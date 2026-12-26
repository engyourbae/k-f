// Menu Alat: modul tiap kelompok baru dimuat saat dibuka, dilepas saat ditinggal
const box = document.getElementById('toolbox');
const LIST = [
  ['pdf','merge','Gabung jadi PDF'],['pdf','pdfzip','Kompres PDF'],['pdf','pdf2word','PDF ke Word'],['pdf','word2pdf','Word ke PDF'],
  ['pdf','pdf2excel','PDF ke Excel'],['pdf','text','PDF, Word, Excel, PPT ke TXT / MD'],['pdf','excel2pdf','Excel ke PDF'],['media','photo','Kompres foto'],['media','mp3','MP4 ke MP3'],
  ['media','joinmp3','Gabung MP3'],['media','joinmp4','Gabung MP4'],['media','zip','Jadikan Zip'],
  ['extra','scan','Scanner dokumen'],['extra','ocr','Foto ke teks'],['qr','qr','Buat kode QR'],['qr','scanqr','Scan kode QR'],['qr','terjemah','Terjemah Inggris–Indonesia'],['extra','split','Ambil halaman PDF']];
// Simpan isi tiap alat supaya tidak hilang saat refresh
const db = () => new Promise((res,rej) => { const r = indexedDB.open('kecilin',1); r.onupgradeneeded = () => r.result.createObjectStore('kv'); r.onsuccess = () => res(r.result); r.onerror = () => rej(r.error); });
async function store(mode, fn){ const d = await db(); return new Promise(res => { const t = d.transaction('kv',mode), q = fn(t.objectStore('kv')); t.oncomplete = () => { d.close(); res(q.result); }; t.onerror = t.onabort = () => { d.close(); res(); }; }); }
let cleanups = [];
const SITES = [['Unduh TikTok','https://cobalt.tools/'],['Unduh YouTube','https://ytmp3s.lt/']];
let urls = [], run = 0;
const el = (tag, props) => Object.assign(document.createElement(tag), props);
const skeleton = () => box.innerHTML = '<div class="card skel"><i></i><i></i><i></i></div>';
export function closeTool(){ run++; cleanups.forEach(f => f()); cleanups = []; urls.forEach(URL.revokeObjectURL); urls = []; menu(); }
function menu(){
  const grid = el('div', {className:'grid2'});
  grid.append(...LIST.map(([group,id,name]) => el('button', {type:'button', className:'tool', textContent:name, onclick:() => open(group,id,name)})));
  const outside = el('div', {className:'grid2'});
  outside.append(...SITES.map(([name, url]) => el('button', {type:'button', className:'tool', textContent:name, onclick:() => warn(name, url)})));
  box.replaceChildren(el('h2', {textContent:'Semua alat'}), grid, el('h2', {textContent:'Unduh lewat situs luar'}), outside);
}
// Persetujuan dulu sebelum membuka situs pihak ketiga
function warn(name, url){
  const d = el('dialog'), row = el('div', {className:'grid2'});
  const close = () => { d.close(); d.remove(); };
  row.append(el('button', {type:'button', textContent:'Batal', onclick:close}),
    el('button', {type:'button', className:'on', textContent:'Setuju', onclick:() => { window.open(url, '_blank', 'noopener,noreferrer'); close(); }}));
  d.append(el('h3', {textContent:name}),
    el('p', {textContent:`Kamu akan membuka ${new URL(url).hostname}, aplikasi web pihak ketiga yang bukan milik Kecilin.`}),
    el('p', {textContent:'Jangan login, jangan izinkan notifikasi, dan jangan pasang apa pun. Kalau ada yang mencurigakan, segera keluar.'}),
    el('p', {textContent:'Unduh hanya videomu sendiri atau yang diizinkan pemiliknya.'}), row);
  d.oncancel = () => d.remove();
  document.body.append(d); d.showModal();
}
async function open(group, id, name){
  const mine = ++run; skeleton(); scrollTo(0,0); localStorage.setItem('tool', id);
  let tool;
  try{ tool = (await import(`./alat-${group}.js`)).default[id]; }
  catch(e){ menu(); return alertBox('Gagal memuat alat. Cek internet.'); }
  if(mine !== run) return;
  const saved = await store('readonly', o => o.get('alat:'+id)) || {};
  if(mine !== run) return;
  let files = saved.files || [], results = saved.results || [], cancel = 0;
  const orders = [];
  const sure = what => new Promise(res => {
    const d = el('dialog'), row = el('div', {className:'grid2'}), end = ok => { d.close(); d.remove(); res(ok); };
    row.append(el('button', {type:'button', textContent:'Batal', onclick:() => end(false)}), el('button', {type:'button', className:'on', textContent:'Hapus', onclick:() => end(true)}));
    d.append(el('h3', {textContent:'Hapus permanen?'}), el('p', {textContent:what}), row); d.oncancel = () => end(false); document.body.append(d); d.showModal();
  });
  const save = () => store('readwrite', o => o.put({files, results}, 'alat:'+id));
  const card = el('div', {className:'card'}), list = el('div'), status = el('p'), out = el('div');
  const input = el('input', {type:'file', accept:tool.accept || '', multiple:!!tool.multiple, hidden:true});
  const pick = el('label', {className:'btn wide', textContent:'Pilih file'}); pick.append(input);
  const go = el('button', {type:'button', className:'main', textContent:'Proses'});
  const button = (text, onclick) => el('button', {type:'button', textContent:text, onclick});
  const draw = () => {
    go.disabled = !files.length && !tool.text;
    list.replaceChildren(...files.map((f,i) => {
      const row = el('div', {className:'row'}), up = button('↑', () => { orders.push([...files]); undo.hidden = false; [files[i-1],files[i]] = [files[i],files[i-1]]; draw(); save(); });
      up.disabled = !i;
      row.append(el('span', {textContent:`${i+1}. ${f.name}`}), button('Lihat', () => show(f, f.name)), up, button('✕', async () => { if(await sure(f.name)){ files = files.filter(x => x !== f); orders.length = 0; undo.hidden = true; draw(); save(); } }));
      return row;
    }));
  };
  const drawOut = () => {
    urls.forEach(URL.revokeObjectURL); urls = [];
    out.replaceChildren(...results.map((r,i) => {
      const url = URL.createObjectURL(r.blob); urls.push(url);
      const row = el('div', {className:'result'}), grid = el('div', {className:'grid3'});
      grid.append(button('Lihat', () => show(r.blob, r.name)), el('a', {className:'btn', href:url, download:r.name, textContent:'Unduh'}),
        button('Hapus', async () => { if(await sure(r.name)){ results = results.filter(x => x !== r); drawOut(); save(); } }));
      row.append(el('p', {textContent:`${r.name} (${(r.blob.size/1024).toFixed(0)} KB)`}), grid);
      if(/\.(txt|md)$/.test(r.name)){
        const c = button('Salin teks '+r.name.split('.').pop().toUpperCase(), async () => {
          try{ await navigator.clipboard.writeText(await r.blob.text()); status.textContent = 'Teks disalin.'; }catch{ status.textContent = 'Gagal menyalin. Buka Lihat lalu salin manual.'; }
        });
        c.className = 'wide'; row.append(c);
      }
      return row;
    }));
    if(results.length > 1) out.prepend(button('Hapus semua hasil', async () => { if(!await sure('Semua hasil di alat ini')) return; results = []; drawOut(); save(); }));
  };
  const add = more => { results = [...more, ...results]; drawOut(); save(); status.textContent = 'Selesai. Tekan Lihat untuk memeriksa.'; };
  input.onchange = () => { files = tool.multiple ? [...files, ...input.files] : [...input.files]; input.value = ''; draw(); save(); };
  const undo = button('Urungkan urutan', () => { if(orders.length){ files = orders.pop(); draw(); save(); } undo.hidden = !orders.length; });
  undo.className = 'wide'; undo.hidden = true;
  const stop = button('Batalkan', () => { cancel++; stop.hidden = true; go.disabled = false; status.textContent = 'Dibatalkan.'; });
  stop.className = 'wide red'; stop.hidden = true;
  let number, text, select;
  card.append(el('h2', {textContent:name}), el('p', {textContent:tool.note}));
  if(tool.custom){
    tool.custom(card, {add, status, el, button, onClose:f => cleanups.push(f), load:() => store('readonly', o => o.get('scan')), keep:v => store('readwrite', o => v ? o.put(v,'scan') : o.delete('scan'))});
    card.append(status, out);
  } else {
    if(tool.text){ text = el('textarea', {rows:4, placeholder:tool.text, value:localStorage.getItem('text:'+id) || ''}); text.oninput = () => localStorage.setItem('text:'+id, text.value); card.append(text); }
    else card.append(pick, list);
    if(tool.select){
      // pilihan berupa tombol, bukan dropdown bawaan HP
      select = {value:tool.select[0][0]};
      const row = el('div', {className:'grid2'});
      row.append(...tool.select.map(([v,t]) => el('button', {type:'button', textContent:t, className:v === select.value ? 'on' : '', onclick:e => { select.value = v; [...row.children].forEach(c => c.classList.toggle('on', c === e.currentTarget)); }})));
      card.append(row);
    }
    if(tool.number){ const label = el('label', {textContent:tool.number[0]}); number = el('input', {type:tool.number[2] || 'number', value:tool.number[1]}); label.append(number); card.append(label); }
    card.append(go, stop, undo, status, out);
  }
  go.onclick = async () => {
    go.disabled = true; stop.hidden = false; status.textContent = 'Memproses…';
    const me = ++cancel;
    try{
      const made = await tool.run(files, t => { if(me === cancel) status.textContent = t; }, select?.value ?? number?.value, text?.value);
      if(mine === run && me === cancel) add(made);
    }catch(e){ if(me === cancel) status.textContent = 'Gagal: ' + e.message; }
    if(me === cancel){ go.disabled = false; stop.hidden = true; }
  };
  draw(); drawOut();
  box.replaceChildren(button('‹ Semua alat', () => { localStorage.removeItem('tool'); closeTool(); }), card);
}
async function show(blob, name){ (await import('./preview.js')).preview(blob, name); }
const alertBox = text => box.prepend(el('p', {textContent:text}));
menu();
const last = LIST.find(x => x[1] === localStorage.getItem('tool'));
if(last) open(...last);
