// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

import assert from 'node:assert/strict';
import { execFileSync, spawnSync } from 'node:child_process';
import fs from 'node:fs';
import http from 'node:http';
import os from 'node:os';
import path from 'node:path';
import test from 'node:test';
import { fileURLToPath } from 'node:url';

import {
  DEFAULT_MANIFEST_PATH,
  archiveTool,
  assertReleaseUrl,
  defaultBaseUrl,
  defaultCacheDir,
  digestsEqual,
  fetchBytes,
  installBinary,
  loadManifest,
  main,
  parseSha256File,
  resolveAsset,
  sha256Hex,
  validateArchiveEntries,
  verifyAttestation,
} from '../lib/installer.mjs';

const TESTS_DIR = path.dirname(fileURLToPath(import.meta.url));
const BIN_SCRIPT = path.resolve(TESTS_DIR, '..', 'bin', 'laconic-check.mjs');

function crc32(buffer) {
  let crc = 0xffffffff;
  for (const byte of buffer) {
    crc ^= byte;
    for (let bit = 0; bit < 8; bit += 1) {
      crc = (crc >>> 1) ^ (0xedb88320 & -(crc & 1));
    }
  }
  return (crc ^ 0xffffffff) >>> 0;
}

function buildZip(entries) {
  const localParts = [];
  const centralParts = [];
  let offset = 0;
  for (const { name, data } of entries) {
    const nameBuf = Buffer.from(name, 'utf8');
    const dataBuf = Buffer.isBuffer(data) ? data : Buffer.from(data, 'utf8');
    const crc = crc32(dataBuf);

    const local = Buffer.alloc(30);
    local.writeUInt32LE(0x04034b50, 0);
    local.writeUInt16LE(20, 4);
    local.writeUInt32LE(crc, 14);
    local.writeUInt32LE(dataBuf.length, 18);
    local.writeUInt32LE(dataBuf.length, 22);
    local.writeUInt16LE(nameBuf.length, 26);
    localParts.push(local, nameBuf, dataBuf);

    const central = Buffer.alloc(46);
    central.writeUInt32LE(0x02014b50, 0);
    central.writeUInt16LE(20, 4);
    central.writeUInt16LE(20, 6);
    central.writeUInt32LE(crc, 16);
    central.writeUInt32LE(dataBuf.length, 20);
    central.writeUInt32LE(dataBuf.length, 24);
    central.writeUInt16LE(nameBuf.length, 28);
    central.writeUInt32LE(offset, 42);
    centralParts.push(central, nameBuf);

    offset += local.length + nameBuf.length + dataBuf.length;
  }
  const centralDir = Buffer.concat(centralParts);
  const eocd = Buffer.alloc(22);
  eocd.writeUInt32LE(0x06054b50, 0);
  eocd.writeUInt16LE(entries.length, 8);
  eocd.writeUInt16LE(entries.length, 10);
  eocd.writeUInt32LE(centralDir.length, 12);
  eocd.writeUInt32LE(offset, 16);
  return Buffer.concat([...localParts, centralDir, eocd]);
}

function buildTarGz(entries) {
  const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'laconic-tar-fixture-'));
  try {
    const names = [];
    for (const { name, data, mode } of entries) {
      const full = path.join(dir, name);
      fs.mkdirSync(path.dirname(full), { recursive: true });
      fs.writeFileSync(full, data);
      if (mode && process.platform !== 'win32') {
        fs.chmodSync(full, mode);
      }
      names.push(name);
    }
    const out = path.join(dir, 'fixture.tar.gz');
    execFileSync('tar', ['-czf', out, '-C', dir, ...names], { shell: false });
    return fs.readFileSync(out);
  } finally {
    fs.rmSync(dir, { recursive: true, force: true });
  }
}

async function withServer(handler, run) {
  const server = http.createServer(handler);
  await new Promise((resolve) => server.listen(0, '127.0.0.1', resolve));
  const { port } = server.address();
  try {
    return await run(`http://127.0.0.1:${port}`);
  } finally {
    await new Promise((resolve) => server.close(resolve));
  }
}

