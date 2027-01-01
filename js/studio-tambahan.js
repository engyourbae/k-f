// Cubit = zoom, geser = pindah (saat Titik kunci aktif)
window.kecilinGerak = panel => {
  const layar = panel.querySelector('.layar canvas');
  if (!layar) return;
  const jari = new Map(), el = s => panel.querySelector(s);
  let awal = null, ubah = false;
  const atur = (s, v) => { const i = el(s); if (i) { i.value = v; i.dispatchEvent(new Event('input', { bubbles: true })); ubah = true; } };
  const catat = () => {
    const p = [...jari.values()];
    awal = p.length ? { mx: p[1] ? (p[0].x+p[1].x)/2 : 0, my: p[1] ? (p[0].y+p[1].y)/2 : 0, x: p[0].x, y: p[0].y, d: p[1] ? Math.hypot(p[0].x-p[1].x, p[0].y-p[1].y) : 0, z: +el('.zoom')?.value || 1, zx: +el('.zx')?.value || 0, zy: +el('.zy')?.value || 0 } : null;
  };
  layar.style.touchAction = 'none';
};

// Roda warna untuk semua input warna
window.kecilinRoda = () => {
  if (window.rodaTerpasang) return;
  window.rodaTerpasang = true;
  addEventListener('click', e => {
    const input = e.target.closest?.('input[type=color]');
    if (!input) return;
    e.preventDefault();
    const w = document.createElement('div');
    w.className = 'roda';
    w.innerHTML = '<div><b>Pilih warna</b><span class="bidang"><canvas width="240" height="240"></canvas><i></i></span><label>Terang<input type="range" min="0" max="100" value="100"></label><output></output><button type="button" data-r="batal">Batal</button><button type="button" data-r="ok">Pakai</button></div>';
    (input.closest('dialog') || document.body).append(w);
    const c = w.querySelector('canvas'), g = c.getContext('2d'), titik = w.querySelector('i'), terang = w.querySelector('[type=range]'), hasil = w.querySelector('output');
    const grad = g.createConicGradient(0, 120, 120);
    for (let h = 0; h <= 360; h += 60) grad.addColorStop(h/360, `hsl(${h} 100% 50%)`);
    g.fillStyle = grad; g.fillRect(0, 0, 240, 240);
    const putih = g.createRadialGradient(120, 120, 0, 120, 120, 120);
    putih.addColorStop(0, '#fff'); putih.addColorStop(1, '#fff0');
    g.fillStyle = putih; g.fillRect(0, 0, 240, 240);
    let warna = input.value;
    hasil.style.background = warna;
    let pos = null;
    const hitung = () => {
      const d = pos ? g.getImageData(pos[0], pos[1], 1, 1).data : [255, 255, 255];
      warna = '#' + [0,1,2].map(i => Math.round(d[i] * terang.value / 100).toString(16).padStart(2, '0')).join('');
      hasil.style.background = warna;
    };
    const pilih = e => {
      const r = c.getBoundingClientRect();
      let x = (e.clientX - r.left) / r.width * 2 - 1, y = (e.clientY - r.top) / r.height * 2 - 1;
      const j = Math.max(1, Math.hypot(x, y) / .98); x /= j; y /= j;
      pos = [Math.round(120 + x*119), Math.round(120 + y*119)];
      titik.style.left = (x+1)*50 + '%'; titik.style.top = (y+1)*50 + '%';
      hitung();
    };
    c.onpointerdown = e => { c.setPointerCapture(e.pointerId); pilih(e); };
    c.onpointermove = e => { if (e.buttons) pilih(e); };
    terang.oninput = hitung;
    w.onclick = e => {
      const r = e.target.dataset.r;
      if (!r) return;
      if (r === 'ok') { input.value = warna; for (const n of ['input','change']) input.dispatchEvent(new Event(n, { bubbles: true })); }
      w.remove();
    };
  }, true);
};

