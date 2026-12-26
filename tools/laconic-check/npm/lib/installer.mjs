// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

import { execFileSync, spawn as spawnChild } from 'node:child_process';
import { createHash, randomBytes, timingSafeEqual } from 'node:crypto';
import { once } from 'node:events';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';
import { fileURLToPath } from 'node:url';

const SEMVER_RE = /^\d+\.\d+\.\d+$/;
const HEX64_RE = /^[0-9a-f]{64}$/i;
const SEGMENT_RE = /^[A-Za-z0-9._-]+$/;
const TAG_PREFIX_RE = /^[A-Za-z0-9._-]+$/;
const VALID_FORMATS = new Set(['tar.gz', 'zip']);
const MAX_ARCHIVE_BYTES = 64 * 1024 * 1024;
const MAX_REDIRECTS = 5;
const FETCH_TIMEOUT_MS = 60_000;
const RENAME_ATTEMPTS = 10;
const RENAME_DELAY_MS = 50;
const FORWARDED_SIGNALS = ['SIGINT', 'SIGTERM', 'SIGHUP'];
const LOOPBACK_HOSTS = new Set(['127.0.0.1', '::1', '[::1]']);

const MODULE_DIR = path.dirname(fileURLToPath(import.meta.url));
export const DEFAULT_MANIFEST_PATH = path.resolve(MODULE_DIR, '..', 'checksums.json');

function isSafeSegment(value) {
  return (
    typeof value === 'string' &&
    SEGMENT_RE.test(value) &&
    value !== '.' &&
    value !== '..' &&
    !value.includes('..')
  );
}

function isValidRepo(repository) {
  if (typeof repository !== 'string') {
    return false;
  }
  const parts = repository.split('/');
  return parts.length === 2 && isSafeSegment(parts[0]) && isSafeSegment(parts[1]);
}

export function loadManifest(manifestPath = DEFAULT_MANIFEST_PATH) {
  // nosemgrep: javascript_pathtraversal_rule-non-literal-fs-filename -- loads package-bundled checksums.json or explicit caller manifest
  const manifest = JSON.parse(fs.readFileSync(manifestPath, 'utf8'));
  if (!SEMVER_RE.test(manifest.version)) {
    throw new Error(`Invalid manifest version: ${manifest.version}`);
  }
  if (!isValidRepo(manifest.repository)) {
    throw new Error(`Invalid manifest repository: ${manifest.repository}`);
  }
  if (typeof manifest.tagPrefix !== 'string' || !TAG_PREFIX_RE.test(manifest.tagPrefix)) {
    throw new Error(`Invalid manifest tagPrefix: ${manifest.tagPrefix}`);
  }
  return manifest;
}

