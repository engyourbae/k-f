//! Ruang "Edit & Gabung Video". Panel dibuat sekali, jadi isinya tetap ada saat keluar-masuk ruang.
use crate::dom::*;
use crate::render::{render, Bagian, Musik, Proyek, Teks};
use js_sys::Array;
use std::{cell::{Cell, RefCell}, rc::Rc};
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::spawn_local;

thread_local! {
    static PANEL: RefCell<JsValue> = RefCell::new(JsValue::UNDEFINED);
    static API: RefCell<JsValue> = RefCell::new(JsValue::UNDEFINED);
    static BATAL: Rc<Cell<bool>> = Rc::new(Cell::new(false));
}

const EFEK: &str = r#"<option value="tidak">Langsung</option><option value="gelap">Gelap ↔ terang</option><option value="blur">Blur ↔ jelas</option><option value="tirai">Tirai sinema</option>"#;

const HTML: &str = r##"
<label class="wide">+ Tambah video<input type="file" class="file-video" accept="video/*" multiple hidden></label>
<div class="daftar-bagian"></div>
<h3>Transisi</h3>
<label>Terapkan ke semua sambungan<select class="semua"><option value="">Pilih…</option><option value="halus">Halus (menyatu)</option><option value="gelap">Gelap ↔ terang</option><option value="blur">Blur ↔ jelas</option><option value="tirai">Tirai sinema</option><option value="tidak">Langsung</option></select></label>
<label>Lama transisi: <output>0.8</output> detik<input type="range" class="durasi" min="0.2" max="2" step="0.1" value="0.8"></label>
<label><input type="checkbox" class="bingkai"> Bingkai sinema hitam atas-bawah sepanjang video</label>
<h3>Teks</h3>
<div class="daftar-teks"></div>
<button type="button" class="wide tambah-teks">+ Tambah teks</button>
<h3>Musik</h3>
<label class="wide">Pilih musik<input type="file" class="file-musik" accept="audio/*,video/*" hidden></label>
<p class="nama-musik">Belum ada musik.</p>
<button type="button" class="wide buang-musik" hidden>Hapus musik</button>
<label>Volume musik: <output>60</output>%<input type="range" class="vol-musik" min="0" max="100" value="60"></label>
<label>Volume suara video: <output>100</output>%<input type="range" class="vol-video" min="0" max="100" value="100"></label>
<label>Musik mulai setelah: <output>0</output> detik<input type="range" class="jeda" min="0" max="15" step="0.5" value="0"></label>
<label>Masuk perlahan (0 → normal): <output>2</output> detik<input type="range" class="fade-masuk" min="0" max="10" step="0.5" value="2"></label>
<label>Keluar perlahan di akhir: <output>3</output> detik<input type="range" class="fade-keluar" min="0" max="10" step="0.5" value="3"></label>
<label><input type="checkbox" class="ulang" checked> Ulangi musik kalau videonya lebih panjang</label>
<h3>Hasil</h3>
<label>Kualitas<select class="kualitas"><option value="1280">720p (disarankan)</option><option value="1920">1080p (berat)</option><option value="854">480p (cepat)</option></select></label>
<div class="grid2"><button type="button" class="coba">Pratinjau cepat</button><button type="button" class="main buat">Buat video</button></div>
<button type="button" class="wide red henti" hidden>Batalkan</button>
<video class="pratinjau" controls playsinline hidden></video>"##;

const HTML_TEKS: &str = r##"
<label>Tulisan<textarea class="isi" rows="2" placeholder="Tulis di sini"></textarea></label>
<div class="grid2">
<label>Gaya<select class="gaya"><option value="biasa">Biasa</option><option value="tebal">Tebal</option><option value="kecil">Kecil</option><option value="3d">3D</option><option value="neon">Neon</option><option value="garis">Garis tepi</option><option value="kotak">Kotak hitam</option></select></label>
<label>Huruf<select class="font"><option value="Jakarta, sans-serif">Jakarta Sans</option><option value="Pensil, cursive">Tulisan pensil</option><option value="serif">Serif klasik</option><option value="monospace">Mesin ketik</option><option value="Impact, sans-serif-condensed, sans-serif">Poster</option><option value="cursive">Sambung</option></select></label>
<label>Animasi<select class="animasi"><option value="pudar">Pudar</option><option value="naik">Naik</option><option value="zoom">Zoom</option><option value="tidak">Tidak ada</option></select></label>
<label>Warna<input type="color" class="warna" value="#ffffff"></label>
<label>Muncul (detik)<input type="number" class="mulai" min="0" step="0.5" value="0"></label>
<label>Hilang (detik)<input type="number" class="selesai" min="0" step="0.5" placeholder="akhir"></label>
</div>
<label>Ukuran<input type="range" class="ukuran" min="3" max="20" value="8"></label>
<label>Posisi atas-bawah<input type="range" class="posisi" min="8" max="92" value="80"></label>
<button type="button" class="wide red buang">Hapus teks</button>"##;