// Cubit di mana saja di bawah preview: lebarkan klip, cubit balik untuk ukuran normal
(() => {
  let awal = null, antre = 0;
  const jarak = t => Math.max(20, Math.abs(t[0].clientX - t[1].clientX));
  const selesai = () => { if (!awal) return; if (awal.tl) awal.tl.style.overflowX = ''; awal = null; };
  addEventListener('touchstart', e => {
    if (e.touches.length !== 2) return;
    const panel = e.touches[0].target.closest?.('.studio');
    if (!panel || [...e.touches].some(t => t.target.closest?.('.layar'))) return;
    const tl = panel.querySelector('.timeline');
    if (tl) tl.style.overflowX = 'hidden';
    awal = { panel, tl, d: jarak(e.touches), s: +panel.dataset.skala || 24 };
  }, { passive: true, capture: true });
  addEventListener('touchmove', e => {
    if (!awal || e.touches.length !== 2) return;
    if (e.cancelable) e.preventDefault();
    awal.baru = Math.min(120, Math.max(24, awal.s * Math.pow(jarak(e.touches) / awal.d, 1.6)));
    antre ||= requestAnimationFrame(() => {
      antre = 0;
      if (!awal) return;
      awal.panel.dataset.skala = awal.baru;
      awal.panel.dispatchEvent(new Event('skala'));
    });
  }, { passive: false, capture: true });
  addEventListener('touchend', e => { if (e.touches.length < 2) selesai(); }, true);
  addEventListener('touchcancel', selesai, true);
})();

// Tombol layar penuh di sebelah kontrol putar; posisi halaman diingat
addEventListener('click', e => {
  const t = e.target.closest?.('.cc-penuh');
  if (!t) return;
  const panel = t.closest('.studio');
  const penuh = !panel.classList.contains('penuh');
  if (penuh) panel.dataset.gulir = scrollY;
  panel.classList.toggle('penuh', penuh);
  kunciLatar(panel, penuh);
  t.innerHTML = penuh ? '<svg viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M6 6l12 12M18 6L6 18"/></svg>' : '<svg viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M4 9V4h5M15 4h5v5M20 15v5h-5M9 20H4v-5"/></svg>';
  t.setAttribute('aria-label', penuh ? 'Kecilkan video' : 'Perbesar video');
  if (!penuh) requestAnimationFrame(() => scrollTo(0, +panel.dataset.gulir || 0));
});
// Selama layar penuh, semua elemen di luar editor dimatikan (tidak bisa diklik) dan disembunyikan
function kunciLatar(panel, penuh) {
  if (!penuh) {
    document.querySelectorAll('[data-terkunci]').forEach(n => { n.inert = false; delete n.dataset.terkunci; });
    document.documentElement.classList.remove('layar-penuh');
    return;
  }
  for (let n = panel; n && n !== document.body; n = n.parentElement)
    for (const s of n.parentElement.children)
      if (s !== n && !s.inert) { s.inert = true; s.dataset.terkunci = '1'; }
  document.documentElement.classList.add('layar-penuh');
}
const gerakLama = window.kecilinGerak;
window.kecilinGerak = panel => {
  gerakLama(panel);
  setTimeout(() => {
    const bar = panel.querySelector('.kendali');
    if (bar && !bar.querySelector('.cc-penuh')) bar.insertAdjacentHTML('beforeend', '<button type="button" class="cc-penuh" aria-label="Perbesar video"><svg viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M4 9V4h5M15 4h5v5M20 15v5h-5M9 20H4v-5"/></svg></button>');
  }, 0);
};

