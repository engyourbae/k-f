//! Satu popup SVG untuk seluruh aplikasi, pengganti popup bawaan HP
use crate::dom::*;
use js_sys::Promise;
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn icon(name: &str) -> JsValue {
    let buat = |tag: &str| call(&global("document"), "createElementNS", &["http://www.w3.org/2000/svg".into(), tag.into()]);
    let atur = |n: &JsValue, k: &str, v: &str| { call(n, "setAttribute", &[k.into(), v.into()]); };
    let (s, u) = (buat("svg"), buat("use"));
    atur(&s, "class", "i big");
    atur(&s, "aria-hidden", "true");
    atur(&u, "href", &format!("#{name}"));
    call(&s, "append", &[u]);
    s
}

#[wasm_bindgen]
pub fn popup(title: String, message: String, opsi: JsValue) -> Promise {
    let pakai = |k: &str, d: &str| get(&opsi, k).as_string().unwrap_or_else(|| d.into());
    let (symbol, yes, no) = (pakai("symbol", "star"), pakai("yes", "Oke"), pakai("no", "Batal"));
    Promise::new(&mut |res, _| {
        let d = el("dialog", &[], &[]);
        let tutup = |d: &JsValue, res: &js_sys::Function, ok: bool| {
            call(d, "remove", &[]);
            let _ = res.call1(&JsValue::NULL, &ok.into());
        };
        let tombol = |label: &str, ok: bool| {
            let (d, res) = (d.clone(), res.clone());
            let klik = cb(move |_| { call(&d, "close", &[]); tutup(&d, &res, ok); });
            el("button", &[("type", "button".into()), ("textContent", label.into()), ("className", if ok { "on" } else { "" }.into()), ("onclick", klik)], &[])
        };
        let row = el("div", &[("className", "grid2".into())], &[tombol(&no, false), tombol(&yes, true)]);
        let (dd, rr) = (d.clone(), res.clone());
        set(&d, "oncancel", cb(move |_| tutup(&dd, &rr, false)));
        for n in [icon(&symbol), el("h3", &[("textContent", title.as_str().into())], &[]), el("p", &[("textContent", message.as_str().into())], &[]), row] {
            call(&d, "append", &[n]);
        }
        call(&get(&global("document"), "body"), "append", &[d.clone()]);
        call(&d, "showModal", &[]);
    })
}
