// Filter-in: detail (mulus, tajam, jernih) lalu warna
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
const luma = (d,i) => d[i]*0.299 + d[i+1]*0.587 + d[i+2]*0.114;

function smooth(src, w, h, amount){
  const out = new Uint8ClampedArray(src), limit = 12 + amount*0.6, mix = Math.min(1, amount/50);
  const near = [-1,1,-w,w,-w-1,-w+1,w-1,w+1,-2,2,-2*w,2*w].map(o => o*4);
  for(let y = 2; y < h-2; y++) for(let x = 2; x < w-2; x++){
    const i = (y*w+x)*4; let r = src[i], g = src[i+1], b = src[i+2], total = 1;
    for(const o of near){
      const j = i+o, k = 1 - (Math.abs(src[j]-src[i]) + Math.abs(src[j+1]-src[i+1]) + Math.abs(src[j+2]-src[i+2]))/(limit*3);
      if(k > 0){ r += src[j]*k; g += src[j+1]*k; b += src[j+2]*k; total += k; }
    }
    out[i] = src[i] + (r/total-src[i])*mix; out[i+1] = src[i+1] + (g/total-src[i+1])*mix; out[i+2] = src[i+2] + (b/total-src[i+2])*mix;
  }
  return out;
}
function boxBlur(src, w, h, r){
  const tmp = new Float32Array(w*h), out = new Float32Array(w*h);
  const pass = (from, to, len, lines, step, line) => {
    for(let l = 0; l < lines; l++){
      const at = i => from[l*line + Math.max(0,Math.min(len-1,i))*step];
      let sum = 0; for(let i = -r; i <= r; i++) sum += at(i);
      for(let i = 0; i < len; i++){ to[l*line+i*step] = sum/(2*r+1); sum += at(i+r+1) - at(i-r); }
    }
  };
  pass(src,tmp,w,h,1,w); pass(tmp,out,h,w,w,1);
  return out;
}
export function detail(data, {sharp, smooth:soft, clarity}){
  const {width:w, height:h} = data, d = soft ? smooth(data.data, w, h, soft) : new Uint8ClampedArray(data.data);
  if(sharp || clarity){
    const L = new Float32Array(w*h);
    for(let p = 0; p < w*h; p++) L[p] = luma(d,p*4);
    const small = sharp ? boxBlur(L,w,h,1) : L, mid = sharp ? boxBlur(L,w,h,3) : L, big = clarity ? boxBlur(L,w,h,Math.round(Math.max(w,h)/60)||1) : L;
    for(let y = 1; y < h-1; y++) for(let x = 1; x < w-1; x++){
      const p = y*w+x, l = L[p];
      let diff = l - small[p];
      diff = Math.sign(diff)*Math.max(0, Math.abs(diff)-1.5); // bintik halus dibiarkan
      let next = l + diff*sharp/24 + (small[p]-mid[p])*sharp/110;
      // batasi supaya tidak muncul garis halo di tepi
      const lo = Math.min(l,L[p-1],L[p+1],L[p-w],L[p+w]) - 10, hi = Math.max(l,L[p-1],L[p+1],L[p-w],L[p+w]) + 10;
      next = Math.min(hi, Math.max(lo, next));
      const add = next - l + (l - big[p])*clarity/160, i = p*4;
      d[i] += add; d[i+1] += add; d[i+2] += add;
    }
  }
  return new ImageData(d, w, h);
}
export function color(input, look, power){
  const {width:w, height:h} = input, src = input.data, out = new ImageData(new Uint8ClampedArray(src), w, h), d = out.data;
  const v = k => (look[k] || 0)*power/100;
  const [auto,exp,con,sat,temp,tint,sh,hi,fade,vig] = ['auto','exposure','contrast','saturation','temp','tint','shadows','highlights','fade','vignette'].map(v);
  let low = 0, high = 255;
  if(auto){
    const hist = new Uint32Array(256);
    for(let i = 0; i < src.length; i += 4) hist[luma(src,i)|0]++;
    const cut = w*h*0.006;
    for(let s = 0; low < 255 && (s += hist[low]) < cut; low++);
    for(let s = 0; high > 0 && (s += hist[high]) < cut; high--);
    if(high - low < 40){ low = 0; high = 255; }
  }
  const stretch = 255/(high-low), a = Math.min(1, auto/100), c = 1 + con/150, e = 1 + exp/200, s = Math.max(0, 1 + sat/100);
  for(let y = 0, i = 0; y < h; y++) for(let x = 0; x < w; x++, i += 4){
    let r = src[i], g = src[i+1], b = src[i+2];
    if(a){ r += ((r-low)*stretch-r)*a; g += ((g-low)*stretch-g)*a; b += ((b-low)*stretch-b)*a; }
    const t = Math.min(1, Math.max(0, (r*0.299+g*0.587+b*0.114)/255)), light = sh*0.6*(1-t)*(1-t) + hi*0.6*t*t;
    r = (r*e + light - 128)*c + 128 + temp*0.35; g = (g*e + light - 128)*c + 128 - tint*0.25; b = (b*e + light - 128)*c + 128 - temp*0.35;
    const l = r*0.299+g*0.587+b*0.114;
    r = l+(r-l)*s; g = l+(g-l)*s; b = l+(b-l)*s;
    if(fade){ const k = 1 - fade/350; r = r*k + fade*0.4; g = g*k + fade*0.4; b = b*k + fade*0.4; }
    if(vig){ const dx = x/w-0.5, dy = y/h-0.5, k = 1 - vig/70*(dx*dx+dy*dy); r *= k; g *= k; b *= k; }
    d[i] = r; d[i+1] = g; d[i+2] = b;
  }
  return out;
}
