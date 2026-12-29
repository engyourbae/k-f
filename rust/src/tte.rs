//! Tanda tangan digital: gambar di kanvas, atau foto/upload lalu diluruskan dan latarnya dihapus
use crate::dom::*;
use crate::latar::{kanvas_dari, piksel, png, tulis};
use std::{cell::{Cell, RefCell}, rc::Rc};
use wasm_bindgen::prelude::*;

fn ctx(c: &JsValue) -> JsValue { call(c, "getContext", &["2d".into()]) }
fn salinan(c: &JsValue) -> JsValue {
    let n = el("canvas", &[("width", get(c, "width")), ("height", get(c, "height"))], &[]);
    call(&ctx(&n), "drawImage", &[c.clone(), 0.into(), 0.into()]);
    n
}
fn pasang(c: &JsValue, s: &JsValue) {
    set(c, "width", get(s, "width"));
    set(c, "height", get(s, "height"));
    call(&ctx(c), "drawImage", &[s.clone(), 0.into(), 0.into()]);
}
/// Kertas (terang) jadi transparan, tinta tetap
fn hapus_kertas(c: &JsValue) {
    let (mut d, w, h) = piksel(c);
    let luma: Vec<f32> = (0..w * h).map(|i| crate::luma(&d, i * 4)).collect();
    let mut urut = luma.clone();
    urut.sort_by(f32::total_cmp);
    let kertas = urut.get(urut.len() * 7 / 10).copied().unwrap_or(255.0);
    for (i, l) in luma.iter().enumerate() {
        let a = ((kertas - 25.0 - l) * 6.0).clamp(0.0, 255.0) as u8;
        d[i * 4 + 3] = d[i * 4 + 3].min(a);
    }
    let _ = tulis(c, &d, w, h);
}

type Atur = Rc<RefCell<Option<(JsValue, js_sys::Array, u32)>>>;

fn xy(p: &js_sys::Array, i: u32) -> (f64, f64) {
    let q = js_sys::Array::from(&p.get(i));
    (q.get(0).as_f64().unwrap_or(0.0), q.get(1).as_f64().unwrap_or(0.0))
}
/// Foto dengan garis dan 4 titik sudut yang bisa diseret
fn lukis_sudut(c: &JsValue, foto: &JsValue, p: &js_sys::Array) {
    pasang(c, foto);
    let x = ctx(c);
    let r = get(c, "width").as_f64().unwrap_or(900.0) / 30.0;
    set(&x, "strokeStyle", "#5b4bd6");
    set(&x, "fillStyle", "#5b4bd688");
    set(&x, "lineWidth", r / 5.0);
    call(&x, "beginPath", &[]);
    for i in 0..4 { let (a, b) = xy(p, i); call(&x, if i == 0 { "moveTo" } else { "lineTo" }, &[a.into(), b.into()]); }
    call(&x, "closePath", &[]);
    call(&x, "stroke", &[]);
    for i in 0..4 {
        let (a, b) = xy(p, i);
        call(&x, "beginPath", &[]);
        call(&x, "arc", &[a.into(), b.into(), r.into(), 0.into(), 7.into()]);
        call(&x, "fill", &[]);
    }
}

