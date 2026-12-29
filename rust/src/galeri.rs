//! Galeri kotak pratinjau: buka, centang, unduh, hapus terpilih, hapus semua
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

/// opsi: judul, aktif, buka(item), hapus(items), geser(item), aksi(item) -> [label, fn]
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
            if jenis.starts_with("image/") { el("img", &[("src", u), ("alt", nama(&x).into()), ("loading", "lazy".into())], &[]) }
            else {
                let src = format!("{}#t=0.1", u.as_string().unwrap_or_default());
                el("video", &[("src", src.into()), ("muted", true.into()), ("playsInline", true.into()), ("preload", "metadata".into())], &[])
            }
        } else {
            let n = nama(&x);
            let ext = n.rsplit('.').next().unwrap_or("").to_uppercase();
            el("b", &[("textContent", ext.into())], &[])
        };
        let lihat = el("button", &[("type", "button".into()), ("className", "thumb".into()), ("title", "Buka".into())], &[thumb]);
        if let Some(f) = fungsi("buka") { let x = x.clone(); set(&lihat, "onclick", cb(move |_| { let _ = f.call1(&JsValue::NULL, &x); })); }
        let cek = el("input", &[("type", "checkbox".into()), ("className", "pilih".into()), ("checked", s.has(&x).into()), ("ariaLabel", format!("Pilih {}", nama(&x)).into())], &[]);
        let (c, s2, y, g) = (cek.clone(), s.clone(), x.clone(), segarkan.clone());
        set(&cek, "onchange", cb(move |_| {
            if get(&c, "checked").is_truthy() { s2.add(&y); } else { s2.delete(&y); }
            (g.borrow())();
        }));
        centang.push((cek.clone(), x.clone()));
        let ukuran = get(&b, "size").as_f64().unwrap_or(0.0);
        let ukuran = if ukuran >= 1048576.0 { format!("{:.1} MB", ukuran / 1048576.0) } else { format!("{:.0} KB", ukuran / 1024.0) };
        let kelas = if get(&opsi, "aktif") == x { "petak aktif" } else { "petak" };
        let p = el("div", &[("className", kelas.into())], &[cek, lihat,
            el("small", &[("textContent", nama(&x).into())], &[]), el("small", &[("textContent", ukuran.into())], &[])]);
        if let Some(f) = fungsi("geser") {
            let y = x.clone();
            call(&p, "append", &[tombol("← Geser", "", move |_| { let _ = f.call1(&JsValue::NULL, &y); })]);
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

    let judul = get(&opsi, "judul").as_string().unwrap_or_default();
    call(&kotak, "replaceChildren", &[
        el("h3", &[("textContent", format!("{judul} ({})", items.length()).into())], &[]),
        el("div", &[("className", "galeri".into())], &petak),
        el("div", &[("className", "grid2".into())], &[pilih_semua, unduh_dipilih, hapus_dipilih, hapus_semua]),
    ]);
}
