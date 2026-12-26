// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

// Runs the browser checker's service worker, web/sw.js, with a stubbed network and cache.
import assert from "node:assert/strict";
import test, { afterEach, beforeEach } from "node:test";
import { setImmediate as tick } from "node:timers/promises";

const PAGE = "https://example.test/Laconic/";
const OWN = [PAGE, `${PAGE}manifest.webmanifest`, `${PAGE}icon-192.png`, `${PAGE}icon-512.png`];
const offline = async () => {
  throw new TypeError("offline");
};

const handlers = {};
let calls;
let stored;
let full;
let shut;
let reply;
let asked;
let sent;
globalThis.self = {
  location: { href: `${PAGE}sw.js` },
  addEventListener: (type, handler) => (handlers[type] = handler),
  skipWaiting: () => calls.push("skipWaiting"),
  clients: { claim: async () => calls.push("claim") },
};
const cache = {
  addAll: async (requests) => {
    await tick();
    for (const { url, cache: mode } of requests) stored.set(url, mode);
  },
  put: async (url, response) => {
    await tick();
    if (full) throw new Error("no room");
    stored.set(url, await response.text());
  },
  match: async (url) => stored.get(url),
};
globalThis.caches = {
  open: async (name) => {
    assert.equal(name, "laconic-check", "the worker opened another site's cache");
    if (shut) throw new Error("no storage");
    return cache;
  },
};
globalThis.fetch = async (request) => {
  sent.push(request.url);
  return reply(request);
};
await import("../web/sw.js");

beforeEach(() => {
  calls = [];
  stored = new Map();
  full = false;
  shut = false;
  reply = offline;
  asked = [];
  sent = [];
});
afterEach(() => assert.deepEqual(sent, asked, "the worker sent a request the page did not make"));

// What the worker hands the browser for an event: undefined when it leaves the event alone.
async function dispatch(type, request) {
  let handed;
  const hand = (promise) => (handed = promise);
  handlers[type]({ request, waitUntil: hand, respondWith: hand });
  return handed;
}
function get(url, mode = "no-cors") {
  asked.push(url);
  return dispatch("fetch", { method: "GET", mode, url });
}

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
  reply = async ({ url }) => new Response(`new ${url}`);
  for (const url of OWN) {
    assert.equal(await (await get(`${url}?from=home`)).text(), `new ${url}?from=home`);
    assert.equal(stored.get(url), `new ${url}?from=home`);
  }
  assert.equal(stored.size, OWN.length);
});

test("a failed reply, or one for another file, is returned but not stored", async () => {
  stored.set(PAGE, "old");
  reply = async () => new Response("missing", { status: 404 });
  assert.equal((await get(PAGE)).status, 404, "the copy hid a failed reply");
  reply = async () => new Response("other");
  assert.equal(await (await get(`${PAGE}other.js`)).text(), "other");
  assert.deepEqual([...stored], [[PAGE, "old"]]);
});

test("a reply that cannot be stored is still returned", async () => {
  stored.set(PAGE, "old");
  reply = async () => new Response("new");
  full = true;
  assert.equal(await (await get(PAGE)).text(), "new");
  shut = true;
  assert.equal(await (await get(PAGE)).text(), "new");
});

test("offline, a navigation gets the page and any other file its own copy", async () => {
  for (const url of OWN) stored.set(url, `copy of ${url}`);
  for (const url of [PAGE, `${PAGE}?from=home`, `${PAGE}index.html`]) {
    assert.equal(await get(url, "navigate"), `copy of ${PAGE}`);
  }
  for (const url of OWN) assert.equal(await get(`${url}?v=1`), `copy of ${url}`);
});

test("offline with no copy, the network's error stands", async () => {
  await assert.rejects(get(PAGE, "navigate"), { name: "TypeError", message: "offline" });
});

test("a request that is not a GET is left to the browser", async () => {
  stored.set(PAGE, "copy");
  assert.equal(await dispatch("fetch", { method: "POST", mode: "navigate", url: PAGE }), undefined);
});
