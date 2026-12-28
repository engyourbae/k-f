import init, {ukuran_isi as bodySize, baris_markdown as line, docx_md, pptx_md, tabel} from '../wasm/kecilin.js';
await init();
// Markdown yang mengikuti ukuran dan tebal huruf asli
const CDN = 'https://cdn.jsdelivr.net/npm/';
export async function pdfMarkdown(file){
  const p = await import(CDN+'pdfjs-dist@4.10.38/build/pdf.min.mjs');
  p.GlobalWorkerOptions.workerSrc = CDN+'pdfjs-dist@4.10.38/build/pdf.worker.min.mjs';
  const pdf = await p.getDocument({data:await file.arrayBuffer(), isEvalSupported:false}).promise, pages = [];
  for(let n = 1; n <= pdf.numPages; n++){
    const page = await pdf.getPage(n);
    await page.getOperatorList();
    const bold = id => { try{ return /bold|black|heavy/i.test(page.commonObjs.get(id).name); }catch{ return false; } };
    const rows = [];
    for(const t of (await page.getTextContent()).items.filter(t => t.str.trim())){
      const x = t.transform[4], y = t.transform[5], size = Math.hypot(t.transform[2], t.transform[3]) || 11;
      let row = rows.find(r => Math.abs(r.y-y) < size*0.4);
      if(!row) rows.push(row = {y, runs:[]});
      row.runs.push({x, end:x+t.width, text:t.str, size, bold:bold(t.fontName)});
    }
    rows.sort((a,b) => b.y-a.y).forEach(r => {
      r.runs.sort((a,b) => a.x-b.x);
      r.runs.forEach((run,i) => { const gap = i ? run.x-r.runs[i-1].end : 0; if(gap > run.size*0.15) run.text = (gap > run.size*1.2 ? '    ' : ' ')+run.text; });
    });
    pages.push(rows);
  }
  const body = bodySize(pages.flat());
  return pages.map(rows => rows.map(r => line(r, body)).join('\n\n')).filter(Boolean).join('\n\n---\n\n');
}
const unzip = async file => {
  const {unzipSync, strFromU8} = await import(CDN+'fflate@0.8.2/+esm'), files = unzipSync(new Uint8Array(await file.arrayBuffer()));
  return {files, xml:name => files[name] ? new DOMParser().parseFromString(strFromU8(files[name]), 'application/xml') : null};
};
export async function docxMarkdown(file){
  const {xml} = await unzip(file);
  return docx_md(xml('word/document.xml'), xml('word/styles.xml'));
}
export async function pptxMarkdown(file){
  const {files, xml} = await unzip(file), num = s => +s.match(/(\d+)\.xml/)[1];
  return pptx_md(Object.keys(files).filter(f => /^ppt\/slides\/slide\d+\.xml$/.test(f)).sort((a,b) => num(a)-num(b)).map(xml));
}
export {tabel as table};
