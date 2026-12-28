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
function scanqr(card, {status, el, button, onClose}){
  const video = el('video', {playsInline:true, muted:true, hidden:true}), out = area(el, 'hasilqr', 'Hasil scan muncul di sini');
  const c = el('canvas'), x = c.getContext('2d', {willReadFrequently:true});
  let stream, timer, jsQR;
  const stop = () => { clearTimeout(timer); stream?.getTracks().forEach(t => t.stop()); stream = null; video.hidden = true; };
  onClose(stop);
  const read = async (source, w, h) => {
    jsQR ||= (await import(CDN+'jsqr@1.4.0/+esm')).default;
    const k = Math.min(1, 1000/Math.max(w,h)); c.width = w*k; c.height = h*k; x.drawImage(source,0,0,c.width,c.height);
    const found = jsQR(x.getImageData(0,0,c.width,c.height).data, c.width, c.height);
    if(found){ out.value = found.data; out.oninput(); status.textContent = 'QR terbaca.'; navigator.vibrate?.(80); }
    return !!found;
  };
  const loop = async () => {
    if(!stream) return;
    try{ if(video.videoWidth && await read(video, video.videoWidth, video.videoHeight)) return stop(); }
    catch{ status.textContent = 'Mesin scan gagal dimuat. Cek internet.'; return stop(); }
    timer = setTimeout(loop, 250);
  };
  const cam = button('Scan pakai kamera', async () => {
    stop();
    try{
      const s = await navigator.mediaDevices.getUserMedia({video:{facingMode:'environment'}});
      if(!card.isConnected) return s.getTracks().forEach(t => t.stop());
      stream = s; video.srcObject = s; video.hidden = false; await video.play(); status.textContent = 'Arahkan ke kode QR…'; loop();
    }catch{ status.textContent = 'Kamera tidak bisa dibuka. Izinkan kamera atau upload gambar.'; }
  });
  const input = el('input', {type:'file', accept:'image/*', hidden:true}), pick = el('label', {className:'btn wide', textContent:'Upload gambar QR'});
  pick.append(input);
  input.onchange = async () => {
    const f = input.files[0]; input.value = ''; if(!f) return;
    stop();
    try{ const pic = await createImageBitmap(f); if(!await read(pic, pic.width, pic.height)) status.textContent = 'Tidak ada QR yang terbaca.'; }
    catch{ status.textContent = 'Gagal membaca gambar.'; }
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