// Musik berlapis: tiap potongan bisa digeser, dibagi, dan dihapus. Semuanya dicampur jadi satu WAV untuk editor.
(() => {
  const simpanan = new Map(), suara = new Map(), RATE = 32000;
  let potongan = [], nama = '', pilih = null, sibuk = false, ketuk = 0;
  const studio = () => document.querySelector('.studio');
  const q = s => studio()?.querySelector(s);
  const pps = () => +studio().dataset.skala || 24;
  const waktu = () => +q('.geser').value;
  const keWaktu = t => { const g = q('.geser'); g.value = Math.max(0, t); g.dispatchEvent(new Event('input', { bubbles: true })); };
  const db = new Promise(ok => { const r = indexedDB.open('kecilin-lapis', 1); r.onupgradeneeded = () => r.result.createObjectStore('s'); r.onsuccess = () => ok(r.result); r.onerror = () => ok(null); });
  const toko = async (k, v) => { const d = await db; if (!d) return; return new Promise(ok => { const s = d.transaction('s', 'readwrite').objectStore('s'); if (v) { s.clear(); s.put(v, k); ok(); } else { const r = s.get(k); r.onsuccess = () => ok(r.result); } }); };
  async function buka(file) {
    if (!suara.has(file)) suara.set(file, await new OfflineAudioContext(2, 1, RATE).decodeAudioData(await file.arrayBuffer()));
    return suara.get(file);
  }
  function wav(buf) {
    const n = buf.length, v = new DataView(new ArrayBuffer(44 + n * 4));
    const teks = (o, s) => [...s].forEach((c, i) => v.setUint8(o + i, c.charCodeAt(0)));
    teks(0, 'RIFF'); v.setUint32(4, 36 + n * 4, true); teks(8, 'WAVEfmt '); v.setUint32(16, 16, true); v.setUint16(20, 1, true); v.setUint16(22, 2, true);
    v.setUint32(24, RATE, true); v.setUint32(28, RATE * 4, true); v.setUint16(32, 4, true); v.setUint16(34, 16, true); teks(36, 'data'); v.setUint32(40, n * 4, true);
    const a = buf.getChannelData(0), b = buf.getChannelData(1);
    for (let i = 0; i < n; i++) { v.setInt16(44 + i * 4, Math.max(-1, Math.min(1, a[i])) * 32767, true); v.setInt16(46 + i * 4, Math.max(-1, Math.min(1, b[i])) * 32767, true); }
    return v.buffer;
  }
  async function campur() {
    sibuk = true;
    try {
      if (!potongan.length) { nama = ''; q('[data-a=m-hapus]').click(); return; }
      const ctx = new OfflineAudioContext(2, Math.ceil(Math.max(...potongan.map(p => p.mulai + p.pan)) * RATE), RATE);
      for (const p of potongan) { const s = ctx.createBufferSource(); s.buffer = await buka(p.file); s.connect(ctx.destination); s.start(p.mulai, p.awal, p.pan); }
      const hasil = new File([wav(await ctx.startRendering())], `campur-${Date.now()}.wav`, { type: 'audio/wav' });
      nama = hasil.name;
      const salin = potongan.map(p => ({ ...p }));
      simpanan.set(nama, salin); toko(nama, salin);
      const input = q('.file-musik'), dt = new DataTransfer();
      dt.items.add(hasil); input.files = dt.files;
      q('.jeda').value = 0; q('.ulang').checked = false;
      const e = new Event('change', { bubbles: true }); e.campuran = true; input.dispatchEvent(e);
    } finally { sibuk = false; }
  }
  addEventListener('change', async e => {
    if (e.campuran || !e.target.matches?.('.studio .file-musik')) return;
    e.stopImmediatePropagation();
    const file = e.target.files[0];
    if (!file) return;
    const t = waktu();
    try {
      const b = await buka(file);
      potongan.push({ file, mulai: t, awal: 0, pan: b.duration, baris: Math.max(-1, ...potongan.map(p => p.baris)) + 1 });
      await campur();
    } catch { alert('File audio ini tidak bisa dibaca.'); }
  }, true);
  async function ikuti() {
    const file = q('.file-musik')?.berkas;
    const kini = file?.name || '';
    if (sibuk || kini === nama) return;
    sibuk = true; nama = kini; pilih = null;
    let simpan = simpanan.get(kini) || (kini && await toko(kini));
    if (!simpan && file) simpan = [{ file, mulai: +q('.jeda').value, awal: 0, pan: (await buka(file).catch(() => ({ duration: 0 }))).duration, baris: 0 }];
    potongan = (simpan || []).map(p => ({ ...p }));
    sibuk = false;
  }
  function gambar() {
    requestAnimationFrame(gambar);
    const asli = q('.bar-musik');
    if (!asli) return;
    let wadah = q('.lapis-musik');
    if (!wadah) { wadah = document.createElement('div'); wadah.className = 'lapis-musik bar-musik-lapis'; asli.before(wadah); }
    const baris = [...new Set(potongan.map(p => p.baris))];
    wadah.style.height = baris.length * 32 + 'px';
    while (wadah.children.length > potongan.length) wadah.lastChild.remove();
    while (wadah.children.length < potongan.length) wadah.append(document.createElement('span'));
    potongan.forEach((p, i) => {
      const s = wadah.children[i];
      s.dataset.i = i;
      if (s.textContent !== p.file.name) s.textContent = p.file.name;
      const css = `left:calc(50% + ${(p.mulai - waktu()) * pps()}px);width:${Math.max(6, p.pan * pps() - 2)}px;top:${baris.indexOf(p.baris) * 32}px`;
      if (s.dataset.css !== css) { s.style.cssText = css; s.dataset.css = css; }
      s.classList.toggle('terpilih', p === pilih);
    });
  }
  addEventListener('pointerdown', e => {
    const s = e.target.closest?.('.lapis-musik span');
    if (!s) { if (!e.target.closest?.('[data-a=belah],[data-a=hapus],.alat-edit,.kendali')) pilih = null; return; }
    const p = potongan[+s.dataset.i], x0 = e.clientX, m0 = p.mulai, t0 = waktu(), siap = p === pilih;
    const di = (x0 - s.getBoundingClientRect().left) / pps();
    let geser = false;
    s.setPointerCapture(e.pointerId);
    s.onpointermove = m => {
      const dx = m.clientX - x0;
      if (Math.abs(dx) > 6) geser = true;
      if (!geser) return;
      if (siap) p.mulai = Math.max(0, m0 + dx / pps()); else keWaktu(t0 - dx / pps());
    };
    s.onpointerup = s.onpointercancel = u => {
      s.onpointermove = s.onpointerup = s.onpointercancel = null;
      if (geser) { if (siap) campur(); return; }
      if (u.type !== 'pointerup') return;
      pilih = p; keWaktu(p.mulai + di);
      if (siap && Date.now() - ketuk < 400) { q('.alat-edit [data-tab=musik]')?.click(); }
      ketuk = Date.now();
    };
  }, true);
  addEventListener('click', e => {
    const a = e.target.closest?.('[data-a=belah],[data-a=hapus]')?.dataset.a;
    if (!a || !pilih || sibuk) return;
    e.stopImmediatePropagation();
    if (a === 'hapus') potongan = potongan.filter(p => p !== pilih);
    else {
      const d = waktu() - pilih.mulai;
      if (d < 0.2 || d > pilih.pan - 0.2) return alert('Geser garis merah ke dalam musik yang dipilih, lalu tekan Bagi.');
      potongan.push({ ...pilih, mulai: pilih.mulai + d, awal: pilih.awal + d, pan: pilih.pan - d });
      pilih.pan = d;
    }
    pilih = null;
    campur();
  }, true);
  setInterval(() => studio() && ikuti(), 200);
  requestAnimationFrame(gambar);
})();

