// Penghalus tepi otomatis dan kuas rapikan manual
export async function canvasOf(blob, max){
  const pic = await createImageBitmap(blob), k = Math.min(1, max/Math.max(pic.width, pic.height));
  const c = document.createElement('canvas'); c.width = Math.round(pic.width*k); c.height = Math.round(pic.height*k);
  c.getContext('2d', {willReadFrequently:true}).drawImage(pic,0,0,c.width,c.height); pic.close();
  return c;
}
const png = c => new Promise(r => c.toBlob(r,'image/png'));
export async function refine(cutBlob, original){
  const m = await canvasOf(cutBlob, 1024), {width:w, height:h} = m, x = m.getContext('2d');
  const img = x.getImageData(0,0,w,h), d = img.data, n = w*h, a = new Uint8Array(n);
  // 1. tegaskan transparansi: sisa samar hilang, bagian pudar dipadatkan
  for(let i = 0; i < n; i++){ const t = Math.min(1, Math.max(0, (d[i*4+3]-35)/180)); a[i] = 255*t*t*(3-2*t); }
  // 2. buang bercak kecil yang terpisah dari objek utama
  const label = new Int32Array(n), sizes = [0];
  for(let s = 0; s < n; s++){
    if(!a[s] || label[s]) continue;
    const id = sizes.length, stack = [s]; label[s] = id; let count = 0;
    while(stack.length){
      const p = stack.pop(); count++;
      for(const q of [p%w ? p-1 : -1, p%w < w-1 ? p+1 : -1, p-w, p+w]) if(q >= 0 && q < n && a[q] && !label[q]){ label[q] = id; stack.push(q); }
    }
    sizes.push(count);
  }
  const biggest = sizes.reduce((p,v) => Math.max(p,v), 0);
  for(let i = 0; i < n; i++) if(sizes[label[i]] < biggest*0.02) a[i] = 0;
  // 3. kikis tipis tepinya supaya pinggiran warna latar berkurang
  for(let i = 0; i < n; i++){
    const low = Math.min(a[i], i%w ? a[i-1] : a[i], i%w < w-1 ? a[i+1] : a[i], i >= w ? a[i-w] : a[i], i < n-w ? a[i+w] : a[i]);
    d[i*4+3] = (a[i] + low)/2;
  }
  x.putImageData(img,0,0);
  const out = await canvasOf(original, 2048), o = out.getContext('2d');
  o.globalCompositeOperation = 'destination-in'; o.drawImage(m,0,0,out.width,out.height);
  return png(out);
}
// Bersihkan pintar: kenali gumpalan objek utama, buang sisa samar dan yang menempel tipis
function keepMask(source, strength){
  const k = Math.min(1, 768/Math.max(source.width, source.height));
  const m = document.createElement('canvas'); m.width = Math.round(source.width*k); m.height = Math.round(source.height*k);
  const x = m.getContext('2d', {willReadFrequently:true}); x.drawImage(source,0,0,m.width,m.height);
  const {width:w, height:h} = m, n = w*h, img = x.getImageData(0,0,w,h), d = img.data;
  const limit = 10 + strength*2, radius = Math.round(strength/14);
  const solid = new Uint8Array(n);
  for(let i = 0; i < n; i++) solid[i] = d[i*4+3] > limit ? 1 : 0;
  // kikis / lebarkan dengan dua lintasan (mendatar lalu tegak)
  const morph = (src, r, grow) => {
    const pass = (from, len, lines, step, line) => {
      const out = new Uint8Array(n);
      for(let l = 0; l < lines; l++) for(let i = 0; i < len; i++){
        let v = grow ? 0 : 1;
        for(let j = Math.max(0,i-r); j <= Math.min(len-1,i+r); j++){
          const p = from[l*line + j*step];
          if(grow ? p : !p){ v = grow ? 1 : 0; break; }
        }
        out[l*line + i*step] = v;
      }
      return out;
    };
    return pass(pass(src,w,h,1,w), h,w,w,1);
  };
  const core = morph(solid, radius, false), label = new Int32Array(n), sizes = [0];
  for(let s = 0; s < n; s++){
    if(!core[s] || label[s]) continue;
    const id = sizes.length, stack = [s]; label[s] = id; let count = 0;
    while(stack.length){
      const p = stack.pop(); count++;
      for(const q of [p%w ? p-1 : -1, p%w < w-1 ? p+1 : -1, p-w, p+w]) if(q >= 0 && q < n && core[q] && !label[q]){ label[q] = id; stack.push(q); }
    }
    sizes.push(count);
  }
  const biggest = sizes.reduce((p,v) => Math.max(p,v), 0), min = biggest*(0.01 + strength*0.0024);
  for(let i = 0; i < n; i++) core[i] = label[i] && sizes[label[i]] >= min ? 1 : 0;
  const keep = morph(core, radius+1, true);
  for(let i = 0; i < n; i++) d[i*4+3] = keep[i] && solid[i] ? 255 : 0;
  x.putImageData(img,0,0);
  return m;
}

