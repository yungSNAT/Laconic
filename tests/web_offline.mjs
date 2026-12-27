// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

// Opens the built browser checker in Chromium and checks that it can be installed, that
// checking a text sends no request, and that it still opens and checks once its server is gone.
// Usage: BROWSER=<chromium> SITE=<folder of the built page> node tests/web_offline.mjs
import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { once } from "node:events";
import fs from "node:fs";
import http from "node:http";
import os from "node:os";
import path from "node:path";
import { setTimeout as sleep } from "node:timers/promises";

const { BROWSER: browserPath, SITE: site } = process.env;
const TYPES = { ".html": "text/html", ".js": "text/javascript", ".png": "image/png", ".webmanifest": "application/manifest+json" };

// GitHub Pages serves the page below the repository's name, not at the root.
const requests = [];
let added = "";
const server = http.createServer((request, response) => {
  requests.push(request.url);
  const name = new URL(request.url, "http://localhost").pathname.replace(/^\/Laconic\//, "") || "index.html";
  if (!fs.readdirSync(site).includes(name)) return response.writeHead(404).end();
  response.writeHead(200, { "content-type": TYPES[path.extname(name)] }).end(Buffer.concat([fs.readFileSync(path.join(site, name)), Buffer.from(name === "index.html" ? added : "")]));
});
server.listen(0, "127.0.0.1");
await once(server, "listening");
const url = `http://127.0.0.1:${server.address().port}/Laconic/`;
assert.equal((await fetch(new URL("/", url))).status, 404, "the page is served at the root");

async function until(what, check, tries = 600) {
  let value;
  for (let i = 0; !(value = await check()); i++) {
    assert.ok(i < tries, `timed out: ${what}`);
    await sleep(100);
  }
  return value;
}

const profile = fs.mkdtempSync(path.join(os.tmpdir(), "laconic-web-"));
const browser = spawn(
  browserPath,
  ["--headless=new", "--no-sandbox", "--disable-gpu", "--no-first-run", "--remote-debugging-port=0", `--user-data-dir=${profile}`, "about:blank"],
  { stdio: "ignore" },
);
const closed = once(browser, "exit");
const exited = () => browser.exitCode !== null || browser.signalCode !== null;
try {
  const portFile = path.join(profile, "DevToolsActivePort");
  // A first start on a fresh runner has taken nearly a minute.
  const [port] = await until("the browser starts", () => {
    assert.ok(!exited(), `the browser exited before it started: ${browser.exitCode ?? browser.signalCode}`);
    return fs.existsSync(portFile) && fs.readFileSync(portFile, "utf8").split("\n");
  }, 1800);
  const targets = await (await fetch(`http://127.0.0.1:${port}/json/list`, { signal: AbortSignal.timeout(60_000) })).json();
  const socket = new WebSocket(targets.find((target) => target.type === "page").webSocketDebuggerUrl);
  await once(socket, "open", { signal: AbortSignal.timeout(60_000) });
  const waiting = new Map();
  const blocked = [];
  let id = 0;
  socket.addEventListener("message", ({ data }) => {
    const message = JSON.parse(data);
    if (message.method === "Log.entryAdded" && /Content Security Policy/.test(message.params.entry.text)) blocked.push(message.params.entry.text);
    const resolve = waiting.get(message.id);
    if (typeof resolve === "function") resolve(message);
  });
  const send = async (method, params = {}) => {
    const answer = new Promise((resolve) => waiting.set(++id, resolve));
    socket.send(JSON.stringify({ id, method, params }));
    // A browser that has died or stopped never answers.
    const { result, error } = await Promise.race([answer, sleep(60_000, { error: "no answer within 60 seconds" })]);
    assert.equal(error, undefined, `${method}: ${JSON.stringify(error)}`);
    return result;
  };
  const evaluate = async (expression) => {
    const { result, exceptionDetails } = await send("Runtime.evaluate", { expression, awaitPromise: true, returnByValue: true });
    assert.equal(exceptionDetails, undefined, JSON.stringify(exceptionDetails));
    return result.value;
  };
  const linted = (text) => until(`the page shows '${text}'`, () => evaluate(`document.getElementById("lint-status")?.textContent === ${JSON.stringify(text)}`));

  await send("Log.enable");
  await send("Page.enable");
  await send("Page.navigate", { url });
  await linted("4 findings");
  await until("the worker controls the page", () => evaluate("navigator.serviceWorker.controller !== null"));

  const manifest = await send("Page.getAppManifest");
  assert.equal(manifest.url, `${url}manifest.webmanifest`);
  assert.deepEqual(manifest.errors, []);
  // An installed app keeps its identity, so it must be the page and not the origin other sites share.
  assert.equal((await send("Page.getAppId")).appId, url);
  const { installabilityErrors } = await send("Page.getInstallabilityErrors");
  assert.deepEqual(installabilityErrors, [], "the browser would not install the page");

  // Nothing a reader types may leave the page, by any request at all.
  requests.length = 0;
  await evaluate(`
    document.getElementById("lint-text").value = "The secret-marker color.";
    document.getElementById("original").value = "secret-marker 5";
    document.getElementById("lint-run").click();
    document.getElementById("preserve-run").click();`);
  await linted("1 finding");
  await sleep(1000);
  assert.deepEqual(requests, [], "checking a text sent a request");

  // A copy that cannot be stored must not hide a new version from an online reader.
  const { origin } = new URL(url);
  await send("Storage.overrideQuotaForOrigin", { origin, quotaSize: 1000 });
  added = '<p id="new-version"></p>';
  await send("Page.navigate", { url: "about:blank" });
  await send("Page.navigate", { url });
  await linted("4 findings");
  assert.equal(await evaluate('document.getElementById("new-version") !== null'), true, "a full store hid the new version");
  await send("Storage.overrideQuotaForOrigin", { origin });

  server.close();
  server.closeAllConnections();
  await assert.rejects(fetch(url), "the server is still up");
  for (const address of [url, `${url}?from=home`, `${url}index.html`]) {
    await send("Page.navigate", { url: "about:blank" });
    await send("Page.navigate", { url: address });
    await linted("4 findings");
    assert.equal(await evaluate("location.href"), address);
  }
  assert.deepEqual(blocked, [], "the page's policy blocked something it needs");
  // A request the page never makes: the policy blocks it, and the check above would have seen it.
  await evaluate('fetch("sw.js").catch(() => {})');
  await until("the policy blocks a request", () => blocked.length);
  // Closed this way, the browser ends its child processes before it exits. A killed one leaves
  // its network process still writing to the profile while the profile is deleted. It may exit
  // before it answers.
  await Promise.race([send("Browser.close"), closed]);
  await until("the browser closes", exited);
  console.log("The page can be installed, sends nothing when it checks a text and opens offline.");
} finally {
  // Does nothing to a browser that has closed. A stopped one ignores a gentler signal.
  browser.kill("SIGKILL");
  await closed;
  server.close();
  // A folder left behind is reported and does not fail the test or hide a failed check.
  await fs.promises.rm(profile, { recursive: true, force: true, maxRetries: 10, retryDelay: 200 }).catch(console.warn);
}
process.exit(0);
