// Markdown yang mengikuti ukuran dan tebal huruf asli
const CDN = 'https://cdn.jsdelivr.net/npm/';
// ukuran huruf isi = ukuran yang paling banyak dipakai
const bodySize = lines => {
  const n = new Map();
  lines.forEach(l => l.runs.forEach(r => { const s = Math.round(r.size); n.set(s, (n.get(s) || 0) + r.text.trim().length); }));
  return [...n].sort((a,b) => b[1]-a[1])[0]?.[0] || 11;
};
function line({runs, level, list}, body){
  const text = runs.map(r => r.text).join('').trim();
  if(!text) return '';
  const big = Math.max(...runs.filter(r => r.text.trim()).map(r => r.size))/body;
  level ||= text.length < 160 ? (big >= 1.6 ? 1 : big >= 1.3 ? 2 : big >= 1.12 ? 3 : 0) : 0;
  if(level) return '#'.repeat(Math.min(6,level))+' '+text;
  const groups = [];
  for(const r of runs){
    const g = groups.at(-1);
    if(g && (g.bold === r.bold || !r.text.trim())) g.text += r.text; else groups.push({bold:r.bold, text:r.text});
  }
  const out = groups.map(g => g.bold && g.text.trim() ? g.text.replace(/^(\s*)(.*?)(\s*)$/s, '$1**$2**$3') : g.text).join('').trim();
  return (list ? '- ' : '')+out;
}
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
const all = (node, tag) => [...(node?.getElementsByTagName(tag) || [])];
const first = (node, tag) => node?.getElementsByTagName(tag)[0];
const val = (node, tag) => first(node, tag)?.getAttribute('w:val');
const flag = (node, tag) => { const e = first(node, tag); return e ? !['0','false','none'].includes(e.getAttribute('w:val')) : undefined; };
export async function docxMarkdown(file){
  const {xml} = await unzip(file), doc = xml('word/document.xml'), sheet = xml('word/styles.xml');
  const styles = new Map(all(sheet,'w:style').map(s => [s.getAttribute('w:styleId'), s]));
  const base = +val(first(sheet,'w:rPrDefault'), 'w:sz') || 22;
  const inherit = (id, read) => { for(let i = 0; id && i < 8; i++){ const s = styles.get(id), v = s && read(s); if(v !== undefined) return v; id = s && val(s,'w:basedOn'); } };
  const size = s => +val(first(s,'w:rPr'), 'w:sz') || undefined;
  const items = [];
  const paragraph = p => {
    const pPr = first(p,'w:pPr'), id = pPr && val(pPr,'w:pStyle') || [...styles].find(([,s]) => s.getAttribute('w:default') === '1' && s.getAttribute('w:type') === 'paragraph')?.[0];
    const name = id && val(styles.get(id), 'w:name') || '', heading = name.match(/^heading (\d)/i);
    const runs = all(p,'w:r').map(r => {
      const rPr = first(r,'w:rPr'), own = rPr && val(rPr,'w:rStyle');
      return {text:[...r.children].map(c => c.tagName === 'w:t' ? c.textContent : c.tagName === 'w:tab' ? '    ' : c.tagName === 'w:br' ? ' ' : '').join(''),
        size:+val(rPr,'w:sz') || inherit(own,size) || inherit(id,size) || base,
        bold:flag(rPr,'w:b') ?? inherit(own, s => flag(first(s,'w:rPr'),'w:b')) ?? inherit(id, s => flag(first(s,'w:rPr'),'w:b')) ?? false};
    }).filter(r => r.text);
    return {runs, level:heading ? +heading[1] : /^title$/i.test(name) ? 1 : 0, list:!!first(p,'w:numPr')};
  };
  const walk = node => [...node.children].forEach(c => {
    if(c.tagName === 'w:p') items.push(paragraph(c));
    else if(c.tagName === 'w:tbl') items.push({table:all(c,'w:tr').map(tr => all(tr,'w:tc').map(tc => all(tc,'w:p').map(p => all(p,'w:t').map(t => t.textContent).join('')).join(' ')))});
    else walk(c);
  });
  walk(first(doc,'w:body'));
  const body = bodySize(items.filter(i => i.runs));
  return items.map(i => i.table ? table(i.table) : line(i, body)).filter(Boolean).join('\n\n');
}
export async function pptxMarkdown(file){
  const {files, xml} = await unzip(file), num = s => +s.match(/(\d+)\.xml/)[1];
  return Object.keys(files).filter(f => /^ppt\/slides\/slide\d+\.xml$/.test(f)).sort((a,b) => num(a)-num(b)).map((name,i) => {
    const out = all(xml(name),'p:sp').flatMap(shape => {
      const title = /title/i.test(first(shape,'p:ph')?.getAttribute('type') || '');
      return all(shape,'a:p').map(p => {
        const runs = all(p,'a:r').map(r => { const pr = first(r,'a:rPr'); return {text:first(r,'a:t')?.textContent || '', size:(+pr?.getAttribute('sz') || 1800)/100, bold:pr?.getAttribute('b') === '1'}; });
        return line({runs, level:title ? 2 : 0}, 18);
      });
    }).filter(Boolean);
    return `### Slide ${i+1}\n\n${out.join('\n\n')}`;
  }).join('\n\n');
}
export function table(rows){
  if(!rows.length) return '';
  const n = Math.max(...rows.map(r => r.length));
  const row = r => '| '+Array.from({length:n}, (_,i) => String(r[i] ?? '').replace(/\|/g,'\\|').replace(/\s+/g,' ')).join(' | ')+' |';
  return [row(rows[0]), '|'+' --- |'.repeat(n), ...rows.slice(1).map(row)].join('\n');
}
