//! Overlay: kroma key, titik kunci gerak, dan layar kemajuan ekspor
use crate::{dom::*, latar::{gambar, kanvas, piksel, tulis}, render::tempel};
use std::cell::RefCell;
use wasm_bindgen::JsValue;

#[derive(Default, Clone)]
pub struct Atur { pub gaya: [String; 8], pub potong: [f64; 4], pub krom: String, pub tol: f64, pub titik: Vec<[f64; 4]> }
thread_local!(static PANGKAS: RefCell<Option<JsValue>> = Default::default());
thread_local!(static KECIL: RefCell<Option<JsValue>> = Default::default());

fn id(f: &JsValue) -> String { format!("ov:{}:{}", get(f, "name").as_string().unwrap_or_default(), get(f, "size").as_f64().unwrap_or(0.0)) }
thread_local!(static INGAT: RefCell<std::collections::HashMap<String, Atur>> = Default::default());
fn lupakan() { INGAT.with(|c| c.borrow_mut().clear()); }
pub fn baca(f: &JsValue) -> Atur {
    let kunci = id(f);
    if let Some(a) = INGAT.with(|c| c.borrow().get(&kunci).cloned()) { return a; }
    let a = urai(f);
    INGAT.with(|c| c.borrow_mut().insert(kunci, a.clone()));
    a
}
fn urai(f: &JsValue) -> Atur {
    let s = call(&global("localStorage"), "getItem", &[id(f).into()]).as_string().unwrap_or_default();
    let mut b = s.split(';');
    let krom = b.next().unwrap_or("").to_string();
    let tol = b.next().and_then(|v| v.parse().ok()).unwrap_or(90.0);
    let mut potong = [0.0; 4];
    for t in s.split(';') { if let Some(r) = t.strip_prefix("c:") { for (i, n) in r.split(',').take(4).enumerate() { potong[i] = n.parse().unwrap_or(0.0); } } }
    let mut gaya: [String; 8] = Default::default();
    for t in s.split(';') { if let Some(r) = t.strip_prefix("a:") { for (i, n) in r.split(',').take(8).enumerate() { gaya[i] = n.into(); } } }
    let titik = b.filter(|t| !t.starts_with("c:") && !t.starts_with("a:")).filter_map(|t| {
        let v: Vec<f64> = t.split(',').filter_map(|n| n.parse().ok()).collect();
        v.try_into().ok()
    }).collect();
    Atur { gaya, potong, krom, tol, titik }
}
pub fn simpan(f: &JsValue, a: &Atur) {
    lupakan();
    let mut s = format!("{};{}", a.krom, a.tol);
    for t in &a.titik { s += &format!(";{},{},{},{}", t[0], t[1], t[2], t[3]); }
    let p = a.potong;
    s += &format!(";c:{},{},{},{}", p[0], p[1], p[2], p[3]);
    s += &format!(";a:{}", a.gaya.join(","));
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

thread_local!(static FOTO: RefCell<std::collections::HashMap<String, JsValue>> = Default::default());
/// Foto besar diperkecil sekali saja, supaya geser dan putar tetap ringan
fn ringan(src: &JsValue, f: &JsValue) -> JsValue {
    let (vw, vh) = (get(src, "naturalWidth").as_f64().unwrap_or(0.0), get(src, "naturalHeight").as_f64().unwrap_or(0.0));
    if vw.max(vh) <= 1280.0 { return src.clone(); }
    FOTO.with(|c| c.borrow_mut().entry(id(f)).or_insert_with(|| {
        let k = 1280.0 / vw.max(vh);
        let c = kanvas((vw * k).round(), (vh * k).round());
        gambar(&call(&c, "getContext", &["2d".into()]), src, 0.0, 0.0, (vw * k).round(), (vh * k).round());
        c
    }).clone())
}
/// Tempel overlay beserta animasi dan garis tepinya
fn pasang(x: &JsValue, src: &JsValue, a: &Atur, w: f64, h: f64, (mut px, mut py, mut s): (f64, f64, f64), (lokal, lama): (f64, f64)) {
    let (mut alfa, mut putar) = (1.0f64, 0.0f64);
    for (nama, p, arah) in [(a.gaya[0].as_str(), (lokal / 0.5).clamp(0.0, 1.0), 1.0), (a.gaya[2].as_str(), ((lama - lokal) / 0.5).clamp(0.0, 1.0), -1.0)] {
        match nama {
            "pudar" => alfa *= p,
            "zoom" => s *= p.max(0.001),
            "kiri" => px -= (1.0 - p) * 100.0,
            "bawah" => py += (1.0 - p) * 100.0,
            "putar" => { putar -= (1.0 - p) * 3.14 * arah; s *= p.max(0.001); }
            _ => {}
        }
    }
    putar += a.gaya[6].parse::<f64>().unwrap_or(0.0).to_radians();
    match a.gaya[1].as_str() {
        "denyut" => s *= 1.0 + 0.08 * (lokal * 6.0).sin(),
        "goyang" => putar += 0.14 * (lokal * 9.0).sin(),
        "melayang" => py += 3.0 * (lokal * 3.0).sin(),
        "putar" => putar += lokal * 1.6,
        _ => {}
    }
    let (sw, sh) = (angka(&get(src, "videoWidth")).max(angka(&get(src, "width"))), angka(&get(src, "videoHeight")).max(angka(&get(src, "height"))));
    if sw <= 0.0 || sh <= 0.0 { return; }
    let (cx, cy, lw) = (w * px / 100.0, h * py / 100.0, w * s / 100.0);
    let lh = lw * sh / sw;
    call(x, "save", &[]);
    set(x, "globalAlpha", alfa);
    call(x, "translate", &[cx.into(), cy.into()]);
    call(x, "rotate", &[putar.into()]);
    call(x, "translate", &[(-cx).into(), (-cy).into()]);
    let lengkung = a.gaya[5].parse::<f64>().unwrap_or(0.0).clamp(0.0, 100.0) / 100.0 * lw.min(lh) / 2.0;
    let bentuk = || {
        call(x, "beginPath", &[]);
        call(x, "roundRect", &[(cx - lw / 2.0).into(), (cy - lh / 2.0).into(), lw.into(), lh.into(), lengkung.into()]);
    };
    call(x, "save", &[]);
    if lengkung > 0.0 { bentuk(); call(x, "clip", &[]); }
    tempel(x, src, w, h, (px, py, s));
    call(x, "restore", &[]);
    let tebal: f64 = a.gaya[3].parse().unwrap_or(0.0);
    if tebal > 0.0 {
        set(x, "lineWidth", tebal * w / 1000.0);
        set(x, "strokeStyle", if a.gaya[4].is_empty() { "#ffffff" } else { a.gaya[4].as_str() });
        bentuk();
        call(x, "stroke", &[]);
    }
    call(x, "restore", &[]);
}
fn angka(v: &JsValue) -> f64 { v.as_f64().unwrap_or(0.0) }

pub fn lukis(x: &JsValue, src: &JsValue, f: &JsValue, w: f64, h: f64, pos: (f64, f64, f64), waktu: (f64, f64)) {
    let a = baca(f);
    let src = &ringan(src, f);
    // pangkas dulu (kiri, atas, kanan, bawah dalam pecahan), baru kroma dan ditempel
    let mut potongan = src.clone();
    let p = a.potong;
    if p.iter().any(|v| *v > 0.001) {
        let ukur = |k: &[&str]| k.iter().filter_map(|k| get(src, k).as_f64()).find(|v| *v > 0.0).unwrap_or(0.0);
        let (vw, vh) = (ukur(&["videoWidth", "naturalWidth", "width"]), ukur(&["videoHeight", "naturalHeight", "height"]));
        if vw == 0.0 || vh == 0.0 { return; }
        let (sw, sh) = ((vw * (1.0 - p[0] - p[2])).max(2.0).round(), (vh * (1.0 - p[1] - p[3])).max(2.0).round());
        let c = PANGKAS.with(|c| c.borrow_mut().get_or_insert_with(|| kanvas(sw, sh)).clone());
        if get(&c, "width").as_f64() != Some(sw) { set(&c, "width", sw); }
        if get(&c, "height").as_f64() != Some(sh) { set(&c, "height", sh); }
        let cx = call(&c, "getContext", &["2d".into()]);
        call(&cx, "clearRect", &[0.0.into(), 0.0.into(), sw.into(), sh.into()]);
        call(&cx, "drawImage", &[src.clone(), (vw * p[0]).into(), (vh * p[1]).into(), sw.into(), sh.into(), 0.0.into(), 0.0.into(), sw.into(), sh.into()]);
        potongan = c;
    }
    let src = &potongan;
    let Ok(rgb) = u32::from_str_radix(a.krom.trim_start_matches('#'), 16) else { return pasang(x, src, &a, w, h, pos, waktu) };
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
    if tulis(&c, &d, pw, ph).is_ok() { pasang(x, &c, &a, w, h, pos, waktu); }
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
pub fn pulih(f: &JsValue, s: &str) { lupakan(); call(&global("localStorage"), "setItem", &[id(f).into(), s.into()]); }
