//! Galeri pratinjau: lipat, tampilan kotak/besar, buka, centang, unduh, hapus
use crate::{dom::*, popup::popup};
use js_sys::{Array, Function, Set};
use std::{cell::RefCell, rc::Rc};
use wasm_bindgen::{prelude::*, JsCast};
use wasm_bindgen_futures::spawn_local;

fn url(m: &str, a: &JsValue) -> JsValue { call(&global("URL"), m, &[a.clone()]) }
fn nama(x: &JsValue) -> String { get(x, "name").as_string().unwrap_or_default() }
fn isi(x: &JsValue) -> JsValue { let b = get(x, "blob"); if b.is_object() { b } else { x.clone() } }
fn tombol(label: &str, kelas: &str, f: impl FnMut(JsValue) + 'static) -> JsValue {
    el("button", &[("type", "button".into()), ("textContent", label.into()), ("className", kelas.into()), ("onclick", cb(f))], &[])
}

fn pilihan(kotak: &JsValue) -> Set {
    let s = get(kotak, "dipilih");
    if s.is_object() { return s.unchecked_into(); }
    let s = Set::new(&JsValue::UNDEFINED);
    set(kotak, "dipilih", JsValue::from(s.clone()));
    s
}

/// Item yang dicentang, urutannya mengikuti daftar
#[wasm_bindgen]
pub fn terpilih(kotak: &JsValue, items: &Array) -> Array {
    let s = pilihan(kotak);
    items.iter().filter(|x| s.has(x)).collect()
}

fn unduh(list: &Array) {
    for (i, x) in list.iter().enumerate() {
        let mulai = cb(move |_| {
            let u = url("createObjectURL", &isi(&x));
            call(&el("a", &[("href", u.clone()), ("download", nama(&x).into())], &[]), "click", &[]);
            let lepas = cb(move |_| { url("revokeObjectURL", &u); });
            call(&js_sys::global(), "setTimeout", &[lepas, 10000.into()]);
        });
        call(&js_sys::global(), "setTimeout", &[mulai, (i as u32 * 400).into()]);
    }
}

fn hapus(list: Array, f: Function) {
    if list.length() == 0 { return; }
    spawn_local(async move {
        let isi = format!("{} file akan dihapus permanen.", list.length());
        let o = obj(&[("symbol", "trash".into()), ("yes", "Hapus".into())]);
        let ya = tunggu(popup("Hapus file?".into(), isi, o).into()).await.map(|v| v.is_truthy()).unwrap_or(false);
        if ya { let _ = f.call1(&JsValue::NULL, &list); }
    });
}

fn ingat(k: &str) -> Option<String> { call(&global("localStorage"), "getItem", &[k.into()]).as_string() }
fn catat_pilihan(k: &str, v: &str) { call(&global("localStorage"), "setItem", &[k.into(), v.into()]); }

