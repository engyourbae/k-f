// Terjemahan Inggris ke Indonesia di perangkat (OPUS-MT), berjalan di latar belakang
let model;
onmessage = async ({data:text}) => {
  try{
    const {pipeline} = await import('https://cdn.jsdelivr.net/npm/@huggingface/transformers@3.7.6');
    model ||= await pipeline('translation', 'Xenova/opus-mt-en-id', {device:'wasm', dtype:'q8',
      progress_callback:p => { if(p.status === 'progress' && p.file.endsWith('.onnx')) postMessage({status:`Mengunduh penerjemah ${Math.round(p.progress)}%`}); }});
    const lines = text.split('\n'), out = [];
    for(const [i,line] of lines.entries()){
      if(!line.trim()){ out.push(''); continue; }
      // potong per kalimat supaya tidak ada yang terlewat
      const parts = line.match(/[^.!?]+[.!?]*\s*/g)?.flatMap(s => s.match(/.{1,350}(\s|$)|.{1,350}/g)) || [line];
      let done = '';
      for(const part of parts) done += (await model(part.trim()))[0].translation_text+' ';
      out.push(done.trim());
      postMessage({status:`Menerjemahkan ${i+1}/${lines.length} baris`, partial:out.join('\n')});
    }
    postMessage({result:out.join('\n')});
  }catch(e){ postMessage({error:e.message || String(e)}); }
};
