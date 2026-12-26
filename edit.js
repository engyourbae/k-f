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
export async function openEditor(cutBlob, original){
  const work = await canvasOf(cutBlob, 2048), x = work.getContext('2d', {willReadFrequently:true});
  const src = original && await canvasOf(original, 2048);
  const d = document.createElement('dialog'); d.id = 'edit';
  d.innerHTML = `<h3>Rapikan foto</h3><div class="stage"></div>
  <div class="grid3"><button data-m="erase" class="on">Hapus</button><button data-m="restore">Pulihkan</button><button data-m="pan">Geser</button></div>
  <label>Ukuran kuas<input type="range" id="brush" min="8" max="90" value="30"></label>
  <div class="grid2"><button data-a="zoom">Perbesar</button><button data-a="undo">Urungkan</button><button data-a="cancel">Batal</button><button data-a="save" class="main">Simpan</button></div>`;
  work.className = 'cut'; d.querySelector('.stage').append(work); document.body.append(d);
  if(!src) d.querySelector('[data-m=restore]').disabled = true;
  let mode = 'erase', zoom = 1, last, undo = [];
  const at = e => { const r = work.getBoundingClientRect(), k = work.width/r.width; return {x:(e.clientX-r.left)*k, y:(e.clientY-r.top)*k, r:+d.querySelector('#brush').value*k/2}; };
  const dab = p => {
    x.save(); x.beginPath(); x.arc(p.x,p.y,p.r,0,7);
    if(mode === 'restore'){ x.clip(); x.clearRect(0,0,work.width,work.height); x.drawImage(src,0,0,work.width,work.height); }
    else { x.globalCompositeOperation = 'destination-out'; x.shadowColor = '#000'; x.shadowBlur = p.r*0.25; x.fill(); }
    x.restore();
  };
  work.onpointerdown = e => {
    if(mode === 'pan') return;
    work.setPointerCapture(e.pointerId);
    undo.push(x.getImageData(0,0,work.width,work.height)); if(undo.length > 4) undo.shift();
    last = at(e); dab(last);
  };
  work.onpointermove = e => {
    if(!last) return;
    const p = at(e), steps = Math.ceil(Math.hypot(p.x-last.x, p.y-last.y)/(p.r/3)) || 1;
    for(let i = 1; i <= steps; i++) dab({x:last.x+(p.x-last.x)*i/steps, y:last.y+(p.y-last.y)*i/steps, r:p.r});
    last = p;
  };
  work.onpointerup = work.onpointercancel = () => last = null;
  d.showModal();
  return new Promise(done => {
    const close = async save => { const blob = save ? await png(work) : null; d.remove(); done(blob); };
    d.oncancel = e => { e.preventDefault(); close(false); };
    d.onclick = e => {
      const b = e.target.closest('button'); if(!b) return;
      if(b.dataset.m){ mode = b.dataset.m; d.querySelectorAll('[data-m]').forEach(y => y.classList.toggle('on', y === b)); work.style.touchAction = mode === 'pan' ? 'auto' : 'none'; }
      else if(b.dataset.a === 'zoom'){ zoom = zoom >= 4 ? 1 : zoom*2; work.style.width = zoom*100+'%'; b.textContent = zoom >= 4 ? 'Perkecil' : 'Perbesar'; }
      else if(b.dataset.a === 'undo'){ const s = undo.pop(); if(s) x.putImageData(s,0,0); }
      else close(b.dataset.a === 'save');
    };
  });
}
