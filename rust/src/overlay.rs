//! Overlay: kroma key, titik kunci gerak, dan layar kemajuan ekspor
use crate::{dom::*, latar::{gambar, kanvas, piksel, tulis}, render::tempel};
use std::cell::RefCell;
use wasm_bindgen::JsValue;

#[derive(Default)]
pub struct Atur { pub krom: String, pub tol: f64, pub titik: Vec<[f64; 4]> }
thread_local!(static KECIL: RefCell<Option<JsValue>> = Default::default());

fn id(f: &JsValue) -> String { format!("ov:{}:{}", get(f, "name").as_string().unwrap_or_default(), get(f, "size").as_f64().unwrap_or(0.0)) }
pub fn baca(f: &JsValue) -> Atur {
    let s = call(&global("localStorage"), "getItem", &[id(f).into()]).as_string().unwrap_or_default();
    let mut b = s.split(';');
    let krom = b.next().unwrap_or("").to_string();
    let tol = b.next().and_then(|v| v.parse().ok()).unwrap_or(90.0);
    let titik = b.filter_map(|t| {
        let v: Vec<f64> = t.split(',').filter_map(|n| n.parse().ok()).collect();
        v.try_into().ok()
    }).collect();
    Atur { krom, tol, titik }
}
pub fn simpan(f: &JsValue, a: &Atur) {
    let mut s = format!("{};{}", a.krom, a.tol);
    for t in &a.titik { s += &format!(";{},{},{},{}", t[0], t[1], t[2], t[3]); }
    call(&global("localStorage"), "setItem", &[id(f).into(), s.into()]);
}
/// Posisi pada waktu lokal t, dihaluskan di antara dua titik
pub fn posisi(f: &JsValue, t: f64) -> Option<(f64, f64, f64)> {
    let k = baca(f).titik;
    let (awal, akhir) = (*k.first()?, *k.last()?);
    let (a, b) = k.windows(2).find(|w| t >= w[0][0] && t <= w[1][0]).map_or(if t < awal[0] { (awal, awal) } else { (akhir, akhir) }, |w| (w[0], w[1]));
    let p = if b[0] > a[0] { crate::render::halus((t - a[0]) / (b[0] - a[0])) } else { 0.0 };
    let m = |i: usize| a[i] + (b[i] - a[i]) * p;
    Some((m(1), m(2), m(3)))
}

pub fn lukis(x: &JsValue, src: &JsValue, f: &JsValue, w: f64, h: f64, pos: (f64, f64, f64)) {
    let a = baca(f);
    let Ok(rgb) = u32::from_str_radix(a.krom.trim_start_matches('#'), 16) else { return tempel(x, src, w, h, pos) };
    let dim = |p: &[&str]| p.iter().filter_map(|k| get(src, k).as_f64()).find(|v| *v > 0.0).unwrap_or(0.0);
    let (vw, vh) = (dim(&["videoWidth", "naturalWidth", "width"]), dim(&["videoHeight", "naturalHeight", "height"]));
    if vw == 0.0 || vh == 0.0 { return; }
    let k = (640.0 / vw.max(vh)).min(1.0);
    let (cw, ch) = ((vw * k).round(), (vh * k).round());
    let c = KECIL.with(|c| c.borrow_mut().get_or_insert_with(|| kanvas(cw, ch)).clone());
    set(&c, "width", cw);
    set(&c, "height", ch);
    let cx = call(&c, "getContext", &["2d".into(), obj(&[("willReadFrequently", true.into())])]);
    gambar(&cx, src, 0.0, 0.0, cw, ch);
    let (mut d, pw, ph) = piksel(&c);
    // bandingkan rona supaya hijau terang maupun gelap sama-sama terbuang
    let kunci = rona((rgb >> 16) as f64, (rgb >> 8 & 255) as f64, (rgb & 255) as f64);
    for p in d.chunks_exact_mut(4) {
        let (r, g, b) = (p[0] as f64, p[1] as f64, p[2] as f64);
        let (h, sat, val) = rona(r, g, b);
        let jarak = if kunci.1 < 0.2 {
            // warna kunci putih, hitam, atau abu
            ((h_beda(val, kunci.2) * 255.0).abs() + (sat - kunci.1).abs() * 255.0) / a.tol
        } else if sat < 0.25 || val < 0.12 { 9.0 } else {
            let beda = (h - kunci.0).abs();
            beda.min(360.0 - beda) / (a.tol * 0.5)
        };
        p[3] = (p[3] as f64 * ((jarak - 1.0) / 0.25).clamp(0.0, 1.0)) as u8;
    }
    if tulis(&c, &d, pw, ph).is_ok() { tempel(x, &c, w, h, pos); }
}

pub fn unduh(blob: &JsValue) {
    let u = call(&global("URL"), "createObjectURL", &[blob.clone()]);
    let n = el("a", &[("href", u), ("download", "video-edit.mp4".into()), ("className", "cc-unduh".into()), ("textContent", "Unduh lagi".into())], &[]);
    let kotak = call(&global("document"), "querySelector", &[".cc-maju div".into()]);
    if kotak.is_object() { call(&kotak, "append", &[n.clone()]); }
    call(&n, "click", &[]);
}

/// Layar kemajuan: angka persen diambil dari pesan mesin ekspor
pub fn maju(teks: &str, persen: Option<u32>) {
    let l = call(&global("document"), "querySelector", &[".studio .cc-maju".into()]);
    if !l.is_object() { return; }
    set(&l, "hidden", false);
    set(&call(&l, "querySelector", &["p".into()]), "textContent", teks);
    let p = persen.or_else(|| teks.strip_suffix('%').and_then(|t| t.rsplit(' ').next()?.parse().ok()));
    if let Some(p) = p {
        set(&call(&l, "querySelector", &["b".into()]), "textContent", format!("{p}%"));
        set(&call(&l, "querySelector", &["progress".into()]), "value", p);
    }
}

fn h_beda(a: f64, b: f64) -> f64 { a - b }
/// (rona 0..360, kepekatan 0..1, terang 0..1)
fn rona(r: f64, g: f64, b: f64) -> (f64, f64, f64) {
    let (maks, min) = (r.max(g).max(b), r.min(g).min(b));
    let c = maks - min;
    let h = if c == 0.0 { 0.0 } else if maks == r { ((g - b) / c).rem_euclid(6.0) } else if maks == g { (b - r) / c + 2.0 } else { (r - g) / c + 4.0 };
    (h * 60.0, if maks == 0.0 { 0.0 } else { c / maks }, maks / 255.0)
}
/// Warna pojok kiri atas = warna latar yang mau dibuang
pub fn warna_pojok(src: &JsValue) -> Option<String> {
    let c = kanvas(8.0, 8.0);
    let cx = call(&c, "getContext", &["2d".into()]);
    call(&cx, "drawImage", &[src.clone(), 2.into(), 2.into(), 8.into(), 8.into(), 0.into(), 0.into(), 8.into(), 8.into()]);
    let (d, _, _) = piksel(&c);
    (d.len() > 3 && d[3] > 0).then(|| format!("#{:02x}{:02x}{:02x}", d[0], d[1], d[2]))
}
pub fn mentah(f: &JsValue) -> String { call(&global("localStorage"), "getItem", &[id(f).into()]).as_string().unwrap_or_default() }
pub fn pulih(f: &JsValue, s: &str) { call(&global("localStorage"), "setItem", &[id(f).into(), s.into()]); }
