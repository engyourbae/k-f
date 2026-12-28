const CACHE = 'kecilin-v35';
const FILES = ['./','index.html','css/style.css','css/riwayat.css','js/riwayat.js','wasm/kecilin.js','wasm/kecilin_bg.wasm','js/app.js','js/bg.js','js/edit.js','js/hd.js','js/filter.js','js/alat.js','js/alat-pdf.js','js/alat-media.js','js/alat-extra.js','js/alat-qr.js','js/popup.js','js/md.js','js/translate-worker.js','js/scan-worker.js','js/preview.js','fonts/plus-jakarta-sans-latin-400-normal.woff2','fonts/plus-jakarta-sans-latin-700-normal.woff2','manifest.webmanifest','vendor/mediabunny.min.mjs','fonts/gaegu-latin-400-normal.woff2','fonts/gaegu-latin-700-normal.woff2','icons/icon-192.png','icons/icon-512.png'];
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
