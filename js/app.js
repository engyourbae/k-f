import init, {draw, ai_upscale as aiUpscale, konstanta_filter, detail_foto as detail, warna_foto as color, hapus_latar, batal_hapus_latar, lepas_mesin, open_editor as openEditor, galeri, pratinjau, buka_tte} from '../wasm/kecilin.js';
import {Input,ALL_FORMATS,BlobSource,Output,Mp4OutputFormat,BufferTarget,Conversion} from '../vendor/mediabunny.min.mjs';

import {catat} from './riwayat.js';

await init();
const {SLIDERS, DETAIL, TEMPLATES} = konstanta_filter();

const $ = id => document.getElementById(id);
const video = $('video');
// Penyimpanan: data tetap ada setelah halaman di-refresh
const db = new Promise((res,rej) => { const r = indexedDB.open('kecilin',1); r.onupgradeneeded = () => r.result.createObjectStore('kv'); r.onsuccess = () => res(r.result); r.onerror = () => rej(r.error); });
globalThis.drafSimpan = d => store('readwrite', s => d ? s.put(d,'draf-video') : s.delete('draf-video')).catch(e => console.warn('draf', e));
globalThis.drafMuat = () => store('readonly', s => s.get('draf-video')).catch(() => null);
async function store(mode, fn){
  const d = await db;
  return new Promise((res,rej) => { const t = d.transaction('kv',mode), q = fn(t.objectStore('kv')); t.oncomplete = () => res(q.result); t.onerror = t.onabort = () => rej(t.error); });
}
const put = (k,v) => store('readwrite', s => s.put(v,k)).catch(() => ask('Tidak tersimpan', 'Memori perangkat tidak cukup, data ini akan hilang saat di-refresh.'));
const get = k => store('readonly', s => s.get(k)).catch(() => undefined);
const drop = k => store('readwrite', s => s.delete(k)).catch(() => {});
const saveSet = () => { if(meta) put('set', {...cut(), preset, mb:$('mb').value, res:$('res').value, mute:$('mute').checked}); };
function showResult(r){
  URL.revokeObjectURL(outUrl); outUrl = URL.createObjectURL(r.blob);
  $('out').src = $('dl').href = outUrl; $('dl').download = r.name;
  $('before').textContent = size(r.before); $('after').textContent = size(r.blob.size);
  $('result').hidden = false;
}
// Popup buatan sendiri
function ask(title, msg = '', {cancel, img, yes = 'Oke'} = {}){
  const d = $('pop');
  if(d.open) d.close();
  $('popT').textContent = title; $('popM').textContent = msg; $('popYes').textContent = yes;
  $('popIco').setAttribute('href', yes === 'Hapus' ? '#trash' : '#star');
  $('popNo').hidden = !cancel; $('popI').hidden = !img; if(img) $('popI').src = img;
  d.returnValue = ''; d.showModal();
  return new Promise(r => d.addEventListener('close', () => r(d.returnValue === 'yes'), {once:true}));
}
let file, meta, job, cancelled, outUrl, srcUrl, preset = 1, playEnd = null;
const PRESETS = [
  {name:'Ukuran sedang, kualitas tinggi', res:1080, vbr:3500000},
  {name:'Ukuran kecil, kualitas tinggi', res:720, vbr:1800000},
  {name:'Ukuran sedang, kualitas sedang', res:720, vbr:1200000},
  {name:'Ukuran kecil, kualitas kecil', res:480, vbr:500000}
];
const clock = s => { const d = Math.round(s*10); return `${Math.floor(d/600)}:${(d%600/10).toFixed(1).padStart(4,'0')}`; };
const cut = () => ({start:+$('start').value, end:+$('end').value});
const length = () => Math.max(0.1, cut().end - cut().start);
const size = b => b >= 1048576 ? (b/1048576).toFixed(2)+' MB' : (b/1024).toFixed(1)+' KB';
const even = n => Math.max(2, Math.round(n/2)*2);
const base = () => file.name.replace(/\.[^.]+$/,'');
const openInput = () => new Input({formats:ALL_FORMATS, source:new BlobSource(file)});

async function load(f, saved){
  if(!f || job) return;
  if(!saved){ await drop('set'); put('video', f); addVideos([f]); }
  file = f; meta = null; drawVideos();
  URL.revokeObjectURL(srcUrl); srcUrl = URL.createObjectURL(f);
  video.src = srcUrl;
  $('work').hidden = false; $('result').hidden = true; $('status').textContent = '';
  $('go').disabled = true;
  $('info').textContent = `${f.name} (${size(f.size)}), membaca…`;
  try{
    const input = openInput();
    const v = await input.getPrimaryVideoTrack();
    if(!v) throw new Error('tidak ada gambar video di file ini');
    const [w,h,duration,stats] = await Promise.all([v.getDisplayWidth(), v.getDisplayHeight(), input.computeDuration(), v.computePacketStats(120)]);
    if(f !== file) return;
    meta = {w,h,duration,fps:stats.averagePacketRate || 30};
    $('info').textContent = `${f.name}: ${size(f.size)}, ${w}×${h}, ${duration.toFixed(1)} detik`;
    $('start').max = $('end').max = duration;
    $('start').value = 0; $('end').value = duration;
    $('scrub').max = duration;
    if(saved?.set){
      const o = saved.set;
      preset = o.preset; $('mb').value = o.mb; $('res').value = o.res; $('mute').checked = o.mute;
      $('end').value = o.end; $('start').value = o.start;
    }
    $('go').disabled = false;
    refresh();
  }catch(e){ $('info').textContent = 'Video tidak bisa dibaca: ' + e.message; }
}

