// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

import { spawn, spawnSync } from 'node:child_process';
import { EventEmitter, once } from 'node:events';
import fs from 'node:fs';
import http from 'node:http';
import path from 'node:path';
import { text } from 'node:stream/consumers';
import { fileURLToPath } from 'node:url';
import { gzipSync } from 'node:zlib';

import { DEFAULT_MANIFEST_PATH, loadManifest, resolveAsset, sha256Hex } from '../lib/installer.mjs';

export const PACKAGE_DIR = fileURLToPath(new URL('..', import.meta.url));

// Runs main() in its own process. With installer options it installs and runs that binary;
// without them the program it runs is Node.js, which every host has.
const LAUNCHER = `
  import { installBinary, main } from ${JSON.stringify(new URL('../lib/installer.mjs', import.meta.url))};
  const [options, ...argv] = process.argv.slice(1);
  const install = async () => (options ? installBinary(JSON.parse(options)) : process.execPath);
  process.exitCode = await main(argv, { install });
`;

export async function launch(argv, { options = '', input = '', onOutput = () => {} } = {}) {
  const child = spawn(process.execPath, ['--input-type=module', '-e', LAUNCHER, '--', options, ...argv]);
  const stderr = text(child.stderr);
  let stdout = '';
  child.stdout.on('data', (chunk) => {
    stdout += chunk;
    onOutput(child, stdout);
  });
  child.stdin.end(input);
  const [status, signal] = await once(child, 'close');
  return { status, signal, stdout, stderr: await stderr };
}

export function exitingChild(status, signal = null) {
  const child = new EventEmitter();
  setImmediate(() => child.emit('exit', status, signal));
  return child;
}

// A copy of the package pinned to a fixture, so its bin entry runs without the network.
export function copyPackage(dir, manifest) {
  for (const part of ['bin', 'lib']) {
    fs.cpSync(path.join(PACKAGE_DIR, part), path.join(dir, part), { recursive: true });
  }
  fs.writeFileSync(path.join(dir, 'checksums.json'), JSON.stringify(manifest));
  return path.join(dir, 'bin', 'laconic-check.mjs');
}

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

export function buildZip(entries) {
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

function tarHeader(name, size, mode) {
  const header = Buffer.alloc(512);
  header.write(name, 0, 100, 'utf8');
  header.write(`${mode.toString(8).padStart(7, '0')}\0`, 100, 8, 'ascii');
  header.write('0000000\0', 108, 8, 'ascii');
  header.write('0000000\0', 116, 8, 'ascii');
  header.write(`${size.toString(8).padStart(11, '0')}\0`, 124, 12, 'ascii');
  header.write('00000000000\0', 136, 12, 'ascii');
  header.fill(0x20, 148, 156);
  header.write('0', 156, 1, 'ascii');
  header.write('ustar\0', 257, 6, 'ascii');
  header.write('00', 263, 2, 'ascii');
  let sum = 0;
  for (const byte of header) {
    sum += byte;
  }
  header.write(`${sum.toString(8).padStart(6, '0')}\0 `, 148, 8, 'ascii');
  return header;
}

export function buildTarGz(entries) {
  const parts = [];
  for (const { name, data, mode } of entries) {
    const dataBuf = Buffer.isBuffer(data) ? data : Buffer.from(data, 'utf8');
    parts.push(tarHeader(name, dataBuf.length, mode || 0o644), dataBuf);
    const pad = (512 - (dataBuf.length % 512)) % 512;
    if (pad > 0) {
      parts.push(Buffer.alloc(pad));
    }
  }
  parts.push(Buffer.alloc(1024));
  return gzipSync(Buffer.concat(parts));
}

export function buildArchive(format, entries) {
  return format === 'zip' ? buildZip(entries) : buildTarGz(entries);
}

export async function withServer(handler, run) {
  const server = http.createServer(handler);
  await new Promise((resolve) => server.listen(0, '127.0.0.1', resolve));
  const { port } = server.address();
  try {
    return await run(`http://127.0.0.1:${port}`);
  } finally {
    await new Promise((resolve) => server.close(resolve));
  }
}

export function hostFixtureAsset(sentinelPath, platform = process.platform, arch = process.arch) {
  const shipped = loadManifest(DEFAULT_MANIFEST_PATH);
  const key = `${platform}:${arch}`;
  const isShippedHost = Object.hasOwn(shipped.assets, key);
  const base = isShippedHost
    ? resolveAsset(shipped, platform, arch)
    : shipped.assets['linux:x64'];
  const data =
    platform === 'win32'
      ? Buffer.from('MZ-synthetic-fixture-binary', 'utf8')
      : Buffer.from(
          `#!/bin/sh\nprintf 'ran' > '${sentinelPath}'\nprintf 'laconic-check ${shipped.version}\\n'\n`,
          'utf8',
        );
  return { ...base, data, isShippedHost };
}

export function runShippedCli(binScript, cacheDir, isShippedHost, fallback = null, runner = spawnSync) {
  if (!isShippedHost) {
    return fallback;
  }
  return runner(process.execPath, [binScript, '--version'], {
    env: { ...process.env, LACONIC_CHECK_CACHE_DIR: cacheDir },
    encoding: 'utf8',
    shell: false,
  });
}

export async function verifyInstalledExecution(
  binPath,
  sentinel,
  cacheDir,
  asset,
  { platform = process.platform, runMain, binScript, spawn, runner = spawnSync },
) {
  if (platform === 'win32') {
    let seen = null;
    const code = await runMain(['--version'], {
      install: async () => binPath,
      spawn: (p) => ((seen = p), exitingChild(0)),
    });
    return { code, seen, ranSentinel: false, cli: null };
  }
  const code = await runMain(['--version'], { install: async () => binPath, spawn });
  const cli = runShippedCli(binScript, cacheDir, asset.isShippedHost, null, runner);
  return { code, seen: binPath, ranSentinel: fs.existsSync(sentinel), cli };
}

export function makeFixtureManifest(asset, sha256, platform = process.platform, arch = process.arch) {
  return {
    version: loadManifest(DEFAULT_MANIFEST_PATH).version,
    repository: 'yungSNAT/Laconic',
    tagPrefix: 'laconic-check-v',
    assets: {
      [`${platform}:${arch}`]: {
        target: asset.target,
        file: asset.file,
        format: asset.format,
        exe: asset.exe,
        sha256,
        binarySha256: sha256Hex(asset.data),
      },
    },
  };
}
