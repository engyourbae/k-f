//! Menu Alat: daftar alat, pilih file, proses, dan hasil (tersimpan walau halaman dimuat ulang)
use crate::{db::di, dom::*, galeri::{galeri, terpilih}, popup::popup};
use js_sys::{Array, Function};
use std::{cell::{Cell, RefCell}, rc::Rc};
use wasm_bindgen::{prelude::*, JsCast};
use wasm_bindgen_futures::{future_to_promise, spawn_local};

const DAFTAR: [(&str, &str, &str); 20] = [
    ("studio","studio","Edit & Gabung Video"),("studio","latar","Latar Foto & Pas Foto"),
    ("pdf","merge","Gabung jadi PDF"),("pdf","pdfzip","Kompres PDF"),("pdf","pdf2word","PDF ke Word"),("pdf","word2pdf","Word ke PDF"),
    ("pdf","pdf2excel","PDF ke Excel"),("pdf","text","PDF, Word, Excel, PPT ke TXT / MD"),("pdf","excel2pdf","Excel ke PDF"),("media","photo","Kompres foto"),("media","mp3","MP4 ke MP3"),
    ("media","joinmp3","Gabung MP3"),("media","joinmp4","Gabung MP4"),("media","zip","Jadikan Zip"),
    ("extra","scan","Scanner dokumen"),("extra","ocr","Foto ke teks"),("qr","qr","Buat kode QR"),("qr","scanqr","Scan kode QR"),("qr","terjemah","Terjemah Inggris–Indonesia"),("extra","split","Ambil halaman PDF")];
const SITUS: [(&str, &str); 2] = [("Unduh TikTok", "https://cobalt.tools/"), ("Unduh YouTube", "https://ytmp3s.lt/")];

#[derive(Default)]
struct Umum { muat: JsValue, impor: JsValue, run: u32, cleanups: Vec<JsValue>, aktif: Option<Rc<Alat>> }
thread_local!(static U: RefCell<Umum> = RefCell::default());
thread_local!(static POSISI: Cell<f64> = Cell::new(0.0));

#[derive(Default)]
struct Alat { id: String, run: u32, batal: Cell<u32>, banyak: bool, teks: bool,
    files: RefCell<Vec<JsValue>>, hasil: RefCell<Vec<JsValue>>, urutan: RefCell<Vec<Vec<JsValue>>>,
    list: JsValue, out: JsValue, status: JsValue, go: JsValue, undo: JsValue }

fn fungsi(f: &JsValue) -> Function { f.clone().unchecked_into() }
fn kotak() -> JsValue { call(&global("document"), "getElementById", &["toolbox".into()]) }
fn s(v: &JsValue, k: &str) -> String { get(v, k).as_string().unwrap_or_default() }
fn tulis(n: &JsValue, teks: &str) { set(n, "textContent", teks); }
fn simpanan(k: &str, v: Option<&str>) -> Option<String> {
    let ls = global("localStorage");
    match v {
        Some(v) => { call(&ls, "setItem", &[k.into(), v.into()]); None }
        None => call(&ls, "getItem", &[k.into()]).as_string(),
    }
}
fn tombol(label: &str, kelas: &str, f: impl FnMut(JsValue) + 'static) -> JsValue {
    el("button", &[("type", "button".into()), ("textContent", label.into()), ("className", kelas.into()), ("onclick", cb(f))], &[])
}
async fn yakin(judul: &str, isi: &str, symbol: &str, ya: &str) -> bool {
    let o = obj(&[("symbol", symbol.into()), ("yes", ya.into())]);
    tunggu(popup(judul.into(), isi.into(), o).into()).await.map(|v| v.is_truthy()).unwrap_or(false)
}
async fn kv(mode: &str, f: impl FnOnce(&JsValue) -> JsValue) -> JsValue { di("kecilin", "kv", false, mode, f).await.unwrap_or_default() }
fn lihat(blob: JsValue, nama: JsValue) {
    let impor = U.with(|u| fungsi(&u.borrow().impor));
    spawn_local(crate::pratinjau::pratinjau(blob, nama.as_string().unwrap_or_default(), impor));
}