function plan(scale = 1){
  if(!meta) return;
  const target = (+$('mb').value || 8) * 1048576;
  const total = target * 8 * 0.95 / length();
  const original = file.size * Math.min(1, length()/meta.duration);
  const audio = $('mute').checked ? 0 : total < 400000 ? 48000 : total < 1200000 ? 96000 : 128000;
  const vbr = Math.max(80000, Math.round((total - audio) * scale));
  const fps = Math.min(30, meta.fps), short = Math.min(meta.w, meta.h);
  const pick = $('res').value;
  let k = 1;
  if(pick === 'auto') k = Math.min(1, Math.max(Math.sqrt(vbr/(0.07*fps)/(meta.w*meta.h)), 360/short));
  else if(+pick) k = Math.min(1, +pick/short);
  const p = {target, vbr, audio, w:even(meta.w*k), h:even(meta.h*k)};
  let msg = `Perkiraan hasil: ${p.w}×${p.h}.`;
  if(target >= original) msg += ' Target lebih besar dari bagian aslinya, kecilkan angkanya.';
  else if(vbr/(p.w*p.h*fps) < 0.04) msg += ' Target sangat kecil untuk durasi ini, gambar akan terlihat pecah.';
  if(length() < 2) msg += ' Durasi terpilih sangat pendek. Tekan "Semua" untuk memakai seluruh video.';
  $('hint').textContent = msg;
  syncPick();
  saveSet();
  return p;
}

// Ukuran target (MB) sebuah template untuk durasi terpilih, maksimal 90% dari aslinya
function presetMb(t){
  const want = (t.vbr + 128000) * length() / 8 / 0.95;
  const max = file.size * Math.min(1, length()/meta.duration) * 0.9;
  return Math.max(0.1, Math.min(want, max) / 1048576);
}
function refresh(){
  if(!meta) return;
  const {start,end} = cut();
  $('t0').textContent = clock(start); $('t1').textContent = clock(end);
  $('range').textContent = `Durasi terpilih: ${clock(length())} dari ${clock(meta.duration)}`;
  $('presets').innerHTML = PRESETS.map((t,i) => `<button data-p="${i}" class="${i === preset ? 'on' : ''}" aria-pressed="${i === preset}">${t.name}<small>${t.res}p, ±${presetMb(t).toFixed(1)} MB</small></button>`).join('');
  if(preset !== null){ $('mb').value = presetMb(PRESETS[preset]).toFixed(1); $('res').value = String(PRESETS[preset].res); }
  plan();
}

async function encode(p){
  const input = openInput();
  const output = new Output({format:new Mp4OutputFormat({fastStart:'in-memory'}), target:new BufferTarget()});
  const video = {width:p.w, height:p.h, fit:'contain', codec:'avc', bitrate:p.vbr, forceTranscode:true};
  if(meta.fps > 31) video.frameRate = 30;
  job = await Conversion.init({input, output, video, trim:p.trim, audio: p.audio ? {bitrate:p.audio, forceTranscode:true} : {discard:true}, showWarnings:false});
  const lost = job.discardedTracks.filter(d => d.reason !== 'discarded_by_user');
  if(!job.isValid || lost.some(d => d.track.type === 'video')) throw new Error('browser ini tidak bisa mengolah format video tersebut. Coba Chrome atau Edge terbaru.');
  job.onProgress = x => $('bar').value = x;
  if(cancelled) throw new Error('dibatalkan');
  await job.execute();
  return {blob:new Blob([output.target.buffer], {type:'video/mp4'}), noAudio:lost.some(d => d.track.type === 'audio')};
}

$('go').onclick = async () => {
  if(!('VideoEncoder' in window)) return $('status').textContent = 'Browser ini belum mendukung kompresi. Pakai Chrome, Edge, atau Safari terbaru.';
  if(!meta) return;
  const c = cut();
  const trim = c.start > 0.05 || c.end < meta.duration - 0.05 ? c : undefined;
  cancelled = false; job = true; playEnd = null;
  $('opts').disabled = $('del').disabled = $('clear').disabled = $('file').disabled = true;
  $('go').disabled = true; $('stop').hidden = $('bar').hidden = false; $('result').hidden = true; $('bar').value = 0;
  try{
    $('status').textContent = 'Mengompres… biarkan halaman tetap terbuka.';
    let p = plan(), r = await encode({...p, trim});
    if(r.blob.size > p.target*1.03 && !cancelled){
      $('status').textContent = 'Menyesuaikan supaya pas dengan target…';
      p = plan(p.target/r.blob.size*0.95); r = await encode({...p, trim});
    }
    const done = {blob:r.blob, name:base()+'-kecil.mp4', before:file.size};
    showResult(done); put('result', done); results.unshift(done); put('results', results); drawResults(); catat(done.blob, done.name);
    ask('Video sudah jadi', `${size(file.size)} menjadi ${size(r.blob.size)}`);
    $('status').textContent = (r.blob.size > p.target*1.03 ? 'Selesai, tapi masih di atas target. Turunkan resolusi atau target.' : 'Selesai.') + (r.noAudio ? ' Suara tidak bisa diproses di browser ini.' : '');
  }catch(e){ $('status').textContent = cancelled ? 'Kompresi dibatalkan.' : 'Gagal: ' + e.message; if(!cancelled) ask('Gagal mengompres', e.message); }
  job = null; $('go').disabled = $('opts').disabled = $('del').disabled = $('clear').disabled = $('file').disabled = false; $('stop').hidden = $('bar').hidden = true;
};
$('stop').onclick = () => { cancelled = true; job?.cancel?.(); };

