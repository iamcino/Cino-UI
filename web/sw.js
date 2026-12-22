/* cino-ui service worker (0.14.2): the web app opens without a network.
   Copy it to the root of your app, list your pages in SHELL and register:

     navigator.serviceWorker.register("sw.js");

   - Pages: the network first, the saved copy when offline, else the first
     page in SHELL.
   - Styles, scripts, fonts, icons and pictures of this site: the saved
     copy at once, refreshed in the background for the next start.
   - Other sites, and anything but GET, go straight to the network.
   Raise CACHE when you change SHELL; older caches are deleted. */
"use strict";
const CACHE = "cino-ui-web-1";
// Relative to this file. The start page comes first.
const SHELL = [
  "examples/mobile.html",
  "examples/mobile.webmanifest",
  "tokens.css",
  "fonts.css",
  "base.css",
  "app.css",
  "mobile.css",
  "theme.js",
  "app.js",
  "mobile.js",
  "icons/sprite.svg",
  "icons/cino-ui.svg",
];

self.addEventListener("install", (event) => {
  event.waitUntil(caches.open(CACHE).then((cache) => cache.addAll(SHELL)).then(() => self.skipWaiting()));
});

self.addEventListener("activate", (event) => {
  // Only this app's caches: other apps can share the origin.
  const name = CACHE.replace(/\d+$/, "");
  event.waitUntil(
    caches.keys()
      .then((keys) => Promise.all(keys.filter((k) => k !== CACHE && k.startsWith(name) && /^\d+$/.test(k.slice(name.length))).map((k) => caches.delete(k))))
      .then(() => self.clients.claim())
  );
});

async function save(request, response) {
  // Errors, redirects and partial answers (audio, video) are not kept.
  if (response.status === 200 && response.type === "basic") {
    const cache = await caches.open(CACHE);
    await cache.put(request, response.clone());
  }
  return response;
}

async function page(request) {
  try {
    return await save(request, await fetch(request));
  } catch (error) {
    const cache = await caches.open(CACHE);
    const saved = (await cache.match(request, { ignoreSearch: true })) || (await cache.match(SHELL[0]));
    if (saved) return saved;
    throw error;
  }
}

self.addEventListener("fetch", (event) => {
  const { request } = event;
  if (request.method !== "GET" || new URL(request.url).origin !== self.location.origin) return;
  if (request.mode === "navigate") {
    event.respondWith(page(request));
    return;
  }
  // Data stays fresh: only the parts a page is made of come from the cache.
  if (!["style", "script", "font", "image", "manifest"].includes(request.destination)) return;
  const fresh = fetch(request).then((response) => save(request, response));
  event.waitUntil(fresh.catch(() => {}));
  event.respondWith(caches.open(CACHE).then((cache) => cache.match(request)).then((saved) => saved || fresh));
});
