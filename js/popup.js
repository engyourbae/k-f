// Penyambung saja; logika popup ada di rust/src/popup.rs
import init, {popup as tampil, icon} from '../wasm/kecilin.js';
await init();
export const popup = (judul, isi = '', opsi) => tampil(String(judul), String(isi), opsi);
export {icon};
