import {Input,ALL_FORMATS,BlobSource,Output,Mp4OutputFormat,BufferTarget,Conversion} from './vendor/mediabunny.min.mjs';

const $ = id => document.getElementById(id);
const video = $('video');
let file, meta, job, cancelled, outUrl, srcUrl;
const size = b => b >= 1048576 ? (b/1048576).toFixed(2)+' MB' : (b/1024).toFixed(1)+' KB';
const even = n => Math.max(2, Math.round(n/2)*2);
const base = () => file.name.replace(/\.[^.]+$/,'');
const openInput = () => new Input({formats:ALL_FORMATS, source:new BlobSource(file)});

async function load(f){
  if(!f || job) return;
  file = f; meta = null;
  URL.revokeObjectURL(srcUrl); srcUrl = URL.createObjectURL(f);
  video.src = srcUrl;
  $('work').hidden = false; $('result').hidden = true; $('status').textContent = '';
  $('shots').innerHTML = ''; $('all').hidden = true; $('go').disabled = true;
  $('info').textContent = `${f.name} (${size(f.size)}), membaca…`;
  try{
    const input = openInput();
    const v = await input.getPrimaryVideoTrack();
    if(!v) throw new Error('tidak ada gambar video di file ini');
    const [w,h,duration,stats] = await Promise.all([v.getDisplayWidth(), v.getDisplayHeight(), input.computeDuration(), v.computePacketStats(120)]);
    if(f !== file) return;
    meta = {w,h,duration,fps:stats.averagePacketRate || 30};
    $('info').textContent = `${f.name}: ${size(f.size)}, ${w}×${h}, ${duration.toFixed(1)} detik`;
    $('go').disabled = false;
    plan();
  }catch(e){ $('info').textContent = 'Video tidak bisa dibaca: ' + e.message; }
}

function plan(scale = 1){
  if(!meta) return;
  const target = (+$('mb').value || 8) * 1048576;
  const total = target * 8 * 0.95 / meta.duration;
  const audio = $('mute').checked ? 0 : total < 400000 ? 48000 : total < 1200000 ? 96000 : 128000;
  const vbr = Math.max(80000, Math.round((total - audio) * scale));
  const fps = Math.min(30, meta.fps), short = Math.min(meta.w, meta.h);
  const pick = $('res').value;
  let k = 1;
  if(pick === 'auto') k = Math.min(1, Math.max(Math.sqrt(vbr/(0.07*fps)/(meta.w*meta.h)), 360/short));
  else if(+pick) k = Math.min(1, +pick/short);
  const p = {target, vbr, audio, w:even(meta.w*k), h:even(meta.h*k)};
  let msg = `Perkiraan hasil: ${p.w}×${p.h}.`;
  if(target >= file.size) msg += ' Target lebih besar dari file asli, kecilkan angkanya.';
  else if(vbr/(p.w*p.h*fps) < 0.04) msg += ' Target sangat kecil untuk durasi ini, gambar akan terlihat pecah.';
  $('hint').textContent = msg;
  return p;
}

async function encode(p){
  const input = openInput();
  const output = new Output({format:new Mp4OutputFormat({fastStart:'in-memory'}), target:new BufferTarget()});
  const video = {width:p.w, height:p.h, fit:'contain', codec:'avc', bitrate:p.vbr, forceTranscode:true};
  if(meta.fps > 31) video.frameRate = 30;
  job = await Conversion.init({input, output, video, audio: p.audio ? {bitrate:p.audio, forceTranscode:true} : {discard:true}, showWarnings:false});
  const lost = job.discardedTracks.filter(d => d.reason !== 'discarded_by_user');
  if(!job.isValid || lost.some(d => d.track.type === 'video')) throw new Error('browser ini tidak bisa mengolah format video tersebut. Coba Chrome atau Edge terbaru.');
  job.onProgress = x => $('bar').value = x;
  if(cancelled) throw new Error('dibatalkan');
  await job.execute();
  return {blob:new Blob([output.target.buffer], {type:'video/mp4'}), noAudio:lost.some(d => d.track.type === 'audio')};
}

