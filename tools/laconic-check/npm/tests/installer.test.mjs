// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

import assert from 'node:assert/strict';
import { execFileSync, execSync } from 'node:child_process';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import test from 'node:test';
import { fileURLToPath } from 'node:url';
import { gunzipSync } from 'node:zlib';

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
import {
  PACKAGE_DIR,
  buildArchive,
  buildTarGz,
  buildZip,
  copyPackage,
  exitingChild,
  hostFixtureAsset,
  launch,
  makeFixtureManifest,
  runShippedCli,
  verifyInstalledExecution,
  withServer,
} from './fixtures.mjs';

const TESTS_DIR = path.dirname(fileURLToPath(import.meta.url));
const BIN_SCRIPT = path.resolve(TESTS_DIR, '..', 'bin', 'laconic-check.mjs');

test('loadManifest validates shipped checksums.json and rejects malformed fields', () => {
  const manifest = loadManifest(DEFAULT_MANIFEST_PATH);
  // npm installs by package.json's version, and the installer downloads the manifest's.
  const pkg = JSON.parse(fs.readFileSync(path.resolve(TESTS_DIR, '..', 'package.json'), 'utf8'));
  assert.equal(manifest.version, pkg.version);
  assert.equal(manifest.repository, 'yungSNAT/Laconic');
  assert.equal(resolveAsset(manifest, 'linux', 'x64').exe, 'laconic-check');
  assert.equal(resolveAsset(manifest, 'darwin', 'arm64').exe, 'laconic-check');
  assert.equal(resolveAsset(manifest, 'win32', 'x64').exe, 'laconic-check.exe');

  const tmp = fs.mkdtempSync(path.join(os.tmpdir(), 'laconic-manifest-'));
  try {
    const write = (name, obj) => {
      const p = path.join(tmp, name);
      fs.writeFileSync(p, JSON.stringify(obj));
      return p;
    };
    assert.throws(() => loadManifest(write('v.json', { ...manifest, version: 'latest' })), /Invalid manifest version/);
    assert.throws(() => loadManifest(write('r1.json', { ...manifest, repository: '../..' })), /Invalid manifest repository/);
    assert.throws(() => loadManifest(write('r2.json', { ...manifest, repository: 42 })), /Invalid manifest repository/);
    assert.throws(() => loadManifest(write('t.json', { ...manifest, tagPrefix: '../v' })), /Invalid manifest tagPrefix/);
  } finally {
    fs.rmSync(tmp, { recursive: true, force: true });
  }

  assert.throws(() => resolveAsset(manifest, 'freebsd', 'x64'), /no prebuilt release binary/);
  assert.throws(
    () => resolveAsset({ ...manifest, assets: { 'linux:x64': { ...manifest.assets['linux:x64'], sha256: 'short' } } }, 'linux', 'x64'),
    /Invalid pinned SHA-256/,
  );
  assert.throws(
    () => resolveAsset({ ...manifest, assets: { 'linux:x64': { ...manifest.assets['linux:x64'], binarySha256: undefined } } }, 'linux', 'x64'),
    /Invalid pinned SHA-256/,
  );
  assert.throws(
    () => resolveAsset({ ...manifest, assets: { 'linux:x64': { ...manifest.assets['linux:x64'], target: '../evil' } } }, 'linux', 'x64'),
    /Invalid manifest asset metadata/,
  );
  assert.throws(
    () => resolveAsset({ ...manifest, assets: { 'linux:x64': { ...manifest.assets['linux:x64'], format: '7z' } } }, 'linux', 'x64'),
    /Invalid manifest asset metadata/,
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

test('archiveTool, verifyAttestation, defaultBaseUrl and defaultCacheDir cover all platforms', () => {
  assert.deepEqual(archiveTool('zip', 'linux').list('a.zip'), ['unzip', ['-Z1', 'a.zip']]);
  assert.deepEqual(archiveTool('zip', 'linux').extract('a.zip', '/d'), ['unzip', ['-oq', 'a.zip', '-d', '/d']]);
  const winTar = path.join('C:\\Windows', 'System32', 'tar.exe');
  assert.deepEqual(archiveTool('zip', 'win32', {}).list('a.zip'), [winTar, ['-tf', 'a.zip']]);
  assert.deepEqual(archiveTool('zip', 'win32', { SystemRoot: 'C:\\Windows' }).extract('a.zip', 'd'), [winTar, ['-xf', 'a.zip', '-C', 'd']]);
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

test('fetchBytes handles redirects, status errors and streaming byte caps', async () => {
  await withServer(
    (req, res) => {
      if (req.url === '/redir') {
        res.writeHead(302, { Location: '/ok' });
        res.end();
      } else if (req.url === '/ok') {
        res.writeHead(200, { 'Content-Length': '5' });
        res.end('hello');
      } else if (req.url === '/chunked') {
        res.writeHead(200);
        res.write('abc');
        res.end('def');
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
      await assert.rejects(() => fetchBytes(`${base}/chunked`, { allowLocalhost: true, maxBytes: 4 }), /exceeded 4 byte limit/);
      await assert.rejects(() => fetchBytes(`${base}/missing`, { allowLocalhost: true }), /HTTP 404/);
      await assert.rejects(() => fetchBytes(`${base}/bad-redir`, { allowLocalhost: true }), /Redirect failed/);
      await assert.rejects(() => fetchBytes(`${base}/loop`, { allowLocalhost: true }), /Redirect failed/);
      await assert.rejects(() => fetchBytes(`${base}/downgrade`, { allowLocalhost: true }), /must use HTTPS/);
    },
  );
});

test('fetchBytes gives up on a download that stalls', async (t) => {
  const timeout = AbortSignal.timeout.bind(AbortSignal);
  const limits = [];
  t.mock.method(AbortSignal, 'timeout', (ms) => {
    limits.push(ms);
    return timeout(100);
  });
  await withServer(
    (_req, res) => {
      res.setTimeout(3000); // Ends the test should the client never give up.
      res.writeHead(200);
      res.write('partial');
    },
    (base) => assert.rejects(() => fetchBytes(base, { allowLocalhost: true }), { name: 'TimeoutError' }),
  );
  assert.deepEqual(limits, [60_000]);
});

test('altered archives and altered .sha256 files are rejected before extraction or execution', async () => {
  const work = fs.mkdtempSync(path.join(os.tmpdir(), 'laconic-alter-test-'));
  try {
    const sentinel = path.join(work, 'executed.sentinel');
    const asset = hostFixtureAsset(sentinel);
    const entries = [
      { name: 'LICENSE', data: 'Apache-2.0\n' },
      { name: 'NOTICE', data: 'Laconic\n' },
      { name: asset.exe, data: asset.data, mode: 0o755 },
    ];
    const validArchive = buildArchive(asset.format, entries);
    const validHash = sha256Hex(validArchive);
    const alteredArchive = Buffer.from(validArchive);
    alteredArchive[alteredArchive.length - 1] ^= 0xff;
    const archives = {
      'altered-archive': alteredArchive,
      'truncated-archive': validArchive.subarray(0, validArchive.length >> 1),
      'altered-sha': validArchive,
    };

    let mode;
    await withServer(
      (req, res) => {
        if (req.url === `/${asset.file}`) {
          res.writeHead(200);
          res.end(archives[mode]);
        } else {
          const digest = mode === 'altered-sha' ? '0'.repeat(64) : validHash;
          res.writeHead(200);
          res.end(`${digest}  ${asset.file}\n`);
        }
      },
      async (baseUrl) => {
        const manifest = makeFixtureManifest(asset, validHash);
        const cacheDir = path.join(work, 'cache');

        for (mode of ['altered-archive', 'truncated-archive']) {
          let errText = '';
          const alteredCode = await main(['--version'], {
            install: () =>
              installBinary({ manifest, cacheDir, baseUrl: `${baseUrl}///`, allowLocalhost: true, toolRunner: assert.fail }),
            spawn: assert.fail,
            stderr: { write: (chunk) => { errText += chunk; } },
          });
          assert.equal(alteredCode, 2);
          assert.equal(fs.existsSync(sentinel), false);
          assert.equal(fs.existsSync(cacheDir), false);
          assert.match(errText, /failed SHA-256 verification before extraction/);
        }

        mode = 'altered-sha';
        await assert.rejects(
          () => installBinary({ manifest, cacheDir, baseUrl, allowLocalhost: true }),
          /does not match pinned release checksum/,
        );
        assert.equal(fs.existsSync(cacheDir), false);
      },
    );
  } finally {
    fs.rmSync(work, { recursive: true, force: true });
  }
});

function createHostBundle(work) {
  const sentinel = path.join(work, 'executed.sentinel');
  const asset = hostFixtureAsset(sentinel);
  const entries = [
    { name: 'LICENSE', data: 'Apache-2.0\n' },
    { name: 'NOTICE', data: 'Laconic\n' },
    { name: asset.exe, data: asset.data, mode: 0o755 },
  ];
  const validArchive = buildArchive(asset.format, entries);
  const validHash = sha256Hex(validArchive);
  return { sentinel, asset, validArchive, validHash, manifest: makeFixtureManifest(asset, validHash) };
}

test('valid download installs, executes and reuses verified cache', async () => {
  const work = fs.mkdtempSync(path.join(os.tmpdir(), 'laconic-cache-ok-'));
  try {
    const { sentinel, asset, validArchive, validHash, manifest } = createHostBundle(work);
    const cacheDir = path.join(work, 'cache');
    let downloads = 0;
    let attested = false;
    await withServer(
      (req, res) => {
        downloads += 1;
        res.writeHead(200);
        res.end(req.url === `/${asset.file}` ? validArchive : `${validHash}  ${asset.file}\n`);
      },
      async (baseUrl) => {
        const binPath = await installBinary({
          manifest,
          cacheDir,
          baseUrl,
          allowLocalhost: true,
          verifyAttestationFlag: true,
          toolRunner: (cmd, args, opts) => (cmd === 'gh' ? ((attested = true), '') : execFileSync(cmd, args, opts)),
        });
        assert.equal(attested, true);
        assert.deepEqual(fs.readdirSync(path.dirname(binPath)), [asset.exe]);
        const before = downloads;
        assert.equal(await installBinary({ manifest, cacheDir, baseUrl, allowLocalhost: true }), binPath);
        assert.equal(downloads, before);
        const hostRun = await verifyInstalledExecution(binPath, sentinel, cacheDir, asset, {
          runMain: main,
          binScript: copyPackage(path.join(work, 'package'), manifest),
        });
        if (hostRun.cli) {
          assert.equal(hostRun.cli.status, 0);
          assert.equal(hostRun.cli.stdout, `laconic-check ${manifest.version}\n`);
        }
        assert.equal(hostRun.code, 0);
        assert.equal(hostRun.seen, binPath);
        assert.equal(hostRun.ranSentinel, process.platform !== 'win32');
      },
    );
  } finally {
    fs.rmSync(work, { recursive: true, force: true });
  }
});

test('fixture helpers cover cross-platform and archive edge cases', async () => {
  const winRun = await verifyInstalledExecution('fake-bin', 'no-sentinel', 'no-cache', { isShippedHost: false }, {
    platform: 'win32',
    runMain: main,
    binScript: BIN_SCRIPT,
  });
  assert.equal(winRun.code, 0);
  assert.equal(winRun.seen, 'fake-bin');
  const unshippedRun = await verifyInstalledExecution(
    'fake-bin',
    'no-sentinel',
    'no-cache',
    { isShippedHost: false },
    { platform: 'linux', runMain: main, binScript: BIN_SCRIPT, spawn: () => exitingChild(0) },
  );
  assert.equal(unshippedRun.cli, null);
  assert.equal(hostFixtureAsset('s', 'win32', 'x64').exe, 'laconic-check.exe');
  assert.equal(hostFixtureAsset('s', 'freebsd', 'x64').isShippedHost, false);
  assert.ok(buildArchive('zip', [{ name: 'b', data: Buffer.from('x') }]).length > 0);
  assert.ok(buildArchive('tar.gz', [{ name: 'exact', data: Buffer.alloc(512, 65) }]).length > 0);
});

test('a cached binary that misses its pinned digest is replaced, or refused', async (t) => {
  const work = fs.mkdtempSync(path.join(os.tmpdir(), 'laconic-cache-bad-'));
  try {
    const { asset, validArchive, validHash, manifest } = createHostBundle(work);
    const cacheDir = path.join(work, 'cache');
    const install = () =>
      installBinary({
        manifest,
        cacheDir,
        baseUrl: 'https://downloads.example',
        fetchImpl: async (url) =>
          new Response(url.endsWith('.sha256') ? `${validHash}  ${asset.file}\n` : validArchive, { status: 200 }),
      });
    const binPath = await install();
    const plant = () => {
      fs.writeFileSync(binPath, 'foreign');
      fs.writeFileSync(`${binPath}.sha256`, `${sha256Hex('foreign')}  ${asset.exe}\n`);
    };
    plant();
    await assert.rejects(
      () =>
        installBinary({
          manifest,
          cacheDir,
          baseUrl: 'https://downloads.example',
          fetchImpl: async () => new Response('', { status: 503 }),
        }),
      /HTTP 503/,
    );
    assert.equal(await install(), binPath);
    assert.deepEqual(fs.readFileSync(binPath), asset.data);

    // Windows refuses to replace a program that a parallel run has started.
    plant();
    const rename = t.mock.method(fs, 'renameSync', () => {
      throw new Error('EPERM: operation not permitted, rename');
    });
    await assert.rejects(install, /EPERM/);
    const attempts = rename.mock.callCount();
    assert.equal(attempts, 10);
    // Another run reading the old file blocks its replacement only for a moment.
    rename.mock.mockImplementationOnce(fs.copyFileSync, attempts + 2);
    assert.equal(await install(), binPath);
    assert.equal(rename.mock.callCount(), attempts + 3);
    assert.deepEqual(fs.readFileSync(binPath), asset.data);
    plant();
    rename.mock.mockImplementation((from, to) => {
      fs.copyFileSync(from, to);
      throw new Error('EPERM: operation not permitted, rename');
    });
    assert.equal(await install(), binPath);
    assert.deepEqual(fs.readFileSync(binPath), asset.data);
    rename.mock.restore();

    fs.rmSync(binPath);
    fs.mkdirSync(binPath);
    const cli = runShippedCli(BIN_SCRIPT, cacheDir, asset.isShippedHost, { status: 2, stderr: 'not a regular file' });
    assert.equal(cli.status, 2);
    assert.match(cli.stderr, /not a regular file/);
    await assert.rejects(
      () => installBinary({ manifest, cacheDir, baseUrl: 'https://downloads.example' }),
      /not a regular file/,
    );
  } finally {
    fs.rmSync(work, { recursive: true, force: true });
  }
});

test('a binary that misses its pinned digest is not cached', async () => {
  const work = fs.mkdtempSync(path.join(os.tmpdir(), 'laconic-bin-digest-'));
  try {
    const { asset, validArchive, validHash } = createHostBundle(work);
    const cacheDir = path.join(work, 'cache');
    await assert.rejects(
      () =>
        installBinary({
          manifest: makeFixtureManifest({ ...asset, data: 'another build' }, validHash),
          cacheDir,
          baseUrl: 'https://downloads.example',
          fetchImpl: async (url) =>
            new Response(url.endsWith('.sha256') ? `${validHash}  ${asset.file}\n` : validArchive, { status: 200 }),
        }),
      /Extracted .* failed SHA-256 verification/,
    );
    assert.equal(fs.existsSync(cacheDir), false);
  } finally {
    fs.rmSync(work, { recursive: true, force: true });
  }
});

test('parallel first runs all succeed', async () => {
  const work = fs.mkdtempSync(path.join(os.tmpdir(), 'laconic-parallel-'));
  try {
    const script = path.join(work, 'program.sh');
    fs.writeFileSync(script, '#!/bin/sh\nexit 0\n');
    // Windows needs a real program: only a running one blocks its own replacement.
    const program = { win32: 'C:\\Windows\\System32\\whoami.exe' }[process.platform] ?? script;
    const asset = { ...hostFixtureAsset(''), data: fs.readFileSync(program) };
    const archive = buildArchive(asset.format, [
      { name: 'LICENSE', data: 'Apache-2.0\n' },
      { name: 'NOTICE', data: 'Laconic\n' },
      { name: asset.exe, data: asset.data, mode: 0o755 },
    ]);
    const hash = sha256Hex(archive);
    const runs = 6;
    const waiting = [];
    await withServer(
      (req, res) => {
        waiting.push(() => res.end(req.url === `/${asset.file}` ? archive : `${hash}  ${asset.file}\n`));
        // Every run asks for 2 files, and none is answered until all have found the cache empty.
        if (waiting.length === runs * 2) {
          waiting.forEach((answer) => answer());
        }
      },
      async (baseUrl) => {
        const options = JSON.stringify({
          manifest: makeFixtureManifest(asset, hash),
          cacheDir: path.join(work, 'cache'),
          baseUrl,
          allowLocalhost: true,
        });
        const results = await Promise.all(Array.from({ length: runs }, () => launch([], { options })));
        assert.deepEqual(
          results.map(({ status, stderr }) => ({ status, stderr })),
          Array(runs).fill({ status: 0, stderr: '' }),
        );
      },
    );
  } finally {
    fs.rmSync(work, { recursive: true, force: true });
  }
});

test('the packed files have LF endings whatever the checkout', () => {
  const work = fs.mkdtempSync(path.join(os.tmpdir(), 'laconic-pack-'));
  try {
    execSync(`npm pack --silent --ignore-scripts --no-update-notifier --pack-destination "${work}"`, {
      cwd: PACKAGE_DIR,
      stdio: 'pipe',
    });
    const [tarball] = fs.readdirSync(work);
    const packed = gunzipSync(fs.readFileSync(path.join(work, tarball)));
    assert.equal(packed.includes('#!/usr/bin/env node\n'), true);
    assert.equal(packed.includes('\r'), false);
  } finally {
    fs.rmSync(work, { recursive: true, force: true });
  }
});

test('POSIX tar.gz path exercises chmod and extraction on every host OS', async (t) => {
  const chmod = t.mock.method(fs, 'chmodSync');
  const work = fs.mkdtempSync(path.join(os.tmpdir(), 'laconic-posix-test-'));
  try {
    const data = '#!/bin/sh\necho ok\n';
    const posixTar = buildTarGz([
      { name: 'LICENSE', data: 'Apache-2.0\n' },
      { name: 'NOTICE', data: 'Laconic\n' },
      { name: 'laconic-check', data, mode: 0o755 },
    ]);
    const posixHash = sha256Hex(posixTar);
    const posixAsset = {
      target: 'x86_64-unknown-linux-musl',
      file: 'laconic-check-x86_64-unknown-linux-musl.tar.gz',
      format: 'tar.gz',
      exe: 'laconic-check',
      data,
    };
    const manifest = makeFixtureManifest(posixAsset, posixHash, 'linux', 'x64');
    const binPath = await installBinary({
      manifest,
      platform: 'linux',
      arch: 'x64',
      cacheDir: path.join(work, 'cache'),
      baseUrl: 'https://downloads.example',
      fetchImpl: async (url) =>
        new Response(url.endsWith('.sha256') ? `${posixHash}  ${posixAsset.file}\n` : posixTar, {
          status: 200,
        }),
      // GNU tar, which Git for Windows brings, takes the C: of an absolute path for a host name.
      toolRunner: (cmd, args, opts) =>
        execFileSync(cmd, args.map((arg) => (path.isAbsolute(arg) ? path.relative(work, arg) : arg)), { ...opts, cwd: work }),
    });
    assert.equal(fs.existsSync(binPath), true);
    assert.deepEqual(chmod.mock.calls.map((call) => call.arguments[1]), [0o700]);
  } finally {
    fs.rmSync(work, { recursive: true, force: true });
  }
});

const WIN_ZIP_ASSET = {
  target: 'x86_64-pc-windows-msvc',
  file: 'laconic-check-x86_64-pc-windows-msvc.zip',
  format: 'zip',
  exe: 'laconic-check.exe',
  data: 'stub',
};

test('unsafe archive traversal entries are rejected before extraction', async () => {
  const work = fs.mkdtempSync(path.join(os.tmpdir(), 'laconic-unsafe-zip-'));
  try {
    const evilZip = buildZip([
      { name: 'LICENSE', data: 'Apache-2.0\n' },
      { name: 'NOTICE', data: 'Laconic\n' },
      { name: '../laconic-check.exe', data: 'evil' },
    ]);
    const evilHash = sha256Hex(evilZip);
    const cacheDir = path.join(work, 'cache');
    await assert.rejects(
      () =>
        installBinary({
          manifest: makeFixtureManifest(WIN_ZIP_ASSET, evilHash, 'win32', 'x64'),
          platform: 'win32',
          arch: 'x64',
          cacheDir,
          baseUrl: 'https://downloads.example',
          fetchImpl: async (url) =>
            new Response(url.endsWith('.sha256') ? `${evilHash}  ${WIN_ZIP_ASSET.file}\n` : evilZip, { status: 200 }),
          toolRunner: () => 'LICENSE\nNOTICE\n../laconic-check.exe\n',
        }),
      /Unsafe archive path rejected/,
    );
    assert.equal(fs.existsSync(cacheDir), false);
  } finally {
    fs.rmSync(work, { recursive: true, force: true });
  }
});

test('non-regular extracted binary is rejected before caching', async () => {
  const work = fs.mkdtempSync(path.join(os.tmpdir(), 'laconic-nonreg-zip-'));
  try {
    const goodZip = buildZip([
      { name: 'LICENSE', data: 'Apache-2.0\n' },
      { name: 'NOTICE', data: 'Laconic\n' },
      { name: 'laconic-check.exe', data: 'stub' },
    ]);
    const goodHash = sha256Hex(goodZip);
    const cacheDir = path.join(work, 'cache');
    let calls = 0;
    await assert.rejects(
      () =>
        installBinary({
          manifest: makeFixtureManifest(WIN_ZIP_ASSET, goodHash, 'win32', 'x64'),
          platform: 'win32',
          arch: 'x64',
          cacheDir,
          baseUrl: 'https://downloads.example',
          fetchImpl: async (url) =>
            new Response(url.endsWith('.sha256') ? `${goodHash}  ${WIN_ZIP_ASSET.file}\n` : goodZip, { status: 200 }),
          toolRunner: (_cmd, args) => {
            calls += 1;
            if (calls === 1) {
              return 'LICENSE\nNOTICE\nlaconic-check.exe\n';
            }
            fs.mkdirSync(path.join(args[args.length - 1], 'laconic-check.exe'));
            return '';
          },
        }),
      /not a regular file/,
    );
    assert.equal(fs.existsSync(cacheDir), false);
  } finally {
    fs.rmSync(work, { recursive: true, force: true });
  }
});

test('main passes on arguments, standard input and every exit code', async () => {
  const script =
    'process.stdout.write(JSON.stringify([process.argv.slice(1), require("fs").readFileSync(0, "utf8")]));' +
    'process.exitCode = Number(process.argv[1]);';
  for (const status of [0, 1, 2, 7]) {
    const args = [String(status), 'two words', 'a"b', ''];
    const result = await launch(['-e', script, '--', ...args], { input: 'some prose\n' });
    assert.deepEqual(result, { status, signal: null, stdout: JSON.stringify([args, 'some prose\n']), stderr: '' });
  }
});

test('a signal sent to the launcher ends the program and then the launcher', async () => {
  // On Windows kill() ends the launcher outright, and the program must still not outlive it.
  const signals = { win32: ['SIGTERM'] }[process.platform] ?? ['SIGINT', 'SIGTERM', 'SIGHUP'];
  const script = `
    const signal = process.argv[1];
    process.once(signal, () => {
      console.log('forwarded');
      process.kill(process.pid, signal);
    });
    setInterval(() => {}, 1000);
    console.log('ready');
  `;
  for (const signal of signals) {
    const result = await launch(['-e', script, '--', signal], {
      onOutput: (child, stdout) => stdout === 'ready\n' && child.kill(signal),
    });
    assert.equal(result.signal, signal);
    assert.equal(result.stdout.includes('forwarded'), process.platform !== 'win32');
  }
});

test('main forwards signals where the platform has them and raises the one that ended the program', async (t) => {
  const raised = t.mock.method(process, 'kill', () => true);
  const signals = ['SIGINT', 'SIGTERM', 'SIGHUP'];
  for (const [platform, forwarded] of [['linux', signals], ['win32', []]]) {
    const received = [];
    const code = await main([], {
      platform,
      install: async () => '/ok',
      spawn: () => {
        const child = exitingChild(null, 'SIGTERM');
        child.kill = (signal) => received.push(signal);
        process.nextTick(() => signals.forEach((signal) => process.emit(signal, signal)));
        return child;
      },
    });
    assert.deepEqual(received, forwarded);
    assert.deepEqual(raised.mock.calls.at(-1).arguments, [process.pid, 'SIGTERM']);
    assert.equal(code, 2);
    assert.deepEqual(signals.map((signal) => process.listenerCount(signal)), [0, 0, 0]);
  }
  assert.equal(raised.mock.callCount(), 2);
});

test('main returns 2 for its own errors, or 1 under hook, where 2 would block the turn', async () => {
  for (const [argv, expected] of [[[], 2], [['lint', 'hook'], 2], [['hook'], 1]]) {
    let errOut = '';
    const errCode = await main(argv, {
      install: async () => path.join(PACKAGE_DIR, 'missing'),
      stderr: { write: (chunk) => { errOut += chunk; } },
    });
    assert.equal(errCode, expected);
    assert.match(errOut, /spawn .*ENOENT/);
  }

  const prevWrite = process.stderr.write;
  const badCache = fs.mkdtempSync(path.join(os.tmpdir(), 'laconic-bin-entry-'));
  let binErr = '';
  try {
    const shipped = loadManifest(DEFAULT_MANIFEST_PATH);
    const targetAsset = hostFixtureAsset('');
    const targetDir = path.join(badCache, shipped.version, targetAsset.target);
    fs.mkdirSync(path.join(targetDir, targetAsset.exe), { recursive: true });
    process.env.LACONIC_CHECK_CACHE_DIR = badCache;
    process.stderr.write = (chunk) => {
      binErr += chunk;
      return true;
    };
    await import('../bin/laconic-check.mjs');
    assert.equal(process.exitCode, 2);
    assert.match(binErr, /not a regular file|no prebuilt release binary/);
  } finally {
    process.stderr.write = prevWrite;
    process.exitCode = 0;
    delete process.env.LACONIC_CHECK_CACHE_DIR;
    fs.rmSync(badCache, { recursive: true, force: true });
  }
});