// Layar penuh: hanya putar/jeda, garis waktu, dan tombol kecilkan yang menerima sentuhan
for (const jenis of ['pointerdown', 'pointerup', 'mousedown', 'click', 'dblclick', 'touchstart', 'touchend']) {
  window.addEventListener(jenis, e => {
    if (!document.querySelector('.studio.penuh') || e.target.closest?.('.studio.penuh :is(.putar,.geser,.cc-penuh)')) return;
    e.stopImmediatePropagation();
    if (e.cancelable) e.preventDefault();
  }, { capture: true, passive: false });
}

// Balok overlay diletakkan tepat di bawah garis waktu klip
setInterval(() => {
  const p = document.querySelector('.studio'), bar = p?.querySelector('.bar-lapis'), tl = p?.querySelector('.timeline');
  if (bar && tl && tl.nextElementSibling !== bar) tl.after(bar);
}, 500);

// Lembar pengaturan overlay yang melayang di bawah layar
setInterval(() => document.querySelectorAll('.studio .bar-lapis .pangkas:not([data-lengkap])').forEach(p => {
  p.dataset.lengkap = '1';
  const panel = p.closest('.studio'), baris = p.parentElement, n = baris.querySelector('p>span').dataset.n;
  const buat = (tag, isi) => Object.assign(document.createElement(tag), isi);
  const tutup = buat('button', { type: 'button', className: 'ov-x', innerHTML: '<svg viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M6 6l12 12M18 6L6 18"/></svg> Tutup', onclick: () => panel.classList.remove('pangkas-buka') });
  p.prepend(tutup);
  const besar = baris.querySelector('.lapis-besar');
  if (besar) { const l = buat('label', { textContent: 'Ukuran' }); l.append(besar); p.append(l); }
  const pilih = (nama, gy, daftar) => {
    const l = buat('label', { textContent: nama }), s = buat('select');
    s.dataset.gy = gy; s.dataset.n = n;
    daftar.forEach(([v, t]) => s.append(buat('option', { value: v, textContent: t })));
    s.addEventListener('change', () => panel.dispatchEvent(new Event('focusout'))); // catat ke undo
    l.append(s); p.append(l);
  };
  const gerak = [['', 'Tanpa'], ['pudar', 'Pudar'], ['zoom', 'Zoom'], ['kiri', 'Geser kiri'], ['bawah', 'Geser bawah'], ['putar', 'Putar']];
  pilih('Masuk', 0, gerak);
  pilih('Selama tampil', 1, [['', 'Diam'], ['denyut', 'Denyut'], ['goyang', 'Goyang'], ['melayang', 'Melayang'], ['putar', 'Berputar']]);
  pilih('Keluar', 2, gerak);
  for (const [nama, gy, attr] of [['Kiri ↔ kanan', 'x', { type: 'range', min: 0, max: 100, step: 0.5, value: 50 }], ['Atas ↕ bawah', 'y', { type: 'range', min: 0, max: 100, step: 0.5, value: 50 }], ['Putar (°)', 6, { type: 'range', min: -360, max: 360, step: 1, value: 0 }], ['Sudut lengkung', 5, { type: 'range', min: 0, max: 100, value: 0 }], ['Garis tepi', 3, { type: 'range', min: 0, max: 40, value: 0 }], ['Warna tepi', 4, { type: 'color', value: '#ffffff' }]]) {
    const l = buat('label', { innerHTML: nama.replace('↔', '<svg viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M4 12h16M8 8l-4 4 4 4M16 8l4 4-4 4"/></svg>').replace('↕', '<svg viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M12 4v16M8 8l4-4 4 4M8 16l4 4 4-4"/></svg>') }), i = buat('input', attr);
    i.dataset.gy = gy; i.dataset.n = n; l.append(i); p.append(l);
  }
  const kunci = buat('button', { type: 'button', innerHTML: '<svg viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M12 4l7 8-7 8-7-8z"/></svg> Titik kunci' }); kunci.dataset.a = 'kunci'; p.append(kunci);
  p.append(buat('button', { type: 'button', textContent: 'Kroma key', onclick: () => { panel.classList.remove('pangkas-buka'); [...panel.querySelectorAll('.alat-edit button')].find(x => x.textContent.trim() === 'Overlay')?.click(); } }));
}), 200);


