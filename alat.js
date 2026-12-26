// Menu Alat: modul tiap kelompok baru dimuat saat dibuka, dilepas saat ditinggal
const box = document.getElementById('toolbox');
const LIST = [
  ['pdf','merge','Gabung jadi PDF'],['pdf','pdfzip','Kompres PDF'],['pdf','pdf2word','PDF ke Word'],['pdf','word2pdf','Word ke PDF'],
  ['pdf','pdf2excel','PDF ke Excel'],['pdf','excel2pdf','Excel ke PDF'],['media','photo','Kompres foto'],['media','mp3','MP4 ke MP3'],
  ['media','joinmp3','Gabung MP3'],['media','joinmp4','Gabung MP4'],['media','zip','Jadikan Zip']];
let urls = [], run = 0;
const el = (tag, props) => Object.assign(document.createElement(tag), props);
const skeleton = () => box.innerHTML = '<div class="card skel"><i></i><i></i><i></i></div>';
export function closeTool(){ run++; urls.forEach(URL.revokeObjectURL); urls = []; menu(); }
function menu(){
  const grid = el('div', {className:'grid2'});
  grid.append(...LIST.map(([group,id,name]) => el('button', {type:'button', className:'tool', textContent:name, onclick:() => open(group,id,name)})));
  box.replaceChildren(el('h2', {textContent:'Semua alat'}), grid);
}
async function open(group, id, name){
  const mine = ++run; skeleton(); scrollTo(0,0);
  let tool;
  try{ tool = (await import(`./alat-${group}.js`)).default[id]; }
  catch(e){ menu(); return alertBox('Gagal memuat alat. Cek internet.'); }
  if(mine !== run) return;
  let files = [];
  const card = el('div', {className:'card'}), list = el('div'), status = el('p'), out = el('div');
  const input = el('input', {type:'file', accept:tool.accept, multiple:!!tool.multiple, hidden:true});
  const pick = el('label', {className:'btn wide', textContent:'Pilih file'}); pick.append(input);
  const go = el('button', {type:'button', className:'main', textContent:'Proses', disabled:true});
  const draw = () => {
    go.disabled = !files.length;
    list.replaceChildren(...files.map((f,i) => {
      const row = el('div', {className:'row'});
      row.append(el('span', {textContent:`${i+1}. ${f.name}`}),
        el('button', {type:'button', textContent:'↑', ariaLabel:'Naikkan', disabled:!i, onclick:() => { [files[i-1],files[i]] = [files[i],files[i-1]]; draw(); }}),
        el('button', {type:'button', textContent:'✕', ariaLabel:'Hapus', onclick:() => { files.splice(i,1); draw(); }}));
      return row;
    }));
  };
  input.onchange = () => { files = tool.multiple ? [...files, ...input.files] : [...input.files]; input.value = ''; draw(); };
  let number;
  card.append(el('h2', {textContent:name}), el('p', {textContent:tool.note}), pick, list);
  if(tool.number){ const label = el('label', {textContent:tool.number[0]}); number = el('input', {type:'number', value:tool.number[1], min:1}); label.append(number); card.append(label); }
  card.append(go, status, out);
  go.onclick = async () => {
    go.disabled = true; out.replaceChildren(); status.textContent = 'Memproses…';
    try{
      const results = await tool.run(files, t => status.textContent = t, +number?.value);
      if(mine !== run) return;
      out.append(...results.map(r => {
        const url = URL.createObjectURL(r.blob); urls.push(url);
        return el('a', {className:'btn wide', href:url, download:r.name, textContent:`Unduh ${r.name} (${(r.blob.size/1024).toFixed(0)} KB)`});
      }));
      status.textContent = 'Selesai.';
    }catch(e){ status.textContent = 'Gagal: ' + e.message; }
    go.disabled = false;
  };
  box.replaceChildren(el('button', {type:'button', className:'wide', textContent:'‹ Semua alat', onclick:closeTool}), card);
}
const alertBox = text => box.prepend(el('p', {textContent:text}));
menu();
