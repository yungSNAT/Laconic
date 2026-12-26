// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

// Runs the browser checker's service worker, web/sw.js, with a stubbed network and cache.
import assert from "node:assert/strict";
import test, { beforeEach } from "node:test";

const PAGE = "https://example.test/Laconic/";
const OWN = [PAGE, `${PAGE}manifest.webmanifest`, `${PAGE}icon-192.png`, `${PAGE}icon-512.png`];
const offline = async () => {
  throw new TypeError("offline");
};

const handlers = {};
let calls;
let stored;
let full;
globalThis.self = {
  location: { href: `${PAGE}sw.js` },
  addEventListener: (type, handler) => (handlers[type] = handler),
  skipWaiting: () => calls.push("skipWaiting"),
  clients: { claim: async () => calls.push("claim") },
};
const cache = {
  addAll: async (requests) => requests.forEach(({ url, cache: mode }) => stored.set(url, mode)),
  put: async (url, response) => {
    if (full) throw new Error("no room");
    stored.set(url, await response.text());
  },
  match: async (url) => stored.get(url),
};
globalThis.caches = {
  open: async (name) => {
    assert.equal(name, "laconic-check", "the worker opened another site's cache");
    return cache;
  },
};
await import("../web/sw.js");

beforeEach(() => {
  calls = [];
  stored = new Map();
  full = false;
});

// What the worker hands the browser for an event: undefined when it leaves the event alone.
async function dispatch(type, request) {
  let handed;
  const hand = (promise) => (handed = promise);
  handlers[type]({ request, waitUntil: hand, respondWith: hand });
  return handed;
}
const get = (url, mode = "no-cors") => dispatch("fetch", { method: "GET", mode, url });

test("install stores exactly the page's own files, past the browser's HTTP cache", async () => {
  await dispatch("install");
  assert.deepEqual([...stored], OWN.map((url) => [url, "reload"]));
  assert.deepEqual(calls, ["skipWaiting"]);
});

test("activate takes over the open pages", async () => {
  await dispatch("activate");
  assert.deepEqual(calls, ["claim"]);
});

test("an online reply is returned and stored without its query", async () => {
  globalThis.fetch = async ({ url }) => new Response(`new ${url}`);
  for (const url of OWN) {
    assert.equal(await (await get(`${url}?from=home`)).text(), `new ${url}?from=home`);
    assert.equal(stored.get(url), `new ${url}?from=home`);
  }
  assert.equal(stored.size, OWN.length);
});

test("a failed reply, or one for another file, is returned but not stored", async () => {
  globalThis.fetch = async () => new Response("missing", { status: 404 });
  assert.equal((await get(PAGE)).status, 404);
  assert.equal(stored.size, 0, "a failed reply was stored");
  globalThis.fetch = async () => new Response("other");
  assert.equal(await (await get(`${PAGE}other.js`)).text(), "other");
  assert.equal(stored.size, 0, "another file was stored");
});

test("a reply that cannot be stored is still returned", async () => {
  stored.set(PAGE, "old");
  full = true;
  globalThis.fetch = async () => new Response("new");
  assert.equal(await (await get(PAGE)).text(), "new");
});

test("offline, a navigation gets the page and any other file its own copy", async () => {
  globalThis.fetch = offline;
  for (const url of OWN) stored.set(url, `copy of ${url}`);
  for (const url of [PAGE, `${PAGE}?from=home`, `${PAGE}index.html`]) {
    assert.equal(await get(url, "navigate"), `copy of ${PAGE}`);
  }
  for (const url of OWN) assert.equal(await get(`${url}?v=1`), `copy of ${url}`);
});

test("offline with no copy, the network's error stands", async () => {
  globalThis.fetch = offline;
  await assert.rejects(get(PAGE, "navigate"), { name: "TypeError", message: "offline" });
});

test("a request that is not a GET is left to the browser", async () => {
  globalThis.fetch = offline;
  stored.set(PAGE, "copy");
  assert.equal(await dispatch("fetch", { method: "POST", mode: "navigate", url: PAGE }), undefined);
});
