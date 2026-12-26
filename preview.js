// Pratinjau sebelum diunduh
const CDN = 'https://cdn.jsdelivr.net/npm/';
export async function preview(blob, name){
  const ext = name.split('.').pop().toLowerCase(), url = URL.createObjectURL(blob);
  const d = document.createElement('dialog'), body = document.createElement('div'), close = document.createElement('button');
  d.id = 'preview'; body.textContent = 'Memuat…'; close.textContent = 'Tutup'; close.className = 'wide'; close.onclick = () => d.close();
  d.onclose = () => { URL.revokeObjectURL(url); d.remove(); };
  d.append(body, close); document.body.append(d); d.showModal();
  const media = tag => Object.assign(document.createElement(tag), {src:url, controls:true});
  const frame = html => { const f = document.createElement('iframe'); f.sandbox = ''; f.srcdoc = `<style>body{font-family:sans-serif;background:#fff}img{max-width:100%}td{border:1px solid #999;padding:3px}</style>${html}`; return f; };
  try{
    let nodes;
    if(['mp3','wav','m4a','ogg'].includes(ext)) nodes = [media('audio')];
    else if(['mp4','webm','mov'].includes(ext)) nodes = [media('video')];
    else if(['jpg','jpeg','png','webp','gif'].includes(ext)) nodes = [media('img')];
    else if(['txt','csv','md'].includes(ext)) nodes = [Object.assign(document.createElement('pre'), {textContent:await blob.text()})];
    else if(ext === 'pdf'){
      const p = await import(CDN+'pdfjs-dist@4.10.38/build/pdf.min.mjs');
      p.GlobalWorkerOptions.workerSrc = CDN+'pdfjs-dist@4.10.38/build/pdf.worker.min.mjs';
      const pdf = await p.getDocument({data:await blob.arrayBuffer(), isEvalSupported:false}).promise;
      nodes = [];
      for(let n = 1; n <= Math.min(pdf.numPages,10); n++){
        const page = await pdf.getPage(n), view = page.getViewport({scale:1.2}), c = document.createElement('canvas');
        c.width = view.width; c.height = view.height;
        await page.render({canvasContext:c.getContext('2d'), viewport:view}).promise;
        nodes.push(c);
      }
      if(pdf.numPages > 10) nodes.push(`Menampilkan 10 dari ${pdf.numPages} halaman.`);
    } else if(ext === 'docx'){
      const m = await import(CDN+'mammoth@1.9.0/+esm');
      nodes = [frame((await (m.default || m).convertToHtml({arrayBuffer:await blob.arrayBuffer()})).value)];
    } else if(ext === 'xlsx' || ext === 'xls'){
      const X = await import('https://cdn.sheetjs.com/xlsx-0.20.3/package/xlsx.mjs'), book = X.read(await blob.arrayBuffer());
      nodes = [frame(book.SheetNames.map(s => X.utils.sheet_to_html(book.Sheets[s])).join(''))];
    } else if(ext === 'zip'){
      const {unzipSync} = await import(CDN+'fflate@0.8.2/+esm'), names = [];
      unzipSync(new Uint8Array(await blob.arrayBuffer()), {filter:f => { names.push(f.name); return false; }});
      nodes = [Object.assign(document.createElement('pre'), {textContent:names.join('\n')})];
    } else nodes = ['Jenis file ini tidak bisa dipratinjau.'];
    body.replaceChildren(...nodes);
  }catch(e){ body.textContent = 'Pratinjau gagal: ' + e.message; }
}
