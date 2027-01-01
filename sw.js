const CACHE = 'kecilin-v112';
const FILES = ['./','index.html','css/style.css','css/riwayat.css','css/capcut.css','ttd.html','qr.html','h.html','vendor/jsQR.js','js/riwayat.js','js/ttd-hd.js','js/studio-tambahan.js','vendor/qrcode.js','wasm/kecilin.js','wasm/kecilin_bg.wasm','js/app.js','js/bg.js','js/popup.js','js/alat.js','js/alat-pdf.js','js/alat-media.js','js/alat-studio.js','js/alat-extra.js','js/alat-qr.js','js/translate-worker.js','js/scan-worker.js','fonts/plus-jakarta-sans-latin-400-normal.woff2','fonts/plus-jakarta-sans-latin-700-normal.woff2','manifest.webmanifest','vendor/mediabunny.min.mjs','fonts/gaegu-latin-400-normal.woff2','fonts/gaegu-latin-700-normal.woff2','icons/icon-192.png','icons/icon-512.png'];
self.addEventListener('install', e => e.waitUntil(caches.open(CACHE).then(c => c.addAll(FILES.map(f => new Request(f, {cache:'reload'})))).then(() => self.skipWaiting())));
self.addEventListener('activate', e => e.waitUntil(caches.keys().then(k => Promise.all(k.filter(x => x.startsWith('kecilin-') && x !== CACHE).map(x => caches.delete(x)))).then(() => self.clients.claim())));
// File aplikasi diambil langsung dari simpanan (tanpa menunggu jaringan). Update masuk lewat versi CACHE yang baru.
const INTI = new Set(FILES.map(f => new URL(f, self.location).pathname));
self.addEventListener('fetch', e => {
  if(e.request.method !== 'GET' || !e.request.url.startsWith(self.location.origin)) return;
  const dariJaringan = () => fetch(e.request, {cache:'no-cache'}).then(r => {
    if(r.ok){ const copy = r.clone(); caches.open(CACHE).then(c => c.put(e.request, copy)); }
    return r;
  });
  if(INTI.has(new URL(e.request.url).pathname))
    e.respondWith(caches.open(CACHE).then(c => c.match(e.request, {ignoreSearch:true})).then(ada => ada || dariJaringan()));
  else e.respondWith(dariJaringan().catch(() => caches.match(e.request, {ignoreSearch:true})));
});