impl Alat {
    fn simpan(&self) {
        let v = obj(&[("files", self.files.borrow().iter().collect::<Array>().into()), ("results", self.hasil.borrow().iter().collect::<Array>().into())]);
        let k = format!("alat:{}", self.id);
        spawn_local(async move { kv("readwrite", |o| call(o, "put", &[v, k.into()])).await; });
    }
    fn gambar(self: &Rc<Self>) {
        let files = self.files.borrow().clone();
        set(&self.go, "disabled", files.is_empty() && !self.teks);
        let a = self.clone();
        let buka = cb(move |f: JsValue| lihat(f.clone(), get(&f, "name")));
        let hapus = cb(move |list| {
            let buang: Vec<JsValue> = Array::from(&list).iter().collect();
            a.files.borrow_mut().retain(|x| !buang.contains(x));
            a.urutan.borrow_mut().clear();
            set(&a.undo, "hidden", true);
            a.gambar();
            a.simpan();
        });
        let opsi = obj(&[("judul", "File diunggah".into()), ("kunci", format!("unggah:{}", self.id).into()), ("buka", buka), ("hapus", hapus)]);
        if self.banyak && files.len() > 1 {
            let a = self.clone();
            set(&opsi, "geser", cb(move |f| {
                let lama = a.files.borrow().clone();
                let Some(i) = lama.iter().position(|x| *x == f).filter(|i| *i > 0) else { return };
                a.urutan.borrow_mut().push(lama);
                set(&a.undo, "hidden", false);
                a.files.borrow_mut().swap(i - 1, i);
                a.gambar();
                a.simpan();
            }));
        }
        if self.id == "zip" {
            let kotak = call(&get(&self.list, "parentElement"), "querySelector", &[".folder-zip".into()]);
            if kotak.is_object() {
                let a = self.clone();
                crate::folder::gambar(&kotak, &self.list, &files.iter().collect(), cb(move |_| a.gambar()).unchecked_into(), cb(move |f: JsValue| lihat(f.clone(), get(&f, "name"))));
            }
        }
        let tampil: Array = files.iter().filter(|f| self.id != "zip" || get(f, "folder").as_string().map_or(true, |n| n.is_empty())).collect();
        galeri(self.list.clone(), tampil, opsi);
    }
    fn bebaskan(&self) {
        for k in [&self.list, &self.out] { galeri(k.clone(), Array::new(), JsValue::UNDEFINED); }
    }
    fn gambar_hasil(self: &Rc<Self>) {
        let hasil = self.hasil.borrow().clone();
        let a = self.clone();
        let buka = cb(move |r: JsValue| lihat(get(&r, "blob"), get(&r, "name")));
        let hapus = cb(move |list| {
            let buang: Vec<JsValue> = Array::from(&list).iter().collect();
            a.hasil.borrow_mut().retain(|x| !buang.contains(x));
            a.gambar_hasil();
            a.simpan();
        });
        // tombol salin hanya untuk hasil teks
        let st = self.status.clone();
        let salin = cb(move |r: JsValue| {
            let (st, blob) = (st.clone(), get(&r, "blob"));
            spawn_local(async move {
                let ok = match tunggu(call(&blob, "text", &[])).await {
                    Ok(t) => tunggu(call(&get(&global("navigator"), "clipboard"), "writeText", &[t])).await.is_ok(),
                    Err(_) => false,
                };
                tulis(&st, if ok { "Teks disalin." } else { "Gagal menyalin. Buka lalu salin manual." });
            });
        });
        let aksi = Closure::<dyn Fn(JsValue) -> JsValue>::new(move |r: JsValue| {
            let nama = s(&r, "name");
            if nama.ends_with(".txt") || nama.ends_with(".md") { Array::of2(&"Salin teks".into(), &salin).into() } else { JsValue::UNDEFINED }
        }).into_js_value();
        let opsi = obj(&[("judul", "Hasil".into()), ("kunci", format!("hasil:{}", self.id).into()), ("buka", buka), ("hapus", hapus), ("aksi", aksi)]);
        galeri(self.out.clone(), hasil.iter().collect(), opsi);
    }
    fn tambah(self: &Rc<Self>, baru: JsValue) {
        let mut semua: Vec<JsValue> = Array::from(&baru).iter().collect();
        for r in &semua { crate::riwayat::catat(get(r, "blob"), s(r, "name"), None, None); }
        semua.extend(self.hasil.borrow().iter().cloned());
        self.hasil.replace(semua);
        self.gambar_hasil();
        self.simpan();
        tulis(&self.status, "Selesai. Tekan Lihat untuk memeriksa.");
    }
}