fn q(o: &JsValue, s: &str) -> JsValue { call(o, "querySelector", &[s.into()]) }
fn semua(o: &JsValue, s: &str) -> Vec<JsValue> { Array::from(&call(o, "querySelectorAll", &[s.into()])).iter().collect() }
fn val(o: &JsValue, s: &str) -> String { get(&q(o, s), "value").as_string().unwrap_or_default() }
fn num(o: &JsValue, s: &str) -> f64 { val(o, s).parse().unwrap_or(0.0) }
fn cek(o: &JsValue, s: &str) -> bool { get(&q(o, s), "checked").is_truthy() }
fn on(o: &JsValue, k: &str, f: impl FnMut(JsValue) + 'static) { set(o, k, cb(f)); }
fn url(m: &str, a: &JsValue) -> JsValue { call(&global("URL"), m, &[a.clone()]) }
fn isi_status(t: &str) { API.with(|a| set(&get(&a.borrow(), "status"), "textContent", t)); }

/// Nomori ulang bagian; bagian pertama tidak punya sambungan sebelumnya
fn nomori(panel: &JsValue) {
    for (i, b) in semua(panel, ".bagian").iter().enumerate() {
        set(&q(b, "b"), "textContent", format!("Bagian {}: {}", i + 1, get(&get(b, "berkas"), "name").as_string().unwrap_or_default()).as_str());
    }
}

fn tambah_bagian(panel: &JsValue, file: JsValue) {
    let src = url("createObjectURL", &file);
    let html = format!(r#"<b></b><video playsinline controls preload="metadata"></video>
<div class="grid2"><label>Mulai (detik)<input type="number" class="mulai" min="0" step="0.5" value="0"></label><label>Selesai (detik)<input type="number" class="selesai" min="0" step="0.5" placeholder="akhir"></label>
<label>Saat masuk<select class="masuk">{EFEK}<option value="halus">Halus dari bagian sebelumnya</option></select></label><label>Saat keluar<select class="keluar">{EFEK}</select></label></div>
<div class="grid3"><button type="button" class="naik">↑ Naik</button><button type="button" class="turun">↓ Turun</button><button type="button" class="red buang">Hapus</button></div>"#);
    let b = el("div", &[("className", "bagian".into()), ("innerHTML", html.into())], &[]);
    set(&b, "berkas", file);
    set(&q(&b, "video"), "src", format!("{}#t=0.1", src.as_string().unwrap_or_default()).as_str());
    for (kelas, arah) in [(".naik", -1), (".turun", 1)] {
        let (b2, p) = (b.clone(), panel.clone());
        on(&q(&b, kelas), "onclick", move |_| {
            let lain = get(&b2, if arah < 0 { "previousElementSibling" } else { "nextElementSibling" });
            if lain.is_object() { call(&lain, if arah < 0 { "before" } else { "after" }, &[b2.clone()]); }
            nomori(&p);
        });
    }
    let (b2, p) = (b.clone(), panel.clone());
    on(&q(&b, ".buang"), "onclick", move |_| { url("revokeObjectURL", &src); call(&b2, "remove", &[]); nomori(&p); });
    call(&q(panel, ".daftar-bagian"), "append", &[b]);
}

fn baca(panel: &JsValue, sisi: f64, fps: f64) -> Proyek {
    let bagian = semua(panel, ".bagian").iter().map(|b| Bagian {
        file: get(b, "berkas"), mulai: num(b, ".mulai"), selesai: num(b, ".selesai"), masuk: val(b, ".masuk"), keluar: val(b, ".keluar"),
    }).collect();
    let teks = semua(panel, ".blok-teks").iter().map(|t| Teks {
        isi: val(t, ".isi"), gaya: val(t, ".gaya"), font: val(t, ".font"), warna: val(t, ".warna"), ukuran: num(t, ".ukuran"),
        posisi: num(t, ".posisi"), mulai: num(t, ".mulai"), selesai: num(t, ".selesai"), animasi: val(t, ".animasi"),
    }).filter(|t| !t.isi.trim().is_empty()).collect();
    let file = get(&q(panel, ".file-musik"), "berkas");
    let musik = file.is_object().then(|| Musik {
        file, volume: num(panel, ".vol-musik") / 100.0, jeda: num(panel, ".jeda"),
        masuk: num(panel, ".fade-masuk"), keluar: num(panel, ".fade-keluar"), ulang: cek(panel, ".ulang"),
    });
    Proyek { bagian, teks, musik, suara_video: num(panel, ".vol-video") / 100.0, durasi: num(panel, ".durasi"), bingkai: cek(panel, ".bingkai"), sisi, fps }
}

fn jalankan(panel: &JsValue, m: &JsValue, coba: bool) {
    if semua(panel, ".bagian").is_empty() { return isi_status("Tambah video dulu."); }
    let p = if coba { baca(panel, 480.0, 20.0) } else { baca(panel, num(panel, ".kualitas"), 30.0) };
    let (panel, m) = (panel.clone(), m.clone());
    let sibuk = |panel: &JsValue, ya: bool| {
        for k in [".coba", ".buat"] { set(&q(panel, k), "disabled", ya); }
        set(&q(panel, ".henti"), "hidden", !ya);
    };
    sibuk(&panel, true);
    let batal = BATAL.with(|b| b.clone());
    batal.set(false);
    spawn_local(async move {
        let fonts = get(&global("document"), "fonts");
        for f in ["400 40px Jakarta", "700 40px Jakarta", "400 40px Pensil"] {
            let _ = tunggu(call(&fonts, "load", &[f.into()])).await;
        }
        match render(&p, &m, isi_status, batal).await {
            Ok(blob) if coba => {
                let v = q(&panel, ".pratinjau");
                let lama = get(&v, "src");
                if lama.as_string().is_some_and(|s| s.starts_with("blob:")) { url("revokeObjectURL", &lama); }
                set(&v, "src", url("createObjectURL", &blob));
                set(&v, "hidden", false);
                call(&v, "scrollIntoView", &[obj(&[("behavior", "smooth".into()), ("block", "center".into())])]);
                isi_status("Pratinjau siap (kualitas rendah).");
            }
            Ok(blob) => {
                let hasil = obj(&[("name", "video-edit.mp4".into()), ("blob", blob)]);
                API.with(|a| { let api = a.borrow(); call(&api, "add", &[Array::of1(&hasil).into()]); });
            }
            Err(e) => isi_status(&format!("Gagal: {}", get(&e, "message").as_string().unwrap_or_default())),
        }
        sibuk(&panel, false);
    });
}

fn buat_panel(m: JsValue) -> JsValue {
    let panel = el("div", &[("className", "studio".into()), ("innerHTML", HTML.into())], &[]);
    let (p, input) = (panel.clone(), q(&panel, ".file-video"));
    on(&input.clone(), "onchange", move |_| {
        for f in Array::from(&get(&input, "files")).iter() { tambah_bagian(&p, f); }
        set(&input, "value", "");
        nomori(&p);
    });
    // angka di samping slider ikut berubah
    on(&panel, "oninput", |e| {
        let t = get(&e, "target");
        let o = q(&get(&t, "parentElement"), "output");
        if o.is_object() { set(&o, "textContent", get(&t, "value")); }
    });
    let (p, s) = (panel.clone(), q(&panel, ".semua"));
    on(&s.clone(), "onchange", move |_| {
        let v = get(&s, "value").as_string().unwrap_or_default();
        if v.is_empty() { return; }
        let list = semua(&p, ".bagian");
        for (i, b) in list.iter().enumerate() {
            let halus = v == "halus";
            set(&q(b, ".masuk"), "value", if halus && i == 0 { "tidak" } else { v.as_str() });
            set(&q(b, ".keluar"), "value", if halus { "tidak" } else { v.as_str() });
        }
    });
    let p = panel.clone();
    on(&q(&panel, ".tambah-teks"), "onclick", move |_| {
        let t = el("div", &[("className", "blok-teks".into()), ("innerHTML", HTML_TEKS.into())], &[]);
        let t2 = t.clone();
        on(&q(&t, ".buang"), "onclick", move |_| { call(&t2, "remove", &[]); });
        call(&q(&p, ".daftar-teks"), "append", &[t]);
    });
    let (p, mi) = (panel.clone(), q(&panel, ".file-musik"));
    let pasang = move |file: JsValue| {
        let mi = q(&p, ".file-musik");
        let nama = get(&file, "name").as_string();
        set(&q(&p, ".nama-musik"), "textContent", nama.as_deref().unwrap_or("Belum ada musik."));
        set(&q(&p, ".buang-musik"), "hidden", nama.is_none());
        set(&mi, "berkas", file);
        set(&mi, "value", "");
    };
    let pasang = Rc::new(pasang);
    let ps = pasang.clone();
    on(&mi.clone(), "onchange", move |_| { let f = Array::from(&get(&mi, "files")).get(0); if f.is_object() { ps(f); } });
    on(&q(&panel, ".buang-musik"), "onclick", move |_| pasang(JsValue::UNDEFINED));
    for (kelas, coba) in [(".coba", true), (".buat", false)] {
        let (p, m) = (panel.clone(), m.clone());
        on(&q(&panel, kelas), "onclick", move |_| jalankan(&p, &m, coba));
    }
    on(&q(&panel, ".henti"), "onclick", |_| { BATAL.with(|b| b.set(true)); isi_status("Membatalkan…"); });
    panel
}

#[wasm_bindgen]
pub fn studio(card: JsValue, api: JsValue, m: JsValue) {
    API.with(|a| a.replace(api.clone()));
    let mut panel = PANEL.with(|p| p.borrow().clone());
    if !panel.is_object() {
        panel = buat_panel(m);
        PANEL.with(|p| p.replace(panel.clone()));
    }
    call(&card, "append", &[panel]);
    // keluar ruang = hentikan proses yang sedang jalan
    call(&api, "onClose", &[cb(|_| BATAL.with(|b| b.set(true)))]);
}
