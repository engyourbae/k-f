//! IndexedDB riwayat: satu kunci per file, jadi tidak saling menimpa
use crate::dom::*;
use js_sys::Promise;
use wasm_bindgen::JsValue;

async fn buka(nama: &str, store: &str, kunci: bool) -> Result<JsValue, JsValue> {
    let (nama, store) = (nama.to_string(), store.to_string());
    tunggu(Promise::new(&mut |ok, gagal| {
        let r = call(&global("indexedDB"), "open", &[nama.as_str().into(), 1.into()]);
        let (req, store) = (r.clone(), store.clone());
        set(&r, "onupgradeneeded", cb(move |_| {
            let opsi = if kunci { obj(&[("keyPath", "id".into())]) } else { JsValue::UNDEFINED };
            call(&get(&req, "result"), "createObjectStore", &[store.as_str().into(), opsi]);
        }));
        let req = r.clone();
        set(&r, "onsuccess", cb(move |_| { let _ = ok.call1(&JsValue::NULL, &get(&req, "result")); }));
        set(&r, "onerror", gagal);
    }).into()).await
}

/// DB riwayat
pub async fn jalankan(mode: &str, f: impl FnOnce(&JsValue) -> JsValue) -> Result<JsValue, JsValue> {
    di("kecilin-riwayat", "f", true, mode, f).await
}

pub async fn di(nama: &str, store: &str, kunci: bool, mode: &str, f: impl FnOnce(&JsValue) -> JsValue) -> Result<JsValue, JsValue> {
    let db = buka(nama, store, kunci).await?;
    let t = call(&db, "transaction", &[store.into(), mode.into()]);
    let q = f(&call(&t, "objectStore", &[store.into()]));
    let selesai = tunggu(Promise::new(&mut |ok, gagal| {
        set(&t, "oncomplete", ok);
        set(&t, "onerror", gagal.clone());
        set(&t, "onabort", gagal);
    }).into()).await;
    call(&db, "close", &[]);
    selesai?;
    Ok(get(&q, "result"))
}