fn menu() {
    let judul = |t: &str| el("h2", &[("textContent", t.into())], &[]);
    let alat: Vec<JsValue> = DAFTAR.iter().map(|&(g, id, nama)| tombol(nama, "tool", move |_| {
        POSISI.with(|p| p.set(global("scrollY").as_f64().unwrap_or(0.0)));
        spawn_local(buka(g, id, nama));
    })).collect();
    let situs: Vec<JsValue> = SITUS.iter().map(|&(nama, url)| tombol(nama, "tool", move |_| spawn_local(async move {
        // persetujuan dulu sebelum membuka situs pihak ketiga
        let host = url.split('/').nth(2).unwrap_or(url);
        let isi = format!("Kamu akan membuka {host}, aplikasi web pihak ketiga yang bukan milik Kecilin. Jangan login, jangan izinkan notifikasi, dan jangan pasang apa pun. Kalau ada yang mencurigakan, segera keluar. Unduh hanya videomu sendiri atau yang diizinkan pemiliknya.");
        if yakin(nama, &isi, "share", "Setuju").await { call(&js_sys::global(), "open", &[url.into(), "_blank".into(), "noopener,noreferrer".into()]); }
    }))).collect();
    let grid = |k: &[JsValue]| el("div", &[("className", "grid2".into())], k);
    call(&kotak(), "replaceChildren", &[judul("Semua alat"), grid(&alat), judul("Unduh lewat situs luar"), grid(&situs)]);
}

#[wasm_bindgen]
pub fn alat_tutup() {
    let (bersih, aktif) = U.with(|u| { let mut u = u.borrow_mut(); u.run += 1; (std::mem::take(&mut u.cleanups), u.aktif.take()) });
    for f in bersih { let _ = fungsi(&f).call0(&JsValue::NULL); }
    if let Some(a) = aktif { a.bebaskan(); a.files.take(); a.hasil.take(); a.urutan.take(); }
    menu();
}