function fixtureExePayload(sentinelPath) {
  if (process.platform === 'win32') {
    return {
      exe: 'laconic-check.exe',
      format: 'zip',
      file: 'laconic-check-x86_64-pc-windows-msvc.zip',
      target: 'x86_64-pc-windows-msvc',
      data: Buffer.from('MZ-synthetic-fixture-binary', 'utf8'),
    };
  }
  const script = `#!/bin/sh\nprintf 'ran' > '${sentinelPath}'\nprintf 'laconic-check 0.14.0\\n'\n`;
  return {
    exe: 'laconic-check',
    format: 'tar.gz',
    file: 'laconic-check-x86_64-unknown-linux-musl.tar.gz',
    target: 'x86_64-unknown-linux-musl',
    data: Buffer.from(script, 'utf8'),
  };
}

function makeFixtureManifest(asset, sha256, platform = process.platform, arch = process.arch) {
  return {
    version: '0.14.0',
    repository: 'yungSNAT/Laconic',
    tagPrefix: 'laconic-check-v',
    assets: {
      [`${platform}:${arch}`]: {
        target: asset.target,
        file: asset.file,
        format: asset.format,
        exe: asset.exe,
        sha256,
      },
    },
  };
}

test('loadManifest validates shipped checksums.json and rejects bad fields', () => {
  const manifest = loadManifest(DEFAULT_MANIFEST_PATH);
  assert.equal(manifest.version, '0.14.0');
  assert.equal(manifest.repository, 'yungSNAT/Laconic');
  assert.equal(resolveAsset(manifest, 'linux', 'x64').exe, 'laconic-check');
  assert.equal(resolveAsset(manifest, 'darwin', 'arm64').exe, 'laconic-check');
  assert.equal(resolveAsset(manifest, 'win32', 'x64').exe, 'laconic-check.exe');

  const tmp = fs.mkdtempSync(path.join(os.tmpdir(), 'laconic-manifest-'));
  try {
    const badVer = path.join(tmp, 'bad-ver.json');
    fs.writeFileSync(badVer, JSON.stringify({ ...manifest, version: 'latest' }));
    assert.throws(() => loadManifest(badVer), /Invalid manifest version/);

    const badRepo = path.join(tmp, 'bad-repo.json');
    fs.writeFileSync(badRepo, JSON.stringify({ ...manifest, repository: 'bad/repo/extra' }));
    assert.throws(() => loadManifest(badRepo), /Invalid manifest repository/);
  } finally {
    fs.rmSync(tmp, { recursive: true, force: true });
  }

  assert.throws(() => resolveAsset(manifest, 'freebsd', 'x64'), /no prebuilt release binary/);
  assert.throws(
    () => resolveAsset({ ...manifest, assets: { 'linux:x64': { sha256: 'short' } } }, 'linux', 'x64'),
    /Invalid pinned SHA-256/,
  );
});

