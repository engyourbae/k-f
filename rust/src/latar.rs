//! Hapus latar: olah piksel dan pengelola worker (dulu di js/app.js, js/edit.js, js/bg.js)
use crate::dom::*;
use js_sys::{Array, Error, Function, Object, Promise, Reflect, Uint8Array, Uint8ClampedArray};
use std::cell::RefCell;
use wasm_bindgen::{prelude::*, JsCast};

/// Beri nomor tiap gumpalan yang tersambung; hasilnya (nomor tiap piksel, ukuran tiap gumpalan)
fn gumpal(a: &[u8], w: usize, h: usize) -> (Vec<usize>, Vec<usize>) {
    let n = w * h;
    let (mut label, mut sizes, mut stack) = (vec![0usize; n], vec![0usize], Vec::new());
    for s in 0..n {
        if a[s] == 0 || label[s] != 0 { continue; }
        let id = sizes.len();
        let mut count = 0;
        label[s] = id;
        stack.push(s);
        while let Some(p) = stack.pop() {
            count += 1;
            let dekat = [(p % w > 0).then(|| p - 1), (p % w < w - 1).then(|| p + 1), p.checked_sub(w), (p + w < n).then(|| p + w)];
            for q in dekat.into_iter().flatten() {
                if a[q] != 0 && label[q] == 0 { label[q] = id; stack.push(q); }
            }
        }
        sizes.push(count);
    }
    (label, sizes)
}

/// Penghalus tepi otomatis
fn haluskan(d: &mut [u8], w: usize, h: usize) {
    let n = w * h;
    let mut a: Vec<u8> = (0..n).map(|i| {
        let t = ((d[i * 4 + 3] as f64 - 35.0) / 180.0).clamp(0.0, 1.0);
        (255.0 * t * t * (3.0 - 2.0 * t)) as u8
    }).collect();
    let (label, sizes) = gumpal(&a, w, h);
    let besar = *sizes.iter().max().unwrap_or(&0) as f64;
    for i in 0..n { if (sizes[label[i]] as f64) < besar * 0.02 { a[i] = 0; } }
    for i in 0..n {
        let c = a[i];
        let low = c
            .min(if i % w > 0 { a[i - 1] } else { c })
            .min(if i % w < w - 1 { a[i + 1] } else { c })
            .min(if i >= w { a[i - w] } else { c })
            .min(if i + w < n { a[i + w] } else { c });
        d[i * 4 + 3] = ((c as f32 + low as f32) / 2.0).round_ties_even() as u8;
    }
}

/// Kikis (grow=false) atau lebarkan (grow=true), mendatar lalu tegak
fn morph(src: &[u8], w: usize, h: usize, r: usize, grow: bool) -> Vec<u8> {
    let pass = |from: &[u8], len: usize, lines: usize, step: usize, line: usize| {
        let mut out = vec![0u8; w * h];
        for l in 0..lines {
            for i in 0..len {
                let mut rentang = i.saturating_sub(r)..=(i + r).min(len - 1);
                let ada = |j: usize| from[l * line + j * step] != 0;
                let v = if grow { rentang.any(ada) } else { rentang.all(ada) };
                out[l * line + i * step] = v as u8;
            }
        }
        out
    };
    pass(&pass(src, w, h, 1, w), h, w, w, 1)
}

/// Slider "Bersihkan otomatis": alpha jadi 255 atau 0
#[wasm_bindgen]
pub fn saring_gumpalan(mut d: Vec<u8>, w: usize, h: usize, strength: f64) -> Vec<u8> {
    let n = w * h;
    let limit = 10.0 + strength * 2.0;
    let r = (strength / 14.0).round() as usize;
    let solid: Vec<u8> = (0..n).map(|i| (d[i * 4 + 3] as f64 > limit) as u8).collect();
    let mut core = morph(&solid, w, h, r, false);
    let (label, sizes) = gumpal(&core, w, h);
    let min = *sizes.iter().max().unwrap_or(&0) as f64 * (0.01 + strength * 0.0024);
    for i in 0..n { core[i] = (label[i] != 0 && sizes[label[i]] as f64 >= min) as u8; }
    let keep = morph(&core, w, h, r + 1, true);
    for i in 0..n { d[i * 4 + 3] = if keep[i] != 0 && solid[i] != 0 { 255 } else { 0 }; }
    d
}

