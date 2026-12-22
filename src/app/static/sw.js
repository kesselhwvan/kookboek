// The service worker: keeps every file of the app on the phone, so the app
// works offline. A new release changes the version below; the phone then
// fetches the new files, and the app shows them when it opens again.
const CACHE = 'kookboek-{versie}';
const FILES = [
  './', 'index.html', 'app.js', 'kookboek.js', 'kookboek_bg.wasm', 'recepten.json',
  'manifest.webmanifest', 'icoon.svg', 'icoon-180.png', 'icoon-192.png', 'icoon-512.png',
];

self.addEventListener('install', function(e){
  e.waitUntil(caches.open(CACHE)
    .then(function(cache){ return cache.addAll(FILES.map(function(f){ return new Request(f, {cache: 'reload'}); })); })
    .then(function(){ return self.skipWaiting(); }));
});

// The files of older versions go.
self.addEventListener('activate', function(e){
  e.waitUntil(caches.keys()
    .then(function(keys){ return Promise.all(keys.filter(function(k){ return k !== CACHE; }).map(function(k){ return caches.delete(k); })); })
    .then(function(){ return self.clients.claim(); }));
});

// From the phone first; the network only for what is not kept.
self.addEventListener('fetch', function(e){
  if (e.request.method !== 'GET') return;
  e.respondWith(caches.open(CACHE)
    .then(function(cache){ return cache.match(e.request, {ignoreSearch: true}); })
    .then(function(hit){ return hit || fetch(e.request); }));
});
