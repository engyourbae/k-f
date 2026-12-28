// Penyambung saja; logika riwayat ada di rust/src/riwayat.rs
import init, {mulai, catat as simpan} from '../wasm/kecilin.js';
import {popup} from './popup.js';
await init();
mulai(popup);
export const catat = (blob, name, id, jenis) => simpan(blob, name, id, jenis);