/// Latar polos: hapus warna yang tersambung dari tepi foto
#[wasm_bindgen]
pub fn hapus_polos(mut d: Vec<u8>, w: usize, h: usize) -> Vec<u8> {
    let rgb = |d: &[u8], p: usize| [d[p * 4] as f32, d[p * 4 + 1] as f32, d[p * 4 + 2] as f32];
    let sudut = [0, w - 1, (h - 1) * w, w * h - 1].map(|p| rgb(&d, p));
    let (mut seen, mut stack) = (vec![false; w * h], Vec::new());
    let mut add = |d: &[u8], stack: &mut Vec<usize>, p: usize| {
        if seen[p] { return; }
        seen[p] = true;
        let c = rgb(d, p);
        if sudut.iter().any(|s| (0..3).map(|k| (c[k] - s[k]).powi(2)).sum::<f32>() < 42.0 * 42.0) { stack.push(p); }
    };
    for i in 0..w { add(&d, &mut stack, i); add(&d, &mut stack, (h - 1) * w + i); }
    for j in 0..h { add(&d, &mut stack, j * w); add(&d, &mut stack, j * w + w - 1); }
    while let Some(p) = stack.pop() {
        let i = p % w;
        d[p * 4 + 3] = 0;
        if i > 0 { add(&d, &mut stack, p - 1); }
        if i < w - 1 { add(&d, &mut stack, p + 1); }
        if p >= w { add(&d, &mut stack, p - w); }
        if p < w * (h - 1) { add(&d, &mut stack, p + w); }
    }
    d
}

// ---- kanvas ----
pub fn ukuran(c: &JsValue) -> (f64, f64) { (get(c, "width").as_f64().unwrap_or(0.0), get(c, "height").as_f64().unwrap_or(0.0)) }
pub fn kanvas(w: f64, h: f64) -> JsValue { el("canvas", &[("width", w.into()), ("height", h.into())], &[]) }
pub fn konteks(c: &JsValue) -> JsValue { call(c, "getContext", &["2d".into(), obj(&[("willReadFrequently", true.into())])]) }
pub fn gambar(x: &JsValue, s: &JsValue, l: f64, t: f64, w: f64, h: f64) { call(x, "drawImage", &[s.clone(), l.into(), t.into(), w.into(), h.into()]); }
pub fn salin(s: &JsValue, w: f64, h: f64) -> JsValue {
    let c = kanvas(w, h);
    gambar(&konteks(&c), s, 0.0, 0.0, w, h);
    c
}
pub fn piksel(c: &JsValue) -> (Vec<u8>, usize, usize) {
    let (w, h) = ukuran(c);
    let img = call(&konteks(c), "getImageData", &[0.into(), 0.into(), w.into(), h.into()]);
    (get(&img, "data").unchecked_into::<Uint8ClampedArray>().to_vec(), w as usize, h as usize)
}
pub fn tulis(c: &JsValue, px: &[u8], w: usize, h: usize) -> Result<(), JsValue> {
    let args = Array::of3(&Uint8ClampedArray::from(px), &(w as u32).into(), &(h as u32).into());
    let img = Reflect::construct(global("ImageData").unchecked_ref::<Function>(), &args)?;
    call(&konteks(c), "putImageData", &[img, 0.into(), 0.into()]);
    Ok(())
}
pub async fn kanvas_dari(blob: &JsValue, max: f64) -> Result<JsValue, JsValue> {
    let pic = tunggu(call_hasil(&js_sys::global(), "createImageBitmap", &[blob.clone()])?).await?;
    let (w, h) = ukuran(&pic);
    let k = (max / w.max(h)).min(1.0);
    let c = salin(&pic, (w * k).round(), (h * k).round());
    call(&pic, "close", &[]);
    Ok(c)
}
pub async fn png(c: &JsValue) -> Result<JsValue, JsValue> {
    let c = c.clone();
    let p = Promise::new(&mut |res, _| { call(&c, "toBlob", &[res.into(), "image/png".into()]); });
    tunggu(p.into()).await
}