async fn buka(grup: &'static str, id: &'static str, nama: &'static str) {
    let (mine, muat) = U.with(|u| { let mut u = u.borrow_mut(); u.run += 1; (u.run, fungsi(&u.muat)) });
    let masih = move || U.with(|u| u.borrow().run == mine);
    set(&kotak(), "innerHTML", "<div class=\"card skel\"><i></i><i></i><i></i></div>");
    call(&js_sys::global(), "scrollTo", &[0.into(), 0.into()]);
    simpanan("tool", Some(id));
    let modul = tunggu(muat.call1(&JsValue::NULL, &grup.into()).unwrap_or_default()).await;
    let Ok(modul) = modul else {
        menu();
        call(&kotak(), "prepend", &[el("p", &[("textContent", "Gagal memuat alat. Cek internet.".into())], &[])]);
        return;
    };
    if !masih() { return; }
    let tool = get(&get(&modul, "default"), id);
    let k = format!("alat:{id}");
    let lama = kv("readonly", |o| call(o, "get", &[k.into()])).await;
    if !masih() { return; }
    let ambil = |k: &str| { let v = get(&lama, k); if v.is_truthy() { Array::from(&v).iter().collect() } else { Vec::new() } };

    let (list, out, status) = (el("div", &[], &[]), el("div", &[], &[]), el("p", &[], &[]));
    let go = el("button", &[("type", "button".into()), ("className", "main".into()), ("textContent", "Proses".into())], &[]);
    let undo = el("button", &[("type", "button".into()), ("className", "wide".into()), ("textContent", "Urungkan urutan".into()), ("hidden", true.into())], &[]);
    let a = Rc::new(Alat { id: id.into(), run: mine, banyak: get(&tool, "multiple").is_truthy(), teks: get(&tool, "text").is_truthy(),
        files: RefCell::new(ambil("files")), hasil: RefCell::new(ambil("results")),
        list: list.clone(), out: out.clone(), status: status.clone(), go: go.clone(), undo: undo.clone(), ..Default::default() });
    U.with(|u| u.borrow_mut().aktif = Some(a.clone()));

    let x = a.clone();
    set(&undo, "onclick", cb(move |_| {
        let sebelum = x.urutan.borrow_mut().pop();
        if let Some(f) = sebelum { x.files.replace(f); x.gambar(); x.simpan(); }
        set(&x.undo, "hidden", x.urutan.borrow().is_empty());
    }));
    let card = el("div", &[("className", "card".into())], &[el("h2", &[("textContent", nama.into())], &[]), el("p", &[("textContent", get(&tool, "note"))], &[])]);
    let tambah = |c: JsValue| { call(&card, "append", &[c]); };
    let custom = get(&tool, "custom");
    let (mut pilihan, mut angka, mut isian) = (None, JsValue::UNDEFINED, JsValue::UNDEFINED);
    if custom.is_truthy() {
        let x = a.clone();
        let add = cb(move |v| x.tambah(v));
        let buat = Closure::<dyn Fn(String, JsValue) -> JsValue>::new(|tag: String, props: JsValue| {
            let n = el(&tag, &[], &[]);
            if props.is_object() { for k in Array::from(&js_sys::Object::keys(props.unchecked_ref::<js_sys::Object>())).iter() { let k = k.as_string().unwrap_or_default(); set(&n, &k, get(&props, &k)); } }
            n
        }).into_js_value();
        let button = Closure::<dyn Fn(String, JsValue) -> JsValue>::new(|t: String, f: JsValue| {
            el("button", &[("type", "button".into()), ("textContent", t.into()), ("onclick", f)], &[])
        }).into_js_value();
        let on_close = cb(|f| U.with(|u| u.borrow_mut().cleanups.push(f)));
        let load = Closure::<dyn Fn() -> js_sys::Promise>::new(|| future_to_promise(async { Ok(kv("readonly", |o| call(o, "get", &["scan".into()])).await) })).into_js_value();
        let keep = Closure::<dyn Fn(JsValue) -> js_sys::Promise>::new(|v: JsValue| future_to_promise(async move {
            Ok(kv("readwrite", |o| if v.is_truthy() { call(o, "put", &[v, "scan".into()]) } else { call(o, "delete", &["scan".into()]) }).await)
        })).into_js_value();
        let api = obj(&[("add", add), ("status", status.clone()), ("el", buat), ("button", button), ("onClose", on_close), ("load", load), ("keep", keep)]);
        call(&tool, "custom", &[card.clone(), api]);
        tambah(status.clone());
        tambah(out.clone());
    } else {
        if a.teks {
            let k = format!("text:{id}");
            isian = el("textarea", &[("rows", 4.into()), ("placeholder", get(&tool, "text")), ("value", simpanan(&k, None).unwrap_or_default().into())], &[]);
            let t = isian.clone();
            set(&isian, "oninput", cb(move |_| { simpanan(&k, Some(&s(&t, "value"))); }));
            tambah(isian.clone());
        } else {
            let input = el("input", &[("type", "file".into()), ("accept", s(&tool, "accept").into()), ("multiple", a.banyak.into()), ("hidden", true.into())], &[]);
            let (x, i) = (a.clone(), input.clone());
            set(&input, "onchange", cb(move |_| {
                let baru = Array::from(&get(&i, "files"));
                // file lama tidak ditimpa; alat satu file memakai yang terbaru (di depan)
                if x.banyak { x.files.borrow_mut().extend(baru.iter()); }
                else { x.files.borrow_mut().splice(0..0, baru.iter()); }
                set(&i, "value", "");
                x.gambar();
                x.simpan();
            }));
            tambah(el("label", &[("className", "btn wide".into()), ("textContent", "Pilih file".into())], &[input]));
            tambah(list.clone());
            tambah(el("p", &[("className", "note".into()), ("textContent", if a.banyak { "Centang untuk memproses sebagian saja. Tanpa centang, semua diproses." } else { "Yang diproses: file yang dicentang, atau yang terbaru." }.into())], &[]));
            if a.id == "zip" {
                tambah(el("div", &[("className", "folder-zip".into())], &[]));
                let z = a.clone();
                tambah(crate::teksfile::panel(cb(move |f| { z.files.borrow_mut().push(f); z.gambar(); z.simpan(); }).unchecked_into()));
                a.gambar();
            }
        }
        let opsi = get(&tool, "select");
        if opsi.is_truthy() {
            // pilihan berupa tombol, bukan dropdown bawaan HP
            let semua: Vec<Array> = Array::from(&opsi).iter().map(|p| Array::from(&p)).collect();
            let nilai = Rc::new(RefCell::new(semua.first().map(|p| p.get(0)).unwrap_or_default()));
            let row = el("div", &[("className", "grid2".into())], &[]);
            for (n, p) in semua.iter().enumerate() {
                let (v, nilai2, r) = (p.get(0), nilai.clone(), row.clone());
                call(&row, "append", &[tombol(&p.get(1).as_string().unwrap_or_default(), if n == 0 { "on" } else { "" }, move |e| {
                    nilai2.replace(v.clone());
                    let ini = get(&e, "currentTarget");
                    for c in Array::from(&get(&r, "children")).iter() { call(&get(&c, "classList"), "toggle", &["on".into(), (c == ini).into()]); }
                })]);
            }
            tambah(row);
            pilihan = Some(nilai);
        }
        let number = get(&tool, "number");
        if number.is_truthy() {
            let n = Array::from(&number);
            let jenis = n.get(2);
            angka = el("input", &[("type", if jenis.is_truthy() { jenis } else { "number".into() }), ("value", n.get(1))], &[]);
            tambah(el("label", &[("textContent", n.get(0))], &[angka.clone()]));
        }
        let x = a.clone();
        let stop = tombol("Batalkan", "wide red", move |e| {
            x.batal.set(x.batal.get() + 1);
            set(&get(&e, "currentTarget"), "hidden", true);
            set(&x.go, "disabled", false);
            tulis(&x.status, "Dibatalkan.");
        });
        set(&stop, "hidden", true);
        for c in [&go, &stop, &undo, &status, &out] { tambah(c.clone()); }
        let x = a.clone();
        set(&go, "onclick", cb(move |_| {
            let (x, tool, stop) = (x.clone(), tool.clone(), stop.clone());
            let nilai = pilihan.as_ref().map(|p| p.borrow().clone()).unwrap_or_else(|| get(&angka, "value"));
            let teks = if isian.is_truthy() { get(&isian, "value") } else { JsValue::UNDEFINED };
            set(&x.go, "disabled", true);
            set(&stop, "hidden", false);
            tulis(&x.status, "Memproses…");
            x.batal.set(x.batal.get() + 1);
            let ke = x.batal.get();
            spawn_local(async move {
                let y = x.clone();
                let lapor = cb(move |t| if y.batal.get() == ke { set(&y.status, "textContent", t); });
                let semua: Array = x.files.borrow().iter().collect();
                // yang dicentang saja; kalau tidak ada, semua (atau yang terbaru)
                let dipilih = terpilih(&x.list, &semua);
                let files = if dipilih.length() > 0 { dipilih } else { semua };
                let janji = call_hasil(&tool, "run", &[files.into(), lapor, nilai, teks]);
                let hasil = match janji { Ok(p) => tunggu(js_sys::Promise::resolve(&p).into()).await, Err(e) => Err(e) };
                if x.batal.get() != ke { return; }
                match hasil {
                    Ok(v) => if U.with(|u| u.borrow().run == x.run) { x.tambah(v) },
                    Err(e) => tulis(&x.status, &format!("Gagal: {}", s(&e, "message"))),
                }
                set(&x.go, "disabled", false);
                set(&stop, "hidden", true);
            });
        }));
    }
    a.gambar();
    a.gambar_hasil();
    let kembali = tombol("‹ Semua alat", "", |_| { call(&global("localStorage"), "removeItem", &["tool".into()]);
        alat_tutup();
        call(&js_sys::global(), "scrollTo", &[0.into(), POSISI.with(|p| p.get()).into()]);
    });
    call(&kotak(), "replaceChildren", &[kembali, card]);
}

#[wasm_bindgen]
pub fn alat_mulai(muat: JsValue, impor: JsValue) {
    U.with(|u| { let mut u = u.borrow_mut(); u.muat = muat; u.impor = impor; });
    menu();
    let terakhir = simpanan("tool", None);
    if let Some(&(g, id, nama)) = DAFTAR.iter().find(|x| Some(x.1) == terakhir.as_deref()) { spawn_local(buka(g, id, nama)); }
}