const toBlob = (c,type,q) => new Promise(r => c.toBlob(r,type,q));
async function squeeze(limit, type){
  const c = document.createElement('canvas');
  for(let k = 1; ; k *= 0.85){
    c.width = even(video.videoWidth*k); c.height = even(video.videoHeight*k);
    c.getContext('2d').drawImage(video,0,0,c.width,c.height);
    let best, smallest;
    if(type === 'image/png'){
      // PNG tidak punya pengaturan kualitas, jadi hanya resolusinya yang diturunkan
      smallest = await toBlob(c,type);
      if(smallest.size <= limit) best = smallest;
    } else {
      let lo = 0.45, hi = 0.95;
      for(let i = 0; i < 6; i++){
        const q = (lo+hi)/2, b = await toBlob(c,type,q);
        if(b.size <= limit){ best = b; lo = q; } else hi = q;
      }
    }
    if(best) return {blob:best, w:c.width, h:c.height};
    if(c.width < 120) return {blob:smallest || await toBlob(c,type,0.45), w:c.width, h:c.height};
  }
}

$('snap').onclick = async () => {
  if(!video.videoWidth) return $('sstatus').textContent = 'Frame tidak bisa ditampilkan. Format video ini mungkin tidak didukung browser.';
  video.pause();
  if(video.seeking) await new Promise(r => video.addEventListener('seeked', r, {once:true}));
  $('snap').disabled = true;
  const t = video.currentTime, type = $('fmt').value;
  const s = await squeeze((+$('kb').value || 80)*1024, type);
  const name = `screenshot-${t.toFixed(3).replace('.','-')}s.${type === 'image/png' ? 'png' : 'jpg'}`;
  const image = new File([s.blob], name, {type});
  catat(image, name);
  select(addShot(image, `${name}, ${size(image.size)}, ${s.w}×${s.h}`));
  $('snap').disabled = false;
  $('sstatus').textContent = image.size > (+$('kb').value || 80)*1024 ? 'Diambil, tapi masih di atas batas KB.' : 'Screenshot diambil.';
};
// Galeri
let current;
const shots = () => [...$('shots').children];
function select(box){
  current = box;
  const list = shots(), n = list.indexOf(box);
  list.forEach(x => x.classList.toggle('sel', x === box));
  $('gallery').hidden = !list.length;
  if(!box) return;
  $('count').textContent = `${n+1} / ${list.length}`; $('meta').textContent = box.info;
  $('prev').disabled = $('mleft').disabled = n === 0;
  $('next').disabled = $('mright').disabled = n === list.length-1;
  $('gscroll').max = list.length-1; $('gscroll').value = n;
  $('send').hidden = !navigator.canShare?.({files:[box.file]});
  $('shots').scrollTo({left: box.offsetLeft - ($('shots').clientWidth - box.clientWidth)/2, behavior:'smooth'});
}
new MutationObserver(() => {
  if(!shots().length){ select(); drop('shots'); }
  else put('shots', shots().map(x => ({file:x.file, info:x.info})));
}).observe($('shots'), {childList:true});
const go = step => { const x = shots()[shots().indexOf(current)+step]; if(x) select(x); };
const move = step => {
  const x = shots()[shots().indexOf(current)+step];
  if(x){ step < 0 ? x.before(current) : x.after(current); select(current); }
};
const save = box => { const a = document.createElement('a'); a.href = box.url; a.download = box.file.name; a.click(); };
$('prev').onclick = () => go(-1); $('next').onclick = () => go(1);
$('mleft').onclick = () => move(-1); $('mright').onclick = () => move(1);
$('shots').onkeydown = e => { const d = e.key === 'ArrowLeft' ? -1 : e.key === 'ArrowRight' ? 1 : 0; if(d){ e.preventDefault(); e.shiftKey ? move(d) : go(d); } };
$('save').onclick = () => save(current);
$('send').onclick = () => navigator.share({files:[current.file]}).catch(() => {});
$('view').onclick = () => ask('Pratinjau', current.info, {img:current.url, yes:'Tutup'});
async function delShot(box){
  if(!await ask('Hapus foto ini?', box.info, {cancel:true, img:box.url, yes:'Hapus'})) return;
  const next = box.nextElementSibling || box.previousElementSibling;
  URL.revokeObjectURL(box.url); box.remove(); select(next);
}
$('drop1').onclick = () => delShot(current);
const dropPicked = document.createElement('button'), dropShots = document.createElement('button');
dropPicked.type = dropShots.type = 'button'; dropPicked.className = dropShots.className = 'wide red';
dropShots.textContent = 'Hapus semua foto'; $('all').after(dropPicked, dropShots);
const picked = () => shots().filter(x => x.querySelector('.pilih').checked);
function countShots(){ const n = picked().length; dropPicked.textContent = `Hapus dipilih (${n})`; dropPicked.disabled = !n; }
async function removeShots(list){
  if(!list.length || !await ask('Hapus foto?', `${list.length} foto akan dihapus.`, {cancel:true, yes:'Hapus'})) return;
  list.forEach(x => { URL.revokeObjectURL(x.url); x.remove(); });
  select(shots()[0]); countShots();
}
dropPicked.onclick = () => removeShots(picked()); dropShots.onclick = () => removeShots(shots()); countShots();
$('all').onclick = async () => { for(const x of shots()){ save(x); await new Promise(r => setTimeout(r,400)); } };

document.querySelectorAll('[data-step]').forEach(b => b.onclick = () => {
  const fps = meta?.fps || 30;
  video.pause();
  const n = Math.floor(video.currentTime*fps + 0.01) + +b.dataset.step;
  video.currentTime = Math.min(Math.max(0,(n+0.5)/fps), video.duration || 0);
});
document.querySelectorAll('[data-tab]').forEach(b => b.onclick = () => {
  const t = b.dataset.tab;
  document.querySelectorAll('[data-tab]').forEach(x => x.classList.toggle('on', x === b));
  const photo = t === 'b' || t === 'h' || t === 'a';
  openTab(t);
  document.body.classList.toggle('bg', photo);
  if(photo) video.pause(); else { $('tab-c').hidden = t !== 'c'; $('tab-s').hidden = t !== 's'; }
  $('tab-b').hidden = t !== 'b'; $('tab-h').hidden = t !== 'h'; $('tab-a').hidden = t !== 'a'; $('mix').hidden = true;
  scrollTo(0,0);
});
$('chips').onclick = e => { if(e.target.dataset.mb){ preset = null; $('mb').value = e.target.dataset.mb; refresh(); } };
['mb','res'].forEach(i => $(i).oninput = () => { preset = null; document.querySelectorAll('#presets button').forEach(b => { b.classList.remove('on'); b.setAttribute('aria-pressed','false'); }); plan(); });
$('mute').oninput = () => plan();
$('presets').onclick = e => { const b = e.target.closest('[data-p]'); if(b){ preset = +b.dataset.p; refresh(); } };

