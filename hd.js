// Perjelas foto: perbesaran biasa atau AI ESRGAN-slim 2x, lalu penajaman
const script = src => new Promise((res,rej) => {
  if(document.querySelector(`script[src="${src}"]`)) return res();
  const s = document.createElement('script'); s.src = src; s.onload = res;
  s.onerror = () => { s.remove(); rej(new Error('gagal memuat mesin')); }; document.head.append(s);
});
export function draw(source, w, h){
  const c = document.createElement('canvas'); c.width = Math.round(w); c.height = Math.round(h);
  const x = c.getContext('2d', {willReadFrequently:true}); x.imageSmoothingQuality = 'high';
  x.fillStyle = '#fff'; x.fillRect(0,0,c.width,c.height); x.drawImage(source,0,0,c.width,c.height);
  return c;
}
let upscaler;
export async function aiUpscale(canvas, progress, signal){
  for(const f of ['tf.min.js','esrgan2x.js','upscaler.min.js']) await script('vendor/hd/'+f);
  upscaler ||= new window.Upscaler({model:{...window.ESRGANSlim2x, path:'vendor/hd/model.json'}});
  const url = await upscaler.upscale(canvas, {patchSize:64, padding:4, awaitNextFrame:true, output:'base64', progress:p => progress(p), signal});
  const img = new Image(); img.src = url; await img.decode();
  return draw(img, img.width, img.height);
}
// Unsharp mask: tambahkan selisih antara gambar dan versi buramnya
export function prepare(base){
  const {width:w, height:h} = base, data = base.getContext('2d').getImageData(0,0,w,h);
  const blur = (src, step) => {
    const out = new Uint8ClampedArray(src);
    for(let i = step; i < src.length-step; i++) out[i] = (src[i-step] + 2*src[i] + src[i+step])/4;
    return out;
  };
  let soft = data.data;
  for(const step of [4, w*4, 4, w*4]) soft = blur(soft, step);
  return {data, soft, w, h};
}
export function sharpen({data, soft, w, h}, amount, target){
  const out = new ImageData(new Uint8ClampedArray(data.data), w, h), k = amount/40;
  for(let i = 0; i < out.data.length; i += 4) for(let j = 0; j < 3; j++){
    const diff = data.data[i+j] - soft[i+j];
    if(Math.abs(diff) > 2) out.data[i+j] = data.data[i+j] + diff*k; // bintik halus tidak ikut ditajamkan
  }
  target.width = w; target.height = h; target.getContext('2d').putImageData(out,0,0);
}