#[wasm_bindgen]
pub fn buka_tte() {
    let doc = get(&js_sys::global(), "document");
    let d = el("dialog", &[("id", "tte".into()), ("innerHTML", r#"<h3>Tanda tangan</h3><canvas width="900" height="400"></canvas>
<button type="button" class="main" data-a="pakai" hidden>Luruskan &amp; pakai</button>
<div class="grid2"><button type="button" data-a="undo">Undo</button><button type="button" data-a="redo">Redo</button></div>
<label>Foto kertas<input type="file" accept="image/*" capture="environment"></label><label>Upload gambar<input type="file" accept="image/*"></label>
<label><input type="checkbox" checked> Hapus background foto</label>
<p class="note">Gambar tanda tangan, bukan TTE tersertifikasi PSrE.</p>
<div class="grid2"><button type="button" data-a="bersih">Bersihkan</button><button type="button" class="main" data-a="unduh">Unduh PNG</button></div><button type="button" data-a="tutup">Tutup</button>"#.into())], &[]);
    call(&get(&doc, "body"), "append", &[d.clone()]);
    let c = call(&d, "querySelector", &["canvas".into()]);
    let (undo, redo) = (Rc::new(RefCell::new(Vec::<JsValue>::new())), Rc::new(RefCell::new(Vec::<JsValue>::new())));
    let gores = Rc::new(Cell::new(false));
    let atur: Atur = Rc::new(RefCell::new(None));
    // posisi pointer dalam piksel kanvas
    let titik = |c: &JsValue, e: &JsValue| {
        let r = call(c, "getBoundingClientRect", &[]);
        let n = |o: &JsValue, k: &str| get(o, k).as_f64().unwrap_or(0.0);
        let k = n(c, "width") / n(&r, "width").max(1.0);
        [((n(e, "clientX") - n(&r, "left")) * k).into(), ((n(e, "clientY") - n(&r, "top")) * k).into()]
    };
    let (cv, u, r, g, at) = (c.clone(), undo.clone(), redo.clone(), gores.clone(), atur.clone());
    set(&c, "onpointerdown", cb(move |e| {
        call(&cv, "setPointerCapture", &[get(&e, "pointerId")]);
        if let Some((_, p, pilih)) = at.borrow_mut().as_mut() {
            let t: [JsValue; 2] = titik(&cv, &e);
            let (px, py) = (t[0].as_f64().unwrap_or(0.0), t[1].as_f64().unwrap_or(0.0));
            let jarak = |i: &u32| { let (a, b) = xy(p, *i); (a - px).hypot(b - py) };
            *pilih = (0..4).min_by(|a, b| jarak(a).total_cmp(&jarak(b))).unwrap_or(0);
            g.set(true);
            return;
        }
        u.borrow_mut().push(salinan(&cv));
        r.borrow_mut().clear();
        g.set(true);
        let x = ctx(&cv);
        set(&x, "lineWidth", get(&cv, "width").as_f64().unwrap_or(900.0) / 160.0);
        set(&x, "lineCap", "round");
        set(&x, "lineJoin", "round");
        set(&x, "strokeStyle", "#111");
        call(&x, "beginPath", &[]);
        call(&x, "moveTo", &titik(&cv, &e));
    }));
    let (cv, g, at) = (c.clone(), gores.clone(), atur.clone());
    set(&c, "onpointermove", cb(move |e| {
        if !g.get() { return; }
        if let Some((foto, p, pilih)) = at.borrow().as_ref() {
            let t: [JsValue; 2] = titik(&cv, &e);
            let dalam = |v: &JsValue, k: &str| v.as_f64().unwrap_or(0.0).clamp(0.0, get(foto, k).as_f64().unwrap_or(0.0));
            p.set(*pilih, js_sys::Array::of2(&dalam(&t[0], "width").into(), &dalam(&t[1], "height").into()).into());
            lukis_sudut(&cv, foto, p);
            return;
        }
        let x = ctx(&cv);
        call(&x, "lineTo", &titik(&cv, &e));
        call(&x, "stroke", &[]);
    }));
    for ev in ["onpointerup", "onpointercancel"] { let g = gores.clone(); set(&c, ev, cb(move |_| g.set(false))); }
    // foto masuk: tampilkan dulu dengan sudut hasil deteksi
    let (cv, u, at, kotak) = (c.clone(), undo.clone(), atur.clone(), d.clone());
    set(&d, "onchange", cb(move |e| {
        let input = get(&e, "target");
        let file = get(&get(&input, "files"), "0");
        if !file.is_object() { return; }
        let (cv, u, at, kotak) = (cv.clone(), u.clone(), at.clone(), kotak.clone());
        wasm_bindgen_futures::spawn_local(async move {
            let Ok(foto) = kanvas_dari(&file, 1600.0).await else { return };
            let n = |k: &str| get(&foto, k).as_f64().unwrap_or(0.0);
            let p = crate::ekstra::sudut_foto(foto.clone(), n("width"), n("height"));
            if at.borrow().is_none() { u.borrow_mut().push(salinan(&cv)); }
            lukis_sudut(&cv, &foto, &p);
            *at.borrow_mut() = Some((foto, p, 0));
            set(&call(&kotak, "querySelector", &["[data-a=pakai]".into()]), "hidden", false);
            set(&input, "value", "");
        });
    }));
    let (cv, kotak) = (c.clone(), d.clone());
    set(&d, "onclick", cb(move |e| {
        let a = get(&get(&get(&e, "target"), "dataset"), "a").as_string().unwrap_or_default();
        let tombol = call(&kotak, "querySelector", &["[data-a=pakai]".into()]);
        if a == "pakai" {
            if let Some((foto, p, _)) = atur.borrow_mut().take() {
                pasang(&cv, &crate::ekstra::warp_foto(foto.clone(), p).unwrap_or(foto));
                if get(&call(&kotak, "querySelector", &["[type=checkbox]".into()]), "checked").is_truthy() { hapus_kertas(&cv); }
                set(&tombol, "hidden", true);
            }
            return;
        }
        // selagi mengatur sudut: Undo/Bersihkan membatalkan foto, Redo/Unduh diabaikan
        if atur.borrow().is_some() {
            if a == "redo" || a == "unduh" { return; }
            if a == "undo" || a == "bersih" {
                atur.borrow_mut().take();
                set(&tombol, "hidden", true);
                if let Some(s) = undo.borrow_mut().pop() { pasang(&cv, &s); }
                if a == "undo" { return; }
            }
        }
        match a.as_str() {
            "undo" => if let Some(s) = undo.borrow_mut().pop() { redo.borrow_mut().push(salinan(&cv)); pasang(&cv, &s); },
            "redo" => if let Some(s) = redo.borrow_mut().pop() { undo.borrow_mut().push(salinan(&cv)); pasang(&cv, &s); },
            "bersih" => { undo.borrow_mut().push(salinan(&cv)); set(&cv, "width", 900); set(&cv, "height", 400); }
            "tutup" => { call(&kotak, "remove", &[]); }
            "unduh" => {
                let cv = cv.clone();
                wasm_bindgen_futures::spawn_local(async move {
                    let Ok(blob) = png(&cv).await else { return };
                    let url = call(&get(&js_sys::global(), "URL"), "createObjectURL", &[blob]);
                    let link = el("a", &[("href", url), ("download", "tanda-tangan.png".into())], &[]);
                    call(&link, "click", &[]);
                });
            }
            _ => {}
        }
    }));
    call(&d, "showModal", &[]);
}
