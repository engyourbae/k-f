import * as M from '../vendor/mediabunny.min.mjs';
// Foto, MP3, dan Zip ada di rust/src/media.rs; gabung video tetap memakai Mediabunny di sini
import init, {buat_mp3, buat_zip, kompres_foto} from '../wasm/kecilin.js';
await init();
const impor = url => import(url);
const RATE = 44100;
async function decode(file){
  const ctx = new OfflineAudioContext(2, 1, RATE);
  return ctx.decodeAudioData(await file.arrayBuffer());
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
export default {
  photo:{accept:'image/*', multiple:true, note:'Bisa banyak foto sekaligus. Hasil JPG.', number:['Maksimal ukuran (KB)',200], run:kompres_foto},
  mp3:{accept:'video/*,audio/*', note:'Ambil suara dari video.', run:(f,say) => buat_mp3(f,say,undefined,impor)},
  joinmp3:{accept:'audio/*', multiple:true, note:'Digabung berurutan jadi satu MP3.', run:(f,say) => buat_mp3(f,say,'gabungan.mp3',impor)},
  joinmp4:{accept:'video/*', multiple:true, note:'Ukuran layar mengikuti video pertama. Pakai klip pendek di HP.', run:joinVideo},
  zip:{multiple:true, note:'Kumpulkan MP3, MP4, atau file apa saja dalam satu Zip.', run:f => buat_zip(f,impor)}
};