// Potong durasi
function setCut(which, value, seek = true){
  if(!meta) return;
  const gap = Math.min(0.5, meta.duration);
  let {start,end} = cut();
  if(which === 'start'){ start = Math.min(value, meta.duration - gap); end = Math.max(end, start + gap); }
  else { end = Math.max(value, gap); start = Math.min(start, end - gap); }
  $('end').value = end; $('start').value = start;
  playEnd = null;
  if(seek){ video.pause(); video.currentTime = which === 'start' ? start : end; }
  refresh();
}
$('start').oninput = e => setCut('start', +e.target.value);
$('end').oninput = e => setCut('end', +e.target.value);
$('setStart').onclick = () => setCut('start', video.currentTime, false);
$('setEnd').onclick = () => setCut('end', video.currentTime, false);
$('lens').onclick = e => {
  if(!meta || !e.target.dataset.len) return;
  const len = +e.target.dataset.len;
  const start = len ? Math.min(cut().start, Math.max(0, meta.duration - len)) : 0;
  $('end').value = len ? Math.min(meta.duration, start + len) : meta.duration;
  $('start').value = start; video.currentTime = start; refresh();
};
$('play').onclick = () => { playEnd = cut().end; video.currentTime = cut().start; video.play(); };
video.ontimeupdate = () => { if(playEnd !== null && video.currentTime >= playEnd){ video.pause(); playEnd = null; } };

// Hapus video yang sedang dibuka, atau semua data
$('del').onclick = async () => {
  if(job || !await ask('Hapus video ini?', 'Video lain, hasil, dan screenshot tetap ada.', {cancel:true, yes:'Hapus'})) return;
  removeVideos(videos.filter(v => same(v, file)));
};
$('clear').onclick = async () => {
  if(job || !await ask('Hapus semua?', 'Semua video, hasil kompres, dan foto dihapus.', {cancel:true, yes:'Hapus'})) return;
  videos = []; results = []; drawVideos(); drawResults(); drop('videos'); drop('results');
  [video, $('out')].forEach(v => { v.pause(); v.removeAttribute('src'); v.load(); });
  [...$('shots').children].forEach(x => URL.revokeObjectURL(x.url));
  URL.revokeObjectURL(srcUrl); URL.revokeObjectURL(outUrl);
  file = meta = null; playEnd = null; $('file').value = '';
  $('dl').removeAttribute('href');
  $('shots').innerHTML = ''; $('status').textContent = $('sstatus').textContent = '';
  $('work').hidden = true; $('result').hidden = true;
  $('info').textContent = 'atau seret ke sini';
  preset = 1; $('mute').checked = false;
  { Object.keys(localStorage).filter(k => k === 'tool' || k.startsWith('text:')).forEach(k => localStorage.removeItem(k)); clearTimeout(keepTimer); keepTimer = hdId = null; hdItems = []; hdBase = hdOrig = null; $('hdlist').replaceChildren(); $('hdview').hidden = $('mix').hidden = true; $('hdstatus').textContent = ''; photos = []; drawPhotos(); $('bgstatus').textContent = ''; await store('readwrite', s => { const q = s.getAllKeys(); q.onsuccess = () => q.result.filter(k => k !== 'draf-video').forEach(k => s.delete(k)); return q; }).catch(() => {}); }
};
$('file').multiple = true;
$('file').onchange = e => { const list = [...e.target.files]; e.target.value = ''; if(list.length && !job){ addVideos(list); load(list[0]); } };

// Panah untuk menyembunyikan atau menampilkan isi kartu
function lipat(card, key, label){
  const b = document.createElement('button'); b.type = 'button'; b.className = 'wide lipatan';
  const set = tutup => {
    card.classList.toggle('lipat', tutup); b.innerHTML = tutup ? '<svg viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M9 6l6 6-6 6"/></svg>' : '<svg viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M6 9l6 6 6-6"/></svg>'; b.append(` ${label}`); b.setAttribute('aria-expanded', !tutup);
    if(tutup) card.querySelector('video')?.pause();
  };
  b.onclick = () => { const tutup = !card.classList.contains('lipat'); localStorage.setItem('lipat:'+key, tutup ? '1' : '0'); set(tutup); };
  card.prepend(b); set(localStorage.getItem('lipat:'+key) === '1');
}
lipat(video.parentElement, 'video', 'Pratinjau video');
lipat($('gallery'), 'shots', 'Galeri foto');

