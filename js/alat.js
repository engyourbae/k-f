// Penyambung saja; menu Alat ada di rust/src/alat.rs
import './riwayat.js';
import init, {alat_mulai, alat_tutup} from '../wasm/kecilin.js';
await init();
alat_mulai(grup => {
  let tutup;
  const tunda = setTimeout(() => { tutup = window.kerangka?.(); }, 150);
  return import(`./alat-${grup}.js`).finally(() => { clearTimeout(tunda); tutup?.(); });
}, url => import(url));
export const closeTool = alat_tutup;
