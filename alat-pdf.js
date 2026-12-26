const CDN = 'https://cdn.jsdelivr.net/npm/';
const pdflib = () => import(CDN+'pdf-lib@1.17.1/+esm');
async function pdfjs(file){
  const p = await import(CDN+'pdfjs-dist@4.10.38/build/pdf.min.mjs');
  p.GlobalWorkerOptions.workerSrc = CDN+'pdfjs-dist@4.10.38/build/pdf.worker.min.mjs';
  return p.getDocument({data:await file.arrayBuffer(), isEvalSupported:false}).promise;
}
const base = f => f.name.replace(/\.[^.]+$/,'');
const jpg = (c, q=0.9) => new Promise(r => c.toBlob(b => b.arrayBuffer().then(r), 'image/jpeg', q));
const pdfOut = async (doc, name) => [{name, blob:new Blob([await doc.save()], {type:'application/pdf'})}];
async function addImagePage(doc, canvas, w, h, q){
  const img = await doc.embedJpg(await jpg(canvas, q));
  doc.addPage([w,h]).drawImage(img, {x:0, y:0, width:w, height:h});
}
// HTML (dari Word/Excel) digambar lalu dipotong per halaman A4
async function htmlToPages(doc, html){
  const {default:shot} = await import(CDN+'html2canvas@1.4.1/+esm');
  const d = document.createElement('div'); d.className = 'sheet'; d.innerHTML = html; document.body.append(d);
  try{
    d.style.width = Math.min(1600, Math.max(794, d.scrollWidth))+'px';
    const c = await shot(d, {scale:Math.min(1.5, 14000/d.scrollHeight), backgroundColor:'#fff'});
    const step = Math.floor(c.width*1.414);
    for(let y = 0; y < c.height; y += step){
      const page = Object.assign(document.createElement('canvas'), {width:c.width, height:step}), x = page.getContext('2d');
      x.fillStyle = '#fff'; x.fillRect(0,0,c.width,step); x.drawImage(c,0,-y);
      await addImagePage(doc, page, 595, 842);
    }
  } finally { d.remove(); }
}
async function append(doc, file){
  const name = file.name.toLowerCase();
  if(name.endsWith('.pdf')){
    const {PDFDocument} = await pdflib(), src = await PDFDocument.load(await file.arrayBuffer());
    (await doc.copyPages(src, src.getPageIndices())).forEach(p => doc.addPage(p));
  } else if(name.endsWith('.docx')){
    const m = await import(CDN+'mammoth@1.9.0/+esm');
    await htmlToPages(doc, (await (m.default || m).convertToHtml({arrayBuffer:await file.arrayBuffer()})).value);
  } else if(/\.(xlsx|xls|csv)$/.test(name)){
    const X = await import('https://cdn.sheetjs.com/xlsx-0.20.3/package/xlsx.mjs');
    const book = X.read(await file.arrayBuffer());
    for(const s of book.SheetNames) await htmlToPages(doc, X.utils.sheet_to_html(book.Sheets[s]));
  } else if(file.type.startsWith('image/')){
    const pic = await createImageBitmap(file), k = Math.min(1, 2000/Math.max(pic.width,pic.height));
    const c = Object.assign(document.createElement('canvas'), {width:pic.width*k, height:pic.height*k}), x = c.getContext('2d');
    x.fillStyle = '#fff'; x.fillRect(0,0,c.width,c.height); x.drawImage(pic,0,0,c.width,c.height);
    await addImagePage(doc, c, c.width*0.5, c.height*0.5);
  } else throw new Error(file.name+' tidak didukung (pakai PDF, foto, .docx, atau .xlsx)');
}
async function toPdf(files, say, name){
  const {PDFDocument} = await pdflib(), doc = await PDFDocument.create();
  for(const [i,f] of files.entries()){ say(`File ${i+1} dari ${files.length}…`); await append(doc, f); }
  return pdfOut(doc, name);
}
// Teks PDF per baris, tiap baris dipecah jadi sel kalau jaraknya lebar
async function lines(file){
  const pdf = await pdfjs(file), pages = [];
  for(let n = 1; n <= pdf.numPages; n++){
    const {items} = await (await pdf.getPage(n)).getTextContent(), rows = [];
    for(const it of items.filter(t => t.str.trim())){
      const y = it.transform[5]; let row = rows.find(r => Math.abs(r.y-y) < 4);
      if(!row) rows.push(row = {y, parts:[]});
      row.parts.push({x:it.transform[4], end:it.transform[4]+it.width, text:it.str});
    }
    pages.push(rows.sort((a,b) => b.y-a.y).map(r => {
      const cells = []; let end = -1e9;
      for(const p of r.parts.sort((a,b) => a.x-b.x)){
        if(p.x-end > 12) cells.push(p.text); else cells[cells.length-1] += (p.x-end > 1 ? ' ' : '')+p.text;
        end = p.end;
      }
      return cells;
    }));
  }
  if(!pages.some(p => p.length)) throw new Error('PDF ini hasil scan/gambar, tidak ada teks yang bisa diambil');
  return pages;
}
const table = rows => {
  if(!rows.length) return '';
  const n = Math.max(...rows.map(r => r.length));
  const line = r => '| '+Array.from({length:n}, (_,i) => String(r[i] ?? '').replace(/\|/g,'\\|').replace(/\s+/g,' ')).join(' | ')+' |';
  return [line(rows[0]), '|'+' --- |'.repeat(n), ...rows.slice(1).map(line)].join('\n');
};
function walk(node){
  if(node.nodeType === 3) return node.textContent;
  const inner = () => [...node.childNodes].map(walk).join(''), tag = node.nodeName;
  if(/^H[1-6]$/.test(tag)) return '#'.repeat(+tag[1])+' '+inner()+'\n\n';
  if(tag === 'P') return inner()+'\n\n';
  if(tag === 'STRONG') return `**${inner()}**`;
  if(tag === 'LI') return (node.parentNode.nodeName === 'OL' ? '1. ' : '- ')+inner().trim()+'\n';
  if(tag === 'UL' || tag === 'OL') return inner()+'\n';
  if(tag === 'BR') return '\n';
  if(tag === 'TABLE') return table([...node.rows].map(r => [...r.cells].map(c => c.textContent)))+'\n\n';
  return inner();
}
export async function toMarkdown(file){
  const ext = file.name.split('.').pop().toLowerCase();
  if(ext === 'pdf') return (await lines(file)).map((p,i) => `## Halaman ${i+1}\n\n`+p.map(c => c.join('    ')).join('\n')).join('\n\n');
  if(ext === 'docx'){
    const m = await import(CDN+'mammoth@1.9.0/+esm');
    const {value} = await (m.default || m).convertToHtml({arrayBuffer:await file.arrayBuffer()}, {convertImage:(m.default || m).images.imgElement(() => Promise.resolve({src:''}))});
    return walk(new DOMParser().parseFromString(value, 'text/html').body);
  }
  if(ext === 'pptx'){
    const {unzipSync, strFromU8} = await import(CDN+'fflate@0.8.2/+esm');
    const files = unzipSync(new Uint8Array(await file.arrayBuffer()), {filter:f => /^ppt\/slides\/slide\d+\.xml$/.test(f.name)});
    const num = s => +s.match(/\d+\.xml/)[0].split('.')[0];
    return Object.keys(files).sort((a,b) => num(a)-num(b)).map((name,i) => {
      const xml = new DOMParser().parseFromString(strFromU8(files[name]), 'application/xml');
      const text = [...xml.getElementsByTagName('a:p')].map(p => [...p.getElementsByTagName('a:t')].map(t => t.textContent).join('')).filter(Boolean);
      return `## Slide ${i+1}\n\n${text.join('\n')}`;
    }).join('\n\n');
  }
  if(['xlsx','xls','csv'].includes(ext)){
    const X = await import('https://cdn.sheetjs.com/xlsx-0.20.3/package/xlsx.mjs'), book = X.read(await file.arrayBuffer());
    return book.SheetNames.map(s => `## ${s}\n\n`+table(X.utils.sheet_to_json(book.Sheets[s], {header:1, raw:false, blankrows:false}))).join('\n\n');
  }
  throw new Error('format tidak didukung (.doc dan .ppt lama simpan dulu sebagai .docx atau .pptx)');
}
export default {
  merge:{accept:'.pdf,.docx,.xlsx,.xls,.csv,image/*', multiple:true, note:'PDF, foto, Word, dan Excel digabung sesuai urutan.', run:(f,say) => toPdf(f,say,'gabungan.pdf')},
  word2pdf:{accept:'.docx', note:'File .docx. Hasil berupa halaman gambar, tata letak bisa sedikit berbeda.', run:(f,say) => toPdf(f,say,base(f[0])+'.pdf')},
  excel2pdf:{accept:'.xlsx,.xls,.csv', note:'Tiap lembar menjadi halaman PDF.', run:(f,say) => toPdf(f,say,base(f[0])+'.pdf')},
  pdfzip:{accept:'.pdf', note:'Halaman diubah jadi gambar. Teks tidak bisa diseleksi lagi.', number:['Kualitas (1–100)',60], run:async (f,say,q) => {
    const src = await pdfjs(f[0]), {PDFDocument} = await pdflib(), doc = await PDFDocument.create();
    q = Math.min(100, Math.max(10, q || 60))/100;
    for(let n = 1; n <= src.numPages; n++){
      say(`Halaman ${n} dari ${src.numPages}…`);
      const page = await src.getPage(n), real = page.getViewport({scale:1}), view = page.getViewport({scale:0.8+q});
      const c = Object.assign(document.createElement('canvas'), {width:view.width, height:view.height});
      await page.render({canvasContext:c.getContext('2d'), viewport:view}).promise;
      await addImagePage(doc, c, real.width, real.height, q);
    }
    const out = await pdfOut(doc, base(f[0])+'-kecil.pdf');
    if(out[0].blob.size >= f[0].size) throw new Error('file ini sudah kecil, hasil kompres malah lebih besar');
    return out;
  }},
  pdf2word:{accept:'.pdf', note:'Pilih "bisa diedit" untuk teks, atau "persis" kalau tampilannya tidak boleh berubah.', select:[['edit','Bisa diedit (posisi teks dipertahankan)'],['image','Persis seperti PDF (halaman jadi gambar)']], run:async (f,say,mode) => {
    const pdf = await pdfjs(f[0]), D = await import(CDN+'docx@9.1.0/+esm'), sections = [];
    let found = 0;
    for(let n = 1; n <= pdf.numPages; n++){
      say(`Halaman ${n} dari ${pdf.numPages}…`);
      const page = await pdf.getPage(n), {width:W, height:H} = page.getViewport({scale:1});
      const size = {width:Math.round(W*20), height:Math.round(H*20)};
      if(mode === 'image'){
        const view = page.getViewport({scale:2}), c = Object.assign(document.createElement('canvas'), {width:view.width, height:view.height});
        await page.render({canvasContext:c.getContext('2d'), viewport:view}).promise;
        sections.push({properties:{page:{size, margin:{top:0,bottom:0,left:0,right:0}}}, children:[new D.Paragraph({children:[new D.ImageRun({type:'jpg', data:await jpg(c), transformation:{width:W*4/3-2, height:H*4/3-4}})]})]});
        found++; continue;
      }
      await page.getOperatorList(); // supaya nama font (tebal/miring) bisa dibaca
      const font = id => { try{ return page.commonObjs.get(id).name || ''; }catch{ return ''; } };
      const rows = [];
      for(const t of (await page.getTextContent()).items.filter(t => t.str.trim())){
        const x = t.transform[4], y = t.transform[5], h = Math.hypot(t.transform[2], t.transform[3]) || 11;
        let row = rows.find(r => Math.abs(r.y-y) < h*0.4);
        if(!row) rows.push(row = {y, h, parts:[]});
        row.parts.push({x, end:x+t.width, text:t.str, h, font:font(t.fontName)});
      }
      rows.sort((a,b) => b.y-a.y); found += rows.length;
      const left = Math.min(W, ...rows.map(r => Math.min(...r.parts.map(p => p.x))));
      const top = rows.length ? Math.max(0, H-rows[0].y-rows[0].h) : 36;
      let prev;
      const children = rows.map(r => {
        r.parts.sort((a,b) => a.x-b.x);
        const groups = [];
        for(const p of r.parts){
          const g = groups.at(-1);
          if(g && p.x-g.end < p.h*1.2){ g.runs.push({...p, text:(p.x-g.end > p.h*0.15 ? ' ' : '')+p.text}); g.end = p.end; }
          else groups.push({x:p.x, end:p.end, runs:[p]});
        }
        const gap = prev ? Math.max(0, prev-r.y-r.h*1.2) : 0; prev = r.y;
        const runs = groups.flatMap((g,i) => g.runs.map((p,j) => new D.TextRun({children:i && !j ? [new D.Tab(), p.text] : [p.text], size:Math.round(p.h*2), bold:/bold|black/i.test(p.font), italics:/italic|oblique/i.test(p.font), font:/times|serif/i.test(p.font) && !/sans/i.test(p.font) ? 'Times New Roman' : 'Arial'})));
        return new D.Paragraph({children:runs, indent:{left:Math.round((groups[0].x-left)*20)}, spacing:{before:Math.round(gap*20), after:0},
          tabStops:groups.slice(1).map(g => ({type:'left', position:Math.round((g.x-left)*20)}))});
      });
      sections.push({properties:{page:{size, margin:{top:Math.round(top*20), bottom:360, left:Math.round(left*20), right:240}}}, children});
    }
    if(!found) throw new Error('PDF ini hasil scan. Pakai pilihan "Persis seperti PDF"');
    return [{name:base(f[0])+'.docx', blob:await D.Packer.toBlob(new D.Document({sections}))}];
  }},
  text:{accept:'.pdf,.docx,.xlsx,.xls,.csv,.pptx', note:'PDF, Word (.docx), Excel, atau PowerPoint (.pptx) menjadi teks .txt dan .md.', run:async f => {
    const md = await toMarkdown(f[0]);
    if(!md.trim()) throw new Error('tidak ada teks di file ini');
    const plain = md.replace(/^#{1,6} /gm,'').replace(/\*\*/g,'').replace(/^\|( ?-+ ?\|)+\n/gm,'');
    return [['md',md],['txt',plain]].map(([ext,text]) => ({name:`${base(f[0])}.${ext}`, blob:new Blob([text], {type:'text/plain'})}));
  }},
  pdf2excel:{accept:'.pdf', note:'Cocok untuk PDF berisi tabel teks. Periksa lagi kolomnya.', run:async f => {
    const pages = await lines(f[0]), X = await import('https://cdn.sheetjs.com/xlsx-0.20.3/package/xlsx.mjs'), book = X.utils.book_new();
    pages.forEach((p,i) => X.utils.book_append_sheet(book, X.utils.aoa_to_sheet(p), 'Hal '+(i+1)));
    return [{name:base(f[0])+'.xlsx', blob:new Blob([X.write(book, {type:'array', bookType:'xlsx'})])}];
  }}
};
