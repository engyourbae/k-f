// Riwayat semua file: tiap item punya kunci sendiri, jadi tidak saling menimpa
import {popup} from './popup.js';

const db = new Promise((res, rej) => {
  const r = indexedDB.open('kecilin-riwayat', 1);
  r.onupgradeneeded = () => r.result.createObjectStore('f', {keyPath:'id'});
  r.onsuccess = () => res(r.result); r.onerror = () => rej(r.error);
});
async function run(mode, fn){
  const t = (await db).transaction('f', mode), q = fn(t.objectStore('f'));
  return new Promise((res, rej) => { t.oncomplete = () => res(q?.result); t.onerror = t.onabort = () => rej(t.error); });
}
const sesi = +sessionStorage.getItem('sesi') || Date.now();
sessionStorage.setItem('sesi', sesi);

export function catat(blob, name, id = `${Date.now()}-${Math.random().toString(36).slice(2,7)}`, jenis = 'Hasil'){
  return run('readwrite', s => s.put({id, blob, name, jenis, sesi, waktu:Date.now()})).catch(() => popup('Riwayat penuh', 'Memori perangkat tidak cukup. Hapus sebagian riwayat.', {symbol:'trash'}));
}
// Semua unggahan (pilih file atau seret) ikut dicatat
const unggah = list => [...list || []].forEach(f => catat(f, f.name, undefined, 'Unggahan'));
addEventListener('change', e => { if(e.target.type === 'file') unggah(e.target.files); }, true);
addEventListener('drop', e => unggah(e.dataTransfer?.files), true);

const el = (tag, props = {}, ...kids) => { const n = Object.assign(document.createElement(tag), props); n.append(...kids); return n; };
const button = (textContent, onclick, className = '') => el('button', {type:'button', textContent, onclick, className});
const dialog = el('dialog', {id:'riwayat'});
document.body.append(dialog);
let items = [], urls = [];
const picked = new Set();

async function hapus(list, judul){
  if(!list.length) return;
  dialog.close();
  if(await popup(judul, `${list.length} file akan dihapus permanen dari riwayat.`, {symbol:'trash', yes:'Hapus'})){
    await run('readwrite', s => { list.forEach(x => s.delete(x.id)); });
    list.forEach(x => picked.delete(x.id));
  }
  open();
}
function unduh(x){
  const url = URL.createObjectURL(x.blob);
  el('a', {href:url, download:x.name}).click();
  setTimeout(() => URL.revokeObjectURL(url), 10000);
}
function media(x){
  const jenis = x.blob.type.split('/')[0];
  if(jenis !== 'image' && jenis !== 'video') return el('b', {textContent:x.name.split('.').pop().toUpperCase()});
  const src = URL.createObjectURL(x.blob); urls.push(src);
  return jenis === 'image' ? el('img', {src, alt:''}) : el('video', {src, muted:true, controls:true, preload:'metadata'});
}
function draw(){
  urls.forEach(URL.revokeObjectURL); urls = [];
  const chosen = () => items.filter(x => picked.has(x.id));
  const del = button('', () => hapus(chosen(), 'Hapus yang dicentang?'), 'red');
  const count = () => { del.textContent = `Hapus terpilih (${picked.size})`; del.disabled = !picked.size; };
  const all = button(items.length && picked.size === items.length ? 'Batal centang' : 'Centang semua', () => {
    const full = picked.size === items.length; picked.clear(); if(!full) items.forEach(x => picked.add(x.id)); draw();
  });
  const groups = [...new Set(items.map(x => x.sesi))].map(id => {
    const list = items.filter(x => x.sesi === id);
    const title = id === sesi ? 'Sesi ini' : new Date(id).toLocaleString('id-ID', {dateStyle:'medium', timeStyle:'short'});
    return el('section', {},
      el('div', {className:'kepala'}, el('h3', {textContent:title}), button('Hapus sesi ini', () => hapus(list, `Hapus semua di ${title}?`), 'red')),
      ...list.map(x => {
        const check = el('input', {type:'checkbox', checked:picked.has(x.id), ariaLabel:'Pilih '+x.name});
        check.onchange = () => { check.checked ? picked.add(x.id) : picked.delete(x.id); count(); };
        return el('figure', {}, check, media(x),
          el('figcaption', {}, el('span', {textContent:x.name}), el('small', {textContent:`${x.jenis}, ${(x.blob.size/1048576).toFixed(2)} MB`})),
          button('Unduh', () => unduh(x)), button('Hapus', () => hapus([x], 'Hapus file ini?'), 'red'));
      }));
  });
  count();
  dialog.replaceChildren(
    el('div', {className:'kepala'}, el('h2', {textContent:'Riwayat file'}), button('Tutup', () => dialog.close())),
    el('div', {className:'kepala'}, all, del, button('Hapus semua', () => hapus(items, 'Hapus seluruh riwayat?'), 'red')),
    ...(groups.length ? groups : [el('p', {textContent:'Belum ada file. Unggah atau buat sesuatu dulu.'})]));
}
async function open(){
  items = (await run('readonly', s => s.getAll())).sort((a, b) => b.waktu - a.waktu);
  draw(); if(!dialog.open) dialog.showModal();
}
dialog.onclose = () => { urls.forEach(URL.revokeObjectURL); urls = []; };
document.getElementById('lib').onclick = () => { picked.clear(); open(); };
