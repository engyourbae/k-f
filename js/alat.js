// Penyambung saja; menu Alat ada di rust/src/alat.rs
import './riwayat.js';
import init, {alat_mulai, alat_tutup} from '../wasm/kecilin.js';
await init();
alat_mulai(grup => import(`./alat-${grup}.js`), url => import(url));
export const closeTool = alat_tutup;
