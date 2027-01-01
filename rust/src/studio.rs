//! Ruang "Edit & Gabung Video": pratinjau menyambung, timeline, dan alat edit.
//! Panel dibuat sekali, jadi isinya tetap ada saat keluar-masuk ruang.
use crate::dom::*;
use crate::latar::{gambar, kanvas};
use crate::render::{hentak, tempel, perbesar, perbesar_putar, zoom_di, Kunci, gain_klip, gain_musik, lukis, render, Adegan, Bagian, Musik, Proyek, Teks};
use js_sys::{Array, Function, Promise, Reflect};
use std::{cell::{Cell, RefCell}, rc::Rc};
use wasm_bindgen::{prelude::*, JsCast};
use wasm_bindgen_futures::{spawn_local, JsFuture};

#[derive(Clone)]
struct Klip { kunci: Vec<Kunci>, dasar: (f64, f64, f64), id: u32, file: JsValue, url: String, video: JsValue, dur: f64, mulai: f64, selesai: f64, efek: String, kecil: JsValue, laju: f64, vol: f64, ekor: JsValue }
impl Klip { fn len(&self) -> f64 { (self.selesai - self.mulai).max(0.0) / self.laju } }

struct Lapis { k: Klip, di: f64, x: f64, y: f64, skala: f64 }

struct St { diam: (f64, f64), beat: Vec<f64>, kilat: bool, lapis: Vec<Lapis>, sentuh: bool, zoom: JsValue, jam: f64, dt: f64, macet: u32, panel: JsValue, klip: Vec<Klip>, nomor: u32, penutup: String, t: f64, aktif: usize, pilih: usize, main: bool, layar: JsValue, bersih: JsValue, lalu: JsValue, musik: JsValue }
type S = Rc<RefCell<St>>;

thread_local! {
    static EDITOR: RefCell<Option<S>> = RefCell::new(None);
    static API: RefCell<JsValue> = RefCell::new(JsValue::UNDEFINED);
    static BATAL: Rc<Cell<bool>> = Rc::new(Cell::new(false));
}