// 1) Halaman editor tidak bisa dicubit-zoom oleh browser
for (const jenis of ['touchmove', 'gesturestart']) {
  addEventListener(jenis, e => { if ((e.touches?.length > 1 || jenis === 'gesturestart') && e.target.closest?.('.studio') && e.cancelable) e.preventDefault(); }, { passive: false, capture: true });
}
// 3) Semua menu dan lembar punya tombol tutup yang selalu terlihat
setInterval(() => document.querySelectorAll('.studio section[data-p]').forEach(s => {
  if (s.querySelector(':scope>.menu-x')) return;
  const b = document.createElement('button');
  b.type = 'button'; b.className = 'menu-x'; b.innerHTML = '<svg viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M6 6l12 12M18 6L6 18"/></svg> Tutup';
  b.onclick = () => s.closest('.studio').classList.remove('buka');
  s.prepend(b);
}), 300);
// mengetuk balok overlay menutup menu yang masih terbuka
addEventListener('pointerdown', e => e.target.closest?.('.studio .bar-lapis p>span')?.closest('.studio').classList.remove('buka'), true);

// Klik hanya sah di lembar overlay kalau sentuhannya juga dimulai di lembar (cegah klik tembus saat baru muncul)
(() => {
  let diLembar = false;
  addEventListener('pointerdown', e => { diLembar = !!e.target.closest?.('.pangkas'); }, true);
  addEventListener('click', e => {
    if (e.isTrusted && e.detail && !diLembar && e.target.closest?.('.studio .pangkas')) { e.preventDefault(); e.stopImmediatePropagation(); }
  }, true);
})();


