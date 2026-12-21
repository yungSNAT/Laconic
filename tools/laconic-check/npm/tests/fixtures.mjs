// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

import { execFileSync } from 'node:child_process';
import fs from 'node:fs';
import http from 'node:http';
import os from 'node:os';
import path from 'node:path';

import { DEFAULT_MANIFEST_PATH, loadManifest, resolveAsset } from '../lib/installer.mjs';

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

export function buildTarGz(entries) {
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

export function hostFixtureAsset(sentinelPath) {
  const shipped = loadManifest(DEFAULT_MANIFEST_PATH);
  const key = `${process.platform}:${process.arch}`;
  const isShippedHost = Object.hasOwn(shipped.assets, key);
  const base = isShippedHost
    ? resolveAsset(shipped, process.platform, process.arch)
    : shipped.assets['linux:x64'];
  const data =
    process.platform === 'win32'
      ? Buffer.from('MZ-synthetic-fixture-binary', 'utf8')
      : Buffer.from(
          `#!/bin/sh\nprintf 'ran' > '${sentinelPath}'\nprintf 'laconic-check 0.14.0\\n'\n`,
          'utf8',
        );
  return { ...base, data, isShippedHost };
}

export function makeFixtureManifest(asset, sha256, platform = process.platform, arch = process.arch) {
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
