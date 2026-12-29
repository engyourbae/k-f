//! Daftar slider dan template Filter-in, pembungkus ImageData (dulu js/filter.js)
use crate::dom::*;
use js_sys::{Array, Function, Reflect, Uint8ClampedArray};
use wasm_bindgen::{prelude::*, JsCast};

const DATA: &str = r#"{
"SLIDERS":[["sharp","Tajam",0,100],["smooth","Mulus",0,100],["clarity","Jernih",0,100],
["exposure","Terang",-100,100],["contrast","Kontras",-100,100],["saturation","Warna",-100,100],
["temp","Hangat",-100,100],["tint","Rona merah muda",-100,100],["shadows","Bayangan",-100,100],
["highlights","Sorotan",-100,100],["fade","Pudar film",0,100],["vignette","Tepi gelap",0,100]],
"DETAIL":["sharp","smooth","clarity"],
"TEMPLATES":[
["HD jernih",{"auto":65,"saturation":10,"contrast":10,"shadows":8}],
["Asli",{}],
["Anti pucat",{"auto":100,"saturation":18,"contrast":8}],
["Cerah segar",{"exposure":12,"saturation":20,"shadows":20,"temp":4}],
["Hangat lembut",{"temp":28,"contrast":-4,"shadows":15,"saturation":8,"highlights":-15}],
["Sejuk bersih",{"temp":-22,"exposure":8,"contrast":10,"highlights":-10}],
["Tegas",{"contrast":28,"saturation":28,"shadows":-10,"vignette":15}],
["Film pudar",{"fade":35,"temp":12,"saturation":-15,"vignette":20}],
["Hitam putih",{"saturation":-100,"contrast":20}]]}"#;

const KEYS: [&str; 10] = ["auto", "exposure", "contrast", "saturation", "temp", "tint", "shadows", "highlights", "fade", "vignette"];

#[wasm_bindgen]
pub fn konstanta_filter() -> Result<JsValue, JsValue> { js_sys::JSON::parse(DATA) }

fn angka(o: &JsValue, k: &str) -> f32 { get(o, k).as_f64().unwrap_or(0.0) as f32 }

fn baca(img: &JsValue) -> (Vec<u8>, usize, usize) {
    let data = get(img, "data").unchecked_into::<Uint8ClampedArray>().to_vec();
    (data, angka(img, "width") as usize, angka(img, "height") as usize)
}

fn gambar(px: &[u8], w: usize, h: usize) -> Result<JsValue, JsValue> {
    let args = Array::of3(&Uint8ClampedArray::from(px), &(w as u32).into(), &(h as u32).into());
    Reflect::construct(global("ImageData").unchecked_ref::<Function>(), &args)
}

#[wasm_bindgen]
pub fn detail_foto(img: JsValue, atur: JsValue) -> Result<JsValue, JsValue> {
    let (d, w, h) = baca(&img);
    let px = crate::detail::detail(&d, w, h, angka(&atur, "sharp"), angka(&atur, "smooth"), angka(&atur, "clarity"));
    gambar(&px, w, h)
}

#[wasm_bindgen]
pub fn warna_foto(img: JsValue, look: JsValue, power: f32) -> Result<JsValue, JsValue> {
    let (d, w, h) = baca(&img);
    let nilai = KEYS.map(|k| angka(&look, k));
    gambar(&crate::warna::color(&d, w, h, &nilai, power), w, h)
}
