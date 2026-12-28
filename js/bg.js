// Worker: proses hapus latar jalan di belakang supaya layar tidak macet
const say = text => postMessage({text});
const toCanvas = async file => {
  const pic = await createImageBitmap(file);
  const c = new OffscreenCanvas(pic.width, pic.height);
  c.getContext('2d', {willReadFrequently:true}).drawImage(pic,0,0);
  return c;
};
// Latar polos: hapus warna yang tersambung dari tepi foto. Tanpa unduhan.
async function flat(file){
  const c = await toCanvas(file), {width:w, height:h} = c, x = c.getContext('2d');
  const img = x.getImageData(0,0,w,h), d = img.data, seen = new Uint8Array(w*h), stack = [];
  const corners = [0, w-1, (h-1)*w, w*h-1].map(p => [d[p*4], d[p*4+1], d[p*4+2]]);
  const near = p => corners.some(([r,g,b]) => Math.hypot(d[p*4]-r, d[p*4+1]-g, d[p*4+2]-b) < 42);
  const add = p => { if(!seen[p]){ seen[p] = 1; if(near(p)) stack.push(p); } };
  for(let i = 0; i < w; i++){ add(i); add((h-1)*w+i); }
  for(let j = 0; j < h; j++){ add(j*w); add(j*w+w-1); }
  while(stack.length){
    const p = stack.pop(), i = p % w;
    d[p*4+3] = 0;
    if(i > 0) add(p-1);
    if(i < w-1) add(p+1);
    if(p >= w) add(p-w);
    if(p < w*(h-1)) add(p+w);
  }
  x.putImageData(img,0,0);
  return c.convertToBlob({type:'image/png'});
}
let modnet;
async function person(file){
  const T = await import('https://cdn.jsdelivr.net/npm/@huggingface/transformers@4.3.2');
  modnet ||= await T.pipeline('background-removal', 'Xenova/modnet', {device:'wasm', dtype:'fp32',
    progress_callback:p => { if(p.status === 'progress' && p.file.endsWith('.onnx')) say(`Mengunduh mesin ${Math.round(p.progress)}%`); }});
  say('Menghapus latar…');
  const out = await modnet(await T.RawImage.fromBlob(file));
  return (Array.isArray(out) ? out[0] : out).toBlob('image/png');
}
async function object(file){
  const {removeBackground} = await import('https://cdn.jsdelivr.net/npm/@imgly/background-removal@1.7.0/+esm');
  return removeBackground(file, {model:'isnet_quint8', device:'cpu', output:{format:'image/png'},
    progress:(key,now,total) => say(key.startsWith('fetch') && now < total ? `Mengunduh mesin ${Math.round(now/total*100)}%` : 'Menghapus latar, bisa sampai 1–2 menit…')});
}
onmessage = async ({data}) => {
  try{ postMessage({blob:await ({flat, person, object})[data.mode](data.file)}); }
  catch(e){ postMessage({error:e.message || String(e)}); }
};
