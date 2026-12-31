//! Cubit dan geser di preview (logikanya di js/studio-tambahan.js)
use wasm_bindgen::JsValue;
pub fn pasang(panel: &JsValue) { crate::dom::call(&js_sys::global(), "kecilinGerak", &[panel.clone()]); }
