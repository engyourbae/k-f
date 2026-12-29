// Worker: penyambung ke pustaka mesin. Latar polos dan penghalus tepi ada di rust/src/latar.rs
import init, {hapus_polos} from '../wasm/kecilin.js';
const say = text => postMessage({text});
async function flat(px, w, h){
  await init();
  return hapus_polos(px, w, h);
}
let modnet;
async function person(px, w, h){
  const T = await import('https://cdn.jsdelivr.net/npm/@huggingface/transformers@4.3.2');
  modnet ||= await T.pipeline('background-removal', 'Xenova/modnet', {device:'wasm', dtype:'fp32',
    progress_callback:p => { if(p.status === 'progress' && p.file.endsWith('.onnx')) say(`Mengunduh mesin ${Math.round(p.progress)}%`); }});
  say('Menghapus latar…');
  const out = await modnet(new T.RawImage(new Uint8ClampedArray(px), w, h, 4).rgb());
  return (Array.isArray(out) ? out[0] : out).rgba().data;
}
async function object(px, w, h){
  const {removeBackground} = await import('https://cdn.jsdelivr.net/npm/@imgly/background-removal@1.7.0/+esm');
  // x-rgba8 = piksel mentah, jadi pustaka tidak perlu men-decode gambar
  const out = await removeBackground(new Blob([px], {type:`image/x-rgba8;width=${w};height=${h}`}), {model:'isnet_quint8', device:'cpu', output:{format:'image/x-rgba8'},
    progress:(key,now,total) => say(key.startsWith('fetch') && now < total ? `Mengunduh mesin ${Math.round(now/total*100)}%` : 'Menghapus latar, bisa sampai 1–2 menit…')});
  return new Uint8Array(await out.arrayBuffer());
}
onmessage = async ({data:{mode, pixels, width, height}}) => {
  try{ postMessage({pixels:await ({flat, person, object})[mode](pixels, width, height)}); }
  catch(e){ postMessage({error:e.message || String(e)}); }
};
