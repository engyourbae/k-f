import * as M from '../vendor/mediabunny.min.mjs';
const base = f => f.name.replace(/\.[^.]+$/,'');
const RATE = 44100;
async function decode(file){
  const ctx = new OfflineAudioContext(2, 1, RATE);
  return ctx.decodeAudioData(await file.arrayBuffer());
}
async function mp3(files, say, name){
  const {Mp3Encoder} = await import('https://cdn.jsdelivr.net/npm/@breezystack/lamejs@1.2.7/+esm');
  const enc = new Mp3Encoder(2, RATE, 128), parts = [];
  for(const [n,f] of files.entries()){
    const a = await decode(f).catch(() => { throw new Error(f.name+' tidak punya suara yang bisa dibaca'); });
    const ch = [0,1].map(c => a.getChannelData(Math.min(c, a.numberOfChannels-1)));
    for(let i = 0; i < a.length; i += 1152){
      const [l,r] = ch.map(d => Int16Array.from(d.subarray(i,i+1152), v => Math.max(-1,Math.min(1,v))*32767));
      parts.push(new Uint8Array(enc.encodeBuffer(l,r)));
      if(i % (1152*300) === 0){ say(`File ${n+1}/${files.length}: ${Math.round(i/a.length*100)}%`); await new Promise(r => setTimeout(r)); }
    }
  }
  parts.push(new Uint8Array(enc.flush()));
  return [{name, blob:new Blob(parts, {type:'audio/mpeg'})}];
}
async function joinVideo(files, say){
  const open = f => new M.Input({formats:M.ALL_FORMATS, source:new M.BlobSource(f)});
  const first = await open(files[0]).getPrimaryVideoTrack();
  const w0 = await first.getDisplayWidth(), h0 = await first.getDisplayHeight(), k = Math.min(1, 1280/Math.max(w0,h0));
  const width = Math.round(w0*k/2)*2, height = Math.round(h0*k/2)*2;
  const canvas = Object.assign(document.createElement('canvas'), {width, height}), x = canvas.getContext('2d');
  const output = new M.Output({format:new M.Mp4OutputFormat({fastStart:'in-memory'}), target:new M.BufferTarget()});
  const video = new M.CanvasSource(canvas, {codec:'avc', bitrate:2500000});
  const audio = new M.AudioBufferSource({codec:await M.getFirstEncodableAudioCodec(['aac','opus']), bitrate:128000});
  output.addVideoTrack(video); output.addAudioTrack(audio); await output.start();
  let offset = 0;
  for(const [n,f] of files.entries()){
    const input = open(f), track = await input.getPrimaryVideoTrack(), length = await input.computeDuration();
    // suara disamakan panjangnya dengan gambar supaya tetap sinkron
    const sound = new AudioBuffer({numberOfChannels:2, length:Math.ceil(length*RATE), sampleRate:RATE});
    const src = await decode(f).catch(() => null);
    if(src) [0,1].forEach(c => sound.copyToChannel(src.getChannelData(Math.min(c,src.numberOfChannels-1)).subarray(0,sound.length), c));
    await audio.add(sound);
    let last = -1;
    for await (const frame of new M.CanvasSink(track, {width, height, fit:'contain', poolSize:2}).canvases()){
      const t = Math.max(0, frame.timestamp);
      if(t - last < 1/31) continue;
      last = t; x.drawImage(frame.canvas,0,0);
      await video.add(offset+t, Math.max(frame.duration, 1/30));
      say(`Video ${n+1}/${files.length}: ${Math.round(Math.min(1,t/length)*100)}%`);
    }
    offset += length;
  }
  await output.finalize();
  return [{name:'gabungan.mp4', blob:new Blob([output.target.buffer], {type:'video/mp4'})}];
}
async function photo(files, say, kb){
  const out = [];
  for(const f of files){
    say('Mengompres '+f.name);
    const pic = await createImageBitmap(f), limit = (kb || 200)*1024;
    let k = Math.min(1, 2560/Math.max(pic.width,pic.height)), q = 0.9, blob;
    for(let i = 0; i < 14; i++){
      const c = Object.assign(document.createElement('canvas'), {width:pic.width*k, height:pic.height*k}), x = c.getContext('2d');
      x.fillStyle = '#fff'; x.fillRect(0,0,c.width,c.height); x.drawImage(pic,0,0,c.width,c.height);
      blob = await new Promise(r => c.toBlob(r,'image/jpeg',q));
      if(blob.size <= limit) break;
      if(q > 0.6) q -= 0.1; else k *= 0.85;
    }
    out.push({name:base(f)+'-kecil.jpg', blob});
  }
  return out;
}
async function zip(files){
  const {zipSync} = await import('https://cdn.jsdelivr.net/npm/fflate@0.8.2/+esm'), data = {};
  for(const [i,f] of files.entries()) data[data[f.name] ? `${i+1}-${f.name}` : f.name] = new Uint8Array(await f.arrayBuffer());
  return [{name:'kumpulan.zip', blob:new Blob([zipSync(data, {level:0})], {type:'application/zip'})}];
}
export default {
  photo:{accept:'image/*', multiple:true, note:'Bisa banyak foto sekaligus. Hasil JPG.', number:['Maksimal ukuran (KB)',200], run:photo},
  mp3:{accept:'video/*,audio/*', note:'Ambil suara dari video.', run:(f,say) => mp3(f,say,base(f[0])+'.mp3')},
  joinmp3:{accept:'audio/*', multiple:true, note:'Digabung berurutan jadi satu MP3.', run:(f,say) => mp3(f,say,'gabungan.mp3')},
  joinmp4:{accept:'video/*', multiple:true, note:'Ukuran layar mengikuti video pertama. Pakai klip pendek di HP.', run:joinVideo},
  zip:{multiple:true, note:'Kumpulkan MP3, MP4, atau file apa saja dalam satu Zip.', run:zip}
};