// Daftar video dan hasil: unggahan baru tidak menimpa yang lama
let videos = [], results = [];
const vlist = document.createElement('div'), rlist = document.createElement('div');
vlist.id = 'vlist'; rlist.id = 'rlist'; $('drop').after(vlist); $('result').after(rlist);
const see = (blob, name) => pratinjau(blob, name, url => import(url));
const same = (a, b) => a && b && a.name === b.name && a.size === b.size && a.lastModified === b.lastModified;
function addVideos(list){
  const baru = list.filter(f => !videos.some(v => same(v, f)));
  if(baru.length){ videos.push(...baru); put('videos', videos); }
  drawVideos();
}
function drawVideos(){
  galeri(vlist, videos, {judul:'Video diunggah', aktif:videos.find(v => same(v, file)), buka:f => load(f), hapus:removeVideos});
}
function removeVideos(list){
  if(job) return;
  videos = videos.filter(v => !list.includes(v)); put('videos', videos);
  if(!list.some(v => same(v, file))) return drawVideos();
  closeVideo();
  if(videos.length) load(videos[videos.length-1]); else drawVideos();
}
function closeVideo(){
  video.pause(); video.removeAttribute('src'); video.load(); URL.revokeObjectURL(srcUrl);
  file = meta = null; playEnd = null; $('file').value = '';
  $('work').hidden = true; $('status').textContent = $('sstatus').textContent = '';
  $('info').textContent = 'atau seret ke sini';
  drop('video'); drop('set');
}
function drawResults(){
  galeri(rlist, results, {judul:'Hasil kompres', buka:r => { showResult(r); put('result', r); $('result').scrollIntoView({behavior:'smooth'}); },
    hapus:list => { results = results.filter(r => !list.includes(r)); put('results', results); drawResults(); }});
}
Promise.all([get('videos'), get('results'), get('video'), get('result')]).then(([v, r, f, one]) => {
  videos = [...(v || []), ...videos];
  if(f && !videos.some(x => same(x, f))) videos.push(f);
  results = r || (one ? [one] : []);
  drawVideos(); drawResults();
});
addEventListener('dragover', e => e.preventDefault());
addEventListener('drop', e => { e.preventDefault(); if(document.body.classList.contains('bg')) ($('tab-h').hidden ? cutOut : enhance)(e.dataTransfer.files[0]); else load(e.dataTransfer.files[0]); });
if('serviceWorker' in navigator) navigator.serviceWorker.register('sw.js');

function addShot(file, info){
  const box = document.createElement('figure'), img = new Image();
  box.file = file; box.info = info; box.url = img.src = URL.createObjectURL(file);
  img.alt = info;
  const del = iconButton('x', '', e => { e.stopPropagation(); delShot(box); });
  del.className = 'x'; del.setAttribute('aria-label','Hapus foto ini');
  const tick = document.createElement('input'); tick.type = 'checkbox'; tick.className = 'pilih'; tick.setAttribute('aria-label','Pilih foto');
  tick.onclick = e => e.stopPropagation(); tick.onchange = countShots;
  box.append(img, tick, del); box.onclick = () => select(box);
  $('shots').append(box); return box;
}
$('gscroll').oninput = e => select(shots()[+e.target.value]);
$('scrub').oninput = e => { video.pause(); video.currentTime = +e.target.value; $('now').textContent = clock(+e.target.value); };
['timeupdate','seeked'].forEach(n => video.addEventListener(n, () => { $('scrub').value = video.currentTime; $('now').textContent = clock(video.currentTime); }));
$('delres').onclick = async () => {
  if(!await ask('Hapus hasil kompres?', '', {cancel:true, yes:'Hapus'})) return;
  const shown = await get('result');
  results = results.filter(r => !(r.name === shown?.name && r.blob.size === shown.blob.size)); put('results', results); drawResults();
  $('out').removeAttribute('src'); $('out').load(); $('dl').removeAttribute('href');
  URL.revokeObjectURL(outUrl); $('result').hidden = true; $('status').textContent = ''; drop('result');
};
function paint(theme){
  document.documentElement.dataset.theme = theme;
  document.querySelector('meta[name=theme-color]').content = theme === 'dark' ? '#1e201e' : '#fbfaf6';
  try{ localStorage.setItem('theme', theme); }catch{}
}
paint(document.documentElement.dataset.theme || 'light');
$('theme').onclick = () => paint(document.documentElement.dataset.theme === 'dark' ? 'light' : 'dark');

// Tombol berikon
function iconButton(icon, text, onclick){
  const b = document.createElement('button'); b.type = 'button';
  b.innerHTML = `<svg class="i"><use href="#${icon}"/></svg>`;
  b.append(text); b.onclick = onclick; return b;
}
// Popup pilihan sendiri pengganti dropdown bawaan
function syncPick(){ document.querySelectorAll('select').forEach(x => { const t = x.nextElementSibling?.querySelector('span'); if(t) t.textContent = x.selectedOptions[0]?.text || ''; }); }
function pakaiPopup(sel, baru){
  if(sel.dataset.popup) return; sel.dataset.popup = 1;
  const b = document.createElement('button'); b.type = 'button'; b.className = 'wide';
  b.innerHTML = '<span></span><svg class="i"><use href="#r"/></svg>';
  sel.hidden = true; sel.after(b);
  b.onclick = e => {
    e.preventDefault();
    $('pickList').replaceChildren(...[...sel.options].map(o => {
      const item = iconButton(o.selected ? 'star' : 'r', o.text, () => { $('pick').close(); sel.value = o.value; sel.dispatchEvent(new Event('input')); if(baru) sel.dispatchEvent(new Event('change')); syncPick(); });
      item.className = o.selected ? 'wide on' : 'wide'; return item;
    }));
    $('pick').showModal();
  };
}
document.querySelectorAll('select').forEach(x => pakaiPopup(x));
syncPick();
new MutationObserver(() => { const b = document.querySelectorAll('select:not([data-popup])'); if(b.length){ b.forEach(x => pakaiPopup(x, true)); syncPick(); } }).observe(document.body, {childList:true, subtree:true});
import('./popup.js').then(m => $('pick').prepend(m.icon('grid')));
$('pick').onclick = e => { if(e.target === $('pick')) $('pick').close(); };

