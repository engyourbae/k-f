//! Perjelas foto: perbesaran biasa atau AI ESRGAN-medium 2x (dulu js/hd.js)
use crate::dom::*;
use js_sys::{Array, Error, Function, Object, Promise, Reflect};
use std::cell::RefCell;
use wasm_bindgen::{prelude::*, JsCast};

thread_local!(static UPSCALER: RefCell<JsValue> = RefCell::new(JsValue::UNDEFINED));

#[wasm_bindgen]
pub fn draw(source: JsValue, w: f64, h: f64) -> JsValue {
    let (w, h) = (w.round(), h.round());
    let c = el("canvas", &[("width", w.into()), ("height", h.into())], &[]);
    let x = call(&c, "getContext", &["2d".into(), obj(&[("willReadFrequently", true.into())])]);
    set(&x, "imageSmoothingQuality", "high");
    set(&x, "fillStyle", "#fff");
    let kotak = [0.into(), 0.into(), w.into(), h.into()];
    call(&x, "fillRect", &kotak);
    call(&x, "drawImage", &[source, 0.into(), 0.into(), w.into(), h.into()]);
    c
}

async fn script(src: &str) -> Result<(), JsValue> {
    let doc = global("document");
    let ada = call(&doc, "querySelector", &[format!("script[src=\"{src}\"]").into()]);
    if ada.is_object() { return Ok(()); }
    let janji = Promise::new(&mut |res, rej| {
        let s = el("script", &[("src", src.into())], &[]);
        set(&s, "onload", res);
        let gagal = s.clone();
        set(&s, "onerror", cb(move |_| {
            call(&gagal, "remove", &[]);
            let _ = rej.call1(&JsValue::NULL, &Error::new("gagal memuat mesin"));
        }));
        call(&get(&doc, "head"), "append", &[s]);
    });
    tunggu(janji.into()).await.map(|_| ())
}

#[wasm_bindgen]
pub async fn ai_upscale(canvas: JsValue, progress: JsValue, signal: JsValue) -> Result<JsValue, JsValue> {
    for f in ["tf.min.js", "medium/esrgan2x.js", "upscaler.min.js"] { script(&format!("vendor/hd/{f}")).await?; }
    let mut up = UPSCALER.with(|u| u.borrow().clone());
    if up.is_undefined() {
        let model = Object::assign(&Object::new(), global("ESRGANMedium2x").unchecked_ref());
        set(&model, "path", "vendor/hd/medium/model.json");
        let args = Array::of1(&obj(&[("model", model.into())]));
        up = Reflect::construct(global("Upscaler").unchecked_ref::<Function>(), &args)?;
        UPSCALER.with(|u| *u.borrow_mut() = up.clone());
    }
    let opsi = obj(&[("patchSize", 64.into()), ("padding", 4.into()), ("awaitNextFrame", true.into()),
        ("output", "base64".into()), ("progress", progress), ("signal", signal)]);
    let url = tunggu(call_hasil(&up, "upscale", &[canvas, opsi])?).await?;
    let img = Reflect::construct(global("Image").unchecked_ref::<Function>(), &Array::new())?;
    set(&img, "src", url);
    tunggu(call_hasil(&img, "decode", &[])?).await?;
    let (w, h) = (get(&img, "width"), get(&img, "height"));
    Ok(draw(img, w.as_f64().unwrap_or(0.0), h.as_f64().unwrap_or(0.0)))
}
