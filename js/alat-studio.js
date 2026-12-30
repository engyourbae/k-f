// Penyambung saja; editor ada di rust/src/studio.rs dan render.rs
import * as M from '../vendor/mediabunny.min.mjs';
import init, {studio, latar_warna} from '../wasm/kecilin.js';
await init();
globalThis.kImpor = p => import(p);
export default {
  latar:{note:'Hapus latar, ganti warna bebas, pas foto. Simpan PNG, JPG, SVG, PDF, atau Zip.', custom:card => latar_warna(card)},
  studio:{note:'Gabung beberapa part video jadi satu, dengan transisi, teks, dan musik.', custom:(card, api) => studio(card, api, M)}
};