// Hapus latar foto
let photos = [], busy = false;
const savePhotos = () => photos.length ? put('bg', photos) : drop('bg');
function drawPhotos(){
  galeri($('bglist'), photos, {judul:'Hasil tanpa latar', besar:true, buka:f => see(f, f.name), aksi:f => ['Rapikan', fixPhoto],
    hapus:list => { list.forEach(f => { drop('orig:'+f.lastModified); drop('draft:'+f.lastModified); }); photos = photos.filter(x => !list.includes(x)); savePhotos(); drawPhotos(); }});
}
async function fixPhoto(file){
  const key = 'draft:'+file.lastModified;
  const blob = await openEditor(await get(key) || file, await get('orig:'+file.lastModified), b => put(key, b));
  await drop(key);
  if(!blob) return;
  photos = photos.map(x => x === file ? new File([blob], file.name, {type:'image/png', lastModified:file.lastModified}) : x);
  savePhotos(); drawPhotos();
}

$('bgstop').onclick = () => batal_hapus_latar();
// Buang mesin HD lama (±110 MB) dari penyimpanan
globalThis.caches?.open('transformers-cache').then(async c => { for(const k of await c.keys()) if(k.url.includes('birefnet')) c.delete(k); }).catch(() => {});
async function cutOut(file){
  if(!file || busy) return;
  busy = true; $('bgfile').disabled = $('clear').disabled = true;
  $('bgstop').hidden = false; $('bgstatus').textContent = 'Menyiapkan…';
  try{
    const blob = await hapus_latar(file, $('engine').value, t => $('bgstatus').textContent = t), id = Date.now();
    photos.unshift(new File([blob], file.name.replace(/\.[^.]+$/,'')+'-tanpa-bg.png', {type:'image/png', lastModified:id}));
    put('orig:'+id, file); catat(photos[0], photos[0].name);
    savePhotos(); drawPhotos();
    $('bgstatus').textContent = 'Selesai.';
  }catch(e){ $('bgstatus').textContent = ''; if(e.message !== 'dibatalkan') ask('Gagal menghapus latar', `Cek internet, atau pilih mesin yang lebih ringan. (${e.message})`); }
  busy = false; $('bgstop').hidden = true; $('bgfile').disabled = $('clear').disabled = false;
}
$('bgfile').onchange = e => { cutOut(e.target.files[0]); e.target.value = ''; };
$('tobg').onclick = () => { const f = current.file; document.querySelector('[data-tab=b]').click(); cutOut(f); };
get('bg').then(list => { if(list){ photos = list; drawPhotos(); } });

