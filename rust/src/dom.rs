//! Penyambung kecil ke objek browser
use js_sys::{Array, Function, Object, Promise, Reflect};
use wasm_bindgen::{prelude::*, JsCast};
use wasm_bindgen_futures::JsFuture;

pub fn global(k: &str) -> JsValue { get(&js_sys::global(), k) }
pub fn get(o: &JsValue, k: &str) -> JsValue { Reflect::get(o, &k.into()).unwrap_or(JsValue::UNDEFINED) }
pub fn set(o: &JsValue, k: &str, v: impl Into<JsValue>) { let _ = Reflect::set(o, &k.into(), &v.into()); }
pub fn call(o: &JsValue, m: &str, a: &[JsValue]) -> JsValue {
    let args: Array = a.iter().collect();
    get(o, m).unchecked_into::<Function>().apply(o, &args).unwrap_or(JsValue::UNDEFINED)
}
pub fn obj(p: &[(&str, JsValue)]) -> JsValue {
    let o: JsValue = Object::new().into();
    for (k, v) in p { set(&o, k, v.clone()); }
    o
}
pub fn cb(f: impl FnMut(JsValue) + 'static) -> JsValue { Closure::<dyn FnMut(JsValue)>::new(f).into_js_value() }
pub fn el(tag: &str, props: &[(&str, JsValue)], kids: &[JsValue]) -> JsValue {
    let n = call(&global("document"), "createElement", &[tag.into()]);
    for (k, v) in props { set(&n, k, v.clone()); }
    for c in kids { call(&n, "append", &[c.clone()]); }
    n
}
pub async fn tunggu(p: JsValue) -> Result<JsValue, JsValue> { JsFuture::from(p.unchecked_into::<Promise>()).await }
/// Seperti call, tapi error dari JavaScript diteruskan
pub fn call_hasil(o: &JsValue, m: &str, a: &[JsValue]) -> Result<JsValue, JsValue> {
    let args: Array = a.iter().collect();
    get(o, m).unchecked_into::<Function>().apply(o, &args)
}
