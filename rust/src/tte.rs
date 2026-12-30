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

async fn lukis_qr(c: &JsValue, nama: &str, jab: &str, ins: &str, logo: Option<JsValue>) {
    let waktu = js_sys::Date::new_0().to_locale_string("id-ID", &JsValue::UNDEFINED).as_string().unwrap_or_default();
    let isi = format!("Ditandatangani oleh: {nama}\n{jab}\n{ins}\nWaktu: {waktu}\nTidak tersertifikasi PSrE");
    // ukuran 1000x360 berarti kanvas sudah berisi stempel QR: pakai goresan yang disimpan
    if !(get(c, "width").as_f64() == Some(1000.0) && get(c, "height").as_f64() == Some(360.0)) { let data = kecilkan(c).await; GORES.with(|g| g.replace(data)); }
    let gores = GORES.with(|g| g.borrow().clone());
    let isi = if gores.is_empty() { isi } else {
        let e = |s: &str| String::from(js_sys::encode_uri_component(s));
        let dasar = get(&global("location"), "href").as_string().unwrap_or_default();
        let alamat = get(&js_sys::Reflect::construct(global("URL").unchecked_ref::<js_sys::Function>(), &js_sys::Array::of2(&"ttd.html".into(), &dasar.into())).unwrap_or(JsValue::UNDEFINED), "href").as_string().unwrap_or_default();
        format!("{alamat}#n={}&j={}&i={}&w={}&s={}", e(nama), e(jab), e(ins), e(&waktu), e(&gores))
    };
    let Ok(kode) = qrcode::QrCode::with_error_correction_level(isi.as_bytes(), qrcode::EcLevel::M) else { return };
    set(c, "width", 1000);
    set(c, "height", 360);
    let x = ctx(c);
    let kotak = |a: f64, b: f64, l: f64| { call(&x, "fillRect", &[a.into(), b.into(), l.into(), l.into()]); };
    let n = kode.width();
    let sel = (320.0 / n as f64).floor();
    let lebar = sel * n as f64;
    set(&x, "fillStyle", "#111");
    for (i, w) in kode.to_colors().iter().enumerate() {
        if *w == qrcode::Color::Dark { kotak(20.0 + (i % n) as f64 * sel, 20.0 + (i / n) as f64 * sel, sel); }
    }
    if let Some(l) = logo {
        let (s, o) = (lebar * 0.22, 20.0 + lebar * 0.39);
        set(&x, "fillStyle", "#fff");
        kotak(o - 6.0, o - 6.0, s + 12.0);
        let n = |k: &str| get(&l, k).as_f64().unwrap_or(0.0);
        let m = n("width").min(n("height"));
        call(&x, "drawImage", &[l.clone(), ((n("width") - m) / 2.0).into(), ((n("height") - m) / 2.0).into(), m.into(), m.into(), o.into(), o.into(), s.into(), s.into()]);
    }
    set(&x, "fillStyle", "#111");
    for (teks, y, f) in [("Ditandatangani secara elektronik oleh:", 80.0, "26px"), (nama, 135.0, "bold 40px"), (jab, 185.0, "30px"), (ins, 230.0, "30px"), (waktu.as_str(), 280.0, "24px"), ("Tanda tangan QR · tidak tersertifikasi PSrE", 320.0, "20px")] {
        set(&x, "font", format!("{f} sans-serif"));
        call(&x, "fillText", &[teks.into(), 370.into(), y.into(), 610.into()]);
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
<h3>Atau tanda tangan QR</h3><label>Nama <i class="wajib"></i><input class="q-nama" placeholder="Nama"></label><label>Jabatan <i class="wajib"></i><input class="q-jab" placeholder="Jabatan"></label><label>Instansi <i class="wajib"></i><input class="q-ins" placeholder="Instansi"></label><label>Logo di tengah QR (kosongkan = polos)<input class="q-logo" type="file" accept="image/*"></label><button type="button" data-a="qr">Buat QR</button><button type="button" data-a="lihat">Lihat besar</button>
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
        if !file.is_object() || get(&input, "className").as_string().as_deref() == Some("q-logo") { return; }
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
        if a == "qr" {
            let isi = |k: &str| get(&call(&kotak, "querySelector", &[k.into()]), "value").as_string().unwrap_or_default();
            let (nama, jab, ins) = (isi(".q-nama"), isi(".q-jab"), isi(".q-ins"));
            let mut kurang = false;
            for k in [".q-nama", ".q-jab", ".q-ins"] {
                let n = call(&kotak, "querySelector", &[k.into()]);
                let kosong = isi(k).trim().is_empty();
                call(&get(&n, "classList"), "toggle", &["kurang".into(), kosong.into()]);
                if kosong && !kurang { kurang = true; call(&n, "focus", &[]); }
            }
            if kurang { return; }
            let logo = get(&get(&call(&kotak, "querySelector", &[".q-logo".into()]), "files"), "0");
            undo.borrow_mut().push(salinan(&cv));
            let cv = cv.clone();
            wasm_bindgen_futures::spawn_local(async move {
                let logo = if logo.is_object() { kanvas_dari(&logo, 400.0).await.ok() } else { None };
                lukis_qr(&cv, &nama, &jab, &ins, logo).await;
            });
            return;
        }
        if a == "lihat" {
            let gambar = call(&cv, "toDataURL", &[]).as_string().unwrap_or_default();
            // QR diperbesar tersendiri supaya mudah dipindai dari layar HP
            let k = el("canvas", &[("width", 360.into()), ("height", 360.into())], &[]);
            call(&ctx(&k), "drawImage", &[cv.clone(), 0.into(), 0.into(), 360.into(), 360.into(), 0.into(), 0.into(), 360.into(), 360.into()]);
            let qr = call(&k, "toDataURL", &[]).as_string().unwrap_or_default();
            let besar = el("dialog", &[("id", "qrbesar".into()), ("innerHTML", format!(r#"<img alt="QR diperbesar" src="{qr}"><img alt="Pratinjau tanda tangan" src="{gambar}"><button type="button" aria-label="Tutup"><svg viewBox="0 0 24 24" width="22" height="22" fill="none" stroke="currentColor" stroke-width="3"><path d="M6 6l12 12M18 6L6 18"/></svg></button>"#).into())], &[]);
            call(&get(&get(&js_sys::global(), "document"), "body"), "append", &[besar.clone()]);
            let b = besar.clone();
            set(&besar, "onclick", cb(move |_| { call(&b, "remove", &[]); }));
            call(&besar, "showModal", &[]);
            return;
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

thread_local!(static GORES: std::cell::RefCell<String> = Default::default());
/// Goresan jadi bitmap 1-bit 200x90 (ada tepi, di tengah), dimampatkan agar muat di QR
async fn kecilkan(c: &JsValue) -> String {
    let (d, w, h) = crate::latar::piksel(c);
    let tinta = |x: usize, y: usize| { let p = (y * w + x) * 4; d[p + 3] > 60 && crate::luma(&d, p) < 170.0 };
    let (mut l, mut t, mut r, mut b) = (w, h, 0, 0);
    for y in 0..h { for x in 0..w { if tinta(x, y) { l = l.min(x); t = t.min(y); r = r.max(x + 1); b = b.max(y + 1); } } }
    if r <= l { return String::new(); }
    let k = ((r - l) as f64 / 188.0).max((b - t) as f64 / 78.0).max(1.0);
    let (ox, oy) = ((200.0 - (r - l) as f64 / k) / 2.0, (90.0 - (b - t) as f64 / k) / 2.0);
    let mut hit = vec![0u32; 200 * 90];
    for y in t..b { for x in l..r { if tinta(x, y) {
        let (px, py) = ((ox + (x - l) as f64 / k) as usize, (oy + (y - t) as f64 / k) as usize);
        hit[py.min(89) * 200 + px.min(199)] += 1;
    } } }
    let cukup = (k * k * 0.22).max(1.0) as u32;
    let mut bit = vec![0u8; 2250];
    for (i, n) in hit.iter().enumerate() { if *n >= cukup { bit[i / 8] |= 0x80 >> (i % 8); } }
    let buat = |n: &str, a: &[JsValue]| js_sys::Reflect::construct(global(n).unchecked_ref::<js_sys::Function>(), &a.iter().collect::<js_sys::Array>()).unwrap_or(JsValue::UNDEFINED);
    let blob = buat("Blob", &[js_sys::Array::of1(&js_sys::Uint8Array::from(&bit[..])).into()]);
    let arus = call(&call(&blob, "stream", &[]), "pipeThrough", &[buat("CompressionStream", &["deflate-raw".into()])]);
    let Ok(buf) = tunggu(call(&buat("Response", &[arus]), "arrayBuffer", &[])).await else { return String::new() };
    let s: String = js_sys::Uint8Array::new(&buf).to_vec().iter().map(|&v| v as char).collect();
    let b64 = call(&js_sys::global(), "btoa", &[s.into()]).as_string().unwrap_or_default();
    b64.replace('+', "-").replace('/', "_").replace('=', "")
}