/// opsi: kunci, besar (tampilan awal), judul, aktif, buka(item), hapus(items), geser(item), aksi(item) -> [label, fn]
#[wasm_bindgen]
pub fn galeri(kotak: JsValue, items: Array, opsi: JsValue) {
    let lama = get(&kotak, "urls");
    if lama.is_object() { for u in Array::from(&lama).iter() { url("revokeObjectURL", &u); } }
    let urls = Array::new();
    set(&kotak, "urls", JsValue::from(urls.clone()));
    let s = pilihan(&kotak);
    let sisa: Vec<JsValue> = items.iter().filter(|x| s.has(x)).collect();
    s.clear();
    for x in &sisa { s.add(x); }
    if items.length() == 0 { call(&kotak, "replaceChildren", &[]); return; }

    // pilihan lipat dan tampilan diingat per galeri
    let kunci = get(&opsi, "kunci").as_string().or_else(|| get(&kotak, "id").as_string()).unwrap_or_default();
    let (k_lipat, k_tampil) = (format!("lipat:{kunci}"), format!("tampil:{kunci}"));
    let terlipat = ingat(&k_lipat).as_deref() == Some("1");
    let besar = ingat(&k_tampil).map(|v| v == "besar").unwrap_or_else(|| get(&opsi, "besar").is_truthy());
    let ulang = |label: String, kelas: &str, k: String, v: &'static str| {
        let (kotak, items, opsi) = (kotak.clone(), items.clone(), opsi.clone());
        tombol(&label, kelas, move |_| { catat_pilihan(&k, v); galeri(kotak.clone(), items.clone(), opsi.clone()); })
    };
    let judul = get(&opsi, "judul").as_string().unwrap_or_default();
    let kepala = ulang(format!(" {judul} ({})", items.length()), "wide lipatan", k_lipat, if terlipat { "0" } else { "1" });
    call(&kepala, "insertAdjacentHTML", &["afterbegin".into(), if terlipat { r#"<svg class="i" viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M9 6l6 6-6 6"/></svg>"# } else { r#"<svg class="i" viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M6 9l6 6 6-6"/></svg>"# }.into()]);
    call(&kepala, "setAttribute", &["aria-expanded".into(), (!terlipat).to_string().into()]);
    if terlipat { call(&kotak, "replaceChildren", &[kepala]); return; }

    let fungsi = |k: &str| get(&opsi, k).dyn_into::<Function>().ok();
    // dipanggil ulang setiap centang berubah
    let segarkan: Rc<RefCell<Box<dyn Fn()>>> = Rc::new(RefCell::new(Box::new(|| {})));
    let mut centang = Vec::new();
    let petak: Vec<JsValue> = items.iter().map(|x| {
        let b = isi(&x);
        let jenis = get(&b, "type").as_string().unwrap_or_default();
        let thumb = if jenis.starts_with("image/") || jenis.starts_with("video/") {
            let u = url("createObjectURL", &b);
            urls.push(&u);
            if besar && jenis.starts_with("video/") {
                el("video", &[("src", u), ("controls", true.into()), ("controlsList", "nodownload noplaybackrate noremoteplayback".into()), ("disablePictureInPicture", true.into()), ("playsInline", true.into()), ("preload", "metadata".into())], &[])
            } else if jenis.starts_with("image/") { el("img", &[("src", u), ("alt", nama(&x).into()), ("loading", "lazy".into())], &[]) }
            else {
                let src = format!("{}#t=0.1", u.as_string().unwrap_or_default());
                el("video", &[("src", src.into()), ("muted", true.into()), ("playsInline", true.into()), ("preload", "metadata".into())], &[])
            }
        } else {
            let n = nama(&x);
            let ext = n.rsplit('.').next().unwrap_or("").to_uppercase();
            el("b", &[("textContent", ext.into())], &[])
        };
        let main_video = besar && jenis.starts_with("video/");
        let lihat = if main_video { el("div", &[("className", "thumb".into())], &[thumb]) }
            else { el("button", &[("type", "button".into()), ("className", "thumb".into()), ("title", "Buka".into())], &[thumb]) };
        if let Some(f) = fungsi("buka").filter(|_| !main_video) { let x = x.clone(); set(&lihat, "onclick", cb(move |_| { let _ = f.call1(&JsValue::NULL, &x); })); }
        let cek = el("input", &[("type", "checkbox".into()), ("className", "pilih".into()), ("checked", s.has(&x).into()), ("ariaLabel", format!("Pilih {}", nama(&x)).into())], &[]);
        let (c, s2, y, g) = (cek.clone(), s.clone(), x.clone(), segarkan.clone());
        set(&cek, "onchange", cb(move |_| {
            if get(&c, "checked").is_truthy() { s2.add(&y); } else { s2.delete(&y); }
            (g.borrow())();
        }));
        centang.push((cek.clone(), x.clone()));
        let ukuran = get(&b, "size").as_f64().unwrap_or(0.0);
        let ukuran = if ukuran >= 1048576.0 { format!("{:.1} MB", ukuran / 1048576.0) } else { format!("{:.0} KB", ukuran / 1024.0) };
        let kelas = format!("petak{}{}", if besar { " besar" } else { "" }, if get(&opsi, "aktif") == x { " aktif" } else { "" });
        let p = el("div", &[("className", kelas.into())], &[cek, lihat,
            el("small", &[("textContent", nama(&x).into())], &[]), el("small", &[("textContent", ukuran.into())], &[])]);
        if let Some(f) = fungsi("geser") {
            let y = x.clone();
            call(&p, "append", &[tombol("Geser", "", move |_| { let _ = f.call1(&JsValue::NULL, &y); })]);
        }
        if let Some(f) = fungsi("aksi") {
            let a = f.call1(&JsValue::NULL, &x).unwrap_or(JsValue::UNDEFINED);
            if a.is_object() {
                let a = Array::from(&a);
                let (label, g) = (a.get(0).as_string().unwrap_or_default(), a.get(1).unchecked_into::<Function>());
                let y = x.clone();
                call(&p, "append", &[tombol(&label, "", move |_| { let _ = g.call1(&JsValue::NULL, &y); })]);
            }
        }
        if besar {
            if main_video { if let Some(f) = fungsi("buka") {
                let y = x.clone();
                call(&p, "append", &[tombol("Pakai video ini", "", move |_| { let _ = f.call1(&JsValue::NULL, &y); })]);
            } }
            let y = x.clone();
            let ambil = tombol("Unduh", "", move |_| unduh(&Array::of1(&y)));
            let (y, f) = (x.clone(), fungsi("hapus"));
            let buang = tombol("Hapus", "red", move |_| { if let Some(f) = f.clone() { hapus(Array::of1(&y), f); } });
            call(&p, "append", &[el("div", &[("className", "grid2".into())], &[ambil, buang])]);
        }
        p
    }).collect();

    let (s2, i2, semua, g) = (s.clone(), items.clone(), centang.clone(), segarkan.clone());
    let pilih_semua = tombol("Pilih semua", "", move |_| {
        let penuh = s2.size() == i2.length();
        for (c, x) in &semua {
            set(c, "checked", !penuh);
            if penuh { s2.delete(x); } else { s2.add(x); }
        }
        (g.borrow())();
    });
    let (k2, i2) = (kotak.clone(), items.clone());
    let unduh_dipilih = tombol("", "", move |_| unduh(&terpilih(&k2, &i2)));
    let f = fungsi("hapus");
    let (k2, i2, f2) = (kotak.clone(), items.clone(), f.clone());
    let hapus_dipilih = tombol("", "red", move |_| { if let Some(f) = f2.clone() { hapus(terpilih(&k2, &i2), f); } });
    let i2 = items.clone();
    let hapus_semua = tombol("Hapus semua", "red", move |_| { if let Some(f) = f.clone() { hapus(i2.slice(0, i2.length()), f); } });

    let (a, b, c, s2, total) = (pilih_semua.clone(), unduh_dipilih.clone(), hapus_dipilih.clone(), s.clone(), items.length());
    let tulis = move || {
        let n = s2.size();
        set(&a, "textContent", if n == total { "Batal pilih" } else { "Pilih semua" });
        set(&b, "textContent", format!("Unduh dipilih ({n})"));
        set(&c, "textContent", format!("Hapus dipilih ({n})"));
        set(&b, "disabled", n == 0);
        set(&c, "disabled", n == 0);
    };
    tulis();
    *segarkan.borrow_mut() = Box::new(tulis);

    let tampilan = ulang(if besar { "Tampilan: besar (ganti ke kotak)" } else { "Tampilan: kotak (ganti ke besar)" }.into(), "wide", k_tampil, if besar { "kotak" } else { "besar" });
    call(&kotak, "replaceChildren", &[
        kepala,
        tampilan,
        el("div", &[("className", if besar { "galeri satu" } else { "galeri" }.into())], &petak),
        el("div", &[("className", "grid2".into())], &[pilih_semua, unduh_dipilih, hapus_dipilih, hapus_semua]),
    ]);
}