export function resolveAsset(manifest, platform = process.platform, arch = process.arch) {
  const key = `${platform}:${arch}`;
  if (!Object.hasOwn(manifest.assets, key)) {
    throw new Error(`laconic-check has no prebuilt release binary for ${platform}/${arch}`);
  }
  const asset = manifest.assets[key];
  if (
    !isSafeSegment(asset.target) ||
    !isSafeSegment(asset.file) ||
    !isSafeSegment(asset.exe) ||
    !VALID_FORMATS.has(asset.format)
  ) {
    throw new Error(`Invalid manifest asset metadata for ${key}`);
  }
  if (!HEX64_RE.test(asset.sha256) || !HEX64_RE.test(asset.binarySha256)) {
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

async function readResponseBounded(response, maxBytes) {
  const contentLength = response.headers.get('content-length');
  if (contentLength !== null && Number(contentLength) > maxBytes) {
    await response.body?.cancel();
    throw new Error(`Download exceeded ${maxBytes} byte limit`);
  }
  const chunks = [];
  let total = 0;
  for await (const chunk of response.body) {
    const buf = Buffer.from(chunk);
    total += buf.length;
    if (total > maxBytes) {
      throw new Error(`Download exceeded ${maxBytes} byte limit`);
    }
    chunks.push(buf);
  }
  return Buffer.concat(chunks);
}

export async function fetchBytes(
  urlString,
  { allowLocalhost = false, fetchImpl = fetch, maxBytes = MAX_ARCHIVE_BYTES } = {},
) {
  let current = assertReleaseUrl(urlString, allowLocalhost);
  for (let hops = 0; hops <= MAX_REDIRECTS; hops += 1) {
    const response = await fetchImpl(current.href, {
      redirect: 'manual',
      signal: AbortSignal.timeout(FETCH_TIMEOUT_MS),
    });
    if (response.status >= 300 && response.status < 400) {
      await response.body?.cancel();
      const location = response.headers.get('location');
      if (!location) {
        throw new Error(`Redirect failed for ${current.href}`);
      }
      if (hops < MAX_REDIRECTS) {
        current = assertReleaseUrl(new URL(location, current).href, allowLocalhost);
      }
      continue;
    }
    if (!response.ok) {
      await response.body?.cancel();
      throw new Error(`Download failed with HTTP ${response.status} for ${current.href}`);
    }
    return readResponseBounded(response, maxBytes);
  }
  throw new Error(`Redirect failed for ${current.href}`);
}

function isUnsafeArchivePath(entry) {
  return (
    entry.startsWith('/') ||
    entry.includes('\\') ||
    entry.includes('..') ||
    /^[A-Za-z]:/.test(entry)
  );
}

export function validateArchiveEntries(entries, expectedExe) {
  const cleaned = entries
    .map((entry) => entry.replace(/\r$/, '').replace(/^\.\//, ''))
    .filter((entry) => entry.length > 0);
  const expected = new Set(['LICENSE', 'NOTICE', expectedExe]);
  const seen = new Set();
  for (const entry of cleaned) {
    if (isUnsafeArchivePath(entry)) {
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

export function archiveTool(format, platform = process.platform, env = process.env) {
  if (format === 'zip' && platform !== 'win32') {
    return {
      list: (archivePath) => ['unzip', ['-Z1', archivePath]],
      extract: (archivePath, destDir) => ['unzip', ['-oq', archivePath, '-d', destDir]],
    };
  }
  if (format === 'zip') {
    const tarExe = path.join(env.SystemRoot || 'C:\\Windows', 'System32', 'tar.exe');
    return {
      list: (archivePath) => [tarExe, ['-tf', archivePath]],
      extract: (archivePath, destDir) => [tarExe, ['-xf', archivePath, '-C', destDir]],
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

function lstatOrNull(filePath) {
  try {
    // nosemgrep: javascript_pathtraversal_rule-non-literal-fs-filename -- checks validated cache entry without following symlinks
    return fs.lstatSync(filePath);
  } catch {
    return null;
  }
}

function isVerifiedCache(binPath, asset) {
  const stat = lstatOrNull(binPath);
  if (!stat) {
    return false;
  }
  if (!stat.isFile()) {
    throw new Error(`Cached binary is not a regular file: ${binPath}`);
  }
  // nosemgrep: javascript_pathtraversal_rule-non-literal-fs-filename -- verified regular binary file inside versioned cache directory
  return digestsEqual(sha256Hex(fs.readFileSync(binPath)), asset.binarySha256);
}

export function defaultBaseUrl(manifest) {
  return `https://github.com/${manifest.repository}/releases/download/${manifest.tagPrefix}${manifest.version}`;
}

function trimTrailingSlashes(value) {
  let end = value.length;
  while (end > 0 && value.charCodeAt(end - 1) === 47) {
    end -= 1;
  }
  return value.slice(0, end);
}

async function downloadVerifiedArchive(asset, baseUrl, { allowLocalhost, fetchImpl }) {
  const rootUrl = trimTrailingSlashes(baseUrl);
  const archiveUrl = `${rootUrl}/${asset.file}`;
  const checksumUrl = `${archiveUrl}.sha256`;
  const [archiveBytes, checksumBytes] = await Promise.all([
    fetchBytes(archiveUrl, { allowLocalhost, fetchImpl }),
    fetchBytes(checksumUrl, { allowLocalhost, fetchImpl, maxBytes: 4096 }),
  ]);

  const publishedDigest = parseSha256File(checksumBytes.toString('utf8'), asset.file);
  if (!digestsEqual(publishedDigest, asset.sha256)) {
    throw new Error(`Published SHA-256 for ${asset.file} does not match pinned release checksum`);
  }
  const actualDigest = sha256Hex(archiveBytes);
  if (!digestsEqual(actualDigest, asset.sha256)) {
    throw new Error(`Downloaded ${asset.file} failed SHA-256 verification before extraction`);
  }
  return archiveBytes;
}

// Windows also refuses whilst a parallel run reads the old file, which takes only a moment.
async function renameWithRetry(from, to, attempts = RENAME_ATTEMPTS) {
  try {
    // nosemgrep: javascript_pathtraversal_rule-non-literal-fs-filename -- atomic replacement within versioned cache directory
    fs.renameSync(from, to);
  } catch (error) {
    if (attempts === 1) {
      throw error;
    }
    await sleep(RENAME_DELAY_MS);
    await renameWithRetry(from, to, attempts - 1);
  }
}

async function commitToCache(extractedBin, asset, targetDir, platform) {
  // nosemgrep: javascript_pathtraversal_rule-non-literal-fs-filename -- versioned cache directory derived from validated semver and target
  fs.mkdirSync(targetDir, { recursive: true });
  const nonce = `${process.pid}-${randomBytes(8).toString('hex')}`;
  const stagedTarget = path.join(targetDir, `.${asset.exe}.${nonce}.tmp`);
  const finalBin = path.join(targetDir, asset.exe);
  try {
    fs.copyFileSync(extractedBin, stagedTarget, fs.constants.COPYFILE_EXCL);
    if (platform !== 'win32') {
      // nosemgrep: javascript_pathtraversal_rule-non-literal-fs-filename -- newly created temp file inside versioned cache directory
      fs.chmodSync(stagedTarget, 0o700);
    }
    try {
      await renameWithRetry(stagedTarget, finalBin);
    } catch (error) {
      // Windows refuses to replace a program that a parallel first run has already started.
      if (!isVerifiedCache(finalBin, asset)) {
        throw error;
      }
    }
    return finalBin;
  } finally {
    fs.rmSync(stagedTarget, { force: true });
  }
}

async function stageAndCommitBinary(archiveBytes, asset, targetDir, options) {
  const { manifest, platform, verifyAttestationFlag, toolRunner } = options;
  const staging = fs.mkdtempSync(path.join(os.tmpdir(), 'laconic-check-stage-'));
  try {
    const archivePath = path.join(staging, asset.file);
    const unpackDir = path.join(staging, 'unpack');
    // nosemgrep: javascript_pathtraversal_rule-non-literal-fs-filename -- fresh mkdtempSync staging directory
    fs.mkdirSync(unpackDir);
    // nosemgrep: javascript_pathtraversal_rule-non-literal-fs-filename -- validated asset filename inside fresh mkdtempSync staging directory
    fs.writeFileSync(archivePath, archiveBytes, { flag: 'wx' });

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
    // nosemgrep: javascript_pathtraversal_rule-non-literal-fs-filename -- validated exe name inside fresh mkdtempSync unpack directory
    const stat = fs.lstatSync(extractedBin);
    if (!stat.isFile()) {
      throw new Error(`Extracted ${asset.exe} is not a regular file`);
    }
    // nosemgrep: javascript_pathtraversal_rule-non-literal-fs-filename -- verified regular file inside fresh mkdtempSync unpack directory
    if (!digestsEqual(sha256Hex(fs.readFileSync(extractedBin)), asset.binarySha256)) {
      throw new Error(`Extracted ${asset.exe} failed SHA-256 verification`);
    }
    return await commitToCache(extractedBin, asset, targetDir, platform);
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
  const cached = path.join(targetDir, asset.exe);
  if (isVerifiedCache(cached, asset)) {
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

async function runBinary(binPath, argv, spawn, platform) {
  let child;
  const forward = (signal) => {
    // A Windows console sends Ctrl+C to the child itself, and kill() there would only terminate it.
    if (platform !== 'win32') {
      child.kill(signal);
    }
  };
  FORWARDED_SIGNALS.forEach((signal) => process.on(signal, forward));
  try {
    child = spawn(binPath, argv, { stdio: 'inherit', shell: false });
    return await once(child, 'exit');
  } finally {
    FORWARDED_SIGNALS.forEach((signal) => process.off(signal, forward));
  }
}

// Returns the checker's exit status, or 2 for the launcher's own errors, as docs/checker.md defines.
// Under `hook` they return 1, as the checker's do: from a Stop hook, 2 sends the agent back to work.
export async function main(
  argv,
  { install = installBinary, spawn = spawnChild, stderr = process.stderr, platform = process.platform } = {},
) {
  const failure = argv[0] === 'hook' ? 1 : 2;
  try {
    const [status, signal] = await runBinary(await install(), argv, spawn, platform);
    if (signal) {
      process.kill(process.pid, signal);
    }
    return status ?? failure;
  } catch (error) {
    stderr.write(`laconic-check: ${error.message}\n`);
    return failure;
  }
}
