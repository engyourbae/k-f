// Perjelas foto: perbesaran biasa atau AI ESRGAN-medium 2x, lalu penajaman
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
  for(const f of ['tf.min.js','medium/esrgan2x.js','upscaler.min.js']) await script('vendor/hd/'+f);
  upscaler ||= new window.Upscaler({model:{...window.ESRGANMedium2x, path:'vendor/hd/medium/model.json'}});
  const url = await upscaler.upscale(canvas, {patchSize:64, padding:4, awaitNextFrame:true, output:'base64', progress:p => progress(p), signal});
  const img = new Image(); img.src = url; await img.decode();
  return draw(img, img.width, img.height);
}
