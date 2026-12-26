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
  pdf2word:{accept:'.pdf', note:'Mengambil teksnya saja. Gambar dan tata letak rumit tidak ikut.', run:async f => {
    const pages = await lines(f[0]), D = await import(CDN+'docx@9.1.0/+esm');
    const children = pages.flatMap((p,i) => p.map((cells,j) => new D.Paragraph({text:cells.join('    '), pageBreakBefore:i > 0 && j === 0})));
    return [{name:base(f[0])+'.docx', blob:await D.Packer.toBlob(new D.Document({sections:[{children}]}))}];
  }},
  pdf2excel:{accept:'.pdf', note:'Cocok untuk PDF berisi tabel teks. Periksa lagi kolomnya.', run:async f => {
    const pages = await lines(f[0]), X = await import('https://cdn.sheetjs.com/xlsx-0.20.3/package/xlsx.mjs'), book = X.utils.book_new();
    pages.forEach((p,i) => X.utils.book_append_sheet(book, X.utils.aoa_to_sheet(p), 'Hal '+(i+1)));
    return [{name:base(f[0])+'.xlsx', blob:new Blob([X.write(book, {type:'array', bookType:'xlsx'})])}];
  }}
};
