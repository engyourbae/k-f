//! Layar riwayat: daftar per sesi, centang, hapus satu, terpilih, per sesi, atau semua
use crate::{db::jalankan, dom::*};
use js_sys::{Array, Date};
use std::{cell::RefCell, collections::HashSet};
use wasm_bindgen::{prelude::*, JsCast};
use wasm_bindgen_futures::spawn_local;

#[derive(Default)]
struct Layar { dialog: JsValue, popup: JsValue, sesi: f64, pilih: HashSet<String>, urls: Vec<JsValue> }
thread_local!(static L: RefCell<Layar> = RefCell::default());

fn teks(v: &JsValue, k: &str) -> String { get(v, k).as_string().unwrap_or_default() }
fn popup() -> JsValue { L.with(|l| l.borrow().popup.clone()) }
fn dialog() -> JsValue { L.with(|l| l.borrow().dialog.clone()) }
fn tanya(judul: &str, isi: &str, ya: Option<&str>) -> JsValue {
    let mut o = vec![("symbol", JsValue::from("trash"))];
    if let Some(y) = ya { o.push(("yes", y.into())); }
    popup().unchecked_into::<js_sys::Function>().call3(&JsValue::NULL, &judul.into(), &isi.into(), &obj(&o)).unwrap_or_default()
}
fn tombol(label: &str, kelas: &str, f: impl FnMut(JsValue) + 'static) -> JsValue {
    el("button", &[("type", "button".into()), ("textContent", label.into()), ("className", kelas.into()), ("onclick", cb(f))], &[])
}
fn baris(kids: &[JsValue]) -> JsValue { el("div", &[("className", "kepala".into())], kids) }

async fn simpan(blob: JsValue, name: String, id: String, jenis: String) {
    let waktu = Date::now();
    let sesi = L.with(|l| l.borrow().sesi);
    let item = obj(&[("id", id.into()), ("blob", blob), ("name", name.into()), ("jenis", jenis.into()), ("sesi", sesi.into()), ("waktu", waktu.into())]);
    if jalankan("readwrite", |s| call(s, "put", &[item])).await.is_err() {
        tanya("Riwayat penuh", "Memori perangkat tidak cukup. Hapus sebagian riwayat.", None);
    }
}

#[wasm_bindgen]
pub fn catat(blob: JsValue, name: String, id: Option<String>, jenis: Option<String>) {
    let id = id.unwrap_or_else(|| format!("{}-{}", Date::now(), js_sys::Math::random()));
    spawn_local(simpan(blob, name, id, jenis.unwrap_or_else(|| "Hasil".into())));
}

fn unggah(files: JsValue) {
    if files.is_object() {
        for f in Array::from(&files).iter() { catat(f.clone(), teks(&f, "name"), None, Some("Unggahan".into())); }
    }
}

fn hapus(ids: Vec<String>, judul: String) {
    if ids.is_empty() { return; }
    spawn_local(async move {
        call(&dialog(), "close", &[]);
        let isi = format!("{} file akan dihapus permanen dari riwayat.", ids.len());
        if tunggu(tanya(&judul, &isi, Some("Hapus"))).await.map(|v| v.is_truthy()).unwrap_or(false) {
            let hasil = jalankan("readwrite", |s| { for id in &ids { call(s, "delete", &[id.into()]); } JsValue::NULL }).await;
            if hasil.is_ok() { L.with(|l| for id in &ids { l.borrow_mut().pilih.remove(id); }); }
        }
        buka_layar().await;
    });
}

fn bebaskan() {
    for u in L.with(|l| std::mem::take(&mut l.borrow_mut().urls)) { call(&global("URL"), "revokeObjectURL", &[u]); }
}
fn alamat(blob: &JsValue) -> JsValue { call(&global("URL"), "createObjectURL", &[blob.clone()]) }

fn media(x: &JsValue) -> JsValue {
    let blob = get(x, "blob");
    let jenis = teks(&blob, "type");
    let (foto, video) = (jenis.starts_with("image/"), jenis.starts_with("video/"));
    if !foto && !video {
        let ext = teks(x, "name").rsplit('.').next().unwrap_or("").to_uppercase();
        return el("b", &[("textContent", ext.into())], &[]);
    }
    let src = alamat(&blob);
    L.with(|l| l.borrow_mut().urls.push(src.clone()));
    if foto { el("img", &[("src", src), ("alt", "".into())], &[]) }
    else { el("video", &[("src", src), ("muted", true.into()), ("controls", true.into()), ("preload", "metadata".into())], &[]) }
}

fn unduh(x: &JsValue) {
    let url = alamat(&get(x, "blob"));
    call(&el("a", &[("href", url.clone()), ("download", get(x, "name"))], &[]), "click", &[]);
    let lepas = cb(move |_| { call(&global("URL"), "revokeObjectURL", &[url.clone()]); });
    call(&js_sys::global(), "setTimeout", &[lepas, 10000.into()]);
}

fn hitung(del: &JsValue) {
    let n = L.with(|l| l.borrow().pilih.len());
    set(del, "textContent", format!("Hapus terpilih ({n})"));
    set(del, "disabled", n == 0);
}

