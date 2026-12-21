// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

import { execFileSync, spawnSync } from 'node:child_process';
import { createHash, timingSafeEqual } from 'node:crypto';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const SEMVER_RE = /^\d+\.\d+\.\d+$/;
const HEX64_RE = /^[0-9a-f]{64}$/i;
const REPO_RE = /^[A-Za-z0-9_.-]+\/[A-Za-z0-9_.-]+$/;
const MAX_ARCHIVE_BYTES = 64 * 1024 * 1024;
const MAX_REDIRECTS = 5;
const LOOPBACK_HOSTS = new Set(['127.0.0.1', '::1', '[::1]']);

const MODULE_DIR = path.dirname(fileURLToPath(import.meta.url));
export const DEFAULT_MANIFEST_PATH = path.resolve(MODULE_DIR, '..', 'checksums.json');

export function loadManifest(manifestPath = DEFAULT_MANIFEST_PATH) {
  const manifest = JSON.parse(fs.readFileSync(manifestPath, 'utf8'));
  if (!SEMVER_RE.test(manifest.version)) {
    throw new Error(`Invalid manifest version: ${manifest.version}`);
  }
  if (!REPO_RE.test(manifest.repository)) {
    throw new Error(`Invalid manifest repository: ${manifest.repository}`);
  }
  return manifest;
}

export function resolveAsset(manifest, platform = process.platform, arch = process.arch) {
  const key = `${platform}:${arch}`;
  if (!Object.hasOwn(manifest.assets, key)) {
    throw new Error(`laconic-check has no prebuilt release binary for ${platform}/${arch}`);
  }
  const asset = manifest.assets[key];
  if (!HEX64_RE.test(asset.sha256)) {
    throw new Error(`Invalid pinned SHA-256 for ${key}`);
  }
  return asset;
}

export function assertReleaseUrl(urlString, allowLocalhost = false) {
  const parsed = new URL(urlString);
  if (parsed.username || parsed.password) {
    throw new Error('Release URL must not contain credentials');
  }
  if (parsed.protocol === 'https:') {
    return parsed;
  }
  if (allowLocalhost && parsed.protocol === 'http:' && LOOPBACK_HOSTS.has(parsed.hostname)) {
    return parsed;
  }
  throw new Error(`Release URL must use HTTPS: ${parsed.protocol}`);
}

export function sha256Hex(buffer) {
  return createHash('sha256').update(buffer).digest('hex');
}

export function digestsEqual(left, right) {
  if (!HEX64_RE.test(left) || !HEX64_RE.test(right)) {
    return false;
  }
  return timingSafeEqual(
    Buffer.from(left.toLowerCase(), 'hex'),
    Buffer.from(right.toLowerCase(), 'hex'),
  );
}

export function parseSha256File(text, expectedFile) {
  const lines = text
    .split(/\r?\n/)
    .map((line) => line.trim())
    .filter((line) => line.length > 0);
  if (lines.length !== 1) {
    throw new Error(`Expected 1 checksum line for ${expectedFile}, found ${lines.length}`);
  }
  const match = /^([0-9a-f]{64})\s+\*?(\S+)$/i.exec(lines[0]);
  if (!match) {
    throw new Error(`Malformed SHA-256 file for ${expectedFile}`);
  }
  if (match[2] !== expectedFile) {
    throw new Error(`Checksum filename mismatch: expected ${expectedFile}, got ${match[2]}`);
  }
  return match[1].toLowerCase();
}

export async function fetchBytes(
  urlString,
  { allowLocalhost = false, fetchImpl = fetch, maxBytes = MAX_ARCHIVE_BYTES } = {},
) {
  let current = assertReleaseUrl(urlString, allowLocalhost);
  for (let hops = 0; hops <= MAX_REDIRECTS; hops += 1) {
    const response = await fetchImpl(current.href, { redirect: 'manual' });
    if (response.status >= 300 && response.status < 400) {
      const location = response.headers.get('location');
      if (!location || hops === MAX_REDIRECTS) {
        throw new Error(`Redirect failed for ${current.href}`);
      }
      current = assertReleaseUrl(new URL(location, current).href, allowLocalhost);
      continue;
    }
    if (!response.ok) {
      throw new Error(`Download failed with HTTP ${response.status} for ${current.href}`);
    }
    const bytes = Buffer.from(await response.arrayBuffer());
    if (bytes.length > maxBytes) {
      throw new Error(`Download exceeded ${maxBytes} byte limit`);
    }
    return bytes;
  }
}