$('go').onclick = async () => {
  if(!('VideoEncoder' in window)) return $('status').textContent = 'Browser ini belum mendukung kompresi. Pakai Chrome, Edge, atau Safari terbaru.';
  cancelled = false; job = true;
  $('go').disabled = true; $('stop').hidden = $('bar').hidden = false; $('result').hidden = true; $('bar').value = 0;
  try{
    $('status').textContent = 'Mengompres… biarkan halaman tetap terbuka.';
    let p = plan(), r = await encode(p);
    if(r.blob.size > p.target*1.03 && !cancelled){
      $('status').textContent = 'Menyesuaikan supaya pas dengan target…';
      p = plan(p.target/r.blob.size*0.95); r = await encode(p);
    }
    URL.revokeObjectURL(outUrl); outUrl = URL.createObjectURL(r.blob);
    $('out').src = $('dl').href = outUrl; $('dl').download = base()+'-kecil.mp4';
    $('before').textContent = size(file.size); $('after').textContent = size(r.blob.size);
    $('result').hidden = false;
    $('status').textContent = (r.blob.size > p.target*1.03 ? 'Selesai, tapi masih di atas target. Turunkan resolusi atau target.' : 'Selesai.') + (r.noAudio ? ' Suara tidak bisa diproses di browser ini.' : '');
  }catch(e){ $('status').textContent = cancelled ? 'Kompresi dibatalkan.' : 'Gagal: ' + e.message; }
  job = null; $('go').disabled = false; $('stop').hidden = $('bar').hidden = true;
};
$('stop').onclick = () => { cancelled = true; job?.cancel?.(); };

const toBlob = (c,type,q) => new Promise(r => c.toBlob(r,type,q));
async function squeeze(limit, type){
  const c = document.createElement('canvas');
  for(let k = 1; ; k *= 0.85){
    c.width = even(video.videoWidth*k); c.height = even(video.videoHeight*k);
    c.getContext('2d').drawImage(video,0,0,c.width,c.height);
    let lo = 0.45, hi = 0.95, best;
    for(let i = 0; i < 6; i++){
      const q = (lo+hi)/2, b = await toBlob(c,type,q);
      if(b.size <= limit){ best = b; lo = q; } else hi = q;
    }
    if(best) return {blob:best, w:c.width, h:c.height};
    if(c.width < 120) return {blob:await toBlob(c,type,0.45), w:c.width, h:c.height};
  }
}

$('snap').onclick = async () => {
  if(!video.videoWidth) return $('sstatus').textContent = 'Frame tidak bisa ditampilkan. Format video ini mungkin tidak didukung browser.';
  video.pause();
  if(video.seeking) await new Promise(r => video.addEventListener('seeked', r, {once:true}));
  $('snap').disabled = true;
  const t = video.currentTime;
  const s = await squeeze((+$('kb').value || 80)*1024, $('fmt').value);
  const ext = s.blob.type === 'image/webp' ? 'webp' : s.blob.type === 'image/png' ? 'png' : 'jpg';
  const a = document.createElement('a'), img = new Image();
  a.href = img.src = URL.createObjectURL(s.blob);
  a.download = `${base()}-${t.toFixed(3)}s.${ext}`;
  img.alt = `Frame pada ${t.toFixed(2)} detik`;
  a.append(img, `${size(s.blob.size)}, ${s.w}×${s.h}. Ketuk untuk unduh`);
  $('shots').prepend(a); $('all').hidden = false; $('snap').disabled = false;
  $('sstatus').textContent = 'Screenshot diambil.';
};
$('all').onclick = async () => { for(const a of $('shots').children){ a.click(); await new Promise(r => setTimeout(r,400)); } };

document.querySelectorAll('[data-step]').forEach(b => b.onclick = () => {
  const fps = meta?.fps || 30;
  video.pause();
  const n = Math.floor(video.currentTime*fps + 0.01) + +b.dataset.step;
  video.currentTime = Math.min(Math.max(0,(n+0.5)/fps), video.duration || 0);
});
document.querySelectorAll('[data-tab]').forEach(b => b.onclick = () => {
  document.querySelectorAll('[data-tab]').forEach(x => x.classList.toggle('on', x === b));
  $('tab-c').hidden = b.dataset.tab !== 'c'; $('tab-s').hidden = b.dataset.tab !== 's';
});
$('chips').onclick = e => { if(e.target.dataset.mb){ $('mb').value = e.target.dataset.mb; plan(); } };
['mb','res','mute'].forEach(i => $(i).oninput = () => plan());
$('file').onchange = e => load(e.target.files[0]);
addEventListener('dragover', e => e.preventDefault());
addEventListener('drop', e => { e.preventDefault(); load(e.dataTransfer.files[0]); });
if('serviceWorker' in navigator) navigator.serviceWorker.register('sw.js');