export async function openEditor(cutBlob, original, onDraft){
  const loaded = await canvasOf(cutBlob, 2048);
  const copyOf = c => { const n = document.createElement('canvas'); n.width = c.width; n.height = c.height; n.getContext('2d').drawImage(c,0,0); return n; };
  const work = copyOf(loaded), x = work.getContext('2d');
  const replace = c => { x.clearRect(0,0,work.width,work.height); x.drawImage(c,0,0); };
  // Foto asli disamakan ukurannya persis dengan hasil potongan
  let src;
  if(original){
    const full = await canvasOf(original, 2048);
    src = document.createElement('canvas'); src.width = work.width; src.height = work.height;
    src.getContext('2d').drawImage(full,0,0,src.width,src.height);
  }
  const d = document.createElement('dialog'); d.id = 'edit';
  d.innerHTML = `<h3><svg class="i"><use href="#magic"/></svg> Rapikan foto</h3><div class="stage"><div class="stick" hidden></div><div class="grip" hidden></div><div class="ring" hidden></div></div>
  <div class="tools">
    <label>Bersihkan otomatis: <output id="pow">0</output><input type="range" id="auto" min="0" max="100" value="0"></label>
    <div class="grid2"><label>Besar kuas<input type="range" id="brush" min="4" max="90" value="24"></label><label>Panjang tongkat<input type="range" id="len" min="0" max="160" value="70"></label></div>
    <div class="grid3"><button data-m="erase" class="on">Hapus</button><button data-m="restore">Pulihkan</button><button data-m="pan">Geser</button>
    <button data-a="out">Zoom −</button><button data-a="fit">Pas layar</button><button data-a="in">Zoom +</button>
    <button data-a="dir">Arah tongkat: atas</button><button data-a="undo">Urungkan</button><button data-a="redo">Ulangi</button><button data-a="cancel">Batal</button><button data-a="save" class="on wide2">Simpan</button></div>
  </div>`;
  const stage = d.querySelector('.stage'), ring = d.querySelector('.ring');
  work.className = 'cut'; stage.prepend(work); document.body.append(d);
  if(!src) d.querySelector('[data-m=restore]').disabled = true;
  d.showModal();
  // Draf disimpan otomatis supaya editan tidak hilang kalau aplikasi ditutup
  let draftTimer;
  const draft = () => { clearTimeout(draftTimer); draftTimer = setTimeout(() => work.toBlob(b => d.isConnected && onDraft?.(b), 'image/png'), 2500); };
  d.addEventListener('pointerdown', () => clearTimeout(draftTimer)); // jangan menyimpan saat sedang menyapu
  ['pointerup','click','change'].forEach(n => d.addEventListener(n, draft));

  // Tampilan: geser dan zoom foto, tombol tetap diam
  let scale = 1, tx = 0, ty = 0, fitScale = 1;
  const show = () => work.style.transform = `translate(${tx}px,${ty}px) scale(${scale})`;
  const fit = () => {
    fitScale = scale = Math.min(stage.clientWidth/work.width, stage.clientHeight/work.height);
    tx = (stage.clientWidth - work.width*scale)/2; ty = (stage.clientHeight - work.height*scale)/2; show();
  };
  const zoomAt = (factor, cx, cy) => {
    const next = Math.min(fitScale*10, Math.max(fitScale*0.7, scale*factor)), f = next/scale;
    tx = cx - (cx-tx)*f; ty = cy - (cy-ty)*f; scale = next; show();
  };
  fit();

  let mode = 'erase', last = null, pinch = null, base = null;
  const undo = [], redo = [], fingers = new Map();
  const snapshot = () => { redo.length = 0; undo.push(copyOf(work)); if(undo.length > 5) undo.shift(); };
  const local = e => { const r = stage.getBoundingClientRect(); return {x:e.clientX-r.left, y:e.clientY-r.top}; };
  const brush = () => +d.querySelector('#brush').value;
  const toImage = p => ({x:(p.x-tx)/scale, y:(p.y-ty)/scale, r:brush()/2/scale});
  // Tongkat: kuas berada sejauh tongkat dari jari supaya area yang dikerjakan terlihat
  const DIRS = [['atas',0,-1],['kiri',-1,0],['kanan',1,0],['bawah',0,1]];
  let dir = 0;
  const stick = d.querySelector('.stick'), grip = d.querySelector('.grip');
  const len = () => +d.querySelector('#len').value;
  const end = p => ({x:p.x+DIRS[dir][1]*len(), y:p.y+DIRS[dir][2]*len()});
  const cursor = p => {
    ring.hidden = !p; stick.hidden = grip.hidden = !p || !len();
    if(!p) return;
    const t = end(p);
    Object.assign(ring.style, {left:t.x+'px', top:t.y+'px', width:brush()+'px', height:brush()+'px'});
    Object.assign(grip.style, {left:p.x+'px', top:p.y+'px'});
    Object.assign(stick.style, {left:p.x+'px', top:p.y+'px', width:Math.max(0,len()-brush()/2)+'px', transform:`rotate(${Math.atan2(t.y-p.y, t.x-p.x)}rad)`});
  };
  // Cap kuas bertepi lembut dibuat sekali, lalu ditempel berulang
  const soft = document.createElement('canvas'), tip = document.createElement('canvas');
  soft.width = soft.height = tip.width = tip.height = 128;
  const sc = soft.getContext('2d'), tc = tip.getContext('2d'), fade = sc.createRadialGradient(64,64,0,64,64,64);
  fade.addColorStop(0,'#000'); fade.addColorStop(0.65,'#000'); fade.addColorStop(1,'rgba(0,0,0,0)');
  sc.fillStyle = fade; sc.fillRect(0,0,128,128);
  const dab = p => {
    const size = p.r*2, left = p.x-p.r, top = p.y-p.r;
    if(mode === 'restore'){
      // ambil potongan kecil foto asli saja, lalu bentuk sesuai kuas
      tc.globalCompositeOperation = 'source-over'; tc.clearRect(0,0,128,128);
      tc.setTransform(128/size,0,0,128/size,-left*128/size,-top*128/size); tc.drawImage(src,0,0); tc.setTransform(1,0,0,1,0,0);
      tc.globalCompositeOperation = 'destination-in'; tc.drawImage(soft,0,0);
      x.drawImage(tip,left,top,size,size);
    } else {
      x.globalCompositeOperation = 'destination-out'; x.drawImage(soft,left,top,size,size); x.globalCompositeOperation = 'source-over';
    }
  };
  const two = () => { const [a,b] = [...fingers.values()]; return {x:(a.x+b.x)/2, y:(a.y+b.y)/2, d:Math.hypot(a.x-b.x, a.y-b.y) || 1}; };
  stage.onpointerdown = e => {
    stage.setPointerCapture(e.pointerId);
    const p = local(e); fingers.set(e.pointerId, p);
    if(fingers.size === 2){
      if(last && undo.length && mode !== 'pan') replace(undo.pop()); // batalkan goresan tak sengaja
      last = null; cursor(); pinch = two(); return;
    }
    if(fingers.size > 2) return;
    if(mode === 'pan'){ last = p; return; }
    snapshot(); base = null; d.querySelector('#auto').value = 0; d.querySelector('#pow').textContent = 0;
    last = p; dab(toImage(end(p))); cursor(p);
  };
  stage.onpointermove = e => {
    if(!fingers.has(e.pointerId)) return;
    const p = local(e); fingers.set(e.pointerId, p);
    if(pinch && fingers.size >= 2){
      const now = two(); tx += now.x-pinch.x; ty += now.y-pinch.y; zoomAt(now.d/pinch.d, now.x, now.y); pinch = now; return;
    }
    if(!last) return;
    if(mode === 'pan'){ tx += p.x-last.x; ty += p.y-last.y; show(); }
    else {
      const steps = Math.ceil(Math.hypot(p.x-last.x, p.y-last.y)/(brush()/8)) || 1;
      for(let i = 1; i <= steps; i++) dab(toImage(end({x:last.x+(p.x-last.x)*i/steps, y:last.y+(p.y-last.y)*i/steps})));
      cursor(p);
    }
    last = p;
  };
  stage.onpointerup = stage.onpointercancel = e => { fingers.delete(e.pointerId); pinch = null; last = null; cursor(); };

  const sample = () => cursor({x:stage.clientWidth/2-DIRS[dir][1]*len()/2, y:stage.clientHeight/2-DIRS[dir][2]*len()/2});
  ['#brush','#len'].forEach(q => { const el = d.querySelector(q); el.oninput = sample; el.onchange = () => cursor(); });

  // Slider bersihkan otomatis: selalu dihitung dari gambar sebelum digeser
  let timer;
  d.querySelector('#auto').oninput = e => {
    const v = +e.target.value; d.querySelector('#pow').textContent = v;
    if(!base){ snapshot(); base = document.createElement('canvas'); base.width = work.width; base.height = work.height; base.getContext('2d').drawImage(work,0,0); }
    clearTimeout(timer);
    timer = setTimeout(() => {
      if(!base) return;
      x.clearRect(0,0,work.width,work.height); x.drawImage(base,0,0);
      if(v){ x.globalCompositeOperation = 'destination-in'; x.drawImage(keepMask(base,v),0,0,work.width,work.height); x.globalCompositeOperation = 'source-over'; }
    }, 120);
  };

  return new Promise(done => {
    const close = async save => {
      clearTimeout(draftTimer);
      let out = work;
      // Warna selalu diambil dari foto asli, editan hanya menentukan bagian yang terlihat
      if(save && src){
        out = document.createElement('canvas'); out.width = work.width; out.height = work.height;
        const o = out.getContext('2d'); o.drawImage(src,0,0);
        o.globalCompositeOperation = 'destination-in'; o.drawImage(work,0,0);
      }
      const blob = save ? await png(out) : null; d.remove(); done(blob);
    };
    d.oncancel = e => { e.preventDefault(); close(false); };
    d.onclick = e => {
      const b = e.target.closest('button'); if(!b) return;
      const a = b.dataset.a;
      if(b.dataset.m){ mode = b.dataset.m; d.querySelectorAll('[data-m]').forEach(y => y.classList.toggle('on', y === b)); }
      else if(a === 'in' || a === 'out') zoomAt(a === 'in' ? 1.5 : 1/1.5, stage.clientWidth/2, stage.clientHeight/2);
      else if(a === 'fit') fit();
      else if(a === 'dir'){ dir = (dir+1)%DIRS.length; b.textContent = 'Arah tongkat: '+DIRS[dir][0]; sample(); setTimeout(() => { if(!last) cursor(); }, 900); }
      else if(a === 'undo' || a === 'redo'){ clearTimeout(timer); const [from,to] = a === 'undo' ? [undo,redo] : [redo,undo], s = from.pop(); if(s){ to.push(copyOf(work)); replace(s); } base = null; d.querySelector('#auto').value = 0; d.querySelector('#pow').textContent = 0; }
      else close(a === 'save');
    };
  });
}
