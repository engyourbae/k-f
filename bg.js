// Mesin hapus latar. HD: BiRefNet-lite 1024 (WebGPU). Ringan: ISNet (@imgly), jalan di hampir semua HP.
let hd;
async function runHD(file, say){
  const adapter = await navigator.gpu?.requestAdapter();
  if(!adapter || adapter.limits.maxStorageBuffersPerShaderStage < 8) throw new Error('GPU tidak mendukung');
  const T = await import('https://cdn.jsdelivr.net/npm/@huggingface/transformers@4.3.2');
  hd ||= await T.AutoModel.from_pretrained('jiabins0303/birefnet-lite-1024-webgpu', {device:'webgpu', dtype:'fp32', model_file_name:'model_fp16',
    progress_callback:p => { if(p.status === 'progress' && p.file.endsWith('.onnx')) say(`Mengunduh mesin HD ${Math.round(p.progress)}%`); }});
  say('Menghapus latar…');
  const N = 1024, pic = await createImageBitmap(file);
  const c = document.createElement('canvas'); c.width = c.height = N;
  const x = c.getContext('2d', {willReadFrequently:true}); x.drawImage(pic,0,0,N,N);
  const px = x.getImageData(0,0,N,N).data, input = new Float32Array(3*N*N);
  const mean = [0.485,0.456,0.406], std = [0.229,0.224,0.225];
  for(let i = 0; i < N*N; i++) for(let k = 0; k < 3; k++) input[k*N*N+i] = (px[i*4+k]/255 - mean[k])/std[k];
  const out = await hd({input_image:new T.Tensor('float32', input, [1,3,N,N])});
  const logits = (out.output_image || Object.values(out)[0]).data;
  const mask = new ImageData(N,N);
  for(let i = 0; i < N*N; i++) mask.data[i*4+3] = 255/(1+Math.exp(-logits[i]));
  x.putImageData(mask,0,0);
  const o = document.createElement('canvas'); o.width = pic.width; o.height = pic.height;
  const g = o.getContext('2d'); g.drawImage(pic,0,0);
  g.globalCompositeOperation = 'destination-in'; g.drawImage(c,0,0,o.width,o.height);
  return new Promise(r => o.toBlob(r,'image/png'));
}
async function runLight(file, say){
  const {removeBackground} = await import('https://cdn.jsdelivr.net/npm/@imgly/background-removal@1.7.0/+esm');
  return removeBackground(file, {model:'isnet_fp16', output:{format:'image/png'},
    progress:(key,now,total) => say(key.startsWith('fetch') ? `Mengunduh mesin ${Math.round(now/total*100)}%` : 'Menghapus latar…')});
}
export async function removeBg(file, quality, say){
  say('Menyiapkan mesin…');
  if(quality === 'hd'){
    try{ return {blob:await runHD(file, say), engine:'HD'}; }
    catch(e){ console.warn(e); hd = null; say('Mode HD tidak jalan di HP ini, pindah ke mode ringan…'); }
  }
  return {blob:await runLight(file, say), engine:'Ringan'};
}