thread_local!(static SKALA: Cell<f64> = Cell::new(24.0));
/// Piksel per detik di timeline (diubah dengan cubitan)
fn pps() -> f64 { SKALA.with(Cell::get) }
const PUTAR: &str = r##"<svg class="i"><use href="#play"/></svg>"##;
const JEDA: &str = r#"<span class="jeda-ikon"></span>"#;
const EFEK: [(&str, &str, &str); 5] = [("tidak", r#"<svg viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M12 4v16"/></svg>"#, "Langsung"), ("halus", r#"<svg viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="9" cy="12" r="6"/><circle cx="15" cy="12" r="6"/></svg>"#, "Halus"), ("gelap", r#"<svg viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="8"/><path d="M12 4a8 8 0 0 1 0 16z" fill="currentColor"/></svg>"#, "Gelap"), ("blur", r#"<svg viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="8" stroke-dasharray="2 3"/></svg>"#, "Blur"), ("tirai", r#"<svg viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M4 5h16v14H4zM4 9h16M4 15h16"/></svg>"#, "Tirai")];

const HTML: &str = r##"
<div class="atas"><button type="button" data-a="tutup"><svg viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M15 5l-7 7 7 7"/></svg> Tutup</button><span class="lapor" aria-live="polite"></span></div>
<div class="layar"><canvas width="640" height="360"></canvas><p class="kosong">Tambahkan video atau foto untuk mulai mengedit</p></div>
<div class="kendali"><button type="button" data-a="putar" class="putar" aria-label="Putar atau jeda"><svg class="i"><use href="#play"/></svg></button><input type="range" class="geser" min="0" max="0" step="0.05" value="0" aria-label="Posisi video"><span class="waktu">0:00 / 0:00</span><label class="tambah" aria-label="Tambah video atau foto"><svg viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M12 5v14M5 12h14"/></svg><input type="file" class="file-video" accept="video/*,image/*" multiple hidden></label></div>
<div class="jalur"><div class="timeline"></div><div class="bar-teks"></div><div class="bar-musik" hidden><span></span></div></div>
<div class="urung"><button type="button" data-a="urung"><svg viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M9 7L4 12l5 5M4 12h10a6 6 0 0 1 6 6"/></svg> Undo</button><button type="button" data-a="ulang-lagi"><svg viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M15 7l5 5-5 5M20 12H10a6 6 0 0 0-6 6"/></svg> Redo</button></div>
<div class="bar-lapis"></div>

<div class="gudang"></div>
<div class="alat-edit"><button type="button" data-tab="klip" class="on"><svg class="i"><use href="#cut"/></svg><small>Potong</small></button><button type="button" data-tab="zoom"><svg class="i"><use href="#eye"/></svg><small>Zoom</small></button><button type="button" data-tab="transisi"><svg class="i"><use href="#magic"/></svg><small>Transisi</small></button><button type="button" data-tab="teks"><b>T</b><small>Teks</small></button><button type="button" data-tab="musik"><svg class="i"><use href="#play"/></svg><small>Musik</small></button><button type="button" data-tab="ekspor"><svg class="i"><use href="#down"/></svg><small>Simpan</small></button><button type="button" data-tab="ukuran"><svg class="i"><use href="#grid"/></svg><small>Ukuran</small></button></div>
<section data-p="ukuran" hidden><div class="pilihan rasio"><button type="button" data-a="opsi" data-val="0" class="on">Asli</button><button type="button" data-a="opsi" data-val="0.5625">Reels 9:16</button><button type="button" data-a="opsi" data-val="0.75">Potret 3:4</button><button type="button" data-a="opsi" data-val="0.8">Feed 4:5</button><button type="button" data-a="opsi" data-val="1">Kotak 1:1</button><button type="button" data-a="opsi" data-val="1.7778">Lanskap 16:9</button></div></section>

<section data-p="klip">
<p class="judul-klip">Ketuk klip di timeline untuk memilihnya.</p>
<button type="button" class="wide besar" data-a="belah">Potong di sini</button>
<label>Awal <output class="o-awal">0.0</output> detik<input type="range" class="awal" min="0" step="0.1" value="0"></label>
<label>Kecepatan klip (0,25–3×)<input type="range" class="laju" min="0.25" max="3" step="0.25" value="1"></label><label>Suara klip (0 = bisu)<input type="range" class="vol-klip" min="0" max="100" value="100"></label><button type="button" data-a="tempo" data-val="0.5">Slowmo di titik kunci</button><button type="button" data-a="tempo" data-val="2">Cepat di titik kunci</button><button type="button" class="wide" data-a="mp3">Ambil MP3 dari klip</button>
<label>Akhir <output class="o-akhir">0.0</output> detik<input type="range" class="akhir" min="0" step="0.1" value="0"></label>
<div class="grid2"><button type="button" data-a="kiri"><svg class="i" viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M19 12H5M11 6l-6 6 6 6"/></svg> Maju</button><button type="button" data-a="kanan">Mundur <svg class="i" viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M5 12h14M13 6l6 6-6 6"/></svg></button><button type="button" data-a="ganda">Gandakan</button><button type="button" data-a="hapus" class="red">Hapus klip</button></div>
</section>

<section data-p="zoom" class="berhalaman" data-hal="1" hidden><div class="hal-tab"><button type="button" data-a="hal" data-val="1">1</button><button type="button" data-a="hal" data-val="2">2</button></div><div class="hal hal1">
<label>Zoom <output>1</output>×<input type="range" class="zoom" min="0.5" max="4" step="0.05" value="1"></label>
<label>Kiri <svg class="i" viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M4 12h16M8 8l-4 4 4 4M16 8l4 4-4 4"/></svg> kanan<input type="range" class="zx" min="0" max="100" value="50"></label>
<label>Atas <svg class="i" viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M12 4v16M8 8l4-4 4 4M8 16l4 4 4-4"/></svg> bawah<input type="range" class="zy" min="0" max="100" value="50"></label>
<button type="button" class="besar" data-a="titik"><svg class="i" viewBox="0 0 24 24" width="16" height="16" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M12 4l8 8-8 8-8-8z"/></svg> Titik kunci</button>
<button type="button" data-a="titik-hapus">Hapus titik</button><button type="button" data-a="zoom-reset" class="red">Reset</button>
</div><div class="hal hal2"><div class="grup">Template animasi zoom (klip terpilih)<div class="pilihan"><button type="button" data-a="anim" data-val="0.5">Hentak 0,5 dtk</button><button type="button" data-a="anim" data-val="1">Hentak 1 dtk</button><button type="button" data-a="anim" data-val="2">Hentak 2 dtk</button><button type="button" data-a="anim" data-val="masuk">Zoom masuk</button><button type="button" data-a="anim" data-val="keluar">Zoom keluar</button><button type="button" data-a="anim" data-val="ayun">Ayun</button></div></div><button type="button" data-a="titik">Manual: + titik di sini</button><button type="button" data-a="zoom-reset" class="red">Hapus animasi</button></div></section>
<section data-p="transisi" hidden>
<p class="judul-efek"></p>
<div class="chips"></div>
<button type="button" class="wide" data-a="semua">Terapkan ke semua</button>
<div class="grup">Penutup<div class="pilihan penutup"><button type="button" data-a="opsi" data-val="tidak" class="on">Langsung</button><button type="button" data-a="opsi" data-val="gelap">Gelap</button><button type="button" data-a="opsi" data-val="blur">Blur</button><button type="button" data-a="opsi" data-val="tirai">Tirai</button></div></div>
<label>Durasi <output>0.8</output> detik<input type="range" class="durasi" min="0.2" max="2" step="0.1" value="0.8"></label>
<label class="centang"><input type="checkbox" class="bingkai"> Bingkai sinema</label>
</section>

<section data-p="teks" hidden><button type="button" class="wide besar" data-a="t-baru">＋ Teks</button><div class="daftar-teks"></div></section>

<section data-p="musik" class="berhalaman" data-hal="1" hidden><div class="hal-tab"><button type="button" data-a="hal" data-val="1">1</button><button type="button" data-a="hal" data-val="2">2</button></div><div class="hal hal1">
<label class="tambah">Pilih musik<input type="file" class="file-musik" accept="audio/*,video/*" hidden></label>
<p class="nama-musik">Belum ada musik.</p>
<button type="button" class="wide red" data-a="m-hapus" hidden>Hapus musik</button>
<label>Musik <output>60</output>%<input type="range" class="vol-musik" min="0" max="100" value="60"></label>
<label>Suara video <output>100</output>%<input type="range" class="vol-video" min="0" max="100" value="100"></label>
</div><div class="hal hal2"><label>Mulai <output>0</output> detik<input type="range" class="jeda" min="0" max="15" step="0.5" value="0"></label>
<label>Fade masuk <output>2</output> detik<input type="range" class="fade-masuk" min="0" max="10" step="0.5" value="2"></label>
<label>Fade keluar <output>3</output> detik<input type="range" class="fade-keluar" min="0" max="10" step="0.5" value="3"></label>
<label class="centang"><input type="checkbox" class="ulang" checked> Ulangi</label></div>
</section>

<section data-p="ekspor" hidden>
<div class="grup">Kualitas<div class="pilihan kualitas"><button type="button" data-a="opsi" data-val="854">480p</button><button type="button" data-a="opsi" data-val="1280" class="on">720p</button><button type="button" data-a="opsi" data-val="1920">1080p</button><button type="button" data-a="opsi" data-val="2560">1440p</button></div>Frame per detik<div class="pilihan fps"><button type="button" data-a="opsi" data-val="24">24</button><button type="button" data-a="opsi" data-val="30" class="on">30</button><button type="button" data-a="opsi" data-val="60">60</button></div></div>
<button type="button" class="main buat" data-a="buat">Buat video</button>
<button type="button" class="wide red henti" data-a="henti" hidden>Batalkan</button>
</section>"##;

const HTML_TEKS: &str = r##"
<div class="hal-tab"><button type="button" data-a="hal" data-val="1">1</button><button type="button" data-a="hal" data-val="2">2</button></div><div class="hal hal1"><label><textarea class="isi" rows="2" placeholder="Tulis di sini"></textarea></label>
<div class="grid2">
<div class="grup">Gaya<div class="pilihan gaya"><button type="button" data-a="opsi" data-val="biasa" class="on">Biasa</button><button type="button" data-a="opsi" data-val="tebal">Tebal</button><button type="button" data-a="opsi" data-val="kecil">Kecil</button><button type="button" data-a="opsi" data-val="3d">3D</button><button type="button" data-a="opsi" data-val="neon">Neon</button><button type="button" data-a="opsi" data-val="garis">Garis</button><button type="button" data-a="opsi" data-val="kotak">Kotak</button></div></div>
</div><div class="hal hal2"><div class="grup">Huruf<div class="pilihan font"><button type="button" data-a="opsi" data-val="Jakarta, sans-serif" class="on">Jakarta</button><button type="button" data-a="opsi" data-val="Pensil, cursive">Pensil</button><button type="button" data-a="opsi" data-val="serif">Serif</button><button type="button" data-a="opsi" data-val="monospace">Ketik</button><button type="button" data-a="opsi" data-val="Impact, sans-serif-condensed, sans-serif">Poster</button><button type="button" data-a="opsi" data-val="cursive">Sambung</button></div></div>
<div class="grup">Animasi masuk<div class="pilihan animasi"><button type="button" data-a="opsi" data-val="pudar" class="on">Pudar</button><button type="button" data-a="opsi" data-val="naik">Naik</button><button type="button" data-a="opsi" data-val="zoom">Zoom</button><button type="button" data-a="opsi" data-val="tidak">Diam</button></div></div>
<div class="grup">Animasi keluar<div class="pilihan keluar-a"><button type="button" data-a="opsi" data-val="pudar" class="on">Pudar</button><button type="button" data-a="opsi" data-val="naik">Turun</button><button type="button" data-a="opsi" data-val="zoom">Zoom</button><button type="button" data-a="opsi" data-val="tidak">Diam</button></div></div>
<div class="grup">Selama tampil<div class="pilihan loop-a"><button type="button" data-a="opsi" data-val="tidak" class="on">Diam</button><button type="button" data-a="opsi" data-val="denyut">Denyut</button><button type="button" data-a="opsi" data-val="goyang">Goyang</button><button type="button" data-a="opsi" data-val="layang">Melayang</button></div></div>
<div class="grup">Warna<div class="pilihan warna"><button type="button" data-a="opsi" data-val="#ffffff" style="background:#ffffff" aria-label="#ffffff" class="on"></button><button type="button" data-a="opsi" data-val="#000000" style="background:#000000" aria-label="#000000"></button><button type="button" data-a="opsi" data-val="#ffd21f" style="background:#ffd21f" aria-label="#ffd21f"></button><button type="button" data-a="opsi" data-val="#ff4d4d" style="background:#ff4d4d" aria-label="#ff4d4d"></button><button type="button" data-a="opsi" data-val="#3ddc84" style="background:#3ddc84" aria-label="#3ddc84"></button><button type="button" data-a="opsi" data-val="#3da9ff" style="background:#3da9ff" aria-label="#3da9ff"></button><button type="button" data-a="opsi" data-val="#ff6fd8" style="background:#ff6fd8" aria-label="#ff6fd8"></button></div></div>
<label>Muncul (detik)<input type="number" class="mulai" min="0" step="0.5" value="0"></label>
<label>Hilang (detik)<input type="number" class="selesai" min="0" step="0.5" placeholder="akhir"></label>
<button type="button" data-a="t-mulai">Muncul di sini</button><button type="button" data-a="t-selesai">Hilang di sini</button>
</div>
<label>Ukuran<input type="range" class="ukuran" min="3" max="20" value="8"></label>
<label>Posisi atas-bawah<input type="hidden" class="tx" value="50"><input type="range" class="posisi" min="8" max="92" value="75"></label>
<button type="button" class="wide" data-a="t-potong">Potong teks di garis waktu</button><button type="button" class="wide red" data-a="t-hapus">Hapus teks</button></div>"##;

fn q(o: &JsValue, s: &str) -> JsValue { call(o, "querySelector", &[s.into()]) }
fn semua(o: &JsValue, s: &str) -> Vec<JsValue> { Array::from(&call(o, "querySelectorAll", &[s.into()])).iter().collect() }
fn str_(o: &JsValue, k: &str) -> String { get(o, k).as_string().unwrap_or_default() }
fn val(o: &JsValue, s: &str) -> String { str_(&q(o, s), "value") }
fn num(o: &JsValue, s: &str) -> f64 { val(o, s).parse().unwrap_or(0.0) }
fn angka(o: &JsValue, k: &str) -> f64 { get(o, k).as_f64().unwrap_or(0.0) }
fn cek(o: &JsValue, s: &str) -> bool { get(&q(o, s), "checked").is_truthy() }
fn url(m: &str, a: &JsValue) -> JsValue { call(&global("URL"), m, &[a.clone()]) }
fn status(t: &str) {
    API.with(|a| set(&get(&a.borrow(), "status"), "textContent", t));
    set(&q(&global("document"), ".studio .lapor"), "textContent", t);
}
/// Pilihan kustom menyimpan nilainya di properti value
fn awali(o: &JsValue) { for p in semua(o, ".pilihan") { set(&p, "value", str_(&get(&q(&p, ".on"), "dataset"), "val").as_str()); } }
fn foto(f: &JsValue) -> bool { str_(f, "type").starts_with("image/") }
fn jam(t: f64) -> String { let t = t.max(0.0) as u32; format!("{}:{:02}", t / 60, t % 60) }
fn mainkan(v: &JsValue) { let p = call(v, "play", &[]); if p.is_object() { call(&p, "catch", &[cb(|_| {})]); } }
fn num_prop(o: &JsValue, s: &str) -> f64 { val(o, s).parse().unwrap_or(0.0) }
fn konteks2d(c: &JsValue) -> JsValue { call(c, "getContext", &["2d".into()]) }

/// Gambar video utuh di tengah kanvas, sisanya hitam
fn muat(c: &JsValue, v: &JsValue) {
    let (w, h, vw, vh) = (angka(c, "width"), angka(c, "height"), angka(v, "videoWidth").max(angka(v, "naturalWidth")), angka(v, "videoHeight").max(angka(v, "naturalHeight")));
    if vw == 0.0 { return; }
    let x = konteks2d(c);
    set(&x, "fillStyle", "#000");
    call(&x, "fillRect", &[0.into(), 0.into(), w.into(), h.into()]);
    let k = (w / vw).min(h / vh);
    gambar(&x, v, (w - vw * k) / 2.0, (h - vh * k) / 2.0, vw * k, vh * k);
}

impl St {
    fn total(&self) -> f64 { self.klip.iter().map(Klip::len).sum() }
    fn awal(&self, i: usize) -> f64 { self.klip.iter().take(i).map(Klip::len).sum() }
    /// Efek di akhir klip i ditentukan sambungan sesudahnya
    fn keluar(&self, i: usize) -> String {
        match self.klip.get(i + 1) { Some(k) if k.efek == "halus" => "tidak".into(), Some(k) => k.efek.clone(), None => self.penutup.clone() }
    }
    fn teks(&self) -> Vec<Teks> {
        semua(&self.panel, ".blok-teks").iter().map(|t| Teks {
            isi: val(t, ".isi"), gaya: val(t, ".gaya"), font: val(t, ".font"), warna: val(t, ".warna"), ukuran: num(t, ".ukuran"),
            posisi: num(t, ".posisi"), mulai: num(t, ".mulai"), selesai: num(t, ".selesai"), animasi: val(t, ".animasi"), keluar_anim: val(t, ".keluar-a"), loop_anim: val(t, ".loop-a"), x: val(t, ".tx").parse().unwrap_or(50.0),
        }).filter(|t| !t.isi.trim().is_empty()).collect()
    }
    fn musik_atur(&self) -> Option<Musik> {
        let file = get(&q(&self.panel, ".file-musik"), "berkas");
        file.is_object().then(|| Musik {
            file, volume: num(&self.panel, ".vol-musik") / 100.0, jeda: num(&self.panel, ".jeda"),
            masuk: num(&self.panel, ".fade-masuk"), keluar: num(&self.panel, ".fade-keluar"), ulang: cek(&self.panel, ".ulang"), geser: str_(&q(&self.panel, ".file-musik"), "geser").parse().unwrap_or(0.0),
        })
    }
    fn ukur(&self) {
        let Some(k) = self.klip.first() else { return };
        let mut r = num_prop(&self.panel, ".rasio");
        if r <= 0.0 { r = angka(&k.video, "videoWidth").max(angka(&k.video, "naturalWidth")) / angka(&k.video, "videoHeight").max(angka(&k.video, "naturalHeight")).max(1.0); }
        if !r.is_finite() || r <= 0.0 { return; }
        let (w, h) = if r >= 1.0 { (640.0, (640.0 / r).round()) } else { ((640.0 * r).round(), 640.0) };
        for c in [&self.layar, &self.bersih, &self.lalu, &self.zoom] { if angka(c, "width") != w || angka(c, "height") != h { set(c, "width", w); set(c, "height", h); } }
    }
    fn jeda(&mut self) {
        self.main = false;
        for k in &self.klip { call(&k.video, "pause", &[]); }
        for l in &self.lapis { call(&l.k.video, "pause", &[]); }
        call(&self.musik, "pause", &[]);
        set(&q(&self.panel, ".putar"), "innerHTML", PUTAR);
    }
    fn isi_lalu(&self, i: usize) {
        if i == 0 { return; }
        if let Some(k) = self.klip.get(i - 1) { perbesar(&konteks2d(&self.lalu), &k.ekor, angka(&self.lalu, "width"), angka(&self.lalu, "height"), zoom_di(&k.kunci, k.dasar, k.selesai)); }
    }
    fn cari(&mut self, t: f64) {
        if self.klip.is_empty() { return; }
        self.t = t.clamp(0.0, self.total());
        let (mut i, mut awal) = (0, 0.0);
        while i + 1 < self.klip.len() && self.t >= awal + self.klip[i].len() { awal += self.klip[i].len(); i += 1; }
        for (j, k) in self.klip.iter().enumerate() { if j != i { call(&k.video, "pause", &[]); } }
        self.aktif = i;
        let k = &self.klip[i];
        let mau = k.mulai + (self.t - awal).min((k.len() - 0.05).max(0.0)) * k.laju;
        if get(&k.video, "seeking").is_truthy() { TUNDA.with(|c| c.set(Some((i, mau)))); }
        else { TUNDA.with(|c| c.set(None)); set(&k.video, "currentTime", mau); }
        if self.main { mainkan(&k.video); }
        self.isi_lalu(i);
    }
    fn putar(&mut self) {
        if self.klip.is_empty() { return; }
        if self.main { return self.jeda(); }
        self.main = true;
        self.sentuh = false;
        self.macet = 0;
        for k in &self.klip { set(&k.video, "muted", false); }
        set(&q(&self.panel, ".putar"), "innerHTML", JEDA);
        let t = if self.t >= self.total() - 0.1 { 0.0 } else { self.t };
        self.cari(t);
    }
    /// Dipanggil ±30x per detik: lanjut ke klip berikutnya, gambar layar, atur volume
    fn denyut(&mut self) {
        if let Some((i, mau)) = TUNDA.with(Cell::get) {
            if let Some(k) = self.klip.get(i) {
                let lama = LAMA.with(|c| c.replace(c.get() + 1));
                if lama > 20 || !get(&k.video, "seeking").is_truthy() { LAMA.with(|c| c.set(0)); TUNDA.with(|c| c.set(None)); set(&k.video, "currentTime", mau); }
            }
        }
        if !get(&self.panel, "isConnected").is_truthy() { if self.main { self.jeda(); } return; }
        if self.klip.is_empty() { return; }
        let kini = call(&global("performance"), "now", &[]).as_f64().unwrap_or(0.0);
        self.dt = ((kini - self.jam) / 1000.0).clamp(0.0, 0.05);
        self.jam = kini;
        self.aktif = self.aktif.min(self.klip.len() - 1);
        if self.main {
            let v = self.klip[self.aktif].video.clone();
            if foto(&self.klip[self.aktif].file) {
                self.t += self.dt;
                if self.t >= self.awal(self.aktif) + self.klip[self.aktif].len() {
                    if self.aktif + 1 < self.klip.len() { let t = self.awal(self.aktif + 1); self.cari(t); } else { self.t = self.total(); self.jeda(); }
                }
            } else {
            if get(&v, "paused").is_truthy() && !get(&v, "ended").is_truthy() {
                self.macet += 1;
                if self.macet == 20 { set(&v, "muted", true); status("HP menahan suara: pratinjau diputar tanpa suara."); }
                if self.macet % 10 == 0 { mainkan(&v); }
            }
            let kini_v = angka(&v, "currentTime");
            if (kini_v - self.diam.0).abs() < 0.001 { self.diam.1 += self.dt; } else { self.diam = (kini_v, 0.0); }
            if get(&v, "error").is_object() {
                // galat decoder sering hanya sementara: muat ulang dulu, klip tidak dilewati
                self.diam.1 = 0.0;
                if GALAT.with(|g| g.replace(g.get() + 1)) < 4 {
                    let di = angka(&v, "currentTime");
                    call(&v, "load", &[]);
                    set(&v, "currentTime", di);
                    status("Memuat ulang video…");
                } else {
                    GALAT.with(|g| g.set(0));
                    self.jeda();
                    status("Video macet. Tekan putar untuk mencoba lagi.");
                }
                return;
            }
            if self.diam.1 > 1.5 && (!get(&v, "seeking").is_truthy() || self.diam.1 > 6.0) {
                self.diam.1 = 0.0;
                set(&v, "currentTime", kini_v + 0.1);
                mainkan(&v);
            }
            let k = &self.klip[self.aktif];
            set(&k.video, "playbackRate", k.laju);
            let lokal = (angka(&k.video, "currentTime") - k.mulai) / k.laju;
            if lokal >= k.len() - 0.05 || get(&k.video, "ended").is_truthy() {
                let lebur = self.klip.get(self.aktif + 1).map_or(false, |n| n.efek == "halus" && n.video != k.video);
                if lebur { set(&k.video, "volume", 0.0); } else { call(&k.video, "pause", &[]); }
                if self.aktif + 1 < self.klip.len() {
                    self.aktif += 1;
                    let n = &self.klip[self.aktif];
                    // lompat hanya bila perlu; seek membuat patah
                    if (angka(&n.video, "currentTime") - n.mulai).abs() > 0.3 { set(&n.video, "currentTime", n.mulai); }
                    set(&n.video, "muted", false);
                    mainkan(&n.video);
                    self.isi_lalu(self.aktif);
                    self.t = self.awal(self.aktif);
                } else { self.t = self.total(); self.jeda(); }
            } else {
                let asli = self.awal(self.aktif) + lokal.max(0.0);
                let awal = self.awal(self.aktif);
                // waktu tidak pernah mundur; di awal klip transisi tetap jalan walau video baru belum siap
                if !get(&v, "seeking").is_truthy() || self.t - awal < 0.25 {
                    let macet = get(&v, "paused").is_truthy() && self.t - awal >= 0.25;
                    let maju = if macet { 0.0 } else { self.dt };
                    self.t = (self.t + maju).min((asli + 0.1).max(awal + 0.25)).max(asli).max(self.t).min(awal + k.len());
                }
                if let Some(n) = self.klip.get(self.aktif + 1) {
                    let lain = n.video != v && !foto(&n.file) && !get(&n.video, "seeking").is_truthy();
                    let diam = get(&n.video, "paused").is_truthy();
                    if lain && diam && (angka(&n.video, "currentTime") - n.mulai).abs() > 0.05 { set(&n.video, "currentTime", n.mulai); }
                }
            }
            }
        }
        let i = self.aktif;
        if self.main && i > 0 {
            let p = &self.klip[i - 1];
            if p.video != self.klip[i].video && !get(&p.video, "paused").is_truthy() {
                let lewat = self.t - self.awal(i);
                if self.klip[i].efek == "halus" && lewat < num(&self.panel, ".durasi") {
                    perbesar(&konteks2d(&self.lalu), &p.video, angka(&self.lalu, "width"), angka(&self.lalu, "height"), zoom_di(&p.kunci, p.dasar, p.selesai));
                } else { call(&p.video, "pause", &[]); }
            }
        }
        let (total, awal) = (self.total(), self.awal(i));
        let keluar = self.keluar(i);
        if self.pilih != self.aktif && self.aktif < self.klip.len() { self.pilih = self.aktif; self.gambar_ulang(); }
        let k = &self.klip[i];
        if foto(&k.file) || (!get(&k.video, "seeking").is_truthy() && angka(&k.video, "readyState") >= 2.0) { muat(&self.bersih, &k.video); }
        let (lokal, durasi) = ((self.t - awal).clamp(0.0, k.len()), num(&self.panel, ".durasi"));
        let mut teks = self.teks();
        // saat dijeda teks ditampilkan penuh supaya langsung terlihat
        if !self.main { for x in &mut teks { x.animasi = "tidak".into(); x.keluar_anim = "tidak".into(); x.loop_anim = "tidak".into(); } }
        let zoom = zoom_di(&k.kunci, k.dasar, k.mulai + lokal * k.laju);
        perbesar_putar(&konteks2d(&self.zoom), &self.bersih, angka(&self.zoom, "width"), angka(&self.zoom, "height"), zoom, &k.file);
        for e in semua(&self.panel, ".putar-video") {
            let v = crate::overlay::baca(&k.file).gaya[7].clone();
            let v = if v.is_empty() { "0".to_string() } else { v };
            if e != get(&global("document"), "activeElement") && str_(&e, "value") != v { set(&e, "value", v.as_str()); }
        }
        if !k.kunci.is_empty() {
            for (s, v) in [(".zoom", zoom.0), (".zx", zoom.1 * 100.0), (".zy", zoom.2 * 100.0)] { set(&q(&self.panel, s), "value", v); }
        }
        // ikuti titik kunci hanya saat waktu berubah, supaya overlay tetap bisa diseret
        if (WAKTU.with(|w| w.replace(self.t)) - self.t).abs() > 0.001 {
            let t = self.t;
            for (n, l) in self.lapis.iter_mut().enumerate() { if SERET.with(Cell::get) == n { continue; } if let Some(p) = crate::overlay::posisi(&l.k.file, t - l.di + l.k.mulai) { (l.x, l.y, l.skala) = p; } }
        }
        for l in &self.lapis {
            let (v, lewat) = (&l.k.video, self.t - l.di);
            let aktif = lewat >= 0.0 && lewat < l.k.len();
            if !foto(&l.k.file) {
                let mau = l.k.mulai + lewat.max(0.0);
                if aktif && self.main {
                    set(v, "muted", false);
                    set(v, "volume", (num(&self.panel, ".vol-video") / 100.0).clamp(0.0, 1.0));
                    if (angka(v, "currentTime") - mau).abs() > 0.3 { set(v, "currentTime", mau); }
                    if get(v, "paused").is_truthy() { mainkan(v); }
                } else {
                    call(v, "pause", &[]);
                    if aktif && !get(v, "seeking").is_truthy() && (angka(v, "currentTime") - mau).abs() > 0.1 { set(v, "currentTime", mau); }
                }
            }
            if aktif { crate::overlay::lukis(&konteks2d(&self.zoom), v, &l.k.file, angka(&self.zoom, "width"), angka(&self.zoom, "height"), (l.x, l.y, l.skala), (self.t - l.di, l.k.len())); }
        }
        // bar video lapisan
        let wadah = q(&self.panel, ".bar-lapis");
        if semua(&wadah, "p").len() != self.lapis.len() {
            let baris: Vec<JsValue> = (0..self.lapis.len()).map(|n| el("div", &[("innerHTML", format!(r#"<p><span data-n="{n}"></span></p><div class="pangkas"><b>Pangkas</b><button type="button" class="bentuk" data-n="{n}" data-r="0">Asli</button><button type="button" class="bentuk" data-n="{n}" data-r="1">1:1</button><button type="button" class="bentuk" data-n="{n}" data-r="0.5625">9:16</button><button type="button" class="bentuk" data-n="{n}" data-r="1.7778">16:9</button><button type="button" class="bentuk" data-n="{n}" data-r="0.8">4:5</button><label>Kiri<input type="range" class="sisi" data-n="{n}" data-s="0" min="0" max="48" value="0"></label><label>Atas<input type="range" class="sisi" data-n="{n}" data-s="1" min="0" max="48" value="0"></label><label>Kanan<input type="range" class="sisi" data-n="{n}" data-s="2" min="0" max="48" value="0"></label><label>Bawah<input type="range" class="sisi" data-n="{n}" data-s="3" min="0" max="48" value="0"></label></div><input type="range" class="lapis-besar" data-n="{n}" min="5" max="300" value="{}" aria-label="Ukuran lapisan"><button type="button" data-a="turun" data-n="{n}">Kembalikan</button>"#, self.lapis[n].skala).into())], &[])).collect();
            call(&wadah, "replaceChildren", &baris);
        }
        for (l, sp) in self.lapis.iter().zip(semua(&wadah, "p>span")) {
            set(&sp, "textContent", format!("Overlay · {:.1}s", l.k.len()).as_str());
            let css = format!("left:calc(50% + {:.1}px);width:{:.1}px", (l.di - self.t) * pps(), l.k.len() * pps());
            if str_(&get(&sp, "dataset"), "css") != css { set(&get(&sp, "style"), "cssText", css.as_str()); set(&get(&sp, "dataset"), "css", css.as_str()); }
        }
        for e in semua(&wadah, "[data-gy]") {
            if e == get(&global("document"), "activeElement") { continue; }
            let d = get(&e, "dataset");
            let (n, k) = (str_(&d, "n").parse::<usize>().unwrap_or(0), str_(&d, "gy"));
            let Some(l) = self.lapis.get(n) else { continue };
            let v = match k.as_str() { "x" => l.x.to_string(), "y" => l.y.to_string(), _ => crate::overlay::baca(&l.k.file).gaya[k.parse::<usize>().unwrap_or(0).min(6)].clone() };
            if !v.is_empty() && str_(&e, "value") != v { set(&e, "value", v.as_str()); }
        }
        for e in semua(&wadah, ".sisi") {
            let d = get(&e, "dataset");
            let (n, k): (usize, usize) = (str_(&d, "n").parse().unwrap_or(0), str_(&d, "s").parse().unwrap_or(0));
            if let Some(l) = self.lapis.get(n) { set(&e, "value", (crate::overlay::baca(&l.k.file).potong[k.min(3)] * 100.0).round()); }
        }
        hentak(&konteks2d(&self.zoom), &self.zoom, angka(&self.zoom, "width"), angka(&self.zoom, "height"), self.t, &self.beat, self.kilat);
        lukis(&konteks2d(&self.layar), &self.zoom, &self.lalu, angka(&self.layar, "width"), angka(&self.layar, "height"), &Adegan {
            // saat dijeda, klip pertama/terakhir tetap terlihat (tidak hitam)
            masuk: if !self.main && self.t < 0.05 { "tidak" } else { &k.efek }, keluar: &keluar,
            ada_lalu: i > 0, t: lokal, len: k.len(), global: self.t, total: total + 0.001, langkah: 0.001, durasi, bingkai: cek(&self.panel, ".bingkai"), teks: &teks,
        });
        let suara = num(&self.panel, ".vol-video") / 100.0 * gain_klip(&k.efek, &keluar, durasi, lokal, k.len());
        set(&k.video, "volume", (suara * k.vol).clamp(0.0, 1.0));
        if let (true, Some(mu)) = (self.main, self.musik_atur()) {
            let panjang = angka(&self.musik, "duration");
            let akhir = if mu.ulang || !panjang.is_finite() { total } else { total.min(mu.jeda + panjang - mu.geser) };
            if self.t >= mu.jeda && self.t < akhir && panjang > 0.0 {
                let posisi = (self.t - mu.jeda + mu.geser) % panjang;
                if (angka(&self.musik, "currentTime") - posisi).abs() > 0.35 { set(&self.musik, "currentTime", posisi); }
                set(&self.musik, "volume", gain_musik(&mu, self.t, mu.jeda, akhir).clamp(0.0, 1.0));
                if get(&self.musik, "paused").is_truthy() { mainkan(&self.musik); }
            } else { call(&self.musik, "pause", &[]); }
        }
        // bar durasi teks
        let bar = q(&self.panel, ".bar-teks");
        let blok = semua(&self.panel, ".blok-teks");
        while semua(&bar, "div").len() < blok.len() { call(&bar, "append", &[el("div", &[], &[el("span", &[], &[])])]); }
        // posisi mengikuti video: garis tengah = waktu sekarang, 1 detik = pps() piksel
        let tengah = angka(&call(&bar, "getBoundingClientRect", &[]), "width") / 2.0;
        let mut ujung: Vec<f64> = Vec::new(); // detik akhir tiap baris
        for (n, d) in semua(&bar, "div").iter().enumerate() {
            set(d, "hidden", n >= blok.len());
            let Some(b) = blok.get(n) else { continue };
            let (a, z) = (num(b, ".mulai"), num(b, ".selesai"));
            let z = if z > a { z.min(total) } else { total };
            let baris = ujung.iter().position(|u| *u <= a + 0.05).unwrap_or(ujung.len());
            if baris == ujung.len() { ujung.push(z); } else { ujung[baris] = z; }
            set(&get(d, "style"), "top", format!("{}px", baris * 30).as_str());
            let sp = q(d, "span");
            let kiri = (a - self.t) * pps();
            let lebar = ((z - a) * pps()).max(24.0);
            set(&sp, "textContent", format!("{} · {a:.1}–{z:.1}s", val(b, ".isi")).as_str());
            set(&get(&sp, "dataset"), "n", n.to_string().as_str());
            // tulisan tetap terlihat walau awal bar sudah lewat layar
            let geser = (-(tengah + kiri)).clamp(0.0, (lebar - 60.0).max(0.0));
            set(&get(&sp, "style"), "cssText", format!("left:calc(50% + {kiri}px);width:{lebar}px;padding-left:{}px", geser + 8.0).as_str());
        }
        set(&get(&bar, "style"), "height", format!("{}px", ujung.len() * 30).as_str());
        let jalur = q(&self.panel, ".bar-musik");
        let lagu = get(&q(&self.panel, ".file-musik"), "berkas");
        set(&jalur, "hidden", !lagu.is_object());
        if lagu.is_object() {
            let jeda = num(&self.panel, ".jeda");
            let sp = q(&jalur, "span");
            set(&sp, "textContent", format!("MP3 · {} · {jeda:.1}s", str_(&lagu, "name")).as_str());
            let kiri = (jeda - self.t) * pps();
            let lebar = ((total - jeda) * pps()).max(40.0);
            let tengah = angka(&call(&jalur, "getBoundingClientRect", &[]), "width") / 2.0;
            let gaya = get(&sp, "style");
            set(&gaya, "left", format!("calc(50% + {kiri}px)").as_str());
            set(&gaya, "width", format!("{lebar}px").as_str());
            set(&gaya, "paddingLeft", format!("{}px", (-(tengah + kiri)).max(0.0) + 8.0).as_str());
        }
        for i in semua(&self.panel, ".zx, .zy, .posisi") {
            let mut b = get(&i, "previousElementSibling");
            if str_(&b, "className") != "persen" {
                call(&i, "insertAdjacentHTML", &["beforebegin".into(), r#"<b class="persen"></b>"#.into()]);
                b = get(&i, "previousElementSibling");
            }
            set(&b, "textContent", format!("{}% (awal {}%)", str_(&i, "value"), str_(&i, "defaultValue")).as_str());
        }
        // posisi di timeline
        set(&q(&self.panel, ".geser"), "value", self.t);
        set(&q(&self.panel, ".waktu"), "textContent", format!("{} / {}", jam(self.t), jam(total)).as_str());
        let tl = q(&self.panel, ".timeline");
        // saat dijeda, jari yang memegang kendali
        if angka(&tl, "clientWidth") == 0.0 { set(&get(&tl, "dataset"), "hilang", "1"); }
        else if str_(&get(&tl, "dataset"), "hilang") == "1" {
            // timeline muncul lagi: kembali ke posisi sebelum disembunyikan
            set(&tl, "scrollLeft", (self.t * pps()).round());
            set(&get(&tl, "dataset"), "x", angka(&tl, "scrollLeft").to_string().as_str());
            set(&get(&tl, "dataset"), "hilang", "");
        }
        let meleset = !self.sentuh && angka(&tl, "clientWidth") > 0.0 && (angka(&tl, "scrollLeft") - self.t * pps()).abs() > 2.0;
        if self.main || meleset {
            let x = (self.t * pps()).round();
            set(&tl, "scrollLeft", x);
            set(&get(&tl, "dataset"), "x", angka(&tl, "scrollLeft").to_string().as_str());
        }
        for (j, b) in semua(&self.panel, ".blok-klip").iter().enumerate() {
            call(&get(b, "classList"), "toggle", &["jalan".into(), (j == i).into()]);
            call(&get(b, "classList"), "toggle", &["dipilih".into(), (j == self.pilih).into()]);
            if j == i { set(&get(&q(b, "i"), "style"), "left", format!("{}%", lokal / k.len().max(0.01) * 100.0).as_str()); }
        }
    }
    /// Bangun ulang timeline dan isi panel alat
    fn gambar_ulang(&mut self) {
        let n = self.klip.len();
        self.pilih = self.pilih.min(n.saturating_sub(1));
        let mut isi = Vec::new();
        for (i, k) in self.klip.iter().enumerate() {
            if i > 0 {
                let ikon = EFEK.iter().find(|e| e.0 == k.efek).map(|e| e.1).unwrap_or("");
                let b = el("button", &[("type", "button".into()), ("className", "sambung".into()), ("innerHTML", ikon.into()), ("title", "Atur transisi".into())], &[]);
                set(&get(&b, "dataset"), "i", i.to_string().as_str());
                set(&get(&b, "dataset"), "a", "sambung");
                if i == self.pilih { set(&b, "className", "sambung on"); }
                isi.push(b);
            }
            let b = el("button", &[("type", "button".into()), ("className", if i == self.pilih { "blok-klip dipilih" } else { "blok-klip" }.into())],
                &[k.kecil.clone(), el("small", &[("textContent", format!("{} · {:.1}s", i + 1, k.len()).into())], &[]), el("i", &[], &[])]);
            set(&get(&b, "dataset"), "src", str_(&k.video, "src").as_str());
            set(&get(&b, "dataset"), "mulai", k.mulai.to_string().as_str());
            set(&get(&b, "dataset"), "selesai", (k.mulai + k.len() * k.laju).to_string().as_str());
            if let Some(u) = call(&k.kecil, "toDataURL", &["image/jpeg".into(), 0.6.into()]).as_string() {
                set(&get(&b, "style"), "backgroundImage", format!("url({u})").as_str());
            }
            for u in &k.kunci {
                if u.0 >= k.mulai && u.0 <= k.selesai {
                    let t = el("u", &[], &[]);
                    set(&get(&t, "style"), "left", format!("{}%", (u.0 - k.mulai) / (k.selesai - k.mulai).max(0.01) * 100.0).as_str());
                    call(&b, "append", &[t]);
                }
            }
            set(&get(&b, "style"), "width", format!("{}px", k.len() * pps()).as_str());
            set(&get(&b, "dataset"), "i", i.to_string().as_str());
            set(&get(&b, "dataset"), "a", "pilih");
            isi.push(b);
        }
        call(&q(&self.panel, ".timeline"), "replaceChildren", &isi);
        let tl = q(&self.panel, ".timeline");
        let x = (self.t * pps()).round();
        if (angka(&tl, "scrollLeft") - x).abs() > 2.0 { set(&tl, "scrollLeft", x); }
        set(&get(&tl, "dataset"), "x", angka(&tl, "scrollLeft").to_string().as_str());
        set(&q(&self.panel, ".kosong"), "hidden", n > 0);
        set(&q(&self.panel, ".geser"), "max", self.total());
        for b in semua(&self.panel, "[data-p=klip] button, [data-p=klip] input, [data-a=semua]") { set(&b, "disabled", n == 0); }
        self.isi_panel();
    }
    fn isi_panel(&mut self) {
        if let Some(k) = self.klip.get(self.pilih) { set(&q(&self.panel, ".laju"), "value", k.laju); set(&q(&self.panel, ".vol-klip"), "value", k.vol * 100.0); }
        let judul = q(&self.panel, ".judul-klip");
        let chips = q(&self.panel, ".chips");
        let Some(k) = self.klip.get(self.pilih) else {
            set(&judul, "textContent", "Belum ada klip.");
            set(&q(&self.panel, ".judul-efek"), "textContent", "Belum ada klip.");
            call(&chips, "replaceChildren", &[]);
            return;
        };
        set(&judul, "textContent", format!("Klip {} dipilih: {}", self.pilih + 1, str_(&k.file, "name")).as_str());
        for (s, o, v) in [(".awal", ".o-awal", k.mulai), (".akhir", ".o-akhir", k.selesai)] {
            let r = q(&self.panel, s);
            set(&r, "max", k.dur);
            set(&r, "value", v);
            set(&q(&self.panel, o), "textContent", format!("{v:.1}").as_str());
        }
        set(&q(&self.panel, ".judul-efek"), "textContent",
            if self.pilih == 0 { "Pembuka video (awal klip 1). Ketuk tanda di antara klip untuk mengatur sambungan.".to_string() }
            else { format!("Sambungan klip {} ke klip {}", self.pilih, self.pilih + 1) }.as_str());
        let tombol: Vec<JsValue> = EFEK.iter().filter(|e| self.pilih > 0 || e.0 != "halus").map(|&(v, ikon, nama)| {
            let b = el("button", &[("type", "button".into()), ("className", if k.efek == v { "on" } else { "" }.into()), ("innerHTML", format!("{ikon}<small>{nama}</small>").into())], &[]);
            set(&get(&b, "dataset"), "a", "efek");
            set(&get(&b, "dataset"), "v", v);
            b
        }).collect();
        call(&chips, "replaceChildren", &tombol);
    }
}

/// Geseran jari di garis waktu = maju mundur
fn geser_jalur(s: &S, tl: &JsValue) {
    if angka(tl, "clientWidth") == 0.0 || str_(&get(tl, "dataset"), "hilang") == "1" { return; }
    let x = angka(tl, "scrollLeft");
    if (x - str_(&get(tl, "dataset"), "x").parse().unwrap_or(0.0)).abs() < 1.5 { return; }
    let Ok(mut st) = s.try_borrow_mut() else { return };
    set(&get(tl, "dataset"), "x", x.to_string().as_str());
    if !st.sentuh { return; }
    if st.main { st.jeda(); }
    st.cari(x / pps());
    if st.pilih != st.aktif { st.pilih = st.aktif; st.isi_panel(); }
}

fn buka_tab(panel: &JsValue, tab: &str) {
    for b in semua(panel, "[data-tab]") { call(&get(&b, "classList"), "toggle", &["on".into(), (str_(&get(&b, "dataset"), "tab") == tab).into()]); }
    for p in semua(panel, "[data-p]") { set(&p, "hidden", str_(&get(&p, "dataset"), "p") != tab); }
}

/// Pindah posisi video lalu tunggu gambarnya siap
async fn lompat(v: &JsValue, t: f64) {
    let p = Promise::new(&mut |res, _| {
        set(v, "onseeked", res.clone());
        call(&js_sys::global(), "setTimeout", &[res.into(), 2500.into()]);
        set(v, "currentTime", t);
    });
    let _ = JsFuture::from(p).await;
}

/// Ambil gambar kecil untuk timeline dan gambar terakhir untuk transisi halus
async fn siapkan(s: S, id: u32) {
    let Some(k) = s.borrow().klip.iter().find(|k| k.id == id).cloned() else { return };
    let v = k.video.clone();
    if foto(&k.file) {
        let _ = tunggu(call(&v, "decode", &[])).await;
        let mut st = s.borrow_mut();
        if let Some(x) = st.klip.iter_mut().find(|x| x.id == id) { x.dur = 15.0; if x.selesai <= 0.0 { x.selesai = 3.0; } }
        muat(&k.ekor, &v);
        muat(&k.kecil, &v);
        st.ukur();
        st.gambar_ulang();
        let t = st.t;
        if !st.main { st.cari(t); }
        return;
    }
    if angka(&v, "readyState") < 1.0 {
        let p = Promise::new(&mut |res, rej| { set(&v, "onloadedmetadata", res); set(&v, "onerror", rej); });
        if JsFuture::from(p).await.is_err() {
            status(&format!("{} tidak bisa diputar di HP ini", str_(&k.file, "name")));
            let mut st = s.borrow_mut();
            st.klip.retain(|x| x.id != id);
            return st.gambar_ulang();
        }
    }
    let mut dur = angka(&v, "duration");
    // rekaman tertentu belum tahu panjangnya sampai dilompati ke ujung
    if !dur.is_finite() { lompat(&v, 1e7).await; dur = angka(&v, "duration"); }
    if !dur.is_finite() || dur <= 0.0 { dur = 1.0; }
    let (mulai, selesai) = {
        let mut st = s.borrow_mut();
        let Some(i) = st.klip.iter().position(|x| x.id == id) else { return };
        let x = &mut st.klip[i];
        x.dur = dur;
        if x.selesai <= 0.0 { x.selesai = dur; }
        let r = (x.mulai, x.selesai);
        if i == 0 { st.ukur(); }
        r
    };
    lompat(&v, (selesai - 0.08).max(mulai)).await;
    muat(&k.ekor, &v);
    lompat(&v, mulai + 0.01).await;
    muat(&k.kecil, &v);
    let mut st = s.borrow_mut();
    st.gambar_ulang();
    let t = st.t;
    if !st.main { st.cari(t); }
}

fn klip_baru(st: &mut St, file: JsValue, alamat: String) -> Klip {
    st.nomor += 1;
    let video = el(if foto(&file) { "img" } else { "video" }, &[("playsInline", true.into()), ("preload", "auto".into()), ("src", alamat.as_str().into())], &[]);
    call(&q(&st.panel, ".gudang"), "append", &[video.clone()]);
    Klip { kunci: Vec::new(), dasar: (1.0, 0.5, 0.5), id: st.nomor, file, url: alamat, video, laju: 1.0, vol: 1.0, dur: 0.0, mulai: 0.0, selesai: 0.0, efek: "tidak".into(), kecil: kanvas(160.0, 90.0), ekor: kanvas(640.0, 360.0) }
}

fn proyek(st: &St, sisi: f64) -> Proyek {
    let bagian = st.klip.iter().enumerate().map(|(i, k)| Bagian { kunci: k.kunci.clone(), dasar: k.dasar, file: k.file.clone(), mulai: k.mulai, selesai: k.selesai, masuk: k.efek.clone(), keluar: st.keluar(i), laju: k.laju, vol: k.vol }).collect();
    Proyek { beat: st.beat.clone(), kilat: st.kilat, lapis: st.lapis.iter().map(|l| crate::render::Lapis { file: l.k.file.clone(), di: l.di, mulai: l.k.mulai, selesai: l.k.selesai, x: l.x, y: l.y, skala: l.skala }).collect(), bagian, teks: st.teks(), musik: st.musik_atur(), suara_video: num(&st.panel, ".vol-video") / 100.0, durasi: num(&st.panel, ".durasi"), bingkai: cek(&st.panel, ".bingkai"), sisi, fps: num(&st.panel, ".fps"), rasio: num(&st.panel, ".rasio") }
}

fn buat(s: &S, m: &JsValue) {
    let (panel, p) = {
        let mut st = s.borrow_mut();
        if st.klip.is_empty() { return status("Tambah video dulu."); }
        st.jeda();
        (st.panel.clone(), proyek(&st, num(&st.panel, ".kualitas")))
    };
    let sibuk = |panel: &JsValue, ya: bool| { set(&q(panel, ".buat"), "disabled", ya); set(&q(panel, ".henti"), "hidden", !ya); };
    sibuk(&panel, true);
    let (m, batal) = (m.clone(), BATAL.with(|b| b.clone()));
    batal.set(false);
    spawn_local(async move {
        crate::overlay::maju("Menyiapkan…", Some(0));
        match render(&p, &m, |t: &str| { status(t); crate::overlay::maju(t, None) }, batal).await {
            Ok(blob) => {
                let hasil = obj(&[("name", "video-edit.mp4".into()), ("blob", blob)]);
                API.with(|a| { call(&a.borrow(), "add", &[Array::of1(&hasil).into()]); });
                crate::overlay::maju("Video jadi, sedang diunduh.", Some(100));
                crate::overlay::unduh(&get(&hasil, "blob"));
                status("Video jadi.");
            }
            Err(e) => { let t = format!("Gagal: {}", str_(&e, "message")); crate::overlay::maju(&t, None); status(&t) }
        }
        sibuk(&panel, false);
    });
}

/// Satu penangan untuk semua tombol
fn aksi(s: &S, m: &JsValue, b: JsValue) {
    let data = get(&b, "dataset");
    let tab = str_(&data, "tab");
    let panel = s.borrow().panel.clone();
    if !tab.is_empty() { return buka_tab(&panel, &tab); }
    let a = str_(&data, "a");
    if (a == "belah" || a == "hapus") && balok_aksi(s, &panel, a == "belah") { return; }
    if a == "pilih" { crate::balok::PILIH.with(|p| p.set((0, 0, 0.0))); }
    if a == "kunci" || a == "kunci-saklar" || a.starts_with("ov-") { return ov_aksi(s, &panel, &a); }
    let i: usize = str_(&data, "i").parse().unwrap_or(0);
    match a.as_str() {
        "buat" => return buat(s, m),
        "henti" => { BATAL.with(|x| x.set(true)); return status("Membatalkan…"); }
        _ => {}
    }
    let mut st = s.borrow_mut();
    st.sentuh = false;
    let p = st.pilih;
    let mut siap = Vec::new();
    match a.as_str() {
        "putar" => return st.putar(),
        "hal" => { set(&get(&call(&b, "closest", &[".berhalaman".into()]), "dataset"), "hal", str_(&data, "val").as_str()); return; }
        "tutup" => { st.jeda(); drop(st); call(&q(&global("document"), "#toolbox button"), "click", &[]); return; }
        "opsi" => {
            let g = call(&b, "closest", &[".pilihan".into()]);
            set(&g, "value", str_(&data, "val").as_str());
            for y in semua(&g, "button") { call(&get(&y, "classList"), "toggle", &["on".into(), (y == b).into()]); }
            st.penutup = val(&panel, ".penutup");
            st.ukur();
            if call(&g, "matches", &[".penutup".into()]).is_truthy() {
                let t = st.total() - 1.5;
                st.main = true;
                st.cari(t);
                set(&q(&panel, ".putar"), "innerHTML", JEDA);
            } else if !st.main { let t = st.t; st.cari(t); }
            return;
        }
        "pilih" | "sambung" => {
            st.jeda();
            st.pilih = i;
            // sambungan: mundur sedikit supaya transisinya bisa langsung diputar
            let t = st.awal(i) + if a == "pilih" { 0.15 } else { -1.0 };
            st.cari(t);
            if a == "sambung" { buka_tab(&panel, "transisi"); }
        }
        "efek" => {
            st.klip[p].efek = str_(&data, "v");
            // putar langsung supaya efeknya terlihat
            let t = st.awal(p) - if p > 0 { 1.2 } else { 0.0 };
            st.main = true;
            set(&q(&panel, ".putar"), "innerHTML", JEDA);
            st.cari(t);
        }
        "semua" => {
            let v = st.klip[p].efek.clone();
            for k in st.klip.iter_mut().skip(1) { k.efek = v.clone(); }
            status("Transisi dipakai di semua sambungan.");
        }
        "belah" => {
            st.jeda();
            let i = st.aktif;
            let lokal = st.t - st.awal(i);
            if lokal < 0.2 || lokal > st.klip[i].len() - 0.2 { return status("Geser ke tengah klip dulu, lalu potong."); }
            let asal = st.klip[i].clone();
            let mut baru = klip_baru(&mut st, asal.file.clone(), asal.url.clone());
            baru.mulai = asal.mulai + lokal * asal.laju;
            baru.selesai = asal.selesai;
            baru.dur = asal.dur;
            baru.kunci = asal.kunci.clone();
            baru.dasar = asal.dasar;
            st.klip[i].selesai = baru.mulai;
            siap = vec![asal.id, baru.id];
            st.klip.insert(i + 1, baru);
            st.pilih = i + 1;
        }
        "ganda" => {
            let asal = st.klip[p].clone();
            let mut baru = klip_baru(&mut st, asal.file.clone(), asal.url.clone());
            baru.mulai = asal.mulai;
            baru.selesai = asal.selesai;
            baru.dur = asal.dur;
            baru.kunci = asal.kunci.clone();
            baru.dasar = asal.dasar;
            siap = vec![baru.id];
            st.klip.insert(p + 1, baru);
            st.pilih = p + 1;
        }
        "kiri" | "kanan" => {
            let j = if a == "kiri" { p.checked_sub(1) } else { Some(p + 1) };
            let Some(j) = j.filter(|j| *j < st.klip.len()) else { return };
            st.jeda();
            st.klip.swap(p, j);
            st.pilih = j;
            let t = st.awal(j);
            st.cari(t);
        }
        "hapus" => {
            st.jeda();
            st.klip.remove(p);
            if st.klip.is_empty() {
                st.t = 0.0;
                let x = konteks2d(&st.layar);
                call(&x, "clearRect", &[0.into(), 0.into(), angka(&st.layar, "width").into(), angka(&st.layar, "height").into()]);
                set(&q(&panel, ".waktu"), "textContent", "0:00 / 0:00");
            } else { let t = st.awal(p.min(st.klip.len() - 1)); st.cari(t); }
        }
        "t-baru" => {
            let t = el("div", &[("className", "blok-teks berhalaman".into()), ("innerHTML", HTML_TEKS.into())], &[]);
            set(&q(&t, ".mulai"), "value", format!("{:.1}", st.t).as_str());
            awali(&t);
            let lalu = call(&global("localStorage"), "getItem", &["kecilin-gaya".into()]).as_string().unwrap_or_default();
            for (k, v) in PILIHAN_TEKS.iter().chain(&[".ukuran", ".posisi"]).zip(lalu.split('|')) { if !v.is_empty() { set(&q(&t, k), "value", v); } }
            set(&get(&t, "dataset"), "hal", "1");
            call(&q(&panel, ".daftar-teks"), "prepend", &[t.clone()]);
            pilih_teks(&panel, &t);
            call(&q(&t, ".isi"), "focus", &[]);
        }
        "t-hapus" | "t-mulai" | "t-selesai" => {
            let t = call(&b, "closest", &[".blok-teks".into()]);
            if a == "t-hapus" { call(&t, "remove", &[]); }
            else { set(&q(&t, if a == "t-mulai" { ".mulai" } else { ".selesai" }), "value", format!("{:.1}", st.t).as_str()); }
        }
        "titik" | "titik-hapus" | "zoom-reset" | "anim" => {
            if st.klip.is_empty() { return; }
            st.jeda();
            let i = st.aktif;
            let waktu = st.klip[i].mulai + (st.t - st.awal(i)) * st.klip[i].laju;
            let k = &mut st.klip[i];
            let kini = zoom_di(&k.kunci, k.dasar, waktu);
            match a.as_str() {
                "titik" => { k.kunci.retain(|u| (u.0 - waktu).abs() > 0.15); k.kunci.push((waktu, kini.0, kini.1, kini.2)); k.kunci.sort_by(|a, b| a.0.total_cmp(&b.0)); }
                "anim" => {
                    let (a, z, (dz, x, y)) = (k.mulai, k.selesai, k.dasar);
                    let v = str_(&data, "val");
                    k.kunci = match v.as_str() {
                        "masuk" => vec![(a, dz, x, y), (z, dz * 1.4, x, y)],
                        "keluar" => vec![(a, dz * 1.4, x, y), (z, dz, x, y)],
                        "ayun" => (0..).map(|i| (a + i as f64, i)).take_while(|u| u.0 <= z).map(|(t, i)| (t, dz * 1.15, if i % 2 == 0 { x - 0.08 } else { x + 0.08 }, y)).collect(),
                        _ => {
                            let j: f64 = v.parse().unwrap_or(1.0);
                            (0..).map(|i| a + i as f64 * j).take_while(|t| *t < z).flat_map(|t| [(t, dz, x, y), (t + 0.1, dz * 1.25, x, y), (t + j * 0.7, dz, x, y)]).collect()
                        }
                    };
                }
                "titik-hapus" => k.kunci.retain(|u| (u.0 - waktu).abs() > 0.3),
                _ => { k.kunci.clear(); k.dasar = (1.0, 0.5, 0.5); for (s, v) in [(".zoom", 1.0), (".zx", 50.0), (".zy", 50.0)] { set(&q(&panel, s), "value", v); } }
            }
            st.pilih = i;
            status(match a.as_str() { "titik" => "Titik kunci disimpan.", "titik-hapus" => "Titik di posisi ini dihapus.", "zoom-reset" => "Zoom klip direset.", _ => "Animasi zoom dipasang." });
        }
        "m-hapus" => pasang_musik(&st, JsValue::UNDEFINED),
        _ => return,
    }
    st.gambar_ulang();
    drop(st);
    for id in siap { spawn_local(siapkan(s.clone(), id)); }
}

fn pasang_musik(st: &St, file: JsValue) {
    let input = q(&st.panel, ".file-musik");
    set(&input, "geser", "0");
    let nama = get(&file, "name").as_string();
    call(&st.musik, "pause", &[]);
    let lama = str_(&st.musik, "src");
    if lama.starts_with("blob:") { url("revokeObjectURL", &lama.as_str().into()); }
    if file.is_object() { set(&st.musik, "src", url("createObjectURL", &file)); } else { call(&st.musik, "removeAttribute", &["src".into()]); }
    set(&q(&st.panel, ".nama-musik"), "textContent", nama.as_deref().unwrap_or("Belum ada musik."));
    set(&q(&st.panel, "[data-a=m-hapus]"), "hidden", nama.is_none());
    set(&input, "berkas", file);
    set(&input, "value", "");
}

/// Geser slider atau pilih file
fn ubah(s: &S, t: JsValue, selesai: bool) {
    let kelas = str_(&t, "className");
    let nilai: f64 = str_(&t, "value").parse().unwrap_or(0.0);
    if !matches!(kelas.as_str(), "geser" | "awal" | "akhir") {
        let o = q(&get(&t, "parentElement"), "output");
        if o.is_object() { set(&o, "textContent", get(&t, "value")); }
    }
    let Ok(mut st) = s.try_borrow_mut() else { return };
    match kelas.as_str() {
        "file-video" if selesai => {
            let mut siap = Vec::new();
            for f in Array::from(&get(&t, "files")).iter() {
                let alamat = url("createObjectURL", &f).as_string().unwrap_or_default();
                let k = klip_baru(&mut st, f, alamat);
                siap.push(k.id);
                st.klip.push(k);
            }
            set(&t, "value", "");
            st.gambar_ulang();
            drop(st);
            // satu per satu supaya HP tidak keberatan
            let s = s.clone();
            spawn_local(async move { for id in siap { siapkan(s.clone(), id).await; } });
        }
        "file-musik" if selesai => { let f = Array::from(&get(&t, "files")).get(0); if f.is_object() {
            pasang_musik(&st, f);
        }}
        "lapis-besar" => { let n: usize = str_(&get(&t, "dataset"), "n").parse().unwrap_or(0); if let Some(l) = st.lapis.get_mut(n) { l.skala = nilai; } }
        "laju" | "vol-klip" => { let p = st.pilih; if let Some(k) = st.klip.get_mut(p) { if str_(&t, "className") == "laju" { k.laju = nilai.clamp(0.25, 3.0); } else { k.vol = nilai / 100.0; } } st.gambar_ulang(); }
        "penutup" => st.penutup = str_(&t, "value"),
        "geser" => st.cari(nilai),
        "zoom" | "zx" | "zy" => {
            if st.klip.is_empty() { return; }
            if st.main { st.jeda(); }
            let nilai_z = (num(&st.panel, ".zoom"), num(&st.panel, ".zx") / 100.0, num(&st.panel, ".zy") / 100.0);
            let i = st.aktif;
            let waktu = st.klip[i].mulai + (st.t - st.awal(i)) * st.klip[i].laju;
            let aktif_kunci = call(&get(&st.panel, "classList"), "contains", &["gerak".into()]).is_truthy();
            let k = &mut st.klip[i];
            if k.kunci.is_empty() { k.dasar = nilai_z; }
            else if !aktif_kunci {
                let kini = zoom_di(&k.kunci, k.dasar, waktu);
                let (f, dx, dy) = (nilai_z.0 / kini.0.max(0.01), nilai_z.1 - kini.1, nilai_z.2 - kini.2);
                for u in k.kunci.iter_mut() { *u = (u.0, (u.1 * f).clamp(0.5, 4.0), (u.2 + dx).clamp(0.0, 1.0), (u.3 + dy).clamp(0.0, 1.0)); }
                k.dasar = ((k.dasar.0 * f).clamp(0.5, 4.0), (k.dasar.1 + dx).clamp(0.0, 1.0), (k.dasar.2 + dy).clamp(0.0, 1.0));
                if selesai { st.pilih = i; st.gambar_ulang(); }
            }
            else {
                // sudah ada titik: geser slider = ubah/tambah titik di posisi ini
                k.kunci.retain(|u| (u.0 - waktu).abs() > 0.15);
                k.kunci.push((waktu, nilai_z.0, nilai_z.1, nilai_z.2));
                k.kunci.sort_by(|a, b| a.0.total_cmp(&b.0));
                if selesai { st.pilih = i; st.gambar_ulang(); }
            }
        }
        "awal" | "akhir" => {
            let p = st.pilih;
            if p >= st.klip.len() { return; }
            st.jeda();
            let depan = kelas == "awal";
            let k = &mut st.klip[p];
            if depan { k.mulai = nilai.clamp(0.0, (k.selesai - 0.2).max(0.0)); } else { k.selesai = nilai.clamp(k.mulai + 0.2, k.dur.max(k.mulai + 0.2)); }
            let (v, id) = (if depan { k.mulai } else { k.selesai }, k.id);
            set(&q(&st.panel, if depan { ".o-awal" } else { ".o-akhir" }), "textContent", format!("{v:.1}").as_str());
            let t = st.awal(p) + if depan { 0.0 } else { st.klip[p].len() - 0.05 };
            st.aktif = p;
            st.cari(t);
            if selesai { drop(st); spawn_local(siapkan(s.clone(), id)); }
        }
        _ => {}
    }
}

fn buat_editor(m: JsValue) -> S {
    let panel = el("div", &[("className", "studio".into()), ("innerHTML", HTML.into())], &[]);
    crate::capcut::pasang(&panel);
    let audio = Reflect::construct(global("Audio").unchecked_ref::<Function>(), &Array::new()).unwrap_or(JsValue::UNDEFINED);
    let s: S = Rc::new(RefCell::new(St { diam: (0.0, 0.0), beat: Vec::new(), kilat: false, lapis: Vec::new(), sentuh: false, zoom: kanvas(640.0, 360.0), jam: 0.0, dt: 0.0, macet: 0, panel: panel.clone(), klip: Vec::new(), nomor: 0, penutup: "tidak".into(), t: 0.0, aktif: 0, pilih: 0, main: false,
        layar: q(&panel, ".layar canvas"), bersih: kanvas(640.0, 360.0), lalu: kanvas(640.0, 360.0), musik: audio }));
    let x = s.clone();
    set(&panel, "onclick", cb(move |e| {
        let t = get(&e, "target");
        if str_(&t, "tagName") == "CANVAS" && call(&t, "closest", &[".layar".into()]).is_object() {
            if str_(&get(&t, "dataset"), "geser") == "1" { set(&get(&t, "dataset"), "geser", ""); return; } return x.borrow_mut().putar(); }
        let b = call(&t, "closest", &["button".into()]);
        if !b.is_object() { return; }
        if str_(&get(&b, "dataset"), "a") == "t-potong" { return potong_teks(&x, &call(&b, "closest", &[".blok-teks".into()])); }
        match str_(&get(&b, "dataset"), "a").as_str() {
            "tempo" => return tempo_kunci(&x, str_(&get(&b, "dataset"), "val").parse().unwrap_or(1.0)),
            "mp3" => return ambil_mp3(&x),
            _ => {}
        }
        match str_(&get(&b, "dataset"), "a").as_str() { "urung" => return jelajah(&x, false), "ulang-lagi" => return jelajah(&x, true), _ => {} }
        if str_(&get(&b, "dataset"), "a") == "beat" {
            let mut st = x.borrow_mut();
            let (v, total, t) = (str_(&get(&b, "dataset"), "v"), st.total(), st.t);
            match v.as_str() {
                "titik" => { if !st.beat.iter().any(|u| (u - t).abs() < 0.25) { st.beat.push(t); st.beat.sort_by(f64::total_cmp); } }
                "hapus" => st.beat.clear(),
                "gaya" => { st.kilat = !st.kilat; set(&b, "textContent", if st.kilat { "Gaya: Kilat" } else { "Gaya: Zoom" }); }
                _ => { if let Ok(j) = v.parse::<f64>() { st.beat = (1..).map(|i| i as f64 * j).take_while(|u| *u < total).collect(); } }
            }
            return st.gambar_ulang();
        }
        if str_(&get(&b, "dataset"), "a") != "turun" { return aksi(&x, &m, b); }
        let mut st = x.borrow_mut();
        let n: usize = str_(&get(&b, "dataset"), "n").parse().unwrap_or(0);
        if n < st.lapis.len() {
            st.jeda();
            let l = st.lapis.remove(n);
            call(&q(&st.panel, ".bar-lapis"), "replaceChildren", &[]);
            st.klip.push(l.k);
            st.gambar_ulang();
        }
    }));
    for (acara, selesai) in [("oninput", false), ("onchange", true)] {
        let x = s.clone();
        set(&panel, acara, cb(move |e| ubah(&x, get(&e, "target"), selesai)));
    }
    let (x, tl) = (s.clone(), q(&panel, ".timeline"));
    let t2 = tl.clone();
    let x2 = s.clone();
    set(&tl, "onpointerdown", cb(move |e| {
        let di_tombol = call(&get(&e, "target"), "closest", &[".sambung".into()]).is_object();
        if let Ok(mut st) = x2.try_borrow_mut() {
            st.sentuh = !di_tombol;
            if st.main && !di_tombol { st.jeda(); }
        }
    }));
    let (x3, t3) = (x.clone(), t2.clone());
    set(&tl, "onscroll", cb(move |_| geser_jalur(&x, &t2)));
    // begitu geseran berhenti, samakan sekali lagi dengan garis merah
    set(&tl, "onscrollend", cb(move |_| { set(&get(&t3, "dataset"), "x", "-99"); geser_jalur(&x3, &t3); }));
    let x = s.clone();
    let ulang = Rc::new(RefCell::new(JsValue::UNDEFINED));
    let u = ulang.clone();
    let f = cb(move |_| {
        if let Ok(mut st) = x.try_borrow_mut() { st.denyut(); }
        call(&js_sys::global(), "requestAnimationFrame", &[u.borrow().clone()]);
    });
    *ulang.borrow_mut() = f.clone();
    call(&js_sys::global(), "requestAnimationFrame", &[f]);
    pasang_geser(&s, &panel);
    pasang_lapis(&s, &panel);
    pasang_ov(&s, &panel);
    crate::gerak::pasang(&panel);
    pasang_balok(&s, &panel);
    pasang_usap(&s, &panel);
    RIWAYAT.with(|r| *r.borrow_mut() = (Vec::new(), 0));
    SKALA.with(|c| c.set(24.0));
    // rekam sesaat setelah setiap ketukan, supaya tiap langkah bisa di-undo
    let y = s.clone();
    let rekam = cb(move |_| simpan_draf(&y));
    let nanti = cb(move |_| { call(&js_sys::global(), "setTimeout", &[rekam.clone(), 80.into()]); });
    for ev in ["click", "change", "pointerup", "focusout"] { call(&panel, "addEventListener", &[ev.into(), nanti.clone()]); }
    awali(&panel);
    s.borrow_mut().gambar_ulang();
    let fonts = get(&global("document"), "fonts");
    for f in ["400 40px Jakarta", "700 40px Jakarta", "400 40px Pensil"] { call(&fonts, "load", &[f.into()]); }
    s
}

#[wasm_bindgen]
pub fn studio(card: JsValue, api: JsValue, m: JsValue) {
    let pertama = EDITOR.with(|e| e.borrow().is_none());
    API.with(|a| a.replace(api.clone()));
    let s = EDITOR.with(|e| e.borrow_mut().get_or_insert_with(|| buat_editor(m)).clone());
    let panel = s.borrow().panel.clone();
    call(&card, "append", &[panel]);
    if pertama {
        let x = s.clone();
        spawn_local(async move {
            pulihkan(&x).await;
            let y = x.clone();
            call(&js_sys::global(), "setInterval", &[cb(move |_| simpan_draf(&y)), 1500.into()]);
        });
    }
    // keluar ruang = jeda pratinjau dan hentikan ekspor
    let x = s.clone();
    call(&api, "onClose", &[cb(move |_| { x.borrow_mut().jeda(); simpan_draf(&x); BATAL.with(|b| b.set(true)); })]);
}

const PILIHAN_TEKS: [&str; 6] = [".gaya", ".font", ".warna", ".animasi", ".keluar-a", ".loop-a"];
const ISIAN_TEKS: [&str; 5] = [".isi", ".ukuran", ".posisi", ".mulai", ".selesai"];
const ISIAN_PANEL: [&str; 6] = [".durasi", ".vol-video", ".jeda", ".vol-musik", ".fade-masuk", ".fade-keluar"];
thread_local! { static TERAKHIR: std::cell::RefCell<String> = Default::default(); }

/// Simpan video dan semua editan ke HP; semua klip dihapus = draf ikut terhapus
fn simpan_draf(s: &S) {
    if SERET.with(Cell::get) != usize::MAX { return; }
    let Ok(st) = s.try_borrow() else { return };
    catat(&st);
    let larik = |v: &[f64]| -> JsValue { v.iter().map(|&n| JsValue::from(n)).collect::<Array>().into() };
    let klip: Array = st.klip.iter().map(|k| obj(&[
        ("file", k.file.clone()), ("nama", get(&k.file, "name")), ("besar", get(&k.file, "size")),
        ("mulai", k.mulai.into()), ("selesai", k.selesai.into()), ("efek", k.efek.as_str().into()),
        ("laju", k.laju.into()), ("vol", k.vol.into()),
        ("dasar", larik(&[k.dasar.0, k.dasar.1, k.dasar.2])),
        ("kunci", k.kunci.iter().map(|u| larik(&[u.0, u.1, u.2, u.3])).collect::<Array>().into()),
    ])).collect();
    let teks: Array = semua(&st.panel, ".blok-teks").iter().map(|t| {
        ISIAN_TEKS.iter().chain(&PILIHAN_TEKS).chain(&[".tx"]).map(|k| JsValue::from(val(t, k))).collect::<Array>()
    }).collect();
    let panel: Array = ISIAN_PANEL.iter().map(|k| JsValue::from(val(&st.panel, k))).collect();
    let penutup = val(&st.panel, ".penutup");
    let rasio = val(&st.panel, ".rasio");
    let musik = get(&q(&st.panel, ".file-musik"), "berkas");
    let lapis: Array = st.lapis.iter().map(|l| obj(&[("file", l.k.file.clone()), ("nama", get(&l.k.file, "name")), ("v", larik(&[l.k.mulai, l.k.selesai, l.di, l.x, l.y, l.skala]))])).collect();
    let data = obj(&[("beat", larik(&st.beat)), ("kilat", st.kilat.into()), ("lapis", lapis.into()), ("klip", klip.into()), ("teks", teks.into()), ("panel", panel.into()), ("penutup", penutup.as_str().into()),
        ("rasio", rasio.as_str().into()), ("bingkai", cek(&st.panel, ".bingkai").into()), ("musik", musik.clone()), ("namaMusik", get(&musik, "name")), ("musikGeser", get(&q(&st.panel, ".file-musik"), "geser"))]);
    let tanda = js_sys::JSON::stringify(&data).map(String::from).unwrap_or_default();
    if TERAKHIR.with(|t| t.replace(tanda.clone())) == tanda { return; }
    call(&js_sys::global(), "drafSimpan", &[if st.klip.is_empty() { JsValue::NULL } else { data }]);
}

/// Draf lama bisa tidak punya semua isian; Array::from(undefined) melempar galat dan mematikan editor
fn larik_aman(v: &JsValue) -> Array { if Array::is_array(v) { v.clone().unchecked_into() } else { Array::new() } }

async fn pulihkan(s: &S) {
    let janji = call(&js_sys::global(), "drafMuat", &[]);
    let Ok(d) = JsFuture::from(Promise::resolve(&janji)).await else { return };
    if !d.is_object() || !s.borrow().klip.is_empty() { return; }
    let panel = s.borrow().panel.clone();
    let pilih = |akar: &JsValue, kelas: &str, v: &str| { call(&q(akar, &format!("{kelas} [data-val=\"{v}\"]")), "click", &[]); };
    let isi = |akar: &JsValue, kelas: &str, v: &JsValue| { set(&q(akar, kelas), "value", v.clone()); };
    let mut siap = Vec::new();
    {
        let mut st = s.borrow_mut();
        for x in larik_aman(&get(&d, "klip")).iter() {
            let file = get(&x, "file");
            let alamat = url("createObjectURL", &file).as_string().unwrap_or_default();
            let mut k = klip_baru(&mut st, file, alamat);
            k.mulai = angka(&x, "mulai");
            k.selesai = angka(&x, "selesai");
            k.efek = str_(&x, "efek");
            let n = |a: &Array, i: u32| a.get(i).as_f64().unwrap_or(0.0);
            k.laju = get(&x, "laju").as_f64().unwrap_or(1.0);
            k.vol = get(&x, "vol").as_f64().unwrap_or(1.0);
            let a = larik_aman(&get(&x, "dasar"));
            k.dasar = (n(&a, 0), n(&a, 1), n(&a, 2));
            k.kunci = larik_aman(&get(&x, "kunci")).iter().map(|u| { let a = larik_aman(&u); (n(&a, 0), n(&a, 1), n(&a, 2), n(&a, 3)) }).collect();
            siap.push(k.id);
            st.klip.push(k);
        }
        for x in larik_aman(&get(&d, "lapis")).iter() {
            if !x.is_object() { continue; }
            let file = get(&x, "file");
            let alamat = url("createObjectURL", &file).as_string().unwrap_or_default();
            let mut k = klip_baru(&mut st, file, alamat);
            let v = larik_aman(&get(&x, "v"));
            let n = |i: u32| v.get(i).as_f64().unwrap_or(0.0);
            (k.mulai, k.selesai) = (n(0), n(1));
            st.lapis.push(Lapis { k, di: n(2), x: n(3), y: n(4), skala: n(5) });
        }
        let musik = get(&d, "musik");
        if musik.is_object() {
            pasang_musik(&st, musik);
            let g = get(&d, "musikGeser");
            if g.is_string() { set(&q(&panel, ".file-musik"), "geser", g); }
        }
    }
    pasang_teks(&panel, &larik_aman(&get(&d, "teks")));
    let p = larik_aman(&get(&d, "panel"));
    for (i, k) in ISIAN_PANEL.iter().enumerate() { if !p.get(i as u32).is_undefined() { isi(&panel, k, &p.get(i as u32)); } }
    set(&q(&panel, ".bingkai"), "checked", get(&d, "bingkai"));
    pilih(&panel, ".penutup", &str_(&d, "penutup"));
    pilih(&panel, ".rasio", &str_(&d, "rasio"));
    s.borrow_mut().gambar_ulang();
    for id in siap { spawn_local(siapkan(s.clone(), id)); }
}

/// Seret teks di layar, dan seret bar untuk durasi teks
fn pasang_geser(s: &S, panel: &JsValue) {
    let kotak = |e: &JsValue| call(e, "getBoundingClientRect", &[]);
    // (nomor teks, mode, x awal, mulai, selesai)
    let pegang = Rc::new(Cell::new((usize::MAX, 0u8, 0.0, 0.0, 0.0)));
    let layar = q(panel, ".layar canvas");
    let bar = q(panel, ".bar-teks");
    for c in [&layar, &bar] { set(&get(c, "style"), "touchAction", "none"); }
    let (x, p, c, g) = (s.clone(), panel.clone(), layar.clone(), pegang.clone());
    let p2 = panel.clone();
    set(&layar, "onpointerdown", cb(move |e| {
        if !get(&e, "isPrimary").is_truthy() { return; }
        set(&get(&c, "dataset"), "ov", "");
        let Ok(st) = x.try_borrow() else { return };
        let r = kotak(&c);
        // kanvas memakai object-fit: contain
        let (w, h, rw, rh) = (angka(&c, "width"), angka(&c, "height"), angka(&r, "width"), angka(&r, "height"));
        let k = (rw / w).min(rh / h);
        let px = (angka(&e, "clientX") - angka(&r, "left") - (rw - w * k) / 2.0) / (w * k) * 100.0;
        let py = (angka(&e, "clientY") - angka(&r, "top") - (rh - h * k) / 2.0) / (h * k) * 100.0;
        let kena = semua(&p, ".blok-teks").iter().position(|b| {
            let (a, z) = (num(b, ".mulai"), num(b, ".selesai"));
            !val(b, ".isi").trim().is_empty() && st.t >= a && (z <= a || st.t < z)
                && (py - num(b, ".posisi")).abs() < 10.0 && (px - val(b, ".tx").parse().unwrap_or(50.0)).abs() < 35.0
        });
        if kena.is_none() {
            let cocok = st.lapis.iter().rposition(|l| st.t >= l.di && st.t < l.di + l.k.len() && (px - l.x).abs() < l.skala / 2.0 && (py - l.y).abs() < l.skala / 2.0);
            if let Some(n) = cocok {
                let l = &st.lapis[n];
                g.set((n, 5, px - l.x, py - l.y, 0.0)); SERET.with(|c| c.set(n)); set(&get(&c, "dataset"), "ov", n.to_string().as_str()); call(&c, "setPointerCapture", &[get(&e, "pointerId")]); }
        }
        if let Some(n) = kena {
            g.set((n, 1, 0.0, 0.0, 0.0)); call(&c, "setPointerCapture", &[get(&e, "pointerId")]);
            drop(st);
            buka_teks(&p2, n);
        }
    }));
    let (p, c, g, x) = (panel.clone(), layar.clone(), pegang.clone(), s.clone());
    set(&layar, "onpointermove", cb(move |e| {
        let (n, mode, ox, oy, _) = g.get();
        if (mode != 1 && mode != 5) || !get(&e, "isPrimary").is_truthy() || str_(&get(&c, "dataset"), "cubit") == "1" { return; }
        let r = kotak(&c);
        let (w, h, rw, rh) = (angka(&c, "width"), angka(&c, "height"), angka(&r, "width"), angka(&r, "height"));
        let k = (rw / w).min(rh / h);
        let px = (angka(&e, "clientX") - angka(&r, "left") - (rw - w * k) / 2.0) / (w * k) * 100.0;
        let py = (angka(&e, "clientY") - angka(&r, "top") - (rh - h * k) / 2.0) / (h * k) * 100.0;
        if mode == 5 {
            if let Ok(mut st) = x.try_borrow_mut() { if let Some(l) = st.lapis.get_mut(n) { l.x = (px - ox).clamp(0.0, 100.0); l.y = (py - oy).clamp(0.0, 100.0); } }
            set(&get(&c, "dataset"), "geser", "1");
            return;
        }
        let Some(b) = semua(&p, ".blok-teks").get(n).cloned() else { return };
        set(&q(&b, ".tx"), "value", px.clamp(0.0, 100.0));
        set(&q(&b, ".posisi"), "value", py.clamp(8.0, 92.0).round());
        set(&get(&c, "dataset"), "geser", "1");
    }));
    let (p, c, g, x) = (panel.clone(), bar.clone(), pegang.clone(), s.clone());
    set(&bar, "onpointerdown", cb(move |e| {
        let t = get(&e, "target");
        if str_(&t, "tagName") != "SPAN" { return; }
        let n: usize = str_(&get(&t, "dataset"), "n").parse().unwrap_or(0);
        let Some(b) = semua(&p, ".blok-teks").get(n).cloned() else { return };
        let Ok(st) = x.try_borrow() else { return };
        let (cx, r) = (angka(&e, "clientX"), kotak(&t));
        // 2 = tepi kiri, 3 = tepi kanan, 4 = pindah
        let tepi = (angka(&r, "width") / 3.0).min(20.0);
        let mode = if cx > angka(&r, "right") - tepi { 3 } else if cx < angka(&r, "left") + tepi { 2 } else { 6 };
        let (a, z) = (num(&b, ".mulai"), num(&b, ".selesai"));
        g.set((n, mode, cx, a, if z > a { z } else { st.total() }));
        TEKAN.with(|k| k.set((sekarang(), st.t, false)));
        drop(st);
        call(&c, "setPointerCapture", &[get(&e, "pointerId")]);
    }));
    let (p, c, g, x) = (panel.clone(), bar.clone(), pegang.clone(), s.clone());
    set(&bar, "onpointermove", cb(move |e| {
        let (n, mode, x0, a, z) = g.get();
        if mode < 2 { return; }
        let (turun, t0, geser) = TEKAN.with(Cell::get);
        if !geser && (angka(&e, "clientX") - x0).abs() < 6.0 { return; }
        TEKAN.with(|k| k.set((turun, t0, true)));
        // ujung yang ditahan dulu = pindahkan seluruh teks
        let mode = if !geser && mode < 4 && sekarang() - turun >= 350.0 { g.set((n, 4, x0, a, z)); 4 } else { mode };
        if mode == 6 {
            if let Ok(mut st) = x.try_borrow_mut() { let t = (t0 - (angka(&e, "clientX") - x0) / pps()).clamp(0.0, st.total()); st.cari(t); }
            return;
        }
        let Some(b) = semua(&p, ".blok-teks").get(n).cloned() else { return };
        let Ok(st) = x.try_borrow() else { return };
        let total = st.total();
        let d = (angka(&e, "clientX") - x0) / pps();
        let (a, z) = match mode {
            2 => ((a + d).clamp(0.0, (z - 0.2).max(0.0)), z),
            3 => (a, (z + d).clamp(a + 0.2, total.max(a + 0.2))),
            _ => { let d = d.clamp(-a, (total - z).max(0.0)); (a + d, z + d) }
        };
        set(&q(&b, ".mulai"), "value", format!("{a:.1}").as_str());
        set(&q(&b, ".selesai"), "value", format!("{z:.1}").as_str());
    }));
    for ev in ["onpointerup", "onpointercancel"] {
        for t in [&layar, &bar] { let g = pegang.clone(); set(t, ev, cb(move |_| g.set((usize::MAX, 0, 0.0, 0.0, 0.0)))); }
    }
}

/// Tahan klip di timeline lalu seret ke bawah = jadi video lapisan; seret barnya untuk geser waktu
fn pasang_lapis(s: &S, panel: &JsValue) {
    let tl = q(panel, ".timeline");
    let bar = q(panel, ".bar-lapis");
    let pegang = Rc::new(Cell::new((usize::MAX, 0.0, 0.0)));
    let (g, t) = (pegang.clone(), tl.clone());
    call(&tl, "addEventListener", &["pointerdown".into(), cb(move |e| {
        let b = call(&get(&e, "target"), "closest", &[".blok-klip".into()]);
        if !b.is_object() { return; }
        g.set((str_(&get(&b, "dataset"), "i").parse().unwrap_or(usize::MAX), angka(&e, "clientY"), 0.0));
    })]);
    // tangkap pointer hanya setelah benar-benar diseret, supaya ketukan biasa tetap memilih klip
    let (g, t) = (pegang.clone(), tl.clone());
    set(&tl, "onpointermove", cb(move |e| {
        let (i, y, _) = g.get();
        if i != usize::MAX && angka(&e, "clientY") - y > 12.0 { call(&t, "setPointerCapture", &[get(&e, "pointerId")]); }
    }));
    let (g, x, t) = (pegang.clone(), s.clone(), tl.clone());
    set(&tl, "onpointerup", cb(move |e| {
        let (i, y, _) = g.replace((usize::MAX, 0.0, 0.0));
        if i == usize::MAX || angka(&e, "clientY") - y < 40.0 { return; }
        let Ok(mut st) = x.try_borrow_mut() else { return };
        if i >= st.klip.len() { return; }
        if st.klip.len() < 2 { return status("Perlu minimal 2 klip untuk membuat lapisan."); }
        st.jeda();
        let r = call(&t, "getBoundingClientRect", &[]);
        let waktu = st.t + (angka(&e, "clientX") - angka(&r, "left") - angka(&r, "width") / 2.0) / pps();
        let k = st.klip.remove(i);
        let di = waktu.clamp(0.0, (st.total() - 0.2).max(0.0));
        let mut k = k; k.laju = 1.0;
        st.lapis.push(Lapis { k, di, x: 70.0, y: 30.0, skala: 40.0 });
        st.gambar_ulang();
    }));
    let g = pegang.clone();
    set(&tl, "onpointercancel", cb(move |_| g.set((usize::MAX, 0.0, 0.0))));
    set(&get(&bar, "style"), "touchAction", "pan-y");
}

fn pasang_teks(panel: &JsValue, teks: &Array) {
    // jangan .click(): fungsi ini dipanggil dari dalam penangan klik itu sendiri
    let pilih = |akar: &JsValue, kelas: &str, v: &str| {
        for o in semua(akar, &format!("{kelas} [data-val]")) { call(&get(&o, "classList"), "toggle", &["on".into(), (str_(&get(&o, "dataset"), "val") == v).into()]); }
    };
    let isi = |akar: &JsValue, kelas: &str, v: &JsValue| { set(&q(akar, kelas), "value", v.clone()); };
    for t in teks.iter() {
        let v = larik_aman(&t);
        let blok = el("div", &[("className", "blok-teks berhalaman".into()), ("innerHTML", HTML_TEKS.into())], &[]);
        awali(&blok);
        set(&get(&blok, "dataset"), "hal", "1");
        call(&q(&panel, ".daftar-teks"), "append", &[blok.clone()]);
        for (i, k) in ISIAN_TEKS.iter().enumerate() { isi(&blok, k, &v.get(i as u32)); }
        let tx = v.get((ISIAN_TEKS.len() + PILIHAN_TEKS.len()) as u32);
        if tx.is_string() { isi(&blok, ".tx", &tx); }
        for (i, k) in PILIHAN_TEKS.iter().enumerate() { pilih(&blok, k, &v.get((i + ISIAN_TEKS.len()) as u32).as_string().unwrap_or_default()); }
    }
}

struct Rekam { putar: Vec<String>, musik: JsValue, setel: Vec<String>, atur: Vec<(JsValue, String)>, klip: Vec<Klip>, lapis: Vec<(Klip, f64, f64, f64, f64)>, beat: Vec<f64>, kilat: bool, teks: Array, tanda: String }
const SETEL: [&str; 4] = [".vol-video", ".vol-musik", ".fade-masuk", ".fade-keluar"];
thread_local!(static RIWAYAT: std::cell::RefCell<(Vec<Rc<Rekam>>, usize)> = Default::default());

/// Simpan keadaan sekarang ke riwayat bila ada yang berubah
fn catat(st: &St) {
    if st.klip.iter().any(|k| k.dur <= 0.0) { return; }
    let teks: Vec<Vec<String>> = semua(&st.panel, ".blok-teks").iter().map(|t| ISIAN_TEKS.iter().chain(&PILIHAN_TEKS).chain(&[".tx"]).map(|k| val(t, k)).collect()).collect();
    let klip: Vec<_> = st.klip.iter().map(|k| (k.id, k.mulai, k.selesai, k.laju, k.vol, &k.efek, k.dasar, &k.kunci)).collect();
    // overlay bertitik kunci: posisinya ikut waktu, jadi tidak dihitung sebagai editan
    let lapis: Vec<_> = st.lapis.iter().map(|l| { let a = crate::overlay::mentah(&l.k.file); let diam = crate::overlay::baca(&l.k.file).titik.is_empty(); (l.k.id, l.di, diam.then_some((l.x, l.y, l.skala)), a, l.k.mulai, l.k.selesai) }).collect();
    let musik = get(&q(&st.panel, ".file-musik"), "berkas");
    let putar: Vec<String> = st.klip.iter().map(|k| crate::overlay::baca(&k.file).gaya[7].clone()).collect();
    let setel: Vec<String> = SETEL.iter().map(|k| val(&st.panel, k)).collect();
    let tanda = format!("{klip:?}{lapis:?}{:?}{}{teks:?}{}{setel:?}{putar:?}", st.beat, st.kilat, str_(&musik, "name"));
    RIWAYAT.with(|r| {
        let mut r = r.borrow_mut();
        let (daftar, di) = &mut *r;
        if daftar.get(*di).is_some_and(|x| x.tanda == tanda) || (daftar.is_empty() && st.klip.is_empty()) { return; }
        daftar.truncate(*di + 1);
        daftar.push(Rc::new(Rekam {
            musik, setel, putar,
            atur: st.lapis.iter().map(|l| (l.k.file.clone(), crate::overlay::mentah(&l.k.file))).collect(),
            klip: st.klip.clone(), lapis: st.lapis.iter().map(|l| (l.k.clone(), l.di, l.x, l.y, l.skala)).collect(),
            beat: st.beat.clone(), kilat: st.kilat,
            teks: teks.iter().map(|t| t.iter().map(|v| JsValue::from(v.as_str())).collect::<Array>()).collect(), tanda,
        }));
        if daftar.len() > 60 { daftar.remove(0); }
        *di = daftar.len() - 1;
    });
}

/// Undo (maju = false) atau redo
fn jelajah(s: &S, maju: bool) {
    let Ok(mut st) = s.try_borrow_mut() else { return };
    catat(&st);
    let rekam = RIWAYAT.with(|r| {
        let mut r = r.borrow_mut();
        let n = if maju { r.1 + 1 } else { r.1.checked_sub(1)? };
        let x = r.0.get(n)?.clone();
        r.1 = n;
        Some(x)
    });
    let Some(x) = rekam else { return status(if maju { "Tidak ada yang bisa di-redo." } else { "Tidak ada yang bisa di-undo." }) };
    st.jeda();
    st.klip = x.klip.clone();
    st.lapis = x.lapis.iter().map(|(k, di, a, b, c)| Lapis { k: k.clone(), di: *di, x: *a, y: *b, skala: *c }).collect();
    st.beat = x.beat.clone();
    for (f, a) in &x.atur { crate::overlay::pulih(f, a); }
    WAKTU.with(|w| w.set(-1.0));
    st.kilat = x.kilat;
    for (k, v) in st.klip.iter().zip(&x.putar) {
        let mut a = crate::overlay::baca(&k.file);
        if &a.gaya[7] != v { a.gaya[7] = v.clone(); crate::overlay::simpan(&k.file, &a); }
    }
    if str_(&get(&q(&st.panel, ".file-musik"), "berkas"), "name") != str_(&x.musik, "name") { pasang_musik(&st, x.musik.clone()); }
    for (k, v) in SETEL.iter().zip(&x.setel) { set(&q(&st.panel, k), "value", v.as_str()); }
    st.pilih = st.pilih.min(st.klip.len().saturating_sub(1));
    st.aktif = st.aktif.min(st.klip.len().saturating_sub(1));
    st.t = st.t.min(st.total());
    let panel = st.panel.clone();
    drop(st);
    let terpilih = semua(&panel, ".blok-teks").iter().position(|b| call(&get(b, "classList"), "contains", &["dipilih".into()]).is_truthy());
    for k in [".daftar-teks", ".bar-lapis"] { call(&q(&panel, k), "replaceChildren", &[]); }
    pasang_teks(&panel, &x.teks);
    let semua_teks = semua(&panel, ".blok-teks");
    if let Some(b) = terpilih.and_then(|n| semua_teks.get(n.min(semua_teks.len().saturating_sub(1)))) { pilih_teks(&panel, b); }
    s.borrow_mut().gambar_ulang();
}

/// Hanya blok teks terpilih yang tampil di menu Teks
fn pilih_teks(panel: &JsValue, blok: &JsValue) {
    for b in semua(panel, ".blok-teks") { call(&get(&b, "classList"), "toggle", &["dipilih".into(), (b == *blok).into()]); }
}
fn buka_teks(panel: &JsValue, n: usize) {
    let Some(b) = semua(panel, ".blok-teks").get(n).cloned() else { return };
    pilih_teks(panel, &b);
    call(&q(panel, ".alat-edit [data-tab=teks]"), "click", &[]);
}
/// Belah teks di posisi garis waktu; tiap potongan bisa diedit sendiri
fn potong_teks(s: &S, blok: &JsValue) {
    let (panel, t, total) = { let st = s.borrow(); (st.panel.clone(), st.t, st.total()) };
    let (a, z) = (num(blok, ".mulai"), num(blok, ".selesai"));
    let z = if z > a { z } else { total };
    if t < a + 0.2 || t > z - 0.2 { return status("Geser garis waktu ke dalam durasi teks, lalu potong."); }
    let mut v: Vec<String> = ISIAN_TEKS.iter().chain(&PILIHAN_TEKS).chain(&[".tx"]).map(|k| val(blok, k)).collect();
    for (i, k) in ISIAN_TEKS.iter().enumerate() {
        if *k == ".mulai" { v[i] = format!("{t:.1}"); }
        if *k == ".selesai" { v[i] = format!("{z:.1}"); }
    }
    set(&q(blok, ".selesai"), "value", format!("{t:.1}").as_str());
    let baris: Array = v.iter().map(|x| JsValue::from(x.as_str())).collect();
    pasang_teks(&panel, &Array::of1(&baris));
    if let Some(baru) = semua(&panel, ".blok-teks").last() { pilih_teks(&panel, baru); }
    s.borrow_mut().gambar_ulang();
}

/// Slowmo/cepat hanya di rentang titik kunci: klip dibelah, bagian tengah diberi kecepatan
fn tempo_kunci(s: &S, laju: f64) {
    let Ok(mut st) = s.try_borrow_mut() else { return };
    let p = st.pilih;
    let Some(k) = st.klip.get(p).cloned() else { return };
    if k.kunci.len() < 2 { return status("Buat minimal 2 titik kunci dulu di menu Zoom."); }
    let a = k.kunci.iter().map(|u| u.0).fold(f64::MAX, f64::min).max(k.mulai);
    let z = k.kunci.iter().map(|u| u.0).fold(0.0, f64::max).min(k.selesai);
    if z - a < 0.2 { return status("Jarak titik kunci terlalu pendek."); }
    st.jeda();
    let mut potong = Vec::new();
    for (dari, ke, l) in [(k.mulai, a, k.laju), (a, z, laju), (z, k.selesai, k.laju)] {
        if ke - dari < 0.1 { continue; }
        let mut b = k.clone();
        (b.mulai, b.selesai, b.laju) = (dari, ke, l);
        if !potong.is_empty() { st.nomor += 1; b.id = st.nomor; b.efek = "tidak".into(); }
        potong.push(b);
    }
    st.klip.splice(p..=p, potong);
    st.gambar_ulang();
}
fn ambil_mp3(s: &S) {
    let data = { let st = s.borrow(); st.klip.get(st.pilih).map(|k| (k.id, k.file.clone(), st.awal(st.pilih), k.mulai)) };
    let Some((id, file, awal, mulai)) = data else { return status("Tambahkan video dulu.") };
    status("Memisahkan suara…");
    let s = s.clone();
    spawn_local(async move {
        let impor: js_sys::Function = get(&js_sys::global(), "kImpor").unchecked_into();
        let say: js_sys::Function = cb(|_| {}).unchecked_into();
        let Ok(hasil) = crate::media::buat_mp3(Array::of1(&file), say, None, impor).await else { return status("Gagal: klip ini mungkin tidak punya suara.") };
        let x = Array::from(&hasil).get(0);
        let opsi = obj(&[("type", "audio/mpeg".into())]);
        let mp3: JsValue = web_file(&get(&x, "blob"), &get(&x, "name"), &opsi);
        let mut st = s.borrow_mut();
        pasang_musik(&st, mp3);
        set(&q(&st.panel, ".file-musik"), "geser", format!("{mulai}").as_str());
        let jeda = q(&st.panel, ".jeda");
        set(&jeda, "max", st.total().max(15.0));
        set(&jeda, "step", "0.1");
        set(&jeda, "value", format!("{awal:.1}").as_str());
        set(&q(&st.panel, ".ulang"), "checked", false);
        set(&q(&st.panel, ".vol-musik"), "value", 100);
        for k in [".fade-masuk", ".fade-keluar"] { set(&q(&st.panel, k), "value", 0); }
        if let Some(k) = st.klip.iter_mut().find(|k| k.id == id) { k.vol = 0.0; }
        st.gambar_ulang();
        status("Suara dipisah ke jalur MP3, klip asli dibisukan.");
    });
}
fn web_file(blob: &JsValue, nama: &JsValue, opsi: &JsValue) -> JsValue {
    let kelas: js_sys::Function = get(&js_sys::global(), "File").unchecked_into();
    js_sys::Reflect::construct(&kelas, &Array::of3(&Array::of1(blob), nama, opsi)).unwrap_or(JsValue::UNDEFINED)
}

/// Usap jalur teks (bagian kosong) atau jalur MP3 = geser video; ketuk MP3 = buka menu edit
fn pasang_usap(s: &S, panel: &JsValue) {
    for kelas in [".bar-musik", ".bar-teks"] {
        let bar = q(panel, kelas);
        set(&get(&bar, "style"), "touchAction", "pan-y");
        // (x awal, detik awal, sudah diusap)
        let usap = Rc::new(Cell::new((f64::NAN, 0.0, false)));
        // tahan MP3: (waktu sentuh, waktu mulai lagu, sedang memindah)
        let tahan = Rc::new(Cell::new((0.0, 0.0, false)));
        let sekarang = || call(&get(&js_sys::global(), "performance"), "now", &[]).as_f64().unwrap_or(0.0);
        // bar menyala saat tahanan cukup lama
        let (g, c) = (usap.clone(), bar.clone());
        let nyala = cb(move |_| { let (x0, _, sudah) = g.get(); if !x0.is_nan() && !sudah { call(&get(&c, "classList"), "add", &["angkat".into()]); } });
        call(&bar, "addEventListener", &["contextmenu".into(), cb(|e| { call(&e, "preventDefault", &[]); })]);
        let (g, x, c, h, p) = (usap.clone(), s.clone(), bar.clone(), tahan.clone(), panel.clone());
        call(&bar, "addEventListener", &["pointerdown".into(), cb(move |e| {
            if kelas == ".bar-teks" && str_(&get(&e, "target"), "tagName") == "SPAN" { return; }
            let Ok(st) = x.try_borrow() else { return };
            g.set((angka(&e, "clientX"), st.t, false));
            call(&c, "setPointerCapture", &[get(&e, "pointerId")]);
            if kelas == ".bar-musik" {
                h.set((sekarang(), num(&p, ".jeda"), false));
                call(&js_sys::global(), "setTimeout", &[nyala.clone(), 320.into()]);
            }
        })]);
        let (g, x, h, p) = (usap.clone(), s.clone(), tahan.clone(), panel.clone());
        call(&bar, "addEventListener", &["pointermove".into(), cb(move |e| {
            let (x0, t0, sudah) = g.get();
            let dx = angka(&e, "clientX") - x0;
            if x0.is_nan() || (!sudah && dx.abs() < 6.0) { return; }
            g.set((x0, t0, true));
            let (turun, jeda, pindah) = h.get();
            // ditahan dulu baru digeser = pindahkan lagu; langsung diusap = geser video
            if kelas == ".bar-musik" && (pindah || (!sudah && sekarang() - turun >= 320.0)) {
                h.set((turun, jeda, true));
                let Ok(st) = x.try_borrow() else { return };
                let i = q(&p, ".jeda");
                set(&i, "step", "0.1");
                set(&i, "max", st.total().max(15.0));
                set(&i, "value", format!("{:.1}", (jeda + dx / pps()).clamp(0.0, (st.total() - 0.2).max(0.0))).as_str());
                return;
            }
            let Ok(mut st) = x.try_borrow_mut() else { return };
            if st.main { st.jeda(); }
            st.cari(t0 - dx / pps());
            st.gambar_ulang();
        })]);
        let (g, p, c) = (usap.clone(), panel.clone(), bar.clone());
        call(&bar, "addEventListener", &["pointerup".into(), cb(move |_| {
            let (x0, _, sudah) = g.replace((f64::NAN, 0.0, false));
            call(&get(&c, "classList"), "remove", &["angkat".into()]);
            let _ = (x0, sudah, &p);
        })]);
        let (g, c) = (usap.clone(), bar.clone());
        call(&bar, "addEventListener", &["pointercancel".into(), cb(move |_| { g.set((f64::NAN, 0.0, false)); call(&get(&c, "classList"), "remove", &["angkat".into()]); })]);
    }
}

thread_local!(static TUNDA: Cell<Option<(usize, f64)>> = Cell::new(None));
thread_local!(static LAMA: Cell<u32> = Cell::new(0));
thread_local!(static SERET: Cell<usize> = Cell::new(usize::MAX));
thread_local!(static GESER: Cell<(f64, f64)> = Cell::new((0.0, 0.0)));
thread_local!(static UJUNG: Cell<(u8, f64, f64)> = Cell::new((0, 0.0, 0.0)));
thread_local!(static TURUN: RefCell<(JsValue, f64)> = RefCell::new((JsValue::UNDEFINED, 0.0)));
thread_local!(static WAKTU: Cell<f64> = Cell::new(-1.0));
/// Overlay paling atas yang tampil di garis waktu
fn ov_aktif(st: &St) -> Option<usize> { st.lapis.iter().rposition(|l| st.t >= l.di && st.t < l.di + l.k.len()) }

fn ov_aksi(s: &S, panel: &JsValue, a: &str) {
    if a == "kunci-saklar" {
        let k = get(panel, "classList");
        let nyala = ["gerak", "gerak-ov"].iter().any(|c| call(&k, "contains", &[(*c).into()]).is_truthy());
        for c in ["gerak", "gerak-ov"] { call(&k, "remove", &[c.into()]); }
        if nyala { return status("Titik kunci OFF."); }
        let Ok(st) = s.try_borrow() else { return };
        if ov_aktif(&st).is_some() { call(&k, "add", &["gerak-ov".into()]); }
        else {
            if let Some(c) = st.klip.get(st.aktif) {
                let z = zoom_di(&c.kunci, c.dasar, c.mulai + (st.t - st.awal(st.aktif)) * c.laju);
                for (s, v) in [(".zoom", z.0), (".zx", z.1 * 100.0), (".zy", z.2 * 100.0)] { set(&q(panel, s), "value", v); }
            }
            call(&k, "add", &["gerak".into()]);
        }
        return status("Titik kunci ON.");
    }
    if a == "ov-tutup" { set(&q(panel, ".cc-maju"), "hidden", true); return; }
    let Ok(mut st) = s.try_borrow_mut() else { return };
    let Some(n) = ov_aktif(&st) else {
        if a == "kunci" {
            if st.klip.is_empty() { return status("Tambah video dulu."); }
            // samakan slider dengan zoom yang sedang tampil
            let i = st.aktif.min(st.klip.len() - 1);
            let k = &st.klip[i];
            let z = zoom_di(&k.kunci, k.dasar, k.mulai + (st.t - st.awal(i)) * k.laju);
            for (s, v) in [(".zoom", z.0), (".zx", z.1 * 100.0), (".zy", z.2 * 100.0)] { set(&q(panel, s), "value", v); }
            let waktu = k.mulai + (st.t - st.awal(i)) * k.laju;
            let ada = k.kunci.iter().any(|u| (u.0 - waktu).abs() <= 0.3);
            drop(st);
            // klik ditunda: memanggil penangan klik dari dalam dirinya sendiri gagal tanpa pesan
            let p = panel.clone();
            call(&js_sys::global(), "setTimeout", &[cb(move |_| {
                call(&q(&p, if ada { "[data-a=titik-hapus]" } else { "[data-a=titik]" }), "click", &[]);
                let kelas = get(&p, "classList");
                call(&kelas, "remove", &["gerak-ov".into()]);
                call(&kelas, "add", &["gerak".into()]);
                status(if ada { "Titik dihapus." } else { "Titik tersimpan. Geser waktu, lalu cubit atau geser video." });
            }), 0.into()]);
        } else { status("Geser garis waktu ke overlay dulu."); }
        return;
    };
    st.jeda();
    if a == "kunci" || a == "ov-simpan" {
        let kelas = get(panel, "classList");
        call(&kelas, "remove", &["gerak".into()]);
        call(&kelas, "add", &["gerak-ov".into()]);
    }
    if a == "ov-hapus" {
        let l = st.lapis.remove(n);
        call(&l.k.video, "pause", &[]);
        call(&q(panel, ".bar-lapis"), "replaceChildren", &[]);
    } else {
        let (t, l) = (st.t, &st.lapis[n]);
        let mut atur = crate::overlay::baca(&l.k.file);
        let lokal = t - l.di + l.k.mulai;
        let ada = a == "kunci" && atur.titik.iter().any(|k| (k[0] - lokal).abs() <= 0.3);
        atur.titik.retain(|k| a != "ov-gerak" && (k[0] - lokal).abs() > if ada { 0.3 } else { 0.1 });
        if ada { status("Titik overlay dihapus."); }
        else if a == "kunci" || a == "ov-simpan" {
            atur.titik.push([lokal, l.x, l.y, l.skala]);
            atur.titik.sort_by(|a, b| a[0].total_cmp(&b[0]));
            status(&format!("Titik {} tersimpan. Geser waktu, pindahkan, tekan lagi.", atur.titik.len()));
        } else { status("Gerak overlay dihapus"); }
        crate::overlay::simpan(&l.k.file, &atur);
    }
    st.gambar_ulang();
}

fn pasang_ov(s: &S, panel: &JsValue) {
    let (x, p) = (s.clone(), panel.clone());
    call(panel, "addEventListener", &["change".into(), cb(move |e| {
        let t = get(&e, "target");
        if str_(&t, "className") != "file-ov" { return; }
        let file = Array::from(&get(&t, "files")).get(0);
        set(&t, "value", "");
        if !file.is_object() { return; }
        let alamat = url("createObjectURL", &file).as_string().unwrap_or_default();
        let (x, p) = (x.clone(), p.clone());
        let k = { let mut st = x.borrow_mut(); klip_baru(&mut st, file, alamat) };
        spawn_local(async move {
            let v = k.video.clone();
            let siap = if foto(&k.file) { tunggu(call(&v, "decode", &[])).await.is_ok() } else {
                angka(&v, "readyState") >= 1.0 || JsFuture::from(Promise::new(&mut |ya, tidak| { set(&v, "onloadedmetadata", ya); set(&v, "onerror", tidak); })).await.is_ok()
            };
            if !siap { return status("Overlay tidak bisa dibuka."); }
            let dur = if foto(&k.file) { 3.0 } else { let d = angka(&v, "duration"); if d.is_finite() && d > 0.0 { d } else { 3.0 } };
            let mut k = k;
            (k.dur, k.mulai, k.selesai) = (dur, 0.0, dur);
            let mut st = x.borrow_mut();
            let di = st.t.min((st.total() - 0.2).max(0.0));
            st.lapis.push(Lapis { k, di, x: 50.0, y: 50.0, skala: 50.0 });
            call(&q(&p, ".bar-lapis"), "replaceChildren", &[]);
            st.gambar_ulang();
        });
    })]);
    let (x, p) = (s.clone(), panel.clone());
    call(panel, "addEventListener", &["input".into(), cb(move |e| {
        let t = get(&e, "target");
        let kelas = str_(&t, "className");
        if !kelas.starts_with("ov-") { return; }
        let Ok(mut st) = x.try_borrow_mut() else { return };
        let Some(n) = ov_aktif(&st) else { return status("Geser garis waktu ke overlay dulu.") };
        if kelas == "ov-besar" {
            st.lapis[n].skala = num(&p, ".ov-besar");
        } else {
            let file = st.lapis[n].k.file.clone();
            let mut a = crate::overlay::baca(&file);
            // saat baru dinyalakan, ambil warna latar dari pojok video
            if cek(&p, ".ov-krom") && a.krom.is_empty() {
                if let Some(w) = crate::overlay::warna_pojok(&st.lapis[n].k.video) { set(&q(&p, ".ov-warna"), "value", w); }
            }
            a.krom = if cek(&p, ".ov-krom") { val(&p, ".ov-warna") } else { String::new() };
            a.tol = num(&p, ".ov-tol");
            crate::overlay::simpan(&file, &a);
        }
        st.gambar_ulang();
    })]);
}

thread_local!(static GALAT: Cell<u8> = Cell::new(0));

thread_local!(
    static TEKAN: Cell<(f64, f64, bool)> = Cell::new((0.0, 0.0, false));
    static KETUK: Cell<(f64, usize)> = Cell::new((0.0, usize::MAX));
);
/// Potong atau hapus balok terpilih; false bila tidak ada yang dipilih
fn balok_aksi(s: &S, panel: &JsValue, potong: bool) -> bool {
    use crate::balok::{self, PILIH};
    let (jenis, n, a) = PILIH.with(Cell::get);
    if jenis == 0 { return false; }
    if potong && jenis != 2 {
        let Ok(st) = s.try_borrow() else { return true };
        let kena = if jenis == 1 {
            semua(panel, ".blok-teks").get(n).is_some_and(|b| { let akhir = num(b, ".selesai"); st.t > num(b, ".mulai") + 0.1 && (akhir <= 0.0 || st.t < akhir - 0.1) })
        } else { st.lapis.get(n).is_some_and(|l| st.t > l.di + 0.2 && st.t < l.di + l.k.len() - 0.2) };
        if !kena { PILIH.with(|p| p.set((0, 0, 0.0))); return false; }
    }
    if jenis == 1 {
        let Some(b) = semua(panel, ".blok-teks").get(n).cloned() else { return false };
        if potong { potong_teks(s, &b); } else { call(&q(&b, "[data-a=t-hapus]"), "remove", &[]); call(&b, "remove", &[]); PILIH.with(|p| p.set((0, 0, 0.0))); s.borrow_mut().gambar_ulang(); }
        return true;
    }
    let Ok(mut st) = s.try_borrow_mut() else { return true };
    st.jeda();
    let t = st.t;
    if jenis == 2 {
        if potong {
            let di = t - num(panel, ".jeda");
            if di < 0.2 { status("Geser garis merah ke dalam musik, lalu tekan Bagi."); return true; }
            balok::potong(di);
            status(&format!("Musik dibagi di {}. Ketuk satu bagian, lalu Hapus jika mau.", jam(t)));
        } else { balok::buang(a); }
    } else {
        if n >= st.lapis.len() { return false; }
        if potong {
            let l = &st.lapis[n];
            let lokal = t - l.di;
            if lokal < 0.2 || lokal > l.k.len() - 0.2 { status("Geser garis waktu ke dalam overlay, lalu potong."); return true; }
            let (file, dur, awal, akhir, x, y, skala) = (l.k.file.clone(), l.k.dur, l.k.mulai, l.k.selesai, l.x, l.y, l.skala);
            let alamat = url("createObjectURL", &file).as_string().unwrap_or_default();
            let mut k = klip_baru(&mut st, file, alamat);
            let belah = awal + lokal * st.lapis[n].k.laju;
            (k.dur, k.mulai, k.selesai, k.laju) = (dur, belah, akhir, st.lapis[n].k.laju);
            st.lapis[n].k.selesai = belah;
            st.lapis.insert(n + 1, Lapis { k, di: t, x, y, skala });
        } else {
            let l = st.lapis.remove(n);
            call(&l.k.video, "pause", &[]);
            PILIH.with(|p| p.set((0, 0, 0.0)));
        }
        call(&q(panel, ".bar-lapis"), "replaceChildren", &[]);
    }
    st.gambar_ulang();
    true
}

fn pasang_balok(s: &S, panel: &JsValue) {
    let (x, p) = (s.clone(), panel.clone());
    call(panel, "addEventListener", &["pointerdown".into(), cb(|e| {
        TURUN.with(|t| *t.borrow_mut() = (get(&e, "target"), angka(&e, "clientX")));
    }), true.into()]);
    let y = s.clone();
    call(&global("document"), "addEventListener", &["visibilitychange".into(), cb(move |_| simpan_draf(&y))]);
    let y = s.clone();
    let p3 = panel.clone();
    call(panel, "addEventListener", &["skala".into(), cb(move |_| {
        let baru: f64 = str_(&get(&p3, "dataset"), "skala").parse().unwrap_or(24.0);
        let Ok(mut st) = y.try_borrow_mut() else { return };
        st.sentuh = false;
        if st.main { st.jeda(); }
        SKALA.with(|c| c.set(baru.clamp(24.0, 120.0)));
        for (b, k) in semua(&p3, ".blok-klip").iter().zip(&st.klip) { set(&get(b, "style"), "width", format!("{}px", k.len() * pps()).as_str()); }
        let tl = q(&p3, ".timeline");
        set(&tl, "scrollLeft", (st.t * pps()).round());
        set(&get(&tl, "dataset"), "x", angka(&tl, "scrollLeft").to_string().as_str());
    })]);
    let y = s.clone();
    call(panel, "addEventListener", &["pointerdown".into(), cb(move |e| {
        if call(&get(&e, "target"), "closest", &[".timeline".into()]).is_object() { return; }
        if let Ok(mut st) = y.try_borrow_mut() { st.sentuh = false; }
    }), true.into()]);
    for jenis in ["click", "change"] {
        call(panel, "addEventListener", &[jenis.into(), cb(|e| {
            let blok = call(&get(&e, "target"), "closest", &[".blok-teks".into()]);
            if !blok.is_object() { return; }
            let v: Vec<String> = PILIHAN_TEKS.iter().chain(&[".ukuran", ".posisi"]).map(|k| val(&blok, k)).collect();
            call(&global("localStorage"), "setItem", &["kecilin-gaya".into(), v.join("|").into()]);
        })]);
    }
    // pangkas overlay: templat rasio (dipotong dari tengah) atau geser tiap sisi
    for jenis in ["input", "click"] {
        let y = s.clone();
        call(panel, "addEventListener", &[jenis.into(), cb(move |e| {
            let t = get(&e, "target");
            let kelas = str_(&t, "className");
            let ketik = str_(&e, "type");
            if !(kelas == "sisi" && ketik == "input" || kelas == "bentuk" && ketik == "click") { return; }
            let d = get(&t, "dataset");
            let Ok(st) = y.try_borrow() else { return };
            let Some(l) = st.lapis.get(str_(&d, "n").parse().unwrap_or(usize::MAX)) else { return };
            let mut a = crate::overlay::baca(&l.k.file);
            if kelas == "sisi" {
                let k: usize = str_(&d, "s").parse().unwrap_or(0);
                a.potong[k.min(3)] = angka(&t, "valueAsNumber") / 100.0;
            } else {
                let r: f64 = str_(&d, "r").parse().unwrap_or(0.0);
                let ukur = |a: &str, b: &str| { let v = angka(&l.k.video, a); if v > 0.0 { v } else { angka(&l.k.video, b) } };
                let (w, h) = (ukur("videoWidth", "naturalWidth"), ukur("videoHeight", "naturalHeight"));
                a.potong = [0.0; 4];
                if r > 0.0 && w > 0.0 && h > 0.0 {
                    if w / h > r { let x = (1.0 - r * h / w) / 2.0; (a.potong[0], a.potong[2]) = (x, x); }
                    else { let x = (1.0 - w / h / r) / 2.0; (a.potong[1], a.potong[3]) = (x, x); }
                }
            }
            crate::overlay::simpan(&l.k.file, &a);
        })]);
    }
    let y = s.clone();
    call(panel, "addEventListener", &["input".into(), cb(move |e| {
        let t = get(&e, "target");
        if str_(&t, "className").split(' ').all(|c| c != "putar-video") { return; }
        let Ok(st) = y.try_borrow() else { return };
        let Some(k) = st.klip.get(st.aktif) else { return };
        let mut a = crate::overlay::baca(&k.file);
        a.gaya[7] = str_(&t, "value");
        crate::overlay::simpan(&k.file, &a);
    }), true.into()]);
    for jenis in ["ov-turun", "ov-seret", "ov-geser", "ov-lepas", "ov-pilih"] {
        let y = s.clone();
        let p = panel.clone();
        call(panel, "addEventListener", &[jenis.into(), cb(move |_| {
            let d = get(&p, "dataset");
            let angka_d = |k: &str| str_(&d, k).parse::<f64>().unwrap_or(0.0);
            let (px, py) = (angka_d("px"), angka_d("py"));
            let Ok(mut st) = y.try_borrow_mut() else { return };
            if jenis == "ov-turun" {
                let (w, h) = (angka(&st.zoom, "width"), angka(&st.zoom, "height"));
                let t = st.t;
                let kena = (0..st.lapis.len()).rev().find(|&n| {
                    let l = &st.lapis[n];
                    if t < l.di || t >= l.di + l.k.len() { return false; }
                    let (vw, vh) = (angka(&l.k.video, "videoWidth").max(angka(&l.k.video, "naturalWidth")), angka(&l.k.video, "videoHeight").max(angka(&l.k.video, "naturalHeight")));
                    let tinggi = if vw > 0.0 && h > 0.0 { l.skala * (w / h) * (vh / vw) } else { l.skala };
                    (px - l.x).abs() <= (l.skala / 2.0).max(6.0) && (py - l.y).abs() <= (tinggi / 2.0).max(6.0)
                });
                if let Some(n) = kena { GESER.with(|c| c.set((px - st.lapis[n].x, py - st.lapis[n].y))); }
                set(&d, "kena", kena.map(|n| n.to_string()).unwrap_or_default().as_str());
                return;
            }
            let n: usize = str_(&d, "kena").parse().unwrap_or(usize::MAX);
            if n >= st.lapis.len() { return; }
            if jenis == "ov-seret" {
                let (ox, oy) = GESER.with(Cell::get);
                SERET.with(|c| c.set(n));
                st.lapis[n].x = (px - ox).clamp(0.0, 100.0);
                st.lapis[n].y = (py - oy).clamp(0.0, 100.0);
            } else if jenis == "ov-geser" {
                SERET.with(|c| c.set(n));
                st.lapis[n].x = (st.lapis[n].x + angka_d("dx")).clamp(0.0, 100.0);
                st.lapis[n].y = (st.lapis[n].y + angka_d("dy")).clamp(0.0, 100.0);
            } else if jenis == "ov-pilih" {
                crate::balok::PILIH.with(|c| c.set((3, n, 0.0)));
            } else {
                SERET.with(|c| c.set(usize::MAX));
                let l = &st.lapis[n];
                let mut a = crate::overlay::baca(&l.k.file);
                if !a.titik.is_empty() {
                    let lokal = st.t - l.di + l.k.mulai;
                    a.titik.retain(|k| (k[0] - lokal).abs() > 0.3);
                    a.titik.push([lokal, l.x, l.y, l.skala]);
                    a.titik.sort_by(|a, b| a[0].total_cmp(&b[0]));
                    crate::overlay::simpan(&l.k.file, &a);
                }
            }
        })]);
    }
    let y = s.clone();
    call(panel, "addEventListener", &["input".into(), cb(move |e| {
        let t = get(&e, "target");
        let d = get(&t, "dataset");
        let k = str_(&d, "gy");
        if k.is_empty() { return; }
        let Ok(st) = y.try_borrow() else { return };
        let n: usize = str_(&d, "n").parse().unwrap_or(usize::MAX);
        if k == "x" || k == "y" {
            drop(st);
            let Ok(mut st) = y.try_borrow_mut() else { return };
            let v: f64 = str_(&t, "value").parse().unwrap_or(50.0);
            let t_kini = st.t;
            let Some(l) = st.lapis.get_mut(n) else { return };
            if k == "x" { l.x = v; } else { l.y = v; }
            let mut a = crate::overlay::baca(&l.k.file);
            if !a.titik.is_empty() {
                let lokal = t_kini - l.di + l.k.mulai;
                a.titik.retain(|p| (p[0] - lokal).abs() > 0.3);
                a.titik.push([lokal, l.x, l.y, l.skala]);
                a.titik.sort_by(|a, b| a[0].total_cmp(&b[0]));
                crate::overlay::simpan(&l.k.file, &a);
            }
            return;
        }
        let Some(l) = st.lapis.get(n) else { return };
        let mut a = crate::overlay::baca(&l.k.file);
        a.gaya[k.parse::<usize>().unwrap_or(0).min(6)] = str_(&t, "value");
        crate::overlay::simpan(&l.k.file, &a);
    }), true.into()]);
    // seret balok overlay yang terpilih untuk memindah waktunya
    let pegang = Rc::new(Cell::new((usize::MAX, 0.0, 0.0)));
    let g = pegang.clone();
    let y = s.clone();
    call(panel, "addEventListener", &["pointerdown".into(), cb(move |e| {
        let t = get(&e, "target");
        if !call(&t, "matches", &[".bar-lapis span.terpilih".into()]).is_truthy() { return; }
        let n: usize = str_(&get(&t, "dataset"), "n").parse().unwrap_or(usize::MAX);
        let Ok(st) = y.try_borrow() else { return };
        if let Some(l) = st.lapis.get(n) {
            let r = call(&t, "getBoundingClientRect", &[]);
            let (x, kiri, lebar) = (angka(&e, "clientX"), angka(&r, "left"), angka(&r, "width"));
            let tepi = (lebar / 3.0).min(20.0);
            let sisi = if x > kiri + lebar - tepi { 2 } else if x < kiri + tepi { 1 } else { 0 };
            UJUNG.with(|c| c.set((sisi, l.k.mulai, l.k.selesai)));
            g.set((n, x, l.di)); call(&t, "setPointerCapture", &[get(&e, "pointerId")]);
        }
    })]);
    let y = s.clone();
    call(panel, "addEventListener", &["pointerup".into(), cb(move |e| {
        if !get(&e, "isPrimary").is_truthy() { return; }
        let n = SERET.with(|c| c.replace(usize::MAX));
        let Ok(st) = y.try_borrow() else { return };
        let Some(l) = st.lapis.get(n) else { return };
        let mut a = crate::overlay::baca(&l.k.file);
        if a.titik.is_empty() { return; }
        let lokal = st.t - l.di + l.k.mulai;
        a.titik.retain(|k| (k[0] - lokal).abs() > 0.3);
        a.titik.push([lokal, l.x, l.y, l.skala]);
        a.titik.sort_by(|a, b| a[0].total_cmp(&b[0]));
        crate::overlay::simpan(&l.k.file, &a);
    })]);
    let g = pegang.clone();
    let y = s.clone();
    call(panel, "addEventListener", &["pointermove".into(), cb(move |e| {
        let (n, x, di) = g.get();
        let dx = angka(&e, "clientX") - x;
        if n == usize::MAX || dx.abs() < 6.0 { return; }
        let Ok(mut st) = y.try_borrow_mut() else { return };
        if let Some(l) = st.lapis.get_mut(n) {
            let (sisi, mulai, selesai) = UJUNG.with(Cell::get);
            let foto = str_(&l.k.file, "type").starts_with("image");
            let laju = l.k.laju.max(0.1);
            let geser = dx / pps();
            if sisi == 2 {
                let maks = if foto { 3600.0 } else { l.k.dur };
                l.k.selesai = (selesai + geser * laju).clamp(mulai + 0.3, maks.max(mulai + 0.3));
                if foto { l.k.dur = l.k.dur.max(l.k.selesai); }
            } else if sisi == 1 {
                // ujung kanan tetap di tempat
                let bawah = if foto { -3600.0 } else { 0.0 };
                let baru = (mulai + geser * laju).clamp(bawah, selesai - 0.3).max(mulai - di * laju);
                l.di = (di + (baru - mulai) / laju).max(0.0);
                if foto { l.k.selesai = selesai - (baru - mulai); l.k.dur = l.k.dur.max(l.k.selesai); } else { l.k.mulai = baru; }
            } else { l.di = (di + geser).max(0.0); }
        }
    })]);
    for jenis in ["pointerup", "pointercancel"] {
        let g = pegang.clone();
        call(panel, "addEventListener", &[jenis.into(), cb(move |_| g.set((usize::MAX, 0.0, 0.0)))]);
    }
    // ketuk klip atau penanda titik kunci: lompat tepat ke posisi itu
    let y = s.clone();
    call(panel, "addEventListener", &["click".into(), cb(move |e| {
        let sasaran = get(&e, "target");
        let b = call(&sasaran, "closest", &[".blok-klip".into()]);
        if !b.is_object() { return; }
        call(&e, "stopPropagation", &[]);
        crate::balok::PILIH.with(|c| c.set((0, 0, 0.0)));
        let i: usize = str_(&get(&b, "dataset"), "i").parse().unwrap_or(usize::MAX);
        let f = if str_(&sasaran, "tagName") == "U" {
            str_(&get(&sasaran, "style"), "left").trim_end_matches('%').parse().unwrap_or(0.0) / 100.0
        } else {
            let r = call(&b, "getBoundingClientRect", &[]);
            (angka(&e, "clientX") - angka(&r, "left")) / angka(&r, "width").max(1.0)
        };
        let Ok(mut st) = y.try_borrow_mut() else { return };
        if i >= st.klip.len() { return; }
        st.jeda();
        if i == st.aktif && str_(&sasaran, "tagName") != "U" { st.pilih = i; st.gambar_ulang(); return; }
        st.sentuh = false;
        let t = st.awal(i) + f.clamp(0.0, 0.99) * st.klip[i].len();
        st.cari(t);
        st.pilih = i;
        st.gambar_ulang();
    }), true.into()]);
    // ketuk balok: pilih dan lompat ke awalnya; ketuk teks dua kali: edit
    call(panel, "addEventListener", &["pointerup".into(), cb(move |e| {
        use crate::balok::{awal_potongan, PILIH};
        let (sasaran, x0) = TURUN.with(|t| t.borrow().clone());
        if (angka(&e, "clientX") - x0).abs() > 6.0 { return; }
        if call(&sasaran, "closest", &[".pangkas".into()]).is_object() { return; }
        if str_(&sasaran, "tagName") != "SPAN" { return; }
        let dalam = |s: &str| call(&sasaran, "closest", &[s.into()]).is_object();
        let nomor: usize = str_(&get(&sasaran, "dataset"), "n").parse().unwrap_or(0);
        let tujuan;
        if dalam(".bar-teks") {
            if TEKAN.with(Cell::get).2 { return; }
            let Some(b) = semua(&p, ".blok-teks").get(nomor).cloned() else { return };
            PILIH.with(|c| c.set((1, nomor, 0.0)));
            let (lalu, siapa) = KETUK.with(|k| k.replace((sekarang(), nomor)));
            if siapa == nomor && sekarang() - lalu < 550.0 {
                buka_teks(&p, nomor);
                call(&get(&p, "classList"), "add", &["buka".into()]);
            }
            let kotak = call(&sasaran, "getBoundingClientRect", &[]);
            tujuan = num(&b, ".mulai") + ((angka(&e, "clientX") - angka(&kotak, "left")) / pps()).max(0.0);
        } else if dalam(".bar-musik") {
            let jeda = num(&p, ".jeda");
            let r = call(&sasaran, "getBoundingClientRect", &[]);
            let a = awal_potongan(((angka(&e, "clientX") - angka(&r, "left")) / pps()).max(0.0));
            PILIH.with(|c| c.set((2, 0, a)));
            let (lalu, siapa) = KETUK.with(|k| k.replace((sekarang(), usize::MAX)));
            if siapa == usize::MAX && sekarang() - lalu < 550.0 {
                call(&q(&p, ".alat-edit [data-tab=musik]"), "click", &[]);
                call(&q(&p, "[data-p=musik] .hal-tab [data-val=\"1\"]"), "click", &[]);
                call(&get(&p, "classList"), "add", &["buka".into()]);
            } else { status("Musik dipilih. Geser ke garis merah, lalu tekan Potong."); }
            // garis merah yang sudah berada di musik tidak dipindah, supaya bisa langsung dipotong
            let kini = x.try_borrow().map(|st| st.t).unwrap_or(0.0);
            tujuan = if kini >= jeda { kini - 0.01 } else { jeda + a };
        } else if dalam(".bar-lapis") {
            PILIH.with(|c| c.set((3, nomor, 0.0)));
            let Ok(st) = x.try_borrow() else { return };
            let Some(l) = st.lapis.get(nomor) else { return };
            let kotak = call(&sasaran, "getBoundingClientRect", &[]);
            tujuan = l.di + ((angka(&e, "clientX") - angka(&kotak, "left")) / pps()).clamp(0.0, (l.k.len() - 0.05).max(0.0));
            let (lalu, siapa) = KETUK.with(|k| k.replace((sekarang(), 10000 + nomor)));
            call(&get(&p, "classList"), "toggle", &["pangkas-buka".into(), (siapa == 10000 + nomor && sekarang() - lalu < 550.0).into()]);
        } else { return; }
        if let Ok(mut st) = x.try_borrow_mut() { st.jeda(); let t = (tujuan + 0.01).min(st.total()); st.cari(t); st.gambar_ulang(); };
    })]);
    let p = panel.clone();
    call(&js_sys::global(), "setInterval", &[cb(move |_| {
        let lagu = get(&q(&p, ".file-musik"), "berkas");
        if lagu.is_object() { crate::balok::muat(&str_(&lagu, "name")); }
        crate::balok::tandai(&p, pps());
    }), 200.into()]);
}
fn sekarang() -> f64 { js_sys::Date::now() }
