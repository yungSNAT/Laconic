// Copyright 2026 Ryan Duguid
// SPDX-License-Identifier: Apache-2.0

// Keeps a copy of the page so that it opens with no network. It fetches only the page's own
// files, and never sees the text in the page's boxes. Other sites on this origin share its
// cache storage, so it reads and writes only its own cache.
"use strict";
const CACHE = "laconic-check";
const FILES = ["./", "manifest.webmanifest", "icon-192.png", "icon-512.png"];
const OWN = FILES.map((file) => new URL(file, self.location.href).href);

self.addEventListener("install", (event) => {
  self.skipWaiting();
  event.waitUntil(
    caches.open(CACHE).then((cache) => cache.addAll(OWN.map((url) => new Request(url, { cache: "reload" })))),
  );
});

self.addEventListener("activate", (event) => event.waitUntil(self.clients.claim()));

// The network's answer when there is one, even if it cannot be stored; else the copy.
async function answer(request) {
  const [url] = request.url.split(/[?#]/);
  try {
    const response = await fetch(request);
    if (response.ok && OWN.includes(url)) {
      const copy = response.clone();
      await caches.open(CACHE).then((cache) => cache.put(url, copy)).catch(() => {});
    }
    return response;
  } catch (error) {
    const cache = await caches.open(CACHE);
    const copy = await cache.match(request.mode === "navigate" ? OWN[0] : url);
    if (copy) return copy;
    throw error;
  }
}

self.addEventListener("fetch", (event) => {
  if (event.request.method === "GET") event.respondWith(answer(event.request));
});