test('URL, checksum and archive validation guards fail closed', () => {
  assert.equal(assertReleaseUrl('https://github.com/yungSNAT/Laconic').protocol, 'https:');
  assert.equal(assertReleaseUrl('http://127.0.0.1:8080/a', true).protocol, 'http:');
  assert.throws(() => assertReleaseUrl('http://example.com/a'), /must use HTTPS/);
  assert.throws(() => assertReleaseUrl('http://example.com/a', true), /must use HTTPS/);
  assert.throws(() => assertReleaseUrl('https://user:pass@github.com/a'), /must not contain credentials/);

  assert.equal(digestsEqual('a'.repeat(64), 'A'.repeat(64)), true);
  assert.equal(digestsEqual('a'.repeat(64), 'b'.repeat(64)), false);
  assert.equal(digestsEqual('short', 'a'.repeat(64)), false);

  const hash = 'f'.repeat(64);
  assert.equal(parseSha256File(`${hash}  file.tar.gz\n`, 'file.tar.gz'), hash);
  assert.equal(parseSha256File(`${hash} *file.zip\r\n`, 'file.zip'), hash);
  assert.throws(() => parseSha256File('', 'file.zip'), /Expected 1 checksum line/);
  assert.throws(() => parseSha256File(`${hash}  a\n${hash}  b\n`, 'a'), /Expected 1 checksum line/);
  assert.throws(() => parseSha256File('not-a-hash  a', 'a'), /Malformed SHA-256/);
  assert.throws(() => parseSha256File(`${hash}  other.zip`, 'file.zip'), /filename mismatch/);

  validateArchiveEntries(['./LICENSE\r', 'NOTICE', 'laconic-check', ''], 'laconic-check');
  assert.throws(() => validateArchiveEntries(['../evil', 'LICENSE', 'NOTICE'], 'laconic-check'), /Unsafe archive path/);
  assert.throws(() => validateArchiveEntries(['/etc/passwd', 'LICENSE', 'NOTICE'], 'laconic-check'), /Unsafe archive path/);
  assert.throws(() => validateArchiveEntries(['sub\\bin', 'LICENSE', 'NOTICE'], 'laconic-check'), /Unsafe archive path/);
  assert.throws(() => validateArchiveEntries(['C:evil', 'LICENSE', 'NOTICE'], 'laconic-check'), /Unsafe archive path/);
  assert.throws(() => validateArchiveEntries(['LICENSE', 'NOTICE', 'laconic-check', 'extra'], 'laconic-check'), /Unexpected archive entry/);
  assert.throws(() => validateArchiveEntries(['LICENSE', 'LICENSE', 'NOTICE', 'laconic-check'], 'laconic-check'), /Duplicate archive entry/);
  assert.throws(() => validateArchiveEntries(['LICENSE', 'NOTICE'], 'laconic-check'), /missing required entries/);
});

test('archiveTool, verifyAttestation and defaultCacheDir cover all platforms', () => {
  assert.deepEqual(archiveTool('zip', 'linux').list('a.zip'), ['unzip', ['-Z1', 'a.zip']]);
  assert.deepEqual(archiveTool('zip', 'linux').extract('a.zip', '/d'), ['unzip', ['-oq', 'a.zip', '-d', '/d']]);
  assert.deepEqual(archiveTool('zip', 'win32').list('a.zip'), ['tar', ['-tf', 'a.zip']]);
  assert.deepEqual(archiveTool('zip', 'win32').extract('a.zip', 'd'), ['tar', ['-xf', 'a.zip', '-C', 'd']]);
  assert.deepEqual(archiveTool('tar.gz', 'linux').list('a.tgz'), ['tar', ['-tzf', 'a.tgz']]);
  assert.deepEqual(archiveTool('tar.gz', 'linux').extract('a.tgz', '/d'), ['tar', ['-xzf', 'a.tgz', '-C', '/d']]);

  let recorded = null;
  verifyAttestation('/tmp/a.tgz', { repository: 'yungSNAT/Laconic', tagPrefix: 'laconic-check-v', version: '0.14.0' }, (cmd, args) => {
    recorded = [cmd, args];
  });
  assert.deepEqual(recorded, [
    'gh',
    ['attestation', 'verify', '/tmp/a.tgz', '--repo', 'yungSNAT/Laconic', '--source-ref', 'refs/tags/laconic-check-v0.14.0'],
  ]);

  assert.equal(defaultCacheDir({ LACONIC_CHECK_CACHE_DIR: '/custom' }, 'linux'), '/custom');
  assert.equal(defaultCacheDir({ XDG_CACHE_HOME: '/xdg' }, 'linux'), path.join('/xdg', 'laconic-check'));
  assert.equal(defaultCacheDir({}, 'linux'), path.join(os.homedir(), '.cache', 'laconic-check'));
  assert.equal(defaultCacheDir({ LOCALAPPDATA: 'C:\\Local' }, 'win32'), path.join('C:\\Local', 'laconic-check'));
  assert.equal(defaultCacheDir({}, 'win32'), path.join(os.tmpdir(), 'laconic-check'));
  assert.equal(
    defaultBaseUrl({ repository: 'yungSNAT/Laconic', tagPrefix: 'laconic-check-v', version: '0.14.0' }),
    'https://github.com/yungSNAT/Laconic/releases/download/laconic-check-v0.14.0',
  );
});

