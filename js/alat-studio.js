// Penyambung saja; editor ada di rust/src/studio.rs dan render.rs
import * as M from '../vendor/mediabunny.min.mjs';
import init, {studio} from '../wasm/kecilin.js';
await init();
globalThis.kImpor = p => import(p);
export default {
  studio:{note:'Gabung beberapa part video jadi satu, dengan transisi, teks, dan musik.', custom:(card, api) => studio(card, api, M)}
};
