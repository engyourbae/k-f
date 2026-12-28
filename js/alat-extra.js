import init, * as rust from '../wasm/kecilin.js';
await init();
const CDN = 'https://cdn.jsdelivr.net/npm/';
const canvas = (w,h) => Object.assign(document.createElement('canvas'), {width:Math.round(w), height:Math.round(h)});
const toBlob = c => new Promise(r => c.toBlob(r,'image/jpeg',0.92));
// Pemrosesan gambar ada di rust/src/ekstra.rs
const {sudut_foto:corners, warp_foto:warp, terangkan_foto:enhance} = rust;
const impor = nama => import(CDN+nama+'/+esm');
function scanner(card, {add, status, el, button, onClose, load, keep}){
  const video = el('video', {playsInline:true, muted:true}), overlay = el('canvas'), live = el('div', {className:'live', hidden:true});
  live.append(video, overlay);
  const view = el('canvas', {className:'scan', hidden:true}), result = el('canvas', {className:'scan', hidden:true});
  let stream, timer, photo, pts, page, shown, grab = -1, worker, job = 0, busy = false, touched = false;
  const waiting = new Map();
  // Minta mesin pendeteksi di latar belakang mencari empat sudut
  const detect = (source, w, h) => new Promise(res => {
    if(!worker){
      worker = new Worker('js/scan-worker.js');
      worker.onmessage = ({data}) => { waiting.get(data.id)?.(data.points); waiting.delete(data.id); };
      worker.onerror = () => { waiting.forEach(f => f(null)); waiting.clear(); };
    }
    const k = 640/Math.max(w,h), c = canvas(w*k, h*k), x = c.getContext('2d', {willReadFrequently:true});
    x.drawImage(source,0,0,c.width,c.height);
    const id = ++job; waiting.set(id, points => res(points?.map(([a,b]) => [a/k, b/k])));
    worker.postMessage({id, image:x.getImageData(0,0,c.width,c.height)});
  });
  const auto = async () => {
    const mine = photo; touched = false; status.textContent = 'Mencari tepi dokumen otomatis…';
    const found = await detect(photo, photo.width, photo.height);
    if(mine !== photo || touched) return;
    if(found){ pts = found; paint(); persist(); }
    status.textContent = found ? 'Tepi ditemukan. Geser titik kuning kalau kurang pas.' : 'Tepi tidak ditemukan. Geser titik kuning ke sudut dokumen.';
  };
  const outline = (x, w) => {
    x.strokeStyle = '#19a35b'; x.lineWidth = w/120; x.beginPath(); pts.forEach(p => x.lineTo(...p)); x.closePath(); x.stroke();
    x.fillStyle = '#f2c65c'; pts.forEach(p => { x.beginPath(); x.arc(...p, w/35, 0, 7); x.fill(); x.stroke(); });
  };
  const paint = () => { view.width = photo.width; view.height = photo.height; const x = view.getContext('2d'); x.drawImage(photo,0,0); outline(x, view.width); };
  const stop = () => { clearInterval(timer); stream?.getTracks().forEach(t => t.stop()); stream = null; live.hidden = shot.hidden = true; };
  onClose(() => { stop(); worker?.terminate(); worker = null; });
  const use = async source => {
    stop(); status.textContent = 'Memuat foto…';
    const pic = await createImageBitmap(source), k = Math.min(1, 3500/Math.max(pic.width,pic.height));
    photo = canvas(pic.width*k, pic.height*k); photo.getContext('2d', {willReadFrequently:true}).drawImage(pic,0,0,photo.width,photo.height); pic.close();
    pts = corners(photo, photo.width, photo.height); paint(); view.hidden = false; result.hidden = save.hidden = true; tools.hidden = false;
    blob = await new Promise(r => photo.toBlob(r,'image/jpeg',0.95)); undos.length = redos.length = 0; edit.hidden = false; persist();
    auto();
  };
  // Foto dan titik sudut disimpan supaya tidak hilang saat keluar
  let blob;
  const undos = [], redos = [];
  const persist = () => { if(blob) keep({blob, pts}); };
  const show = async (source, saved) => {
    photo = source; pts = saved || corners(photo, photo.width, photo.height); undos.length = redos.length = 0;
    paint(); view.hidden = false; result.hidden = save.hidden = true; tools.hidden = edit.hidden = false;
  };
  const picker = (label, capture) => {
    const input = el('input', {type:'file', accept:'image/*', hidden:true}), b = el('label', {className:'btn wide', textContent:label});
    if(capture) input.setAttribute('capture','environment');
    input.onchange = () => { const f = input.files[0]; input.value = ''; if(f) use(f); };
    b.append(input); return b;
  };
  const cam = button('Kamera live', async () => {
    stop();
    try{
      stream = await navigator.mediaDevices.getUserMedia({video:{facingMode:'environment', width:{ideal:3840}, height:{ideal:2160}}});
      video.srcObject = stream; await video.play(); live.hidden = shot.hidden = false;
      view.hidden = result.hidden = tools.hidden = save.hidden = true;
      // video tampil langsung; hanya garisnya yang dihitung berkala
      timer = setInterval(async () => {
        const w = video.videoWidth, h = video.videoHeight; if(!w || busy) return;
        busy = true;
        const found = await detect(video,w,h); busy = false;
        if(!stream || !found) return;
        overlay.width = 480; overlay.height = 480*h/w;
        pts = found.map(([x,y]) => [x*480/w, y*480/w]); outline(overlay.getContext('2d'), 480);
      }, 350);
    }catch{ status.textContent = 'Kamera tidak bisa dibuka. Pakai tombol Kamera HP.'; }
  });
  const shot = button('Jepret', async () => {
    shot.disabled = true;
    let source;
    try{ source = await new ImageCapture(stream.getVideoTracks()[0]).takePhoto(); }
    catch{ source = canvas(video.videoWidth, video.videoHeight); source.getContext('2d').drawImage(video,0,0); }
    await use(source); shot.disabled = false;
  });
  shot.className = 'main'; shot.hidden = true; cam.className = 'wide';
  const at = e => { const r = view.getBoundingClientRect(); return [(e.clientX-r.left)*view.width/r.width, (e.clientY-r.top)*view.height/r.height]; };
  // Hanya sentuhan tepat di titik kuning yang menggeser garis; bagian lain dipakai untuk scroll
  const handle = e => {
    const p = at(e), reach = 28*view.width/view.getBoundingClientRect().width;
    let best = -1, dist = reach;
    pts.forEach((q,i) => { const d = Math.hypot(q[0]-p[0], q[1]-p[1]); if(d <= dist){ best = i; dist = d; } });
    return best;
  };
  view.style.touchAction = result.style.touchAction = 'pan-y pinch-zoom';
  view.addEventListener('touchstart', e => { if(e.touches.length === 1 && handle(e.touches[0]) >= 0) e.preventDefault(); }, {passive:false});
  view.onpointerdown = e => { grab = handle(e); if(grab >= 0){ redos.length = 0; undos.push(pts.map(p => [...p])); touched = true; view.setPointerCapture(e.pointerId); } };
  view.onpointermove = e => { if(grab >= 0){ pts[grab] = at(e); paint(); } };
  view.onpointerup = view.onpointercancel = () => { if(grab >= 0) persist(); grab = -1; };
  const tools = el('div', {hidden:true, className:'grid3'});
  // hanya pratinjau; file baru dibuat saat tombol Simpan ditekan
  const look = (name, mode) => button(name, e => {
    status.textContent = 'Memproses…';
    setTimeout(() => {
      page = warp(photo, pts); shown = enhance(page, mode);
      result.width = shown.width; result.height = shown.height; result.getContext('2d').drawImage(shown,0,0);
      result.hidden = save.hidden = false;
      [...tools.children].forEach(b => b.classList.toggle('on', b.textContent === name));
      status.textContent = 'Ini pratinjaunya. Tekan Simpan kalau sudah pas.';
    }, 30);
  });
  tools.append(look('Warna','color'), look('Cerah','bright'), look('Hitam putih','bw'));
  const save = button('Simpan PDF + JPG', async () => {
    save.disabled = true;
    const jpg = await new Promise(r => shown.toBlob(r,'image/jpeg',0.95)), {PDFDocument} = await import(CDN+'pdf-lib@1.17.1/+esm'), doc = await PDFDocument.create(), img = await doc.embedJpg(await jpg.arrayBuffer());
    const w = 595, h = w*img.height/img.width;
    doc.addPage([w,h]).drawImage(img, {x:0, y:0, width:w, height:h});
    const name = 'scan-'+Date.now();
    add([{name:name+'.pdf', blob:new Blob([await doc.save()], {type:'application/pdf'})}, {name:name+'.jpg', blob:jpg}]);
    save.disabled = false;
  });
  save.className = 'main'; save.hidden = true;
  const edit = el('div', {hidden:true, className:'grid3'});
  const swap = (from, to) => () => { const next = from.pop(); if(next){ to.push(pts); pts = next; touched = true; paint(); persist(); result.hidden = save.hidden = true; } };
  edit.append(button('Urungkan titik', swap(undos, redos)), button('Ulangi titik', swap(redos, undos)),
    button('Hapus foto ini', () => { blob = photo = null; keep(); view.hidden = result.hidden = save.hidden = tools.hidden = edit.hidden = true; status.textContent = 'Foto dihapus. Hasil scan tetap ada di bawah.'; }));
  load().then(async old => {
    if(!old || photo) return;
    const pic = await createImageBitmap(old.blob), c = canvas(pic.width, pic.height); c.getContext('2d', {willReadFrequently:true}).drawImage(pic,0,0); pic.close();
    blob = old.blob; show(c, old.pts); status.textContent = 'Foto terakhir dipulihkan.';
  });
  card.append(el('style', {textContent:'.live{position:relative;margin:10px 0}.live video{display:block;width:100%;max-height:none}.live canvas{position:absolute;inset:0;width:100%;height:100%}'}), picker('Kamera HP (paling tajam)', true), cam, picker('Upload foto'), live, shot, view, edit, tools, result, save);
}
export default {
  scan:{note:'Foto dokumen, atur sudutnya, simpan sebagai PDF atau JPG.', custom:scanner},
  ocr:{accept:'image/*', note:'Ambil teks dari foto (Indonesia dan Inggris). Butuh internet.', run:(files, say) => rust.jalankan_ocr(files, say, impor)},
  qr:{note:'Untuk link, nomor WA, atau teks.', text:'Tulis link atau teks', run:(f, say, n, text) => rust.buat_qr(text, impor)},
  split:{accept:'.pdf', note:'Ambil halaman tertentu jadi PDF baru.', number:['Halaman (contoh: 1-3,5)','1','text'], run:(files, say, range) => rust.ambil_halaman(files, range, impor)}
};