fn gambar(items: &[JsValue]) {
    bebaskan();
    let sekarang = L.with(|l| l.borrow().sesi);
    let terpilih = |id: &str| L.with(|l| l.borrow().pilih.contains(id));
    let ids: Vec<String> = items.iter().map(|x| teks(x, "id")).collect();
    let del = tombol("", "red", |_| hapus(L.with(|l| l.borrow().pilih.iter().cloned().collect()), "Hapus yang dicentang?".into()));
    hitung(&del);
    let penuh = !ids.is_empty() && ids.iter().all(|i| terpilih(i));
    let semua_id = ids.clone();
    let centang = tombol(if penuh { "Batal centang" } else { "Centang semua" }, "", move |_| {
        L.with(|l| {
            let p = &mut l.borrow_mut().pilih;
            p.clear();
            if !penuh { p.extend(semua_id.iter().cloned()); }
        });
        spawn_local(buka_layar());
    });
    let semua = tombol("Hapus semua", "red", move |_| hapus(ids.clone(), "Hapus seluruh riwayat?".into()));
    let tutup = tombol("Tutup", "", |_| { call(&dialog(), "close", &[]); });
    let mut isi = vec![baris(&[el("h2", &[("textContent", "Riwayat file".into())], &[]), tutup]), baris(&[centang, del.clone(), semua])];

    let mut sesi: Vec<f64> = items.iter().filter_map(|x| get(x, "sesi").as_f64()).collect();
    sesi.dedup();
    let mut sudah = Vec::new();
    for s in sesi {
        if sudah.contains(&s) { continue; }
        sudah.push(s);
        let daftar: Vec<&JsValue> = items.iter().filter(|x| get(x, "sesi").as_f64() == Some(s)).collect();
        let judul = if s == sekarang { "Sesi ini".to_string() } else {
            let opsi = obj(&[("dateStyle", "medium".into()), ("timeStyle", "short".into())]);
            call(&Date::new(&s.into()), "toLocaleString", &["id-ID".into(), opsi]).as_string().unwrap_or_default()
        };
        let punya: Vec<String> = daftar.iter().map(|x| teks(x, "id")).collect();
        let tanya_sesi = format!("Hapus semua di {judul}?");
        let hapus_sesi = tombol("Hapus sesi ini", "red", move |_| hapus(punya.clone(), tanya_sesi.clone()));
        let mut kids = vec![baris(&[el("h3", &[("textContent", judul.into())], &[]), hapus_sesi])];
        for x in daftar {
            let (id, nama) = (teks(x, "id"), teks(x, "name"));
            let cek = el("input", &[("type", "checkbox".into()), ("checked", terpilih(&id).into()), ("ariaLabel", format!("Pilih {nama}").into())], &[]);
            let (c, d, i) = (cek.clone(), del.clone(), id.clone());
            set(&cek, "onchange", cb(move |_| {
                L.with(|l| {
                    let p = &mut l.borrow_mut().pilih;
                    if get(&c, "checked").is_truthy() { p.insert(i.clone()); } else { p.remove(&i); }
                });
                hitung(&d);
            }));
            let mb = get(&get(x, "blob"), "size").as_f64().unwrap_or(0.0) / 1048576.0;
            let ket = el("figcaption", &[], &[
                el("span", &[("textContent", nama.into())], &[]),
                el("small", &[("textContent", format!("{}, {mb:.2} MB", teks(x, "jenis")).into())], &[]),
            ]);
            let item = x.clone();
            kids.push(el("figure", &[], &[cek, media(x), ket,
                tombol("Unduh", "", move |_| unduh(&item)),
                tombol("Hapus", "red", move |_| hapus(vec![id.clone()], "Hapus file ini?".into()))]));
        }
        isi.push(el("section", &[], &kids));
    }
    if items.is_empty() { isi.push(el("p", &[("textContent", "Belum ada file. Unggah atau buat sesuatu dulu.".into())], &[])); }
    call(&dialog(), "replaceChildren", &isi);
}

async fn buka_layar() {
    let Ok(semua) = jalankan("readonly", |s| call(s, "getAll", &[])).await else { return };
    let mut items: Vec<JsValue> = Array::from(&semua).iter().collect();
    let waktu = |x: &JsValue| get(x, "waktu").as_f64().unwrap_or(0.0);
    items.sort_by(|a, b| waktu(b).total_cmp(&waktu(a)));
    gambar(&items);
    if !get(&dialog(), "open").is_truthy() { call(&dialog(), "showModal", &[]); }
}

#[wasm_bindgen]
pub fn mulai(popup: JsValue) {
    let store = global("sessionStorage");
    let sesi = call(&store, "getItem", &["sesi".into()]).as_string().and_then(|s| s.parse().ok()).unwrap_or_else(Date::now);
    call(&store, "setItem", &["sesi".into(), sesi.to_string().into()]);
    let dialog = el("dialog", &[("id", "riwayat".into())], &[]);
    set(&dialog, "onclose", cb(|_| bebaskan()));
    let doc = global("document");
    call(&get(&doc, "body"), "append", &[dialog.clone()]);
    L.with(|l| { let mut l = l.borrow_mut(); l.dialog = dialog; l.popup = popup; l.sesi = sesi; });
    let win = js_sys::global();
    call(&win, "addEventListener", &["change".into(), cb(|e| {
        let t = get(&e, "target");
        if teks(&t, "type") == "file" { unggah(get(&t, "files")); }
    }), true.into()]);
    call(&win, "addEventListener", &["drop".into(), cb(|e| unggah(get(&get(&e, "dataTransfer"), "files"))), true.into()]);
    let lib = call(&doc, "getElementById", &["lib".into()]);
    set(&lib, "onclick", cb(|_| { L.with(|l| l.borrow_mut().pilih.clear()); spawn_local(buka_layar()); }));
}
