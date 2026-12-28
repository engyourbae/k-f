//! IndexedDB riwayat: satu kunci per file, jadi tidak saling menimpa
use crate::dom::*;
use js_sys::Promise;
use wasm_bindgen::JsValue;

async fn buka() -> Result<JsValue, JsValue> {
    tunggu(Promise::new(&mut |ok, gagal| {
        let r = call(&global("indexedDB"), "open", &["kecilin-riwayat".into(), 1.into()]);
        let req = r.clone();
        set(&r, "onupgradeneeded", cb(move |_| { call(&get(&req, "result"), "createObjectStore", &["f".into(), obj(&[("keyPath", "id".into())])]); }));
        let req = r.clone();
        set(&r, "onsuccess", cb(move |_| { let _ = ok.call1(&JsValue::NULL, &get(&req, "result")); }));
        set(&r, "onerror", gagal);
    }).into()).await
}

pub async fn jalankan(mode: &str, f: impl FnOnce(&JsValue) -> JsValue) -> Result<JsValue, JsValue> {
    let t = call(&buka().await?, "transaction", &["f".into(), mode.into()]);
    let q = f(&call(&t, "objectStore", &["f".into()]));
    tunggu(Promise::new(&mut |ok, gagal| {
        set(&t, "oncomplete", ok);
        set(&t, "onerror", gagal.clone());
        set(&t, "onabort", gagal);
    }).into()).await?;
    Ok(get(&q, "result"))
}