test('fetchBytes handles redirects, status errors and size caps', async () => {
  await withServer(
    (req, res) => {
      if (req.url === '/redir') {
        res.writeHead(302, { Location: '/ok' });
        res.end();
      } else if (req.url === '/ok') {
        res.writeHead(200);
        res.end('hello');
      } else if (req.url === '/bad-redir') {
        res.writeHead(302);
        res.end();
      } else if (req.url === '/loop') {
        res.writeHead(302, { Location: '/loop' });
        res.end();
      } else if (req.url === '/downgrade') {
        res.writeHead(302, { Location: 'http://example.com/evil' });
        res.end();
      } else {
        res.writeHead(404);
        res.end('missing');
      }
    },
    async (base) => {
      const ok = await fetchBytes(`${base}/redir`, { allowLocalhost: true });
      assert.equal(ok.toString('utf8'), 'hello');
      await assert.rejects(() => fetchBytes(`${base}/ok`, { allowLocalhost: true, maxBytes: 2 }), /exceeded 2 byte limit/);
      await assert.rejects(() => fetchBytes(`${base}/missing`, { allowLocalhost: true }), /HTTP 404/);
      await assert.rejects(() => fetchBytes(`${base}/bad-redir`, { allowLocalhost: true }), /Redirect failed/);
      await assert.rejects(() => fetchBytes(`${base}/loop`, { allowLocalhost: true }), /Redirect failed/);
      await assert.rejects(() => fetchBytes(`${base}/downgrade`, { allowLocalhost: true }), /must use HTTPS/);
    },
  );
});

