// Tanda tangan QR versi HD (mengambil alih tombol "Buat QR" dan "Lihat besar")
(() => {
  const skrip = () => window.qrcode ? Promise.resolve() : new Promise((ok, gagal) => {
    const s = document.createElement('script');
    s.src = 'vendor/qrcode.js'; s.onload = ok; s.onerror = gagal;
    document.head.append(s);
  });
  let data = null; // {qr, teks} dari QR terakhir

  // goresan TTD -> bitmap 200x90, deflate, base64url (format yang dibaca ttd.html)
  async function kecilkan(c) {
    const w = c.width, h = c.height, p = c.getContext('2d').getImageData(0, 0, w, h).data;
    const tinta = (x, y) => { const i = (y * w + x) * 4; return p[i+3] > 60 && .299*p[i] + .587*p[i+1] + .114*p[i+2] < 170; };
    let l = w, t = h, r = 0, b = 0;
    for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) if (tinta(x, y)) { l = Math.min(l, x); t = Math.min(t, y); r = Math.max(r, x+1); b = Math.max(b, y+1); }
    if (r <= l) return '';
    const k = Math.max((r-l)/188, (b-t)/78, 1), ox = (200-(r-l)/k)/2, oy = (90-(b-t)/k)/2, hit = new Uint32Array(18000);
    for (let y = t; y < b; y++) for (let x = l; x < r; x++) if (tinta(x, y)) hit[Math.min(89, Math.floor(oy+(y-t)/k))*200 + Math.min(199, Math.floor(ox+(x-l)/k))]++;
    const bit = new Uint8Array(2250), cukup = Math.floor(Math.max(k*k*.22, 1));
    hit.forEach((n, i) => { if (n >= cukup) bit[i>>3] |= 128 >> (i%8); });
    const a = new Uint8Array(await new Response(new Blob([bit]).stream().pipeThrough(new CompressionStream('deflate-raw'))).arrayBuffer());
    return btoa(String.fromCharCode(...a)).replace(/\+/g,'-').replace(/\//g,'_').replace(/=/g,'');
  }
  let gores = '';

  async function buat(d) {
    const v = k => d.querySelector(k).value.trim();
    const nama = v('.q-nama'), jab = v('.q-jab'), ins = v('.q-ins');
    if (!nama || !jab || !ins) return alert('Isi nama, jabatan, dan instansi dulu.');
    await skrip();
    qrcode.stringToBytes = qrcode.stringToBytesFuncs['UTF-8'];
    const waktu = new Date().toLocaleString('id-ID');
    const kanvas = d.querySelector('canvas');
    if (!(kanvas.dataset.stempel && kanvas.width === 3000 && kanvas.height === 1100)) gores = await kecilkan(kanvas);
    const q = qrcode(0, 'Q');
    q.addData(gores
      ? new URL('ttd.html', location.href).href + '#' + new URLSearchParams({ n: nama, j: jab, i: ins, w: waktu, s: gores })
      : `TANDA TANGAN ELEKTRONIK\n--------------------\nNama: ${nama}\nJabatan: ${jab}\nInstansi: ${ins}\nWaktu: ${waktu}`);
    q.make();

    const n = q.getModuleCount(), sel = Math.floor(1600 / (n + 8));
    const qr = document.createElement('canvas');
    qr.width = qr.height = sel * (n + 8);
    const x = qr.getContext('2d');
    x.fillStyle = '#fff'; x.fillRect(0, 0, qr.width, qr.height);
    x.fillStyle = '#000';
    for (let r = 0; r < n; r++) for (let c = 0; c < n; c++)
      if (q.isDark(r, c)) x.fillRect((c + 4) * sel, (r + 4) * sel, sel, sel);

    const file = d.querySelector('.q-logo').files[0];
    if (file) {
      const img = await createImageBitmap(file);
      const s = Math.round(n * sel * .22), o = (qr.width - s) / 2;
      const m = Math.min(img.width, img.height);
      x.fillStyle = '#fff'; x.fillRect(o - sel, o - sel, s + 2 * sel, s + 2 * sel);
      x.imageSmoothingQuality = 'high';
      x.drawImage(img, (img.width - m) / 2, (img.height - m) / 2, m, m, o, o, s, s);
    }

    // stempel 3000x1100: QR di kiri, keterangan di kanan
    const cv = d.querySelector('canvas');
    cv.width = 3000; cv.height = 1100; cv.dataset.stempel = '1';
    const g = cv.getContext('2d');
    g.imageSmoothingQuality = 'high';
    g.drawImage(qr, 40, 50, 1000, 1000);
    const garis = (x1, y1, x2, y2, tebal) => { g.strokeStyle = '#111'; g.lineWidth = tebal; g.beginPath(); g.moveTo(x1, y1); g.lineTo(x2, y2); g.stroke(); };
    garis(1110, 100, 1110, 1000, 6);
    g.fillStyle = '#111';
    g.font = 'bold 82px sans-serif'; g.fillText('TANDA TANGAN ELEKTRONIK', 1200, 210, 1740);
    garis(1200, 290, 2940, 290, 4);
    [['Nama', nama], ['Jabatan', jab], ['Instansi', ins], ['Waktu', waktu]].forEach(([label, isi], k) => {
      const y = 440 + k * 175;
      g.fillStyle = '#555'; g.font = '72px sans-serif'; g.fillText(label, 1200, y); g.fillText(':', 1540, y);
      g.fillStyle = '#111'; g.font = 'bold 84px sans-serif'; g.fillText(isi, 1610, y, 1330);
    });
    let t = d.querySelector('[data-a=unduh-qr]');
    const u = d.querySelector('[data-a=unduh]');
    if (!t && u) {
      t = document.createElement('button'); t.type = 'button'; t.dataset.a = 'unduh-qr'; t.textContent = 'Unduh QR saja';
      u.parentElement.after(t);
    }
    if (u) u.textContent = 'Unduh QR + keterangan';
    if (t) t.hidden = false;
    data = { qr: qr.toDataURL(), teks: cv.toDataURL() };
  }

  function unduh(url, nama) {
    const a = document.createElement('a'); a.href = url; a.download = nama;
    document.body.append(a); a.click(); a.remove();
  }

  function lihat() {
    const b = document.createElement('dialog');
    b.id = 'qrhd';
    b.innerHTML = `<img alt="Pratinjau tanda tangan" src="${data.teks}"><img alt="QR untuk dipindai" src="${data.qr}"><button type="button" data-u="qr">Unduh QR saja</button> <button type="button" data-u="teks">Unduh QR + keterangan</button> <button type="button" data-u="">Tutup</button>`;
    b.querySelectorAll('button').forEach(t => t.onclick = () => t.dataset.u ? unduh(data[t.dataset.u], t.dataset.u === 'qr' ? 'qr-tte.png' : 'tanda-tangan.png') : b.remove());
    b.addEventListener('close', () => b.remove());
    document.body.append(b); b.showModal();
  }

  addEventListener('click', e => {
    const t = e.target.closest?.('#tte [data-a]');
    if (!t) return;
    const a = t.dataset.a, d = t.closest('#tte');
    if (a === 'qr') { e.stopImmediatePropagation(); e.preventDefault(); buat(d).catch(() => alert('QR gagal dibuat.')); }
    else if (a === 'unduh-qr' && data) { e.stopImmediatePropagation(); unduh(data.qr, 'qr-tte.png'); }
    else if (a === 'lihat' && data && d.querySelector('canvas').width === 3000) { e.stopImmediatePropagation(); lihat(); }
    else if (a === 'bersih') { data = null; gores = ''; const t2 = d.querySelector('[data-a=unduh-qr]'); if (t2) t2.hidden = true; const u2 = d.querySelector('[data-a=unduh]'); if (u2) u2.textContent = 'Unduh PNG'; const c = d.querySelector('canvas'); delete c.dataset.stempel; c.width = 900; c.height = 400; }
  }, true);
})();