// Perjelas foto
let hdItems = [], hdBase, hdSmall, hdCache, hdOrig, hdName, hdBusy = false, hdAbort;
const START = {sharp:65, smooth:35, clarity:30, ...TEMPLATES[0][1]};
let look = {...START}, chosen = TEMPLATES[0][0];
// Hasil detail disimpan supaya geser warna tetap ringan
function render(canvas, base){
  const key = DETAIL.map(k => look[k]||0).join();
  if(!hdCache || hdCache.base !== base || hdCache.key !== key)
    hdCache = {base, key, data:detail(base.getContext('2d').getImageData(0,0,base.width,base.height), {sharp:0,smooth:0,clarity:0,...look})};
  canvas.width = base.width; canvas.height = base.height;
  canvas.getContext('2d').putImageData(color(hdCache.data, look, +$('power').value),0,0);
}
const hdShow = () => { if(hdSmall) render($('hdcanvas'), hdSmall); };
let hdTimer;
// Riwayat: hasil tersimpan otomatis dan hanya hilang kalau dihapus
let hdId = null, keepTimer;
const autoKeep = () => { clearTimeout(keepTimer); if(hdId !== null) keepTimer = setTimeout(keep, 2500); };
async function keep(){
  clearTimeout(keepTimer); keepTimer = null;
  const id = hdId, name = hdName;
  if(!hdBase || id === null) return;
  const full = document.createElement('canvas'); render(full, hdBase); hdCache = null;
  const blob = await new Promise(r => full.toBlob(r,'image/jpeg',0.95));
  if(hdDeleted.has(id)) return;
  const file = new File([blob], `${name}-hd.jpg`, {type:'image/jpeg', lastModified:id});
  const at = hdItems.findIndex(x => x.lastModified === id);
  if(at < 0) hdItems.unshift(file); else hdItems[at] = file;
  await put('hd', hdItems); drawHd(); catat(file, file.name, 'hd'+id);
}
const hdDeleted = new Set();
const later = () => { clearTimeout(hdTimer); hdTimer = setTimeout(hdShow, 150); autoKeep(); };
function paintLook(){
  $('looks').querySelectorAll('button').forEach(b => b.classList.toggle('on', b.textContent === chosen));
  SLIDERS.forEach(([k]) => { $('m-'+k).value = look[k]||0; $('o-'+k).textContent = look[k]||0; });
  $('hdpow').textContent = $('power').value+'%';
}
$('looks').replaceChildren(...TEMPLATES.map(([name, set]) => {
  const b = document.createElement('button'); b.type = 'button'; b.textContent = name;
  b.onclick = () => {
    // template hanya mengganti warna, pengaturan mulus dan tajam tetap
    look = {...Object.fromEntries(DETAIL.map(k => [k, look[k]||0])), ...set};
    chosen = name; $('power').value = 100; paintLook(); hdShow(); autoKeep();
  };
  return b;
}));
$('mixer').innerHTML = SLIDERS.map(([k,name,min,max]) => `<label>${name} <output id="o-${k}"></output><input type="range" id="m-${k}" min="${min}" max="${max}"></label>`).join('');
SLIDERS.forEach(([k]) => $('m-'+k).oninput = e => { look[k] = +e.target.value; $('o-'+k).textContent = e.target.value; later(); });
$('power').oninput = () => { $('hdpow').textContent = $('power').value+'%'; later(); };
$('lookreset').onclick = () => { look = {...START}; chosen = TEMPLATES[0][0]; $('power').value = 100; paintLook(); hdShow(); autoKeep(); };
paintLook();
async function enhance(file){
  if(!file || hdBusy) return;
  hdBusy = true; hdAbort = new AbortController(); $('hdfile').disabled = $('clear').disabled = true;
  if(keepTimer) await keep(); // simpan perubahan foto sebelumnya dulu
  hdId = null;
  const mode = $('hdmode').value, ai = mode === 'ai';
  $('hdview').hidden = $('mix').hidden = true; $('hdstop').hidden = !ai; $('hdstatus').textContent = 'Memproses…';
  try{
    const pic = await createImageBitmap(file), long = Math.max(pic.width, pic.height);
    let base;
    if(ai){
      const k = Math.min(1, 1024/long), small = draw(pic, pic.width*k, pic.height*k), sx = small.getContext('2d');
      // bersihkan bintik dulu supaya tidak ikut dipertajam AI
      sx.putImageData(detail(sx.getImageData(0,0,small.width,small.height), {smooth:30}),0,0);
      base = await aiUpscale(small, p => $('hdstatus').textContent = `AI bekerja ${Math.round(p*100)}%`, hdAbort.signal);
    } else {
      const k = Math.min(mode === 'none' ? 1 : 2, 2560/long); base = draw(pic, pic.width*k, pic.height*k);
    }
    hdOrig = draw(pic, base.width, base.height); pic.close();
    hdBase = base; const k = Math.min(1, 1400/Math.max(base.width, base.height)); hdSmall = draw(base, base.width*k, base.height*k); hdName = file.name.replace(/\.[^.]+$/,'');
    hdShow(); $('hdview').hidden = false;
    hdId = Date.now(); await keep(); await saveSession();
    $('hdstatus').textContent = `Selesai: ${base.width}×${base.height}. Sudah masuk riwayat di bawah.`;
  }catch(e){
    $('hdstatus').textContent = hdAbort.signal.aborted ? 'Dibatalkan.' : '';
    if(!hdAbort.signal.aborted) ask('Gagal memperjelas', `Coba mesin Cepat. (${e.message})`);
  }
  hdBusy = false; $('hdstop').hidden = true; $('hdfile').disabled = $('clear').disabled = false;
}
function drawHd(){
  galeri($('hdlist'), hdItems, {judul:'Hasil tersimpan', besar:true, buka:f => see(f, f.name), hapus:list => {
    list.forEach(f => { hdDeleted.add(f.lastModified); if(hdId === f.lastModified){ hdId = null; clearTimeout(keepTimer); keepTimer = null; } });
    hdItems = hdItems.filter(x => !list.includes(x)); put('hd', hdItems); drawHd();
  }});
}
$('hdfile').onchange = e => { enhance(e.target.files[0]); e.target.value = ''; };
$('hdstop').onclick = () => hdAbort?.abort();
// Tahan foto untuk melihat aslinya
let holdTimer, holding = false;
$('hdcanvas').onpointerdown = () => { holdTimer = setTimeout(() => { if(hdOrig){ holding = true; const c = $('hdcanvas'); c.getContext('2d').drawImage(hdOrig,0,0,c.width,c.height); } }, 250); };
['pointerup','pointerleave','pointercancel'].forEach(n => $('hdcanvas').addEventListener(n, () => { clearTimeout(holdTimer); if(holding){ holding = false; hdShow(); } }));

// Panel racik melayang dengan golongan fitur
const CATS = {Template:[], Detail:['sharp','smooth','clarity'], Cahaya:['exposure','contrast','shadows','highlights'], Warna:['saturation','temp','tint'], Efek:['fade','vignette']};
function openCat(name){
  $('cats').querySelectorAll('button').forEach(b => b.classList.toggle('on', b.textContent === name));
  $('looks').hidden = name !== 'Template';
  SLIDERS.forEach(([k]) => $('m-'+k).parentElement.hidden = !CATS[name].includes(k));
  $('mixbody').scrollTop = 0;
}
$('cats').replaceChildren(...Object.keys(CATS).map(name => { const b = document.createElement('button'); b.type = 'button'; b.textContent = name; b.onclick = () => openCat(name); return b; }));
openCat('Template');
function place(x, y){
  const m = $('mix');
  m.style.left = Math.min(innerWidth-m.offsetWidth, Math.max(0,x))+'px';
  m.style.top = Math.min(innerHeight-60, Math.max(0,y))+'px';
}
$('mixopen').onclick = () => {
  $('mix').hidden = false;
  $('hdcanvas').scrollIntoView({block:'start', behavior:'smooth'});
  place((innerWidth-$('mix').offsetWidth)/2, innerHeight-$('mix').offsetHeight-90);
};
$('mixclose').onclick = () => $('mix').hidden = true;
let grab;
$('mixbar').onpointerdown = e => {
  if(e.target.closest('button')) return;
  const r = $('mix').getBoundingClientRect(); grab = {x:e.clientX-r.left, y:e.clientY-r.top};
  $('mixbar').setPointerCapture(e.pointerId);
};
$('mixbar').onpointermove = e => { if(grab) place(e.clientX-grab.x, e.clientY-grab.y); };
$('mixbar').onpointerup = $('mixbar').onpointercancel = () => grab = null;
// Tombol dan judul tidak bisa diblok atau disalin saat ditahan
addEventListener('contextmenu', e => { if(!e.target.closest('input, textarea, pre')) e.preventDefault(); });

$('hdkeep').onclick = async () => {
  if(!hdBase) return;
  if(hdId === null) hdId = Date.now();
  $('hdstatus').textContent = 'Menyimpan…';
  await new Promise(r => setTimeout(r,50));
  await keep(); $('hdstatus').textContent = 'Tersimpan di riwayat.';
};
get('hd').then(list => { if(list){ hdItems = list; drawHd(); } });