test('installer fixture accepts valid download, caches it and rejects altered downloads before execution', async () => {
  const work = fs.mkdtempSync(path.join(os.tmpdir(), 'laconic-install-test-'));
  try {
    const sentinel = path.join(work, 'executed.sentinel');
    const asset = fixtureExePayload(sentinel);
    const entries = [
      { name: 'LICENSE', data: 'Apache-2.0\n' },
      { name: 'NOTICE', data: 'Laconic\n' },
      { name: asset.exe, data: asset.data, mode: 0o755 },
    ];
    const validArchive = asset.format === 'zip' ? buildZip(entries) : buildTarGz(entries);
    const validHash = sha256Hex(validArchive);
    const alteredArchive = Buffer.from(validArchive);
    alteredArchive[alteredArchive.length - 1] ^= 0xff;

    let mode = 'altered-archive';
    let downloads = 0;

    await withServer(
      (req, res) => {
        downloads += 1;
        if (req.url === `/${asset.file}`) {
          res.writeHead(200);
          res.end(mode === 'altered-archive' ? alteredArchive : validArchive);
        } else if (req.url === `/${asset.file}.sha256`) {
          const digest = mode === 'altered-sha' ? '0'.repeat(64) : validHash;
          res.writeHead(200);
          res.end(`${digest}  ${asset.file}\n`);
        } else {
          res.writeHead(404);
          res.end();
        }
      },
      async (baseUrl) => {
        const manifest = makeFixtureManifest(asset, validHash);
        const cacheDir = path.join(work, 'cache');

        // 1. Altered download bytes must fail BEFORE extraction and BEFORE execution.
        let spawned = false;
        let errText = '';
        const alteredCode = await main(['--version'], {
          install: () => installBinary({ manifest, cacheDir, baseUrl, allowLocalhost: true }),
          spawn: () => {
            spawned = true;
            return { status: 0 };
          },
          stderr: { write: (chunk) => { errText += chunk; } },
        });
        assert.equal(alteredCode, 1);
        assert.equal(spawned, false);
        assert.equal(fs.existsSync(sentinel), false);
        assert.equal(fs.existsSync(cacheDir), false);
        assert.match(errText, /failed SHA-256 verification before extraction/);

        // 2. Altered .sha256 file mismatching pinned checksum fails BEFORE extraction/execution.
        mode = 'altered-sha';
        await assert.rejects(
          () => installBinary({ manifest, cacheDir, baseUrl, allowLocalhost: true }),
          /does not match pinned release checksum/,
        );
        assert.equal(fs.existsSync(cacheDir), false);

        // 3. Valid download installs, optionally checks attestation and caches binary.
        mode = 'valid';
        let attested = false;
        const binPath = await installBinary({
          manifest,
          cacheDir,
          baseUrl,
          allowLocalhost: true,
          verifyAttestationFlag: true,
          toolRunner: (cmd, args, opts) => {
            if (cmd === 'gh') {
              attested = true;
              return '';
            }
            return execFileSync(cmd, args, opts);
          },
        });
        assert.equal(attested, true);
        assert.equal(fs.existsSync(binPath), true);

        // Execute through main() on POSIX directly, or via spy on Windows synthetic binary.
        if (process.platform === 'win32') {
          let seenPath = null;
          const code = await main(['--version'], {
            install: async () => binPath,
            spawn: (exe) => {
              seenPath = exe;
              return { status: 0 };
            },
          });
          assert.equal(code, 0);
          assert.equal(seenPath, binPath);
        } else {
          const code = await main(['--version'], {
            install: async () => binPath,
          });
          assert.equal(code, 0);
          assert.equal(fs.existsSync(sentinel), true);

          // Real bin/laconic-check.mjs execution using verified cache.
          const cli = spawnSync(process.execPath, [BIN_SCRIPT, '--version'], {
            env: { ...process.env, LACONIC_CHECK_CACHE_DIR: cacheDir },
            encoding: 'utf8',
            shell: false,
          });
          assert.equal(cli.status, 0);
          assert.match(cli.stdout, /laconic-check 0\.14\.0/);
        }

        // 4. Second install hits cache without downloading again.
        const before = downloads;
        const cachedPath = await installBinary({ manifest, cacheDir, baseUrl, allowLocalhost: true });
        assert.equal(cachedPath, binPath);
        assert.equal(downloads, before);

        // 5. Altered cached binary fails BEFORE execution (including via CLI entrypoint).
        fs.appendFileSync(binPath, 'tampered');
        await assert.rejects(
          () => installBinary({ manifest, cacheDir, baseUrl, allowLocalhost: true }),
          /Cached binary failed SHA-256 verification/,
        );
        const tamperedCli = spawnSync(process.execPath, [BIN_SCRIPT, '--version'], {
          env: { ...process.env, LACONIC_CHECK_CACHE_DIR: cacheDir },
          encoding: 'utf8',
          shell: false,
        });
        assert.equal(tamperedCli.status, 1);
        assert.match(tamperedCli.stderr, /Cached binary failed SHA-256 verification/);

        // 6. Non-regular cached path (directory in place of binary) fails closed.
        fs.rmSync(binPath);
        fs.mkdirSync(binPath);
        await assert.rejects(
          () => installBinary({ manifest, cacheDir, baseUrl, allowLocalhost: true }),
          /not a regular file/,
        );

        // 7. POSIX tar.gz install path exercises chmod and extraction on every host OS.
        const posixEntries = [
          { name: 'LICENSE', data: 'Apache-2.0\n' },
          { name: 'NOTICE', data: 'Laconic\n' },
          { name: 'laconic-check', data: '#!/bin/sh\necho ok\n', mode: 0o755 },
        ];
        const posixTar = buildTarGz(posixEntries);
        const posixHash = sha256Hex(posixTar);
        const posixAsset = {
          target: 'x86_64-unknown-linux-musl',
          file: 'laconic-check-x86_64-unknown-linux-musl.tar.gz',
          format: 'tar.gz',
          exe: 'laconic-check',
        };
        const posixManifest = makeFixtureManifest(posixAsset, posixHash, 'linux', 'x64');
        const posixCache = path.join(work, 'posix-cache');
        const posixBin = await installBinary({
          manifest: posixManifest,
          platform: 'linux',
          arch: 'x64',
          cacheDir: posixCache,
          baseUrl: 'https://downloads.example',
          fetchImpl: async (url) => ({
            ok: true,
            status: 200,
            headers: new Headers(),
            arrayBuffer: async () =>
              url.endsWith('.sha256')
                ? Buffer.from(`${posixHash}  ${posixAsset.file}\n`, 'utf8')
                : posixTar,
          }),
        });
        assert.equal(fs.existsSync(posixBin), true);
      },
    );
  } finally {
    fs.rmSync(work, { recursive: true, force: true });
  }
});

