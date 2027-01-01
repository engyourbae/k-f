import {popup} from './popup.js';
const CDN = 'https://cdn.jsdelivr.net/npm/';
const copy = async (text, status) => {
  if(!text) return status.textContent = 'Belum ada teks.';
  try{ await navigator.clipboard.writeText(text); status.textContent = 'Teks disalin.'; }
  catch{ status.textContent = 'Gagal menyalin. Blok teksnya lalu salin manual.'; }
};
const area = (el, key, placeholder) => {
  const t = el('textarea', {rows:5, placeholder, value:localStorage.getItem('text:'+key) || ''});
  t.oninput = () => localStorage.setItem('text:'+key, t.value);
  return t;
};
const FRAMES = {
  Polos:{bg:'#ffffff', ink:'#1d1b18'},
  Kertas:{bg:'#f6efdc', ink:'#1d1b18', label:'scan aku ya'},
  Sage:{bg:'#3d7a58', ink:'#ffffff', label:'SCAN ME'},
  Ceria:{bg:'#f2c65c', ink:'#1d1b18', label:'SCAN DI SINI', dots:true},
  Malam:{bg:'#1e201e', ink:'#f2c65c', label:'SCAN ME', dots:true},
  Senja:{bg:'#e07a5f', ink:'#ffffff', label:'halo!'}
};
function qr(card, {add, status, el, button}){
  const text = area(el, 'qr', 'Tulis link atau teks');
  const fit = () => { text.style.height = 'auto'; text.style.height = text.scrollHeight+4+'px'; };
  const view = el('canvas', {className:'scan', hidden:true}), row = el('div', {className:'grid3'});
  let frame = 'Polos';
  const make = async () => {
    if(!text.value.trim()) return status.textContent = 'Teksnya masih kosong.';
    try{
      const Q = await import(CDN+'qrcode@1.5.4/+esm'), code = el('canvas');
      await (Q.default || Q).toCanvas(code, text.value, {width:640, margin:2, color:{dark:'#1d1b18', light:'#ffffff'}});
      const f = FRAMES[frame], x = view.getContext('2d');
      view.width = 800; view.height = f.label ? 940 : 800;
      x.fillStyle = f.bg; x.fillRect(0,0,view.width,view.height);
      if(f.dots){ x.fillStyle = f.ink; x.globalAlpha = 0.25; for(let i = 20; i < 800; i += 40) for(const j of [22, view.height-22]){ x.beginPath(); x.arc(i,j,7,0,7); x.fill(); } x.globalAlpha = 1; }
      x.fillStyle = '#ffffff'; x.strokeStyle = '#1d1b18'; x.lineWidth = 8;
      x.beginPath(); x.roundRect(60,60,680,680,40); x.fill(); x.stroke();
      x.drawImage(code,80,80,640,640);
      if(f.label){ x.fillStyle = f.ink; x.textAlign = 'center'; x.font = '700 72px Pensil, cursive'; x.fillText(f.label,400,850); }
      view.hidden = save.hidden = false; status.textContent = '';
    }catch(e){ status.textContent = 'Gagal membuat QR: '+e.message; }
  };
  row.append(...Object.keys(FRAMES).map(name => button(name, e => { frame = name; [...row.children].forEach(b => b.classList.toggle('on', b === e.currentTarget)); make(); })));
  row.firstChild.className = 'on';
  const resize = button('Sesuaikan ukuran kotak', fit), go = button('Buat QR', make);
  resize.className = 'wide'; go.className = 'main';
  const save = button('Simpan QR', () => view.toBlob(blob => add([{name:`qr-${Date.now()}.png`, blob}])));
  save.className = 'main'; save.hidden = true;
  card.append(text, resize, el('p', {textContent:'Pilih bingkai'}), row, go, view, save);
}
// ---- pembaca QR: kamera, banyak foto, ZIP, dan QR berbagian ----
const muatJsQR = () => window.jsQR ? Promise.resolve() : new Promise((ok, gagal) => document.head.append(Object.assign(document.createElement('script'), {src:'vendor/jsQR.js', onload:ok, onerror:gagal})));
const BAGIAN = /#m=([a-z0-9]+)\.(\d+)\.(\d+)\.([\w-]+)/, HALAMAN = /\/h\.html(#(?:a|h|i|m)=\S+)$/;
async function bukaZip(file){
  const a = new Uint8Array(await file.arrayBuffer()), v = new DataView(a.buffer);
  let e = a.length - 22; while(e >= 0 && v.getUint32(e, true) !== 0x06054b50) e--;
  if(e < 0) throw new Error('ZIP rusak');
  const hasil = []; let p = v.getUint32(e+16, true);
  for(let i = v.getUint16(e+10, true); i > 0; i--){
    const cara = v.getUint16(p+10, true), besar = v.getUint32(p+20, true), nl = v.getUint16(p+28, true), lokal = v.getUint32(p+42, true);
    const nama = new TextDecoder().decode(a.subarray(p+46, p+46+nl));
    p += 46 + nl + v.getUint16(p+30, true) + v.getUint16(p+32, true);
    if(!/\.(png|jpe?g|webp|gif|bmp)$/i.test(nama) || nama.startsWith('__MACOSX')) continue;
    const awal = lokal + 30 + v.getUint16(lokal+26, true) + v.getUint16(lokal+28, true), data = a.subarray(awal, awal+besar);
    if(cara === 0) hasil.push(new Blob([data]));
    else if(cara === 8) hasil.push(await new Response(new Blob([data]).stream().pipeThrough(new DecompressionStream('deflate-raw'))).blob());
  }
  return hasil;
}
// halaman isi dibuka di atas aplikasi; tombol kembali menutupnya
function bukaHalaman(hash){
  const f = Object.assign(document.createElement('iframe'), {id:'lapis-qr', src:'h.html' + hash, allow:'camera'});
  f.style.cssText = 'position:fixed;inset:0;width:100%;height:100%;border:0;z-index:2147483000;background:#fff';
  if(window.kerangka) f.addEventListener('load', window.kerangka(), {once:true});
  history.pushState({qr:1}, ''); document.body.append(f);
}
// bagian disimpan di tempat yang sama dengan halaman pengumpul
function olahBagian(daftar){
  const pertama = BAGIAN.exec(daftar[0]); let masuk = 0;
  for(const t of daftar){ const m = BAGIAN.exec(t); if(m && m[1] === pertama[1]){ try{ localStorage.setItem(`qrb:${m[1]}:${+m[2]}`, m[4]); masuk++; }catch{} } }
  bukaHalaman('#' + daftar[0].split('#')[1]);
  return masuk;
}
function scanqr(card, {status, el, button, onClose}){
  const video = el('video', {playsInline:true, muted:true, hidden:true}), out = area(el, 'hasilqr', 'Hasil scan muncul di sini');
  const c = el('canvas'), x = c.getContext('2d', {willReadFrequently:true});
  let stream, timer;
  const stop = () => { clearTimeout(timer); stream?.getTracks().forEach(t => t.stop()); stream = null; video.hidden = true; };
  onClose(stop);
  const detektor = 'BarcodeDetector' in window ? new BarcodeDetector({formats:['qr_code']}) : null;
  // kembalikan semua isi QR yang ada di satu gambar
  const baca = async (source, w, h, sx = 0, sy = 0, batas = 2400) => {
    await muatJsQR();
    const k = Math.min(1, batas/Math.max(w,h)); c.width = w*k; c.height = h*k; x.drawImage(source, sx, sy, w, h, 0, 0, c.width, c.height);
    const hasil = new Set();
    if(detektor) try{ for(const r of await detektor.detect(c)) hasil.add(r.rawValue); }catch{}
    for(let i = 0; i < 20; i++){
      const r = window.jsQR(x.getImageData(0,0,c.width,c.height).data, c.width, c.height);
      if(!r) break;
      hasil.add(r.data);
      const p = Object.values(r.location).filter(v => v && 'x' in v), xs = p.map(v => v.x), ys = p.map(v => v.y);
      x.fillStyle = '#fff'; x.fillRect(Math.min(...xs)-4, Math.min(...ys)-4, Math.max(...xs)-Math.min(...xs)+8, Math.max(...ys)-Math.min(...ys)+8);
    }
    return [...hasil].filter(Boolean);
  };
  const tampilkan = daftar => {
    const bagian = daftar.filter(t => BAGIAN.test(t) && HALAMAN.test(t));
    if(bagian.length){ status.textContent = `${olahBagian(bagian)} bagian QR terbaca.`; return; }
    if(daftar.length === 1 && HALAMAN.test(daftar[0])){ bukaHalaman(HALAMAN.exec(daftar[0])[1]); status.textContent = 'QR terbaca.'; }
    else status.textContent = `${daftar.length} QR terbaca.`;
    out.value = daftar.join('\n'); out.oninput();
    navigator.vibrate?.(80);
  };
  const loop = async () => {
    if(!stream) return;
    try{ const t = video.videoWidth ? await baca(video, video.videoWidth, video.videoHeight, 0, 0, 1280) : []; if(t.length){ if(!stream) return; stop(); return tampilkan(t); } }
    catch{ status.textContent = 'Mesin scan gagal dimuat. Cek internet.'; return stop(); }
    timer = setTimeout(loop, 250);
  };
  const cam = button('Scan pakai kamera', async () => {
    stop();
    try{
      const s = await navigator.mediaDevices.getUserMedia({video:{facingMode:'environment', width:{ideal:1920}, height:{ideal:1080}}});
      if(!card.isConnected) return s.getTracks().forEach(t => t.stop());
      stream = s; video.srcObject = s; video.hidden = false; await video.play(); status.textContent = 'Arahkan ke kode QR…'; loop();
    }catch{ status.textContent = 'Kamera tidak bisa dibuka. Izinkan kamera atau upload gambar.'; }
  });
  const input = el('input', {type:'file', accept:'image/*,.zip,application/zip', multiple:true, hidden:true}), pick = el('label', {className:'btn wide', textContent:'Upload ZIP atau foto QR'});
  pick.append(input);
  input.onchange = async () => {
    const pilihan = [...input.files]; input.value = ''; if(!pilihan.length) return;
    stop();
    const gambar = [], isi = new Set();
    for(const f of pilihan){
      if(/\.zip$/i.test(f.name) || f.type.includes('zip')){ status.textContent = 'Membuka ZIP...'; try{ gambar.push(...await bukaZip(f)); }catch{ status.textContent = 'ZIP tidak bisa dibuka.'; } }
      else gambar.push(f);
    }
    for(const [i, f] of gambar.entries()){
      status.textContent = `Membaca ${i+1} dari ${gambar.length}...`;
      try{
        const pic = await createImageBitmap(f);
        for(const t of await baca(pic, pic.width, pic.height)) isi.add(t);
        // lembar berisi banyak QR: baca juga per kotak
        const kolom = Math.round(pic.width/790), baris = Math.round(pic.height/850);
        if(kolom >= 2) for(let y = 0; y < baris; y++) for(let k = 0; k < kolom; k++) for(const t of await baca(pic, pic.width/kolom, pic.height/baris, k*pic.width/kolom, y*pic.height/baris)) isi.add(t);
      }catch{}
    }
    if(!card.isConnected) return;
    if(isi.size) tampilkan([...isi]); else status.textContent = 'Tidak ada QR yang terbaca.';
  };
  const open = button('Buka link', async () => {
    const url = out.value.trim();
    if(!/^https?:\/\//i.test(url)) return status.textContent = 'Isinya bukan link web.';
    if(await popup('Buka link ini?', url, {symbol:'share', yes:'Buka'})) window.open(url, '_blank', 'noopener,noreferrer');
  });
  const copyIt = button('Salin', () => copy(out.value, status)), row = el('div', {className:'grid2'});
  row.append(copyIt, open); cam.className = 'main';
  card.append(cam, pick, video, out, row);
}
function terjemah(card, {status, el, button, onClose}){
  const source = area(el, 'tr-asal', 'Teks bahasa Inggris. Bisa diketik, ditempel, atau diambil dari file.');
  const target = area(el, 'tr-hasil', 'Terjemahan bahasa Indonesia');
  let worker;
  const stop = () => { worker?.terminate(); worker = null; go.disabled = false; cancel.hidden = true; };
  const input = el('input', {type:'file', accept:'.pdf,.docx,.txt,image/*', hidden:true}), pick = el('label', {className:'btn wide', textContent:'Ambil teks dari PDF, Word, atau gambar'});
  pick.append(input);
  input.onchange = async () => {
    const f = input.files[0]; input.value = ''; if(!f) return;
    status.textContent = 'Membaca file…';
    try{
      let text;
      if(f.type.startsWith('image/')){
        const {createWorker} = (await import(CDN+'tesseract.js@5.1.1/+esm')).default, ocr = await createWorker('eng');
        try{ text = (await ocr.recognize(f)).data.text; } finally{ await ocr.terminate(); }
      } else if(/\.txt$/i.test(f.name)) text = await f.text();
      else text = (await (await import('./alat-pdf.js')).toMarkdown(f)).replace(/^#{1,6} |\*\*/gm,'');
      source.value = text.trim(); source.oninput(); status.textContent = text.trim() ? 'Teks diambil.' : 'Tidak ada teks yang terbaca.';
    }catch(e){ status.textContent = 'Gagal membaca: '+e.message; }
  };
  const selected = t => t.value.slice(t.selectionStart, t.selectionEnd) || t.value;
  const go = button('Terjemahkan (yang diblok atau semua)', () => {
    const text = selected(source).trim();
    if(!text) return status.textContent = 'Belum ada teks.';
    go.disabled = true; cancel.hidden = false; status.textContent = 'Menyiapkan penerjemah…';
    worker ||= new Worker('js/translate-worker.js', {type:'module'});
    worker.onerror = () => { status.textContent = 'Penerjemah berhenti. Memori HP mungkin penuh.'; stop(); };
    worker.onmessage = ({data}) => {
      if(data.status) status.textContent = data.status;
      const value = data.result ?? data.partial;
      if(value !== undefined){ target.value = value; target.oninput(); }
      if(data.result !== undefined){ status.textContent = 'Selesai.'; go.disabled = false; cancel.hidden = true; }
      if(data.error){ status.textContent = 'Gagal: '+data.error; stop(); }
    };
    worker.postMessage(text);
  });
  go.className = 'main';
  const cancel = button('Batalkan', () => { stop(); status.textContent = 'Dibatalkan.'; }); cancel.className = 'wide red'; cancel.hidden = true;
  const row = el('div', {className:'grid2'});
  row.append(button('Salin teks Inggris', () => copy(selected(source), status)), button('Salin terjemahan', () => copy(selected(target), status)),
    button('Hapus teks', async () => { if(await popup('Hapus permanen?', 'Kedua teks akan dihapus.', {symbol:'trash', yes:'Hapus'})){ stop(); source.value = target.value = ''; source.oninput(); target.oninput(); } }));
  onClose(stop);
  card.append(pick, source, go, cancel, target, row);
}
export default {
  qr:{note:'Untuk link, nomor WA, atau teks.', custom:qr},
  scanqr:{note:'Baca kode QR dari kamera atau gambar.', custom:scanqr},
  terjemah:{note:'Inggris ke Indonesia. Pertama kali mengunduh penerjemah (puluhan MB). Blok sebagian teks kalau tidak mau semuanya.', custom:terjemah}
};
