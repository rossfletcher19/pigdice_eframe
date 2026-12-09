// Bump this when the caching logic changes, so old caches get cleared.
var cacheName = 'pigdice-pwa-v2';
var filesToCache = [
  './',
  './index.html',
  './pigdice_eframe.js',
  './pigdice_eframe_bg.wasm',
];

/* Cache the app's files, and take over from any older service worker right away */
self.addEventListener('install', function (e) {
  self.skipWaiting();
  e.waitUntil(
    caches.open(cacheName).then(function (cache) {
      return cache.addAll(filesToCache);
    })
  );
});

/* Delete caches left by older versions, and control already-open pages */
self.addEventListener('activate', function (e) {
  e.waitUntil(
    caches.keys().then(function (names) {
      return Promise.all(
        names.filter(function (name) { return name !== cacheName; })
          .map(function (name) { return caches.delete(name); })
      );
    }).then(function () {
      return self.clients.claim();
    })
  );
});

/* Network first, so new versions show up; fall back to the cache when offline */
self.addEventListener('fetch', function (e) {
  if (e.request.method !== 'GET') {
    return;
  }
  e.respondWith(
    fetch(e.request).then(function (response) {
      if (response.ok) {
        var copy = response.clone();
        caches.open(cacheName).then(function (cache) {
          cache.put(e.request, copy);
        });
      }
      return response;
    }).catch(function () {
      return caches.match(e.request);
    })
  );
});
