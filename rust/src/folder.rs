//! Folder di ruang Zip: buat, masukkan file yang dicentang, keluarkan lagi
use crate::{dom::*, galeri::terpilih};
use js_sys::{Array, Function, Object, Reflect, JSON};
use wasm_bindgen::{prelude::*, JsCast};

const KUNCI: &str = "zip-folder";
const OTOMATIS: [&str; 7] = ["video", "foto", "mp3", "wav", "musik", "dokumen", "lainnya"];

fn teks(o: &JsValue, k: &str) -> String { get(o, k).as_string().unwrap_or_default() }
fn id_file(f: &JsValue) -> String { format!("{}|{}|{}", teks(f, "name"), get(f, "size").as_f64().unwrap_or(0.0), get(f, "lastModified").as_f64().unwrap_or(0.0)) }
fn jenis(f: &JsValue) -> &'static str {
    let n = teks(f, "name").to_lowercase();
    let t = teks(f, "type");
    let e = n.rsplit('.').next().unwrap_or("");
    if e == "mp3" { "mp3" } else if e == "wav" { "wav" }
    else if t.starts_with("video/") { "video" } else if t.starts_with("image/") { "foto" } else if t.starts_with("audio/") { "musik" }
    else if matches!(e, "txt" | "md" | "pdf" | "doc" | "docx" | "xls" | "xlsx" | "ppt" | "pptx" | "csv") { "dokumen" } else { "lainnya" }
}

/// Simpanan: {daftar:[nama folder], isi:{file: folder}}
fn muat() -> (Array, JsValue) {
    let s = call(&global("localStorage"), "getItem", &[KUNCI.into()]).as_string();
    let o = s.and_then(|s| JSON::parse(&s).ok()).unwrap_or_else(|| Object::new().into());
    let d = get(&o, "daftar");
    let isi = get(&o, "isi");
    (if Array::is_array(&d) { d.unchecked_into() } else { Array::new() }, if isi.is_object() { isi } else { Object::new().into() })
}
fn simpan(daftar: &Array, isi: &JsValue) {
    let o = obj(&[("daftar", daftar.into()), ("isi", isi.clone())]);
    if let Ok(s) = JSON::stringify(&o) { call(&global("localStorage"), "setItem", &[KUNCI.into(), s.into()]); }
}
fn tombol(label: &str, kelas: &str, f: impl FnMut(JsValue) + 'static) -> JsValue {
    el("button", &[("type", "button".into()), ("textContent", label.into()), ("className", kelas.into()), ("onclick", cb(f))], &[])
}

/// Gambar ulang daftar folder; `daftar_file` = galeri unggahan tempat centang berada
pub fn gambar(kotak: &JsValue, daftar_file: &JsValue, files: &Array, ulang: Function, buka: JsValue) {
    let (daftar, isi) = muat();
    let folder: Vec<String> = daftar.iter().filter_map(|x| x.as_string()).collect();
    // tanpa folder buatan, Zip memisahkan sendiri menurut jenis
    for f in files.iter() {
        if folder.is_empty() { let _ = Reflect::delete_property(f.unchecked_ref::<Object>(), &"folder".into()); }
        else { let p = teks(&isi, &id_file(&f)); set(&f, "folder", if folder.contains(&p) { p.as_str() } else { "" }); }
    }
    let selesai = {
        let (ulang, list) = (ulang.clone(), daftar_file.clone());
        move || {
            let s = get(&list, "dipilih");
            if s.is_object() { call(&s, "clear", &[]); }
            let _ = ulang.call0(&JsValue::NULL);
        }
    };
    let input = el("input", &[("type", "text".into()), ("placeholder", "Nama folder baru".into())], &[]);
    let (inp, d, i, ok) = (input.clone(), daftar.clone(), isi.clone(), selesai.clone());
    let buat = tombol("+ Buat folder", "", move |_| {
        let n = teks(&inp, "value").trim().replace(['/', '\\'], "-");
        if n.is_empty() { call(&inp, "focus", &[]); return; }
        if !d.iter().any(|x| x.as_string().as_deref() == Some(n.as_str())) { d.push(&n.into()); simpan(&d, &i); }
        ok();
    });
    let (d, i, ok, semua) = (daftar.clone(), isi.clone(), selesai.clone(), files.clone());
    let otomatis = tombol("Pisahkan otomatis", "", move |_| {
        for f in semua.iter() {
            let n = jenis(&f);
            if !d.iter().any(|x| x.as_string().as_deref() == Some(n)) { d.push(&n.into()); }
            set(&i, &id_file(&f), n);
        }
        simpan(&d, &i);
        ok();
    });
    let mut bagian = vec![el("h3", &[("textContent", "Folder di dalam Zip".into())], &[]), input, el("div", &[("className", "grid2".into())], &[buat, otomatis])];
    let mut urut = folder.clone();
    urut.sort_by_key(|n| OTOMATIS.iter().position(|x| x == n).unwrap_or(OTOMATIS.len()));
    for nama in urut {
        let milik: Vec<JsValue> = files.iter().filter(|f| teks(&isi, &id_file(f)) == nama).collect();
        let mut anak = vec![el("b", &[], &[crate::popup::icon("zip"), el("span", &[("textContent", format!(" {nama} ({})", milik.len()).into())], &[])])];
        for f in milik {
            let (d, i, ok, k) = (daftar.clone(), isi.clone(), selesai.clone(), id_file(&f));
            let keluar = tombol("Keluarkan", "", move |_| { let _ = Reflect::delete_property(i.unchecked_ref::<Object>(), &k.as_str().into()); simpan(&d, &i); ok(); });
            let (b, file) = (buka.clone(), f.clone());
            let lihat = tombol("Lihat", "", move |_| { call(&b, "call", &[JsValue::NULL, file.clone()]); });
            anak.push(el("div", &[("className", "baris".into())], &[el("span", &[("textContent", teks(&f, "name").into())], &[]), lihat, keluar]));
        }
        let (d, i, ok, list, semua, n) = (daftar.clone(), isi.clone(), selesai.clone(), daftar_file.clone(), files.clone(), nama.clone());
        let masuk = tombol("Masukkan yang dicentang", "", move |_| {
            let pilih = terpilih(&list, &semua);
            if pilih.length() == 0 { call(&list, "scrollIntoView", &[obj(&[("behavior", "smooth".into())])]); return; }
            for f in pilih.iter() { set(&i, &id_file(&f), n.as_str()); }
            simpan(&d, &i);
            ok();
        });
        let (d, i, ok, n) = (daftar.clone(), isi.clone(), selesai.clone(), nama.clone());
        let hapus = tombol("Hapus folder", "red", move |_| {
            // file tidak ikut terhapus
            let sisa: Array = d.iter().filter(|x| x.as_string().as_deref() != Some(n.as_str())).collect();
            for k in Object::keys(i.unchecked_ref::<Object>()).iter() {
                if get(&i, &k.as_string().unwrap_or_default()).as_string().as_deref() == Some(n.as_str()) { let _ = Reflect::delete_property(i.unchecked_ref::<Object>(), &k); }
            }
            simpan(&sisa, &i);
            ok();
        });
        anak.push(el("div", &[("className", "grid2".into())], &[masuk, hapus]));
        bagian.push(el("div", &[("className", "folder".into())], &anak));
    }
    call(kotak, "replaceChildren", &bagian);
}
