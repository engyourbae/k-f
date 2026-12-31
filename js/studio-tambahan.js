// Cubit = zoom, geser = pindah (saat Titik kunci aktif)
window.kecilinGerak = panel => {
  const layar = panel.querySelector('.layar canvas');
  if (!layar) return;
  const jari = new Map(), el = s => panel.querySelector(s);
  let awal = null, ubah = false;
  const atur = (s, v) => { const i = el(s); if (i) { i.value = v; i.dispatchEvent(new Event('input', { bubbles: true })); ubah = true; } };
  const catat = () => {
    const p = [...jari.values()];
    awal = p.length ? { x: p[0].x, y: p[0].y, d: p[1] ? Math.hypot(p[0].x-p[1].x, p[0].y-p[1].y) : 0, z: +el('.zoom')?.value || 1, zx: +el('.zx')?.value || 0, zy: +el('.zy')?.value || 0 } : null;
  };
  layar.style.touchAction = 'none';
  layar.addEventListener('pointerdown', e => { jari.set(e.pointerId, { x: e.clientX, y: e.clientY }); layar.setPointerCapture(e.pointerId); catat(); });
  layar.addEventListener('pointermove', e => {
    if (!jari.has(e.pointerId) || !awal) return;
    jari.set(e.pointerId, { x: e.clientX, y: e.clientY });
    const p = [...jari.values()];
    if (p[1] && awal.d) atur('.zoom', Math.min(4, Math.max(.5, awal.z * Math.hypot(p[0].x-p[1].x, p[0].y-p[1].y) / awal.d)));
    else if (!p[1] && panel.classList.contains('gerak')) {
      const r = layar.getBoundingClientRect();
      atur('.zx', awal.zx - (e.clientX - awal.x) / r.width * 100);
      atur('.zy', awal.zy - (e.clientY - awal.y) / r.height * 100);
    }
  });
  const lepas = e => {
    if (!jari.delete(e.pointerId)) return;
    catat();
    if (jari.size) return;
    if (ubah) el('.zoom')?.dispatchEvent(new Event('change', { bubbles: true }));
    if (panel.classList.contains('gerak-ov')) el('[data-a=ov-simpan]')?.click();
    ubah = false;
  };
  layar.addEventListener('pointerup', lepas);
  layar.addEventListener('pointercancel', lepas);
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
  t.textContent = penuh ? '✕' : '⛶';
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
    if (bar && !bar.querySelector('.cc-penuh')) bar.insertAdjacentHTML('beforeend', '<button type="button" class="cc-penuh" aria-label="Perbesar video">⛶</button>');
  }, 0);
};