// Gambar klip mengikuti waktunya (bukan satu gambar awal yang bisa hitam)
(() => {
  const simpan = new Map(), antre = [];
  let sibuk = false;
  async function kerja() {
    if (sibuk) return;
    sibuk = true;
    while (antre.length) {
      const { kunci, src, a, b } = antre.shift();
      const v = document.createElement('video');
      v.muted = true; v.preload = 'auto'; v.src = src;
      const tunggu = n => new Promise(ok => { v.addEventListener(n, ok, { once: true }); setTimeout(ok, 2500); });
      await tunggu('loadeddata');
      const n = Math.max(2, Math.min(40, Math.ceil((b - a) / 3))), c = document.createElement('canvas'), hasil = simpan.get(kunci);
      c.height = 72; c.width = Math.round(72 * (v.videoWidth / v.videoHeight || 1));
      for (let i = 0; i < n && v.videoWidth; i++) {
        const p = tunggu('seeked'); v.currentTime = a + (i + 0.5) * (b - a) / n; await p;
        c.getContext('2d').drawImage(v, 0, 0, c.width, c.height);
        hasil.push([i / n * 100, 100 / n, c.toDataURL('image/jpeg', 0.6)]);
      }
      v.removeAttribute('src'); v.load();
    }
    sibuk = false;
  }
  setInterval(() => document.querySelectorAll('.studio .blok-klip[data-src]').forEach(k => {
    const { src, mulai, selesai } = k.dataset, kunci = src + mulai + '-' + selesai;
    if (!simpan.has(kunci)) { simpan.set(kunci, []); antre.push({ kunci, src, a: +mulai, b: +selesai }); kerja(); }
    const gambar = simpan.get(kunci);
    let strip = k.querySelector('.strip');
    if (!strip) { strip = document.createElement('div'); strip.className = 'strip'; k.prepend(strip); }
    while (strip.children.length < gambar.length) {
      const [x, l, url] = gambar[strip.children.length], d = document.createElement('em');
      d.style.cssText = `left:${x}%;width:${l}%;background-image:url(${url})`;
      strip.append(d);
    }
    if (gambar.length && k.style.backgroundImage) k.style.backgroundImage = '';
  }), 500);
})();

// "Buat kode QR" membuka halaman QR lengkap (link, HTML, foto, logo)
addEventListener('click', e => {
  const t = e.target.closest?.('button,a,li');
  if (t && t.textContent.trim() === 'Buat kode QR' && !t.closest('.studio')) { e.preventDefault(); e.stopImmediatePropagation(); const f = Object.assign(document.createElement('iframe'), { id: 'lapis-qr', src: 'qr.html', title: 'Buat kode QR' });
    f.style.cssText = 'position:fixed;inset:0;width:100%;height:100%;border:0;z-index:2147483000;background:var(--bg,#fff)';
    history.pushState({ qr: 1 }, '');
    f.addEventListener('load', window.kerangka(), { once: true });
    document.body.append(f);
    document.documentElement.style.overflow = 'hidden'; }
}, true);

