const CDN = 'https://cdn.jsdelivr.net/npm/';
const canvas = (w,h) => Object.assign(document.createElement('canvas'), {width:Math.round(w), height:Math.round(h)});
const toBlob = c => new Promise(r => c.toBlob(r,'image/jpeg',0.92));
// Cari kertas: area terang terbesar, lalu ambil empat titik terluarnya
function corners(source, sw, sh){
  const k = 160/Math.max(sw,sh), c = canvas(sw*k, sh*k), x = c.getContext('2d', {willReadFrequently:true});
  x.drawImage(source,0,0,c.width,c.height);
  const d = x.getImageData(0,0,c.width,c.height).data, n = c.width*c.height, w = c.width;
  const g = Array.from({length:n}, (_,i) => d[i*4]*0.3+d[i*4+1]*0.59+d[i*4+2]*0.11);
  let t = g.reduce((a,b) => a+b,0)/n;
  for(let r = 0; r < 4; r++){ const hi = g.filter(v => v > t), lo = g.filter(v => v <= t); t = (hi.reduce((a,b)=>a+b,0)/(hi.length||1) + lo.reduce((a,b)=>a+b,0)/(lo.length||1))/2; }
  const seen = new Uint8Array(n); let best = [];
  for(let s = 0; s < n; s++){
    if(seen[s] || g[s] <= t) continue;
    const stack = [s], part = []; seen[s] = 1;
    while(stack.length){ const p = stack.pop(); part.push(p); for(const q of [p%w ? p-1 : -1, p%w < w-1 ? p+1 : -1, p-w, p+w]) if(q >= 0 && q < n && !seen[q] && g[q] > t){ seen[q] = 1; stack.push(q); } }
    if(part.length > best.length) best = part;
  }
  if(best.length < n*0.15) return [[.05,.05],[.95,.05],[.95,.95],[.05,.95]].map(([a,b]) => [a*sw,b*sh]);
  const pts = best.map(p => [p%w, p/w|0]), far = f => pts.reduce((a,b) => f(b) > f(a) ? b : a);
  return [p => -p[0]-p[1], p => p[0]-p[1], p => p[0]+p[1], p => p[1]-p[0]].map(f => far(f).map(v => v/k));
}
// Luruskan perspektif dari empat sudut
function warp(src, [[x0,y0],[x1,y1],[x2,y2],[x3,y3]]){
  const len = (a,b,c,d) => Math.hypot(a-c,b-d);
  let W = Math.max(len(x0,y0,x1,y1), len(x3,y3,x2,y2)), H = Math.max(len(x0,y0,x3,y3), len(x1,y1,x2,y2));
  const k = Math.min(1, 3000/Math.max(W,H)), out = canvas(W*k, H*k), o = out.getContext('2d'), img = o.createImageData(out.width,out.height);
  const sx = x0-x1+x2-x3, sy = y0-y1+y2-y3, dx1 = x1-x2, dx2 = x3-x2, dy1 = y1-y2, dy2 = y3-y2, den = dx1*dy2-dx2*dy1;
  const g = (sx*dy2-dx2*sy)/den, h = (dx1*sy-sx*dy1)/den;
  const s = src.getContext('2d').getImageData(0,0,src.width,src.height).data;
  for(let j = 0; j < out.height; j++) for(let i = 0; i < out.width; i++){
    const u = i/out.width, v = j/out.height, z = g*u+h*v+1;
    const X = Math.max(0, Math.min(src.width-1.001, ((x1-x0+g*x1)*u + (x3-x0+h*x3)*v + x0)/z));
    const Y = Math.max(0, Math.min(src.height-1.001, ((y1-y0+g*y1)*u + (y3-y0+h*y3)*v + y0)/z));
    const ix = X|0, iy = Y|0, fx = X-ix, fy = Y-iy, p = (iy*src.width+ix)*4, row = src.width*4, q = (j*out.width+i)*4;
    for(let c = 0; c < 3; c++) img.data[q+c] = (s[p+c]*(1-fx) + s[p+4+c]*fx)*(1-fy) + (s[p+row+c]*(1-fx) + s[p+row+4+c]*fx)*fy;
    img.data[q+3] = 255;
  }
  o.putImageData(img,0,0); return out;
}
// Ratakan cahaya: tiap piksel dibandingkan dengan terang kertas di sekitarnya
function enhance(page, mode){
  const out = canvas(page.width, page.height), o = out.getContext('2d', {willReadFrequently:true});
  o.drawImage(page,0,0);
  if(mode === 'color') return sharpen(out);
  const small = canvas(24, Math.max(1, 24*page.height/page.width)); small.getContext('2d').drawImage(page,0,0,small.width,small.height);
  const back = canvas(page.width, page.height).getContext('2d', {willReadFrequently:true});
  back.imageSmoothingQuality = 'high'; back.drawImage(small,0,0,page.width,page.height);
  const bg = back.getImageData(0,0,page.width,page.height).data, img = o.getImageData(0,0,page.width,page.height), d = img.data;
  for(let i = 0; i < d.length; i += 4){
    const gain = 235/Math.max(60, bg[i]*0.3+bg[i+1]*0.59+bg[i+2]*0.11);
    if(mode === 'bw'){ const l = ((d[i]*0.3+d[i+1]*0.59+d[i+2]*0.11)*gain-175)*2.4+175; d[i] = d[i+1] = d[i+2] = l; }
    else { d[i] *= gain; d[i+1] *= gain; d[i+2] *= gain; }
  }
  o.putImageData(img,0,0); return sharpen(out);
}
// Penajaman ringan untuk huruf; selisih sangat kecil (bintik) dibiarkan
function sharpen(c){
  const x = c.getContext('2d'), img = x.getImageData(0,0,c.width,c.height), d = img.data, s = new Uint8ClampedArray(d), row = c.width*4;
  for(let i = row+4; i < d.length-row-4; i++){
    if(i%4 === 3) continue;
    const diff = s[i] - (s[i-4]+s[i+4]+s[i-row]+s[i+row])/4;
    if(Math.abs(diff) > 3) d[i] = s[i] + diff*0.7;
  }
  x.putImageData(img,0,0); return c;
}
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
  ocr:{accept:'image/*', note:'Ambil teks dari foto (Indonesia dan Inggris). Butuh internet.', run:async (files, say) => {
    const {createWorker} = (await import(CDN+'tesseract.js@5.1.1/+esm')).default;
    const worker = await createWorker('ind+eng', 1, {logger:m => say(`${Math.round(m.progress*100)}%`)});
    try{ const {data} = await worker.recognize(files[0]); return [{name:'teks.txt', blob:new Blob([data.text], {type:'text/plain'})}]; }
    finally{ await worker.terminate(); }
  }},
  qr:{note:'Untuk link, nomor WA, atau teks.', text:'Tulis link atau teks', run:async (f, say, n, text) => {
    if(!text.trim()) throw new Error('teks masih kosong');
    const Q = await import(CDN+'qrcode@1.5.4/+esm'), url = await (Q.default || Q).toDataURL(text, {width:800, margin:2});
    return [{name:'qr.png', blob:await (await fetch(url)).blob()}];
  }},
  split:{accept:'.pdf', note:'Ambil halaman tertentu jadi PDF baru.', number:['Halaman (contoh: 1-3,5)','1','text'], run:async (files, say, range) => {
    const {PDFDocument} = await import(CDN+'pdf-lib@1.17.1/+esm'), src = await PDFDocument.load(await files[0].arrayBuffer()), doc = await PDFDocument.create();
    const pages = range.split(',').flatMap(part => { const [a,b = a] = part.split('-').map(Number); return a >= 1 && b >= a && b <= src.getPageCount() ? Array.from({length:b-a+1}, (_,i) => a-1+i) : []; });
    if(!pages.length) throw new Error(`halaman tidak valid, PDF ini punya ${src.getPageCount()} halaman`);
    (await doc.copyPages(src, pages)).forEach(p => doc.addPage(p));
    return [{name:'halaman.pdf', blob:new Blob([await doc.save()], {type:'application/pdf'})}];
  }}
};