// ---- worker ----
thread_local! {
    static WORKER: RefCell<JsValue> = RefCell::new(JsValue::UNDEFINED);
    static BATAL: RefCell<Option<Function>> = RefCell::new(None);
}

fn matikan() {
    let w = WORKER.with(|w| w.replace(JsValue::UNDEFINED));
    if w.is_object() { call(&w, "terminate", &[]); }
}

#[wasm_bindgen]
pub fn batal_hapus_latar() {
    if let Some(rej) = BATAL.with(|b| b.borrow_mut().take()) {
        matikan();
        let _ = rej.call1(&JsValue::NULL, &Error::new("dibatalkan"));
    }
}

fn kirim(pesan: JsValue, say: Function) -> Promise {
    Promise::new(&mut |res, rej| {
        let mut worker = WORKER.with(|w| w.borrow().clone());
        if !worker.is_object() {
            let args = Array::of2(&"js/bg.js".into(), &obj(&[("type", "module".into())]));
            match Reflect::construct(global("Worker").unchecked_ref::<Function>(), &args) {
                Ok(w) => { worker = w; WORKER.with(|x| *x.borrow_mut() = worker.clone()); }
                Err(e) => { let _ = rej.call1(&JsValue::NULL, &e); return; }
            }
        }
        BATAL.with(|b| *b.borrow_mut() = Some(rej.clone()));
        let gagal = move |msg: &str| {
            BATAL.with(|b| b.borrow_mut().take());
            matikan();
            let _ = rej.call1(&JsValue::NULL, &Error::new(msg));
        };
        let habis = gagal.clone();
        let timer = call(&js_sys::global(), "setTimeout", &[cb(move |_| habis("terlalu lama")), 240000.into()]);
        let henti = move || { call(&js_sys::global(), "clearTimeout", &[timer.clone()]); };
        let (g, h) = (gagal.clone(), henti.clone());
        set(&worker, "onerror", cb(move |_| { h(); g("mesin berhenti, kemungkinan memori HP penuh"); }));
        let say = say.clone();
        set(&worker, "onmessage", cb(move |e| {
            let data = get(&e, "data");
            if let Some(t) = get(&data, "text").as_string() { let _ = say.call1(&JsValue::NULL, &t.into()); return; }
            henti();
            if let Some(err) = get(&data, "error").as_string() { gagal(&err); return; }
            BATAL.with(|b| b.borrow_mut().take());
            let _ = res.call1(&JsValue::NULL, &get(&data, "pixels"));
        }));
        call(&worker, "postMessage", &[pesan.clone()]);
    })
}

/// Foto asli hanya dibuka sekali; setelah itu yang dikirim dan diterima piksel mentah
#[wasm_bindgen]
pub async fn hapus_latar(file: JsValue, mode: String, say: Function) -> Result<JsValue, JsValue> {
    let asli = kanvas_dari(&file, 2048.0).await?;
    let (w, h) = ukuran(&asli);
    let k = (1024.0 / w.max(h)).min(1.0);
    let kecil = salin(&asli, (w * k).round(), (h * k).round());
    let (px, mw, mh) = piksel(&kecil);
    let pesan: JsValue = Object::new().into();
    set(&pesan, "mode", mode.as_str());
    set(&pesan, "width", mw as u32);
    set(&pesan, "height", mh as u32);
    set(&pesan, "pixels", Uint8Array::from(px.as_slice()));
    let hasil = tunggu(kirim(pesan, say.clone()).into()).await?;
    // mesin berat dilepas dulu supaya memori HP lega
    if mode == "object" { matikan(); }
    let _ = say.call1(&JsValue::NULL, &"Menghaluskan tepi…".into());
    let mut d = Uint8Array::new(&hasil).to_vec();
    if d.len() != mw * mh * 4 { return Err(Error::new("hasil mesin tidak lengkap").into()); }
    haluskan(&mut d, mw, mh);
    tulis(&kecil, &d, mw, mh)?;
    let x = konteks(&asli);
    set(&x, "globalCompositeOperation", "destination-in");
    gambar(&x, &kecil, 0.0, 0.0, w, h);
    png(&asli).await
}

#[wasm_bindgen]
pub fn lepas_mesin() { matikan(); }
