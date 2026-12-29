// Penyambung saja; logika popup ada di rust/src/popup.rs
import init, {popup as tampil, icon} from '../wasm/kecilin.js';
await init();
export const popup = (judul, isi = '', opsi) => tampil(String(judul), String(isi), opsi);
export {icon};

// Semua unduhan ditanyai nama dulu; ekstensi dipertahankan
const klik = HTMLAnchorElement.prototype.click;
let antre = Promise.resolve();
function ganti(a){
  const asal = a.download, data = fetch(a.href).then(r => r.blob()); // ambil sebelum URL dicabut
  antre = antre.then(() => new Promise(selesai => {
    const i = asal.lastIndexOf('.'), ext = i > 0 ? asal.slice(i) : '';
    const d = document.createElement('dialog');
    d.innerHTML = `<h3>Nama file</h3><input type="text"><p class="note"></p><div class="grid2"><button type="button">Batal</button><button type="button" class="on">Unduh</button></div>`;
    const input = d.querySelector('input'), [batal, ok] = d.querySelectorAll('button');
    input.value = ext ? asal.slice(0, i) : asal; d.querySelector('p').textContent = ext;
    const tutup = () => { d.close(); d.remove(); selesai(); };
    batal.onclick = tutup; d.oncancel = tutup;
    ok.onclick = async () => {
      const url = URL.createObjectURL(await data), b = document.createElement('a');
      b.href = url; b.download = (input.value.trim().replace(/[\\/:*?"<>|]/g, '-') || 'file') + ext;
      klik.call(b); setTimeout(() => URL.revokeObjectURL(url), 30000); tutup();
    };
    document.body.append(d); d.showModal();
  }));
}
document.addEventListener('click', e => { const a = e.target.closest?.('a[download]'); if(a){ e.preventDefault(); ganti(a); } }, true);
HTMLAnchorElement.prototype.click = function(){ if(this.download && !this.isConnected) ganti(this); else klik.call(this); };
