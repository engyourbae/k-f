// Filter-in: detail (mulus, tajam, jernih) lalu warna
import init, * as rust from '../wasm/kecilin.js';
await init();

export const SLIDERS = [
  ['sharp','Tajam',0,100],['smooth','Mulus',0,100],['clarity','Jernih',0,100],
  ['exposure','Terang',-100,100],['contrast','Kontras',-100,100],['saturation','Warna',-100,100],
  ['temp','Hangat',-100,100],['tint','Rona merah muda',-100,100],['shadows','Bayangan',-100,100],
  ['highlights','Sorotan',-100,100],['fade','Pudar film',0,100],['vignette','Tepi gelap',0,100]
];
export const DETAIL = ['sharp','smooth','clarity'];
export const TEMPLATES = [
  ['HD jernih',{auto:65,saturation:10,contrast:10,shadows:8}],
  ['Asli',{}],
  ['Anti pucat',{auto:100,saturation:18,contrast:8}],
  ['Cerah segar',{exposure:12,saturation:20,shadows:20,temp:4}],
  ['Hangat lembut',{temp:28,contrast:-4,shadows:15,saturation:8,highlights:-15}],
  ['Sejuk bersih',{temp:-22,exposure:8,contrast:10,highlights:-10}],
  ['Tegas',{contrast:28,saturation:28,shadows:-10,vignette:15}],
  ['Film pudar',{fade:35,temp:12,saturation:-15,vignette:20}],
  ['Hitam putih',{saturation:-100,contrast:20}]
];
const KEYS = ['auto','exposure','contrast','saturation','temp','tint','shadows','highlights','fade','vignette'];
const image = (px, w, h) => new ImageData(new Uint8ClampedArray(px.buffer), w, h);
export const detail = ({data, width:w, height:h}, {sharp=0, smooth=0, clarity=0}) => image(rust.detail(data, w, h, sharp, smooth, clarity), w, h);
export const color = ({data, width:w, height:h}, look, power) => image(rust.color(data, w, h, KEYS.map(k => look[k] || 0), power), w, h);