// Satu-satunya pengendali sentuhan di preview, supaya tidak ada yang berebut.
// 1 jari: geser overlay yang disentuh (atau video bila titik kunci ON). 2 jari: ubah ukuran sekaligus geser overlay / video.
(() => {
  const jari = new Map();
  let s = null, antre = 0;
  const nilai = (panel, k) => +panel.querySelector(k).value;
  const atur = (panel, k, v) => { const i = panel.querySelector(k); i.value = v; i.dispatchEvent(new Event('input', { bubbles: true })); };
  const persen = (layar, x, y) => { const r = layar.getBoundingClientRect(); return [(x - r.left) / r.width * 100, (y - r.top) / r.height * 100]; };
  const duaTitik = () => { const [a, b] = [...jari.values()]; return { a: Math.atan2(b.y - a.y, b.x - a.x) * 180 / Math.PI, x: (a.x + b.x) / 2, y: (a.y + b.y) / 2, d: Math.max(20, Math.hypot(a.x - b.x, a.y - b.y)) }; };
  function mulaiDua() {
    const { panel, layar } = s, m = duaTitik(), n = panel.dataset.kena;
    const ukuran = n ? panel.querySelector(`.lapis-besar[data-n="${n}"]`) : null;
    const putar = n ? panel.querySelector(`.bar-lapis [data-gy="6"][data-n="${n}"]`) : null;
    s.dua = { ...m, putar, r0: putar ? +putar.value : 0, total: 0, ukuran, s0: ukuran ? +ukuran.value : 0, z: nilai(panel, '.zoom'), zx: nilai(panel, '.zx'), zy: nilai(panel, '.zy') };
    if (!n) { s.dua.putar = panel.querySelector('.putar-video'); s.dua.r0 = s.dua.putar ? +s.dua.putar.value : 0; }
  }
  function jalankan() {
    antre = 0;
    if (!s) return;
    const { panel, layar } = s, r = layar.getBoundingClientRect();
    if (s.dua && jari.size > 1) {
      const m = duaTitik(), d = s.dua;
      if (panel.dataset.kena) {
        if (d.ukuran) { d.ukuran.value = d.s0 * m.d / d.d; d.ukuran.dispatchEvent(new Event('input', { bubbles: true })); }
        d.total += ((m.a - d.a + 540) % 360) - 180; d.a = m.a;
        if (d.putar && (d.memutar ||= Math.abs(d.total) > 6)) { // ambang kecil supaya cubit biasa tidak ikut memutar
          d.putar.value = Math.max(-360, Math.min(360, Math.round(d.r0 + d.total)));
          d.putar.dispatchEvent(new Event('input', { bubbles: true }));
        }
        panel.dataset.dx = (m.x - d.x) / r.width * 100; panel.dataset.dy = (m.y - d.y) / r.height * 100;
        panel.dispatchEvent(new Event('ov-geser'));
        d.x = m.x; d.y = m.y;
      } else {
        const z = Math.min(4, Math.max(.5, d.z * m.d / d.d)), k = Math.max(1, Math.abs(z - 1));
        atur(panel, '.zoom', z);
        d.total += ((m.a - d.a + 540) % 360) - 180; d.a = m.a;
        if (d.putar && (d.memutar ||= Math.abs(d.total) > 6)) {
          d.putar.value = Math.max(-360, Math.min(360, Math.round(d.r0 + d.total)));
          d.putar.dispatchEvent(new Event('input', { bubbles: true }));
        }
        atur(panel, '.zx', d.zx - (m.x - d.x) / r.width / k * 100);
        atur(panel, '.zy', d.zy - (m.y - d.y) / r.height / k * 100);
        s.ubah = true;
      }
      return;
    }
    const p = jari.get(s.id);
    if (!p || s.dua) return;
    if (panel.dataset.kena) { [panel.dataset.px, panel.dataset.py] = persen(layar, p.x, p.y); panel.dispatchEvent(new Event('ov-seret')); }
    else if (panel.classList.contains('gerak')) {
      const k = Math.max(1, Math.abs(s.z - 1));
      atur(panel, '.zx', s.zx - (p.x - s.x) / r.width / k * 100);
      atur(panel, '.zy', s.zy - (p.y - s.y) / r.height / k * 100);
      s.ubah = true;
    }
  }
  addEventListener('pointerdown', e => {
    const layar = e.target.closest?.('.studio .layar canvas');
    if (!layar) return;
    const panel = layar.closest('.studio');
    if (e.isPrimary) { jari.clear(); s = null; }
    jari.set(e.pointerId, { x: e.clientX, y: e.clientY });
    try { layar.setPointerCapture(e.pointerId); } catch {}
    if (e.isPrimary) {
      [panel.dataset.px, panel.dataset.py] = persen(layar, e.clientX, e.clientY);
      panel.dispatchEvent(new Event('ov-turun'));
      s = { panel, layar, id: e.pointerId, x: e.clientX, y: e.clientY, gerak: false, z: nilai(panel, '.zoom'), zx: nilai(panel, '.zx'), zy: nilai(panel, '.zy') };
      if (panel.dataset.kena) e.stopImmediatePropagation(); // selain overlay, teks tetap ditangani editor
    } else if (s) {
      e.stopImmediatePropagation();
      if (jari.size === 2) { s.gerak = true; mulaiDua(); }
    }
  }, true);
  addEventListener('pointermove', e => {
    if (!s || !jari.has(e.pointerId)) return;
    jari.set(e.pointerId, { x: e.clientX, y: e.clientY });
    if (!s.dua && !s.gerak && Math.hypot(e.clientX - s.x, e.clientY - s.y) < 3) return;
    s.gerak = true;
    if (s.panel.dataset.kena || s.dua || s.panel.classList.contains('gerak')) e.stopImmediatePropagation();
    antre ||= requestAnimationFrame(jalankan);
  }, true);
  const lepas = e => {
    if (!jari.delete(e.pointerId) || !s) return;
    if (jari.size) return;
    const { panel, gerak, ubah } = s;
    if (antre) { cancelAnimationFrame(antre); antre = 0; }
    if (panel.dataset.kena) {
      if (gerak) { panel.dispatchEvent(new Event('ov-lepas')); panel.dispatchEvent(new Event('focusout')); }
      else if (e.type === 'pointerup') { panel.dispatchEvent(new Event('ov-pilih')); panel.querySelector(`.bar-lapis p>span[data-n="${panel.dataset.kena}"]`)?.scrollIntoView({ block: 'nearest', behavior: 'smooth' }); }
    }
    if (ubah) { panel.querySelector('.zoom').dispatchEvent(new Event('change', { bubbles: true })); if (panel.classList.contains('gerak-ov')) panel.querySelector('[data-a=ov-simpan]')?.click(); }
    s = null;
  };
  addEventListener('pointerup', lepas, true);
  addEventListener('pointercancel', lepas, true);
  // browser tidak boleh mengambil alih sentuhan di preview (gulir, tahan lama, cubit)
  for (const jenis of ['touchstart', 'touchmove', 'contextmenu']) addEventListener(jenis, e => { if (e.target.closest?.('.studio .layar canvas') && e.cancelable) e.preventDefault(); }, { passive: false, capture: true });
})();

