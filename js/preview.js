import {icon} from './popup.js';
// Pratinjau sebelum diunduh
const CDN = 'https://cdn.jsdelivr.net/npm/';
// Tampilan rapi untuk markdown: judul, tebal, daftar, dan tabel
function markdown(text){
  const safe = text.replace(/&/g,'&amp;').replace(/</g,'&lt;').replace(/\*\*(.+?)\*\*/g,'<b>$1</b>');
  return safe.split('\n').map(l => {
    const h = l.match(/^(#{1,6}) (.*)/);
    if(h) return `<h${h[1].length}>${h[2]}</h${h[1].length}>`;
    if(/^\|( ?-+ ?\|)+$/.test(l)) return '';
    if(l.startsWith('|')) return `<table width="100%" style="border-collapse:collapse;table-layout:fixed"><tr>${l.slice(1,-1).split(' | ').map(c => `<td>${c}</td>`).join('')}</tr></table>`;
    if(/^(-|1\.) /.test(l)) return `<div style="margin-left:1em">• ${l.replace(/^(-|1\.) /,'')}</div>`;
    return l ? `<p>${l}</p>` : '';
  }).join('');
}
export async function preview(blob, name){
  const ext = name.split('.').pop().toLowerCase(), url = URL.createObjectURL(blob);
  const d = document.createElement('dialog'), body = document.createElement('div'), close = document.createElement('button');
  d.id = 'preview'; body.textContent = 'Memuat…'; close.textContent = 'Tutup'; close.className = 'wide'; close.onclick = () => d.close();
  d.onclose = () => { URL.revokeObjectURL(url); d.remove(); };
  d.append(icon('eye'), body, close); document.body.append(d); d.showModal();
  const media = tag => Object.assign(document.createElement(tag), {src:url, controls:true});
  const frame = html => { const f = document.createElement('iframe'); f.sandbox = ''; f.srcdoc = `<style>body{font-family:sans-serif;background:#fff}img{max-width:100%}td{border:1px solid #999;padding:3px}</style>${html}`; return f; };
  try{
    let nodes;
    if(['mp3','wav','m4a','ogg'].includes(ext)) nodes = [media('audio')];
    else if(['mp4','webm','mov'].includes(ext)) nodes = [media('video')];
    else if(['jpg','jpeg','png','webp','gif'].includes(ext)) nodes = [media('img')];
    else if(ext === 'md') nodes = [frame(markdown(await blob.text()))];
    else if(['txt','csv'].includes(ext)) nodes = [Object.assign(document.createElement('pre'), {textContent:await blob.text()})];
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
    const pictures = body.querySelectorAll('img,canvas');
    pictures.forEach(p => p.onclick = () => p.classList.toggle('zoom'));
    if(pictures.length) body.prepend('Ketuk gambar untuk memperbesar, lalu geser.');
  }catch(e){ body.textContent = 'Pratinjau gagal: ' + e.message; }
}