// Hanya layar yang dibuka yang aktif; yang lain dihentikan
let tools;
async function openTab(t){
  localStorage.setItem('tab', t);
  document.querySelector('main').classList.add('loading'); setTimeout(() => document.querySelector('main').classList.remove('loading'), 250);
  [video, $('out')].forEach(v => v.pause());
  if(t !== 'b' && !busy) lepas_mesin();
  if(t !== 'a') tools?.closeTool();
  else if(!tools){ $('toolbox').innerHTML = '<div class="card skel"><i></i><i></i><i></i></div>'; tools = await import('./alat.js').catch(() => null); }
}
$('clear').addEventListener('click', () => { localStorage.removeItem('tool'); tools?.closeTool(); });
// Kembali ke layar terakhir setelah refresh
setTimeout(() => document.querySelector(`[data-tab="${localStorage.getItem('tab')}"]`)?.click());

// Urungkan: keadaan dicatat tepat sebelum kontrol disentuh
function history(area, read, write){
  const back = [], forward = [];
  let mark;
  const now = () => JSON.stringify(read());
  // perubahan baru setelah urungkan menghapus daftar ulangi
  const fresh = () => { if(now() !== mark) forward.length = 0; };
  const push = e => { if(e.target.closest('[data-undo], #mixbar, #cats')) return; fresh(); const state = now(); if(back.at(-1) !== state) back.push(state); if(back.length > 30) back.shift(); };
  area.addEventListener('pointerdown', push, true); area.addEventListener('keydown', push, true);
  const move = (from, to) => { const current = now(); let next = from.pop(); while(next && next === current) next = from.pop(); if(!next) return; to.push(current); write(JSON.parse(next)); mark = now(); };
  const row = document.createElement('div'); row.className = 'grid2'; row.dataset.undo = '';
  row.append(iconButton('l', 'Urungkan', () => { fresh(); move(back, forward); }), iconButton('r', 'Ulangi', () => { fresh(); move(forward, back); }));
  return row;
}
$('opts').prepend(history($('opts'), () => ({...cut(), preset, mb:$('mb').value, res:$('res').value, mute:$('mute').checked}), o => {
  preset = o.preset; $('mb').value = o.mb; $('res').value = o.res; $('mute').checked = o.mute; $('end').value = o.end; $('start').value = o.start; refresh();
}));
const lookState = () => ({look, chosen, power:$('power').value});
const setLook = o => { look = o.look; chosen = o.chosen; $('power').value = o.power; paintLook(); hdShow(); autoKeep(); };
$('mix').append(history($('mix'), lookState, setLook));
['click','input'].forEach(n => $('mix').addEventListener(n, () => setTimeout(() => put('hdlook', lookState()))));
// Sesi Filter-in yang sedang dibuka ikut disimpan
const closeHd = iconButton('x', 'Batal (tutup foto ini)', () => { hdBase = hdOrig = null; hdId = null; clearTimeout(keepTimer); keepTimer = null; $('hdview').hidden = $('mix').hidden = true; $('hdstatus').textContent = 'Ditutup. Hasil di riwayat tetap ada.'; drop('hdsession'); });
closeHd.className = 'wide'; $('hdview').append(closeHd);
const blobOf = c => new Promise(r => c.toBlob(r,'image/png'));
async function saveSession(){ if(hdBase) await put('hdsession', {base:await blobOf(hdBase), orig:await blobOf(hdOrig), name:hdName, id:hdId}); }
(async () => {
  const [o, l] = await Promise.all([get('hdsession'), get('hdlook')]);
  if(!o) return;
  const load = async b => { const p = await createImageBitmap(b); const c = draw(p, p.width, p.height); p.close(); return c; };
  hdBase = await load(o.base); hdOrig = await load(o.orig); hdName = o.name; hdId = o.id;
  const k = Math.min(1, 1400/Math.max(hdBase.width, hdBase.height)); hdSmall = draw(hdBase, hdBase.width*k, hdBase.height*k);
  if(l){ look = l.look; chosen = l.chosen; $('power').value = l.power; paintLook(); }
  hdShow(); $('hdview').hidden = false;
})();

// Pulihkan data setelah refresh
(async () => {
  const [f, result, list, set] = await Promise.all(['video','result','shots','set'].map(get));
  if(list?.length){ list.forEach(x => addShot(x.file, x.info)); select(shots()[0]); countShots(); }
  if(!f) return;
  await load(f, {set});
  if(result) showResult(result);
  navigator.storage?.persist?.();
})();

// Usapan di area gelap sekitar popup tidak menggerakkan halaman
addEventListener('touchmove', e => {
  if(e.target.tagName !== 'DIALOG') return;
  const r = e.target.getBoundingClientRect(), t = e.touches[0];
  if(t.clientX < r.left || t.clientX > r.right || t.clientY < r.top || t.clientY > r.bottom) e.preventDefault();
}, {passive:false});

// Setelah popup ditutup, layar kembali ke posisi sebelum popup dibuka
let restY = scrollY, wasOpen = false;
addEventListener('scroll', () => { if(!document.querySelector('dialog[open]')) restY = scrollY; }, {passive:true});
addEventListener('click', () => { if(!document.querySelector('dialog[open]')) restY = scrollY; }, true);
new MutationObserver(() => {
  const open = !!document.querySelector('dialog[open]');
  if(wasOpen && !open){ const y = restY; scrollTo(0,y); requestAnimationFrame(() => scrollTo(0,y)); setTimeout(() => scrollTo(0,y), 80); }
  wasOpen = open;
}).observe(document.body, {subtree:true, childList:true, attributes:true, attributeFilter:['open']});

document.getElementById('bukaTte').onclick = () => buka_tte();