addEventListener('popstate', () => {
  const w = document.getElementById('lapis-qr')?.contentWindow;
  if (w?.bolehKeluar && !w.bolehKeluar()) { history.pushState({ qr: 1 }, ''); w.tanyaKeluar(); return; } // QR belum diunduh
  document.getElementById('lapis-qr')?.remove(); document.documentElement.style.overflow = ''; });

// Slider putar video di menu Zoom
setInterval(() => document.querySelectorAll('.studio section[data-p=zoom]:not([data-putar])').forEach(x => {
  x.dataset.putar = '1';
  const l = Object.assign(document.createElement('label'), { textContent: 'Putar video (°)' });
  l.append(Object.assign(document.createElement('input'), { type: 'range', className: 'putar-video', min: -360, max: 360, step: 1, value: 0 }));
  (x.querySelector('input.zoom')?.closest('label')?.parentElement || x).append(l); // satu halaman dengan slider zoom
}), 300);

// Tiap slider: garis tengah dan tombol kembali ke nilai awal
setInterval(() => document.querySelectorAll('input[type=range]:not([data-ada]):not(.geser)').forEach(i => {
  i.dataset.ada = '1';
  const awal = i.matches('.sisi') ? 0 : i.matches('.lapis-besar') ? 50 : i.matches('.putar-video') ? 0 : ({ x: 50, y: 50, 3: 0, 5: 0, 6: 0 })[i.dataset.gy] ?? (i.defaultValue || i.value);
  const b = document.createElement('button');
  b.type = 'button'; b.className = 'awal'; b.setAttribute('aria-label', 'Kembalikan ke awal'); b.innerHTML = '<svg viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M4 12a8 8 0 108-8H7M10 1L7 4l3 3"/></svg>';
  b.onclick = e => {
    e.preventDefault();
    i.value = awal;
    for (const jenis of ['input', 'change']) i.dispatchEvent(new Event(jenis, { bubbles: true }));
    i.closest('.studio')?.dispatchEvent(new Event('focusout'));
  };
  if (getComputedStyle(i).backgroundImage === 'none') i.classList.add('tengah'); // slider berwarna dibiarkan
  i.after(b);
}), 300);

// Kerangka berkilau: dipakai saat menu atau halaman masih dimuat
window.kerangka = () => {
  const k = document.createElement('div');
  k.className = 'kerangka'; k.setAttribute('aria-label', 'Memuat'); k.innerHTML = '<i></i>'.repeat(6);
  document.body.append(k);
  const batas = setTimeout(() => k.remove(), 10000); // jangan sampai tertahan selamanya
  return () => { clearTimeout(batas); k.remove(); };
};
