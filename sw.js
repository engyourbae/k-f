const CACHE = 'kecilin-v2'; // naikkan angka ini setiap kali ada file yang diubah
const FILES = ['./','index.html','style.css','app.js','manifest.webmanifest','vendor/mediabunny.min.mjs','icons/icon-192.png','icons/icon-512.png'];
self.addEventListener('install', e => e.waitUntil(caches.open(CACHE).then(c => c.addAll(FILES.map(f => new Request(f, {cache:'reload'})))).then(() => self.skipWaiting())));
self.addEventListener('activate', e => e.waitUntil(caches.keys().then(k => Promise.all(k.filter(x => x.startsWith('kecilin-') && x !== CACHE).map(x => caches.delete(x)))).then(() => self.clients.claim())));
self.addEventListener('fetch', e => e.respondWith(caches.match(e.request, {ignoreSearch:true}).then(r => r || fetch(e.request))));
