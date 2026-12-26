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
function warp(src, [[x0,y0],[x1,y1],[x2,y2],[x3,y3]], mode){
  const len = (a,b,c,d) => Math.hypot(a-c,b-d);
  let W = Math.max(len(x0,y0,x1,y1), len(x3,y3,x2,y2)), H = Math.max(len(x0,y0,x3,y3), len(x1,y1,x2,y2));
  const k = Math.min(1, 1800/Math.max(W,H)), out = canvas(W*k, H*k), o = out.getContext('2d'), img = o.createImageData(out.width,out.height);
  const sx = x0-x1+x2-x3, sy = y0-y1+y2-y3, dx1 = x1-x2, dx2 = x3-x2, dy1 = y1-y2, dy2 = y3-y2, den = dx1*dy2-dx2*dy1;
  const g = (sx*dy2-dx2*sy)/den, h = (dx1*sy-sx*dy1)/den;
  const s = src.getContext('2d').getImageData(0,0,src.width,src.height).data;
  for(let j = 0; j < out.height; j++) for(let i = 0; i < out.width; i++){
    const u = i/out.width, v = j/out.height, z = g*u+h*v+1;
    const X = Math.round(((x1-x0+g*x1)*u + (x3-x0+h*x3)*v + x0)/z), Y = Math.round(((y1-y0+g*y1)*u + (y3-y0+h*y3)*v + y0)/z);
    const p = (Math.max(0,Math.min(src.height-1,Y))*src.width + Math.max(0,Math.min(src.width-1,X)))*4, q = (j*out.width+i)*4;
    let [r,gr,b] = [s[p],s[p+1],s[p+2]];
    if(mode === 'bw'){ const l = (r*0.3+gr*0.59+b*0.11-128)*1.6+150; r = gr = b = l; }
    if(mode === 'bright'){ r = r*1.15+12; gr = gr*1.15+12; b = b*1.15+12; }
    img.data.set([r,gr,b,255], q);
  }
  o.putImageData(img,0,0); return out;
}
function scanner(card, {add, status, el, button, onClose}){
  const video = el('video', {playsInline:true, muted:true, hidden:true}), view = el('canvas', {className:'scan', hidden:true});
  const input = el('input', {type:'file', accept:'image/*', hidden:true}), pick = el('label', {className:'btn wide', textContent:'Upload foto'});
  pick.append(input);
  let stream, timer, photo, pts, grab = -1;
  const paint = (source, w, h) => {
    view.width = w; view.height = h; view.hidden = false;
    const x = view.getContext('2d'); x.drawImage(source,0,0,w,h);
    x.strokeStyle = '#19a35b'; x.lineWidth = w/120; x.beginPath(); pts.forEach(p => x.lineTo(...p)); x.closePath(); x.stroke();
    x.fillStyle = '#f2c65c'; pts.forEach(p => { x.beginPath(); x.arc(...p, w/35, 0, 7); x.fill(); x.stroke(); });
  };
  const stop = () => { clearInterval(timer); stream?.getTracks().forEach(t => t.stop()); stream = null; shot.hidden = true; };
  onClose(stop);
  const use = (source, w, h) => {
    stop();
    const k = Math.min(1, 1800/Math.max(w,h)); photo = canvas(w*k, h*k); photo.getContext('2d', {willReadFrequently:true}).drawImage(source,0,0,photo.width,photo.height);
    pts = corners(photo, photo.width, photo.height); paint(photo, photo.width, photo.height); tools.hidden = false;
    status.textContent = 'Geser titik kuning ke sudut dokumen.';
  };
  const cam = button('Buka kamera (live)', async () => {
    stop();
    try{
      stream = await navigator.mediaDevices.getUserMedia({video:{facingMode:'environment', width:{ideal:1920}}});
      video.srcObject = stream; await video.play(); shot.hidden = false; tools.hidden = true;
      timer = setInterval(() => { const w = video.videoWidth, h = video.videoHeight; if(w){ pts = corners(video,w,h); paint(video,w,h); } }, 300);
    }catch{ status.textContent = 'Kamera tidak bisa dibuka. Izinkan akses kamera atau pakai Upload.'; }
  });
  const shot = button('Jepret', () => use(video, video.videoWidth, video.videoHeight)); shot.className = 'main'; shot.hidden = true; cam.className = 'wide';
  input.onchange = async () => { const f = input.files[0]; input.value = ''; if(f){ const pic = await createImageBitmap(f); use(pic, pic.width, pic.height); } };
  const at = e => { const r = view.getBoundingClientRect(); return [(e.clientX-r.left)*view.width/r.width, (e.clientY-r.top)*view.height/r.height]; };
  view.onpointerdown = e => { if(stream) return; const p = at(e); grab = pts.reduce((a,q,i) => Math.hypot(q[0]-p[0],q[1]-p[1]) < Math.hypot(pts[a][0]-p[0],pts[a][1]-p[1]) ? i : a, 0); view.setPointerCapture(e.pointerId); };
  view.onpointermove = e => { if(grab >= 0){ pts[grab] = at(e); paint(photo, photo.width, photo.height); } };
  view.onpointerup = view.onpointercancel = () => grab = -1;
  const tools = el('div', {hidden:true, className:'grid3'});
  const make = mode => async () => {
    status.textContent = 'Memindai…';
    const page = warp(photo, pts, mode), {PDFDocument} = await import(CDN+'pdf-lib@1.17.1/+esm');
    const jpg = await toBlob(page), doc = await PDFDocument.create(), img = await doc.embedJpg(await jpg.arrayBuffer());
    doc.addPage([img.width*0.5, img.height*0.5]).drawImage(img, {x:0, y:0, width:img.width*0.5, height:img.height*0.5});
    const name = 'scan-'+Date.now();
    add([{name:name+'.pdf', blob:new Blob([await doc.save()], {type:'application/pdf'})}, {name:name+'.jpg', blob:jpg}]);
  };
  tools.append(button('Warna', make('color')), button('Cerah', make('bright')), button('Hitam putih', make('bw')));
  card.append(cam, pick, video, view, shot, tools);
}
// Link dikirim ke mesin unduh yang berjalan di HP ini (server/unduh.py di Termux)
function downloader(card, {status, el, button}){
  const input = el('input', {type:'url', className:'link', placeholder:'Tempel link TikTok, Instagram, atau YouTube'});
  const send = kind => () => {
    const link = input.value.trim().match(/https:\/\/\S+/)?.[0];
    if(!link) return status.textContent = 'Tempel link videonya dulu.';
    status.textContent = 'Membuka mesin unduh. Kalau muncul "situs tidak dapat dijangkau", jalankan dulu mesinnya di Termux.';
    window.open('http://127.0.0.1:8000/get?t='+kind+'&u='+encodeURIComponent(link), '_blank', 'noopener');
  };
  const mp4 = button('Unduh MP4', send('mp4')), mp3 = button('Unduh MP3', send('mp3'));
  mp4.className = mp3.className = 'main';
  const code = text => el('pre', {className:'code', textContent:text});
  const help = el('details');
  help.append(el('summary', {textContent:'Cara menyalakan mesin unduh'}),
    el('p', {textContent:'1. Pasang Termux dari F-Droid. 2. Sekali saja, jalankan:'}),
    code('pkg install python ffmpeg\npip install -U yt-dlp\ncurl -O '+new URL('server/unduh.py', location.href).href),
    el('p', {textContent:'3. Setiap mau mengunduh, jalankan ini dan biarkan Termux terbuka di belakang:'}),
    code('python unduh.py'));
  card.append(input, mp4, mp3, help);
}
export default {
  unduh:{note:'Hanya untuk videomu sendiri atau yang diizinkan pemiliknya. Video harus publik.', custom:downloader},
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