test('installer rejects unsafe archive entries and non-regular extracted files before caching', async () => {
  const work = fs.mkdtempSync(path.join(os.tmpdir(), 'laconic-unsafe-zip-'));
  try {
    const evilZip = buildZip([
      { name: 'LICENSE', data: 'Apache-2.0\n' },
      { name: 'NOTICE', data: 'Laconic\n' },
      { name: '../laconic-check.exe', data: 'evil' },
    ]);
    const evilHash = sha256Hex(evilZip);
    const asset = {
      target: 'x86_64-pc-windows-msvc',
      file: 'laconic-check-x86_64-pc-windows-msvc.zip',
      format: 'zip',
      exe: 'laconic-check.exe',
    };
    const manifest = makeFixtureManifest(asset, evilHash, 'win32', 'x64');
    const cacheDir = path.join(work, 'cache');

    await withServer(
      (req, res) => {
        if (req.url === `/${asset.file}`) {
          res.writeHead(200);
          res.end(evilZip);
        } else {
          res.writeHead(200);
          res.end(`${evilHash}  ${asset.file}\n`);
        }
      },
      async (baseUrl) => {
        await assert.rejects(
          () =>
            installBinary({
              manifest,
              platform: 'win32',
              arch: 'x64',
              cacheDir,
              baseUrl,
              allowLocalhost: true,
              toolRunner: () => 'LICENSE\nNOTICE\n../laconic-check.exe\n',
            }),
          /Unsafe archive path rejected/,
        );
        assert.equal(fs.existsSync(cacheDir), false);
      },
    );

    // Extracted non-regular entry (directory) is rejected before caching.
    const goodZip = buildZip([
      { name: 'LICENSE', data: 'Apache-2.0\n' },
      { name: 'NOTICE', data: 'Laconic\n' },
      { name: 'laconic-check.exe', data: 'stub' },
    ]);
    const goodHash = sha256Hex(goodZip);
    const manifest2 = makeFixtureManifest(asset, goodHash, 'win32', 'x64');
    await withServer(
      (req, res) => {
        if (req.url === `/${asset.file}`) {
          res.writeHead(200);
          res.end(goodZip);
        } else {
          res.writeHead(200);
          res.end(`${goodHash}  ${asset.file}\n`);
        }
      },
      async (baseUrl) => {
        let calls = 0;
        await assert.rejects(
          () =>
            installBinary({
              manifest: manifest2,
              platform: 'win32',
              arch: 'x64',
              cacheDir,
              baseUrl,
              allowLocalhost: true,
              toolRunner: (_cmd, args) => {
                calls += 1;
                if (calls === 1) {
                  return 'LICENSE\nNOTICE\nlaconic-check.exe\n';
                }
                const unpackDir = args[args.length - 1];
                fs.mkdirSync(path.join(unpackDir, 'laconic-check.exe'));
                return '';
              },
            }),
          /not a regular file/,
        );
        assert.equal(fs.existsSync(cacheDir), false);
      },
    );
  } finally {
    fs.rmSync(work, { recursive: true, force: true });
  }
});

test('main propagates spawn errors and non-zero exit codes', async () => {
  let errOut = '';
  const errCode = await main([], {
    install: async () => '/missing',
    spawn: () => ({ error: new Error('spawn ENOENT') }),
    stderr: { write: (chunk) => { errOut += chunk; } },
  });
  assert.equal(errCode, 1);
  assert.match(errOut, /spawn ENOENT/);

  const nullStatus = await main([], {
    install: async () => '/ok',
    spawn: () => ({ status: null }),
  });
  assert.equal(nullStatus, 1);
});
