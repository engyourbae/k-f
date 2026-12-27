const CACHE = 'kecilin-v33';
const FILES = ['./','index.html','style.css','app.js','bg.js','edit.js','hd.js','filter.js','alat.js','alat-pdf.js','alat-media.js','alat-extra.js','alat-qr.js','popup.js','md.js','translate-worker.js','scan-worker.js','preview.js','fonts/plus-jakarta-sans-latin-400-normal.woff2','fonts/plus-jakarta-sans-latin-700-normal.woff2','manifest.webmanifest','vendor/mediabunny.min.mjs','fonts/gaegu-latin-400-normal.woff2','fonts/gaegu-latin-700-normal.woff2','icons/icon-192.png','icons/icon-512.png'];
self.addEventListener('install', e => e.waitUntil(caches.open(CACHE).then(c => c.addAll(FILES.map(f => new Request(f, {cache:'reload'})))).then(() => self.skipWaiting())));
self.addEventListener('activate', e => e.waitUntil(caches.keys().then(k => Promise.all(k.filter(x => x.startsWith('kecilin-') && x !== CACHE).map(x => caches.delete(x)))).then(() => self.clients.claim())));
// Utamakan jaringan supaya update langsung terlihat, cache dipakai saat offline
self.addEventListener('fetch', e => {
  if(e.request.method !== 'GET' || !e.request.url.startsWith(self.location.origin)) return;
  e.respondWith(fetch(e.request, {cache:'no-cache'}).then(r => {
    if(r.ok){ const copy = r.clone(); caches.open(CACHE).then(c => c.put(e.request, copy)); }
    return r;
  }).catch(() => caches.match(e.request, {ignoreSearch:true})));
});