export function validateArchiveEntries(entries, expectedExe) {
  const cleaned = entries
    .map((entry) => entry.replace(/\r$/, '').replace(/^\.\//, ''))
    .filter((entry) => entry.length > 0);
  const expected = new Set(['LICENSE', 'NOTICE', expectedExe]);
  const seen = new Set();
  for (const entry of cleaned) {
    if (
      entry.startsWith('/') ||
      entry.includes('\\') ||
      entry.includes('..') ||
      /^[A-Za-z]:/.test(entry)
    ) {
      throw new Error(`Unsafe archive path rejected: ${entry}`);
    }
    if (!expected.has(entry)) {
      throw new Error(`Unexpected archive entry rejected: ${entry}`);
    }
    if (seen.has(entry)) {
      throw new Error(`Duplicate archive entry rejected: ${entry}`);
    }
    seen.add(entry);
  }
  if (seen.size !== expected.size) {
    throw new Error(`Archive missing required entries for ${expectedExe}`);
  }
}

export function archiveTool(format, platform = process.platform) {
  if (format === 'zip' && platform !== 'win32') {
    return {
      list: (archivePath) => ['unzip', ['-Z1', archivePath]],
      extract: (archivePath, destDir) => ['unzip', ['-oq', archivePath, '-d', destDir]],
    };
  }
  if (format === 'zip') {
    return {
      list: (archivePath) => ['tar', ['-tf', archivePath]],
      extract: (archivePath, destDir) => ['tar', ['-xf', archivePath, '-C', destDir]],
    };
  }
  return {
    list: (archivePath) => ['tar', ['-tzf', archivePath]],
    extract: (archivePath, destDir) => ['tar', ['-xzf', archivePath, '-C', destDir]],
  };
}

export function verifyAttestation(archivePath, manifest, runner = execFileSync) {
  const sourceRef = `refs/tags/${manifest.tagPrefix}${manifest.version}`;
  runner(
    'gh',
    ['attestation', 'verify', archivePath, '--repo', manifest.repository, '--source-ref', sourceRef],
    { stdio: 'pipe', shell: false },
  );
}

export function defaultCacheDir(env = process.env, platform = process.platform) {
  if (env.LACONIC_CHECK_CACHE_DIR) {
    return env.LACONIC_CHECK_CACHE_DIR;
  }
  const base =
    platform === 'win32'
      ? env.LOCALAPPDATA || os.tmpdir()
      : env.XDG_CACHE_HOME || path.join(os.homedir(), '.cache');
  return path.join(base, 'laconic-check');
}

function readVerifiedCache(targetDir, exeName) {
  const binPath = path.join(targetDir, exeName);
  const digestPath = path.join(targetDir, `${exeName}.sha256`);
  if (!fs.existsSync(binPath) || !fs.existsSync(digestPath)) {
    return null;
  }
  const stat = fs.lstatSync(binPath);
  // lstatSync does not follow symlinks, so isFile() rejects symlinks and directories.
  if (!stat.isFile()) {
    throw new Error(`Cached binary is not a regular file: ${binPath}`);
  }
  const expected = parseSha256File(fs.readFileSync(digestPath, 'utf8'), exeName);
  const actual = sha256Hex(fs.readFileSync(binPath));
  if (!digestsEqual(expected, actual)) {
    throw new Error(`Cached binary failed SHA-256 verification: ${binPath}`);
  }
  return binPath;
}

export function defaultBaseUrl(manifest) {
  return `https://github.com/${manifest.repository}/releases/download/${manifest.tagPrefix}${manifest.version}`;
}

async function downloadVerifiedArchive(asset, baseUrl, { allowLocalhost, fetchImpl }) {
  const rootUrl = baseUrl.replace(/\/+$/, '');
  const archiveUrl = `${rootUrl}/${asset.file}`;
  const checksumUrl = `${archiveUrl}.sha256`;
  const [archiveBytes, checksumBytes] = await Promise.all([
    fetchBytes(archiveUrl, { allowLocalhost, fetchImpl }),
    fetchBytes(checksumUrl, { allowLocalhost, fetchImpl, maxBytes: 4096 }),
  ]);

  const publishedDigest = parseSha256File(checksumBytes.toString('utf8'), asset.file);
  if (!digestsEqual(publishedDigest, asset.sha256)) {
    throw new Error(
      `Published SHA-256 for ${asset.file} does not match pinned release checksum`,
    );
  }
  const actualDigest = sha256Hex(archiveBytes);
  if (!digestsEqual(actualDigest, asset.sha256)) {
    throw new Error(`Downloaded ${asset.file} failed SHA-256 verification before extraction`);
  }
  return archiveBytes;
}

function stageAndCommitBinary(archiveBytes, asset, targetDir, options) {
  const { manifest, platform, verifyAttestationFlag, toolRunner } = options;
  const staging = fs.mkdtempSync(path.join(os.tmpdir(), 'laconic-check-stage-'));
  try {
    const archivePath = path.join(staging, asset.file);
    const unpackDir = path.join(staging, 'unpack');
    fs.mkdirSync(unpackDir);
    fs.writeFileSync(archivePath, archiveBytes);

    if (verifyAttestationFlag) {
      verifyAttestation(archivePath, manifest, toolRunner);
    }

    const tool = archiveTool(asset.format, platform);
    const [listCmd, listArgs] = tool.list(archivePath);
    const listing = toolRunner(listCmd, listArgs, { encoding: 'utf8', shell: false });
    validateArchiveEntries(listing.split(/\r?\n/), asset.exe);

    const [extractCmd, extractArgs] = tool.extract(archivePath, unpackDir);
    toolRunner(extractCmd, extractArgs, { stdio: 'pipe', shell: false });

    const extractedBin = path.join(unpackDir, asset.exe);
    const stat = fs.lstatSync(extractedBin);
    // lstatSync does not follow symlinks, so isFile() rejects symlinks and directories.
    if (!stat.isFile()) {
      throw new Error(`Extracted ${asset.exe} is not a regular file`);
    }
    const binDigest = sha256Hex(fs.readFileSync(extractedBin));
    if (platform !== 'win32') {
      fs.chmodSync(extractedBin, 0o755);
    }

    fs.mkdirSync(targetDir, { recursive: true });
    const stagedTarget = path.join(targetDir, `.${asset.exe}.${process.pid}.tmp`);
    const stagedDigest = path.join(targetDir, `.${asset.exe}.${process.pid}.sha256.tmp`);
    const finalBin = path.join(targetDir, asset.exe);
    const finalDigest = path.join(targetDir, `${asset.exe}.sha256`);
    fs.copyFileSync(extractedBin, stagedTarget);
    if (platform !== 'win32') {
      fs.chmodSync(stagedTarget, 0o755);
    }
    fs.writeFileSync(stagedDigest, `${binDigest}  ${asset.exe}\n`, 'utf8');
    fs.renameSync(stagedTarget, finalBin);
    fs.renameSync(stagedDigest, finalDigest);
    return finalBin;
  } finally {
    fs.rmSync(staging, { recursive: true, force: true });
  }
}

export async function installBinary({
  manifest = loadManifest(),
  platform = process.platform,
  arch = process.arch,
  cacheDir = defaultCacheDir(),
  baseUrl = defaultBaseUrl(manifest),
  allowLocalhost = false,
  verifyAttestationFlag = false,
  fetchImpl = fetch,
  toolRunner = execFileSync,
} = {}) {
  const asset = resolveAsset(manifest, platform, arch);
  const targetDir = path.join(path.resolve(cacheDir), manifest.version, asset.target);
  const cached = readVerifiedCache(targetDir, asset.exe);
  if (cached) {
    return cached;
  }
  const archiveBytes = await downloadVerifiedArchive(asset, baseUrl, {
    allowLocalhost,
    fetchImpl,
  });
  return stageAndCommitBinary(archiveBytes, asset, targetDir, {
    manifest,
    platform,
    verifyAttestationFlag,
    toolRunner,
  });
}

export async function main(
  argv,
  { install = installBinary, spawn = spawnSync, stderr = process.stderr } = {},
) {
  try {
    const binPath = await install();
    const result = spawn(binPath, argv, { stdio: 'inherit', shell: false });
    if (result.error) {
      throw result.error;
    }
    return result.status ?? 1;
  } catch (error) {
    stderr.write(`laconic-check: ${error.message}\n`);
    return 1;
  }
}
