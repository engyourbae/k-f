//! Ruang "Edit & Gabung Video": pratinjau menyambung, timeline, dan alat edit.
//! Panel dibuat sekali, jadi isinya tetap ada saat keluar-masuk ruang.
use crate::dom::*;
use crate::latar::{gambar, kanvas};
use crate::render::{perbesar, zoom_di, Kunci, gain_klip, gain_musik, lukis, render, Adegan, Bagian, Musik, Proyek, Teks};
use js_sys::{Array, Function, Promise, Reflect};
use std::{cell::{Cell, RefCell}, rc::Rc};
use wasm_bindgen::{prelude::*, JsCast};
use wasm_bindgen_futures::{spawn_local, JsFuture};

#[derive(Clone)]
struct Klip { kunci: Vec<Kunci>, dasar: (f64, f64, f64), id: u32, file: JsValue, url: String, video: JsValue, dur: f64, mulai: f64, selesai: f64, efek: String, kecil: JsValue, ekor: JsValue }
impl Klip { fn len(&self) -> f64 { (self.selesai - self.mulai).max(0.0) } }

struct St { sentuh: bool, zoom: JsValue, jam: f64, dt: f64, macet: u32, panel: JsValue, klip: Vec<Klip>, nomor: u32, penutup: String, t: f64, aktif: usize, pilih: usize, main: bool, layar: JsValue, bersih: JsValue, lalu: JsValue, musik: JsValue }
type S = Rc<RefCell<St>>;

thread_local! {
    static EDITOR: RefCell<Option<S>> = RefCell::new(None);
    static API: RefCell<JsValue> = RefCell::new(JsValue::UNDEFINED);
    static BATAL: Rc<Cell<bool>> = Rc::new(Cell::new(false));
}

const PPS: f64 = 24.0;
const PUTAR: &str = r##"<svg class="i"><use href="#play"/></svg>"##;
const JEDA: &str = r#"<span class="jeda-ikon"></span>"#;
const EFEK: [(&str, &str, &str); 5] = [("tidak", "│", "Langsung"), ("halus", "◎", "Halus"), ("gelap", "◐", "Gelap"), ("blur", "◌", "Blur"), ("tirai", "▤", "Tirai")];

const HTML: &str = r##"
<div class="atas"><button type="button" data-a="tutup">‹ Tutup</button><span class="lapor" aria-live="polite"></span></div>
<div class="layar"><canvas width="640" height="360"></canvas><p class="kosong">Tambahkan video atau foto untuk mulai mengedit</p></div>
<div class="kendali"><button type="button" data-a="putar" class="putar" aria-label="Putar atau jeda"><svg class="i"><use href="#play"/></svg></button><input type="range" class="geser" min="0" max="0" step="0.05" value="0" aria-label="Posisi video"><span class="waktu">0:00 / 0:00</span><label class="tambah" aria-label="Tambah video atau foto">＋<input type="file" class="file-video" accept="video/*,image/*" multiple hidden></label></div>
<div class="jalur"><div class="timeline"></div></div>

<div class="gudang"></div>
<div class="alat-edit"><button type="button" data-tab="klip" class="on"><svg class="i"><use href="#cut"/></svg><small>Potong</small></button><button type="button" data-tab="zoom"><svg class="i"><use href="#eye"/></svg><small>Zoom</small></button><button type="button" data-tab="transisi"><svg class="i"><use href="#magic"/></svg><small>Transisi</small></button><button type="button" data-tab="teks"><b>T</b><small>Teks</small></button><button type="button" data-tab="musik"><svg class="i"><use href="#play"/></svg><small>Musik</small></button><button type="button" data-tab="ekspor"><svg class="i"><use href="#down"/></svg><small>Simpan</small></button><button type="button" data-tab="ukuran"><svg class="i"><use href="#grid"/></svg><small>Ukuran</small></button></div>
<section data-p="ukuran" hidden><div class="pilihan rasio"><button type="button" data-a="opsi" data-val="0" class="on">Asli</button><button type="button" data-a="opsi" data-val="0.5625">Reels 9:16</button><button type="button" data-a="opsi" data-val="0.75">Potret 3:4</button><button type="button" data-a="opsi" data-val="0.8">Feed 4:5</button><button type="button" data-a="opsi" data-val="1">Kotak 1:1</button><button type="button" data-a="opsi" data-val="1.7778">Lanskap 16:9</button></div></section>

<section data-p="klip">
<p class="judul-klip">Ketuk klip di timeline untuk memilihnya.</p>
<button type="button" class="wide besar" data-a="belah">Potong di sini</button>
<label>Awal <output class="o-awal">0.0</output> detik<input type="range" class="awal" min="0" step="0.1" value="0"></label>
<label>Akhir <output class="o-akhir">0.0</output> detik<input type="range" class="akhir" min="0" step="0.1" value="0"></label>
<div class="grid2"><button type="button" data-a="kiri">← Maju</button><button type="button" data-a="kanan">Mundur →</button><button type="button" data-a="ganda">Gandakan</button><button type="button" data-a="hapus" class="red">Hapus klip</button></div>
</section>

<section data-p="zoom" hidden>
<label>Zoom <output>1</output>×<input type="range" class="zoom" min="0.5" max="4" step="0.05" value="1"></label>
<label>Kiri ↔ kanan<input type="range" class="zx" min="0" max="100" value="50"></label>
<label>Atas ↕ bawah<input type="range" class="zy" min="0" max="100" value="50"></label>
<button type="button" class="besar" data-a="titik">◆ Titik kunci</button>
<button type="button" data-a="titik-hapus">Hapus titik</button><button type="button" data-a="zoom-reset" class="red">Reset</button>
</section>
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
<label>Posisi atas-bawah<input type="range" class="posisi" min="8" max="92" value="75"></label>
<button type="button" class="wide red" data-a="t-hapus">Hapus teks</button></div>"##;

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
            posisi: num(t, ".posisi"), mulai: num(t, ".mulai"), selesai: num(t, ".selesai"), animasi: val(t, ".animasi"), keluar_anim: val(t, ".keluar-a"), loop_anim: val(t, ".loop-a"),
        }).filter(|t| !t.isi.trim().is_empty()).collect()
    }
    fn musik_atur(&self) -> Option<Musik> {
        let file = get(&q(&self.panel, ".file-musik"), "berkas");
        file.is_object().then(|| Musik {
            file, volume: num(&self.panel, ".vol-musik") / 100.0, jeda: num(&self.panel, ".jeda"),
            masuk: num(&self.panel, ".fade-masuk"), keluar: num(&self.panel, ".fade-keluar"), ulang: cek(&self.panel, ".ulang"),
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
        set(&k.video, "currentTime", k.mulai + (self.t - awal).min((k.len() - 0.05).max(0.0)));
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
            let k = &self.klip[self.aktif];
            let lokal = angka(&k.video, "currentTime") - k.mulai;
            if lokal >= k.len() - 0.05 || get(&k.video, "ended").is_truthy() {
                call(&k.video, "pause", &[]);
                if self.aktif + 1 < self.klip.len() {
                    self.aktif += 1;
                    let n = &self.klip[self.aktif];
                    set(&n.video, "currentTime", n.mulai);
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
                    if lain && (angka(&n.video, "currentTime") - n.mulai).abs() > 0.05 { set(&n.video, "currentTime", n.mulai); }
                }
            }
            }
        }
        let i = self.aktif;
        let (total, awal) = (self.total(), self.awal(i));
        let keluar = self.keluar(i);
        let k = &self.klip[i];
        if foto(&k.file) || (!get(&k.video, "seeking").is_truthy() && angka(&k.video, "readyState") >= 2.0) { muat(&self.bersih, &k.video); }
        let (lokal, durasi) = ((self.t - awal).clamp(0.0, k.len()), num(&self.panel, ".durasi"));
        let mut teks = self.teks();
        // saat dijeda teks ditampilkan penuh supaya langsung terlihat
        if !self.main { for x in &mut teks { x.animasi = "tidak".into(); x.keluar_anim = "tidak".into(); x.loop_anim = "tidak".into(); } }
        let zoom = zoom_di(&k.kunci, k.dasar, k.mulai + lokal);
        perbesar(&konteks2d(&self.zoom), &self.bersih, angka(&self.zoom, "width"), angka(&self.zoom, "height"), zoom);
        if self.main && !k.kunci.is_empty() {
            for (s, v) in [(".zoom", zoom.0), (".zx", zoom.1 * 100.0), (".zy", zoom.2 * 100.0)] { set(&q(&self.panel, s), "value", v); }
        }
        lukis(&konteks2d(&self.layar), &self.zoom, &self.lalu, angka(&self.layar, "width"), angka(&self.layar, "height"), &Adegan {
            // saat dijeda, klip pertama/terakhir tetap terlihat (tidak hitam)
            masuk: if !self.main && self.t < 0.05 { "tidak" } else { &k.efek }, keluar: &keluar,
            ada_lalu: i > 0, t: lokal, len: k.len(), global: self.t, total: total + 0.001, langkah: 0.001, durasi, bingkai: cek(&self.panel, ".bingkai"), teks: &teks,
        });
        let suara = num(&self.panel, ".vol-video") / 100.0 * gain_klip(&k.efek, &keluar, durasi, lokal, k.len());
        set(&k.video, "volume", suara.clamp(0.0, 1.0));
        if let (true, Some(mu)) = (self.main, self.musik_atur()) {
            let panjang = angka(&self.musik, "duration");
            let akhir = if mu.ulang || !panjang.is_finite() { total } else { total.min(mu.jeda + panjang) };
            if self.t >= mu.jeda && self.t < akhir && panjang > 0.0 {
                let posisi = (self.t - mu.jeda) % panjang;
                if (angka(&self.musik, "currentTime") - posisi).abs() > 0.35 { set(&self.musik, "currentTime", posisi); }
                set(&self.musik, "volume", gain_musik(&mu, self.t, mu.jeda, akhir).clamp(0.0, 1.0));
                if get(&self.musik, "paused").is_truthy() { mainkan(&self.musik); }
            } else { call(&self.musik, "pause", &[]); }
        }
        // posisi di timeline
        set(&q(&self.panel, ".geser"), "value", self.t);
        set(&q(&self.panel, ".waktu"), "textContent", format!("{} / {}", jam(self.t), jam(total)).as_str());
        let tl = q(&self.panel, ".timeline");
        // saat dijeda, jari yang memegang kendali
        if self.main {
            let x = (self.t * PPS).round();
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
                let ikon = EFEK.iter().find(|e| e.0 == k.efek).map(|e| e.1).unwrap_or("✂");
                let b = el("button", &[("type", "button".into()), ("className", "sambung".into()), ("textContent", ikon.into()), ("title", "Atur transisi".into())], &[]);
                set(&get(&b, "dataset"), "i", i.to_string().as_str());
                set(&get(&b, "dataset"), "a", "sambung");
                if i == self.pilih { set(&b, "className", "sambung on"); }
                isi.push(b);
            }
            let b = el("button", &[("type", "button".into()), ("className", if i == self.pilih { "blok-klip dipilih" } else { "blok-klip" }.into())],
                &[k.kecil.clone(), el("small", &[("textContent", format!("{} · {:.1}s", i + 1, k.len()).into())], &[]), el("i", &[], &[])]);
            for u in &k.kunci {
                if u.0 >= k.mulai && u.0 <= k.selesai {
                    let t = el("u", &[], &[]);
                    set(&get(&t, "style"), "left", format!("{}%", (u.0 - k.mulai) / k.len().max(0.01) * 100.0).as_str());
                    call(&b, "append", &[t]);
                }
            }
            set(&get(&b, "style"), "width", format!("{}px", k.len() * PPS).as_str());
            set(&get(&b, "dataset"), "i", i.to_string().as_str());
            set(&get(&b, "dataset"), "a", "pilih");
            isi.push(b);
        }
        call(&q(&self.panel, ".timeline"), "replaceChildren", &isi);
        let tl = q(&self.panel, ".timeline");
        let x = (self.t * PPS).round();
        if (angka(&tl, "scrollLeft") - x).abs() > 2.0 { set(&tl, "scrollLeft", x); }
        set(&get(&tl, "dataset"), "x", angka(&tl, "scrollLeft").to_string().as_str());
        set(&q(&self.panel, ".kosong"), "hidden", n > 0);
        set(&q(&self.panel, ".geser"), "max", self.total());
        for b in semua(&self.panel, "[data-p=klip] button, [data-p=klip] input, [data-a=semua]") { set(&b, "disabled", n == 0); }
        self.isi_panel();
    }
    fn isi_panel(&mut self) {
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
            else { format!("Sambungan klip {} → klip {}", self.pilih, self.pilih + 1) }.as_str());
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
    let x = angka(tl, "scrollLeft");
    if (x - str_(&get(tl, "dataset"), "x").parse().unwrap_or(0.0)).abs() < 1.5 { return; }
    set(&get(tl, "dataset"), "x", x.to_string().as_str());
    let Ok(mut st) = s.try_borrow_mut() else { return };
    if !st.sentuh { return; }
    if st.main { st.jeda(); }
    st.cari(x / PPS);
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
    Klip { kunci: Vec::new(), dasar: (1.0, 0.5, 0.5), id: st.nomor, file, url: alamat, video, dur: 0.0, mulai: 0.0, selesai: 0.0, efek: "tidak".into(), kecil: kanvas(160.0, 90.0), ekor: kanvas(640.0, 360.0) }
}

fn proyek(st: &St, sisi: f64) -> Proyek {
    let bagian = st.klip.iter().enumerate().map(|(i, k)| Bagian { kunci: k.kunci.clone(), dasar: k.dasar, file: k.file.clone(), mulai: k.mulai, selesai: k.selesai, masuk: k.efek.clone(), keluar: st.keluar(i) }).collect();
    Proyek { bagian, teks: st.teks(), musik: st.musik_atur(), suara_video: num(&st.panel, ".vol-video") / 100.0, durasi: num(&st.panel, ".durasi"), bingkai: cek(&st.panel, ".bingkai"), sisi, fps: num(&st.panel, ".fps"), rasio: num(&st.panel, ".rasio") }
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
        match render(&p, &m, status, batal).await {
            Ok(blob) => {
                let hasil = obj(&[("name", "video-edit.mp4".into()), ("blob", blob)]);
                API.with(|a| { call(&a.borrow(), "add", &[Array::of1(&hasil).into()]); });
                status("Video jadi. Ketuk Tutup untuk mengunduhnya.");
            }
            Err(e) => status(&format!("Gagal: {}", str_(&e, "message"))),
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
            baru.mulai = asal.mulai + lokal;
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
            let k = st.klip.remove(p);
            call(&k.video, "removeAttribute", &["src".into()]);
            call(&k.video, "remove", &[]);
            if !st.klip.iter().any(|x| x.url == k.url) { url("revokeObjectURL", &k.url.as_str().into()); }
            if st.klip.is_empty() {
                st.t = 0.0;
                let x = konteks2d(&st.layar);
                call(&x, "clearRect", &[0.into(), 0.into(), angka(&st.layar, "width").into(), angka(&st.layar, "height").into()]);
                set(&q(&panel, ".waktu"), "textContent", "0:00 / 0:00");
            } else { let t = st.awal(p.min(st.klip.len() - 1)); st.cari(t); }
        }
        "t-baru" => {
            let t = el("div", &[("className", "blok-teks berhalaman".into()), ("innerHTML", HTML_TEKS.into())], &[]);
            set(&q(&t, ".mulai"), "value", format!("{:.1}", (st.t - 0.7).max(0.0)).as_str());
            awali(&t);
            set(&get(&t, "dataset"), "hal", "1");
            call(&q(&panel, ".daftar-teks"), "prepend", &[t.clone()]);
            call(&q(&t, ".isi"), "focus", &[]);
        }
        "t-hapus" | "t-mulai" | "t-selesai" => {
            let t = call(&b, "closest", &[".blok-teks".into()]);
            if a == "t-hapus" { call(&t, "remove", &[]); }
            else { set(&q(&t, if a == "t-mulai" { ".mulai" } else { ".selesai" }), "value", format!("{:.1}", st.t).as_str()); }
        }
        "titik" | "titik-hapus" | "zoom-reset" => {
            if st.klip.is_empty() { return; }
            st.jeda();
            let i = st.aktif;
            let waktu = st.klip[i].mulai + st.t - st.awal(i);
            let k = &mut st.klip[i];
            let kini = zoom_di(&k.kunci, k.dasar, waktu);
            match a.as_str() {
                "titik" => { k.kunci.retain(|u| (u.0 - waktu).abs() > 0.15); k.kunci.push((waktu, kini.0, kini.1, kini.2)); k.kunci.sort_by(|a, b| a.0.total_cmp(&b.0)); }
                "titik-hapus" => k.kunci.retain(|u| (u.0 - waktu).abs() > 0.3),
                _ => { k.kunci.clear(); k.dasar = (1.0, 0.5, 0.5); for (s, v) in [(".zoom", 1.0), (".zx", 50.0), (".zy", 50.0)] { set(&q(&panel, s), "value", v); } }
            }
            st.pilih = i;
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
        "file-musik" if selesai => { let f = Array::from(&get(&t, "files")).get(0); if f.is_object() { pasang_musik(&st, f); } }
        "penutup" => st.penutup = str_(&t, "value"),
        "geser" => st.cari(nilai),
        "zoom" | "zx" | "zy" => {
            if st.klip.is_empty() { return; }
            if st.main { st.jeda(); }
            let nilai_z = (num(&st.panel, ".zoom"), num(&st.panel, ".zx") / 100.0, num(&st.panel, ".zy") / 100.0);
            let i = st.aktif;
            let waktu = st.klip[i].mulai + st.t - st.awal(i);
            let k = &mut st.klip[i];
            if k.kunci.is_empty() { k.dasar = nilai_z; }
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
    let audio = Reflect::construct(global("Audio").unchecked_ref::<Function>(), &Array::new()).unwrap_or(JsValue::UNDEFINED);
    let s: S = Rc::new(RefCell::new(St { sentuh: false, zoom: kanvas(640.0, 360.0), jam: 0.0, dt: 0.0, macet: 0, panel: panel.clone(), klip: Vec::new(), nomor: 0, penutup: "tidak".into(), t: 0.0, aktif: 0, pilih: 0, main: false,
        layar: q(&panel, ".layar canvas"), bersih: kanvas(640.0, 360.0), lalu: kanvas(640.0, 360.0), musik: audio }));
    let x = s.clone();
    set(&panel, "onclick", cb(move |e| {
        let t = get(&e, "target");
        if str_(&t, "tagName") == "CANVAS" && call(&t, "closest", &[".layar".into()]).is_object() { return x.borrow_mut().putar(); }
        let b = call(&t, "closest", &["button".into()]);
        if b.is_object() { aksi(&x, &m, b); }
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
        if let Ok(mut st) = x2.try_borrow_mut() { st.sentuh = !di_tombol; }
    }));
    set(&tl, "onscroll", cb(move |_| geser_jalur(&x, &t2)));
    let x = s.clone();
    let ulang = Rc::new(RefCell::new(JsValue::UNDEFINED));
    let u = ulang.clone();
    let f = cb(move |_| {
        if let Ok(mut st) = x.try_borrow_mut() { st.denyut(); }
        call(&js_sys::global(), "requestAnimationFrame", &[u.borrow().clone()]);
    });
    *ulang.borrow_mut() = f.clone();
    call(&js_sys::global(), "requestAnimationFrame", &[f]);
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
const ISIAN_PANEL: [&str; 2] = [".durasi", ".vol-video"];
thread_local! { static TERAKHIR: std::cell::RefCell<String> = Default::default(); }

/// Simpan video dan semua editan ke HP; semua klip dihapus = draf ikut terhapus
fn simpan_draf(s: &S) {
    let Ok(st) = s.try_borrow() else { return };
    let larik = |v: &[f64]| -> JsValue { v.iter().map(|&n| JsValue::from(n)).collect::<Array>().into() };
    let klip: Array = st.klip.iter().map(|k| obj(&[
        ("file", k.file.clone()), ("nama", get(&k.file, "name")), ("besar", get(&k.file, "size")),
        ("mulai", k.mulai.into()), ("selesai", k.selesai.into()), ("efek", k.efek.as_str().into()),
        ("dasar", larik(&[k.dasar.0, k.dasar.1, k.dasar.2])),
        ("kunci", k.kunci.iter().map(|u| larik(&[u.0, u.1, u.2, u.3])).collect::<Array>().into()),
    ])).collect();
    let teks: Array = semua(&st.panel, ".blok-teks").iter().map(|t| {
        ISIAN_TEKS.iter().chain(&PILIHAN_TEKS).map(|k| JsValue::from(val(t, k))).collect::<Array>()
    }).collect();
    let panel: Array = ISIAN_PANEL.iter().map(|k| JsValue::from(val(&st.panel, k))).collect();
    let penutup = val(&st.panel, ".penutup");
    let rasio = val(&st.panel, ".rasio");
    let musik = get(&q(&st.panel, ".file-musik"), "berkas");
    let data = obj(&[("klip", klip.into()), ("teks", teks.into()), ("panel", panel.into()), ("penutup", penutup.as_str().into()),
        ("rasio", rasio.as_str().into()), ("bingkai", cek(&st.panel, ".bingkai").into()), ("musik", musik.clone()), ("namaMusik", get(&musik, "name"))]);
    let tanda = js_sys::JSON::stringify(&data).map(String::from).unwrap_or_default();
    if TERAKHIR.with(|t| t.replace(tanda.clone())) == tanda { return; }
    call(&js_sys::global(), "drafSimpan", &[if st.klip.is_empty() { JsValue::NULL } else { data }]);
}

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
        for x in Array::from(&get(&d, "klip")).iter() {
            let file = get(&x, "file");
            let alamat = url("createObjectURL", &file).as_string().unwrap_or_default();
            let mut k = klip_baru(&mut st, file, alamat);
            k.mulai = angka(&x, "mulai");
            k.selesai = angka(&x, "selesai");
            k.efek = str_(&x, "efek");
            let n = |a: &Array, i: u32| a.get(i).as_f64().unwrap_or(0.0);
            let a = Array::from(&get(&x, "dasar"));
            k.dasar = (n(&a, 0), n(&a, 1), n(&a, 2));
            k.kunci = Array::from(&get(&x, "kunci")).iter().map(|u| { let a = Array::from(&u); (n(&a, 0), n(&a, 1), n(&a, 2), n(&a, 3)) }).collect();
            siap.push(k.id);
            st.klip.push(k);
        }
        let musik = get(&d, "musik");
        if musik.is_object() { pasang_musik(&st, musik); }
    }
    for t in Array::from(&get(&d, "teks")).iter() {
        let v = Array::from(&t);
        let blok = el("div", &[("className", "blok-teks berhalaman".into()), ("innerHTML", HTML_TEKS.into())], &[]);
        awali(&blok);
        set(&get(&blok, "dataset"), "hal", "1");
        call(&q(&panel, ".daftar-teks"), "append", &[blok.clone()]);
        for (i, k) in ISIAN_TEKS.iter().enumerate() { isi(&blok, k, &v.get(i as u32)); }
        for (i, k) in PILIHAN_TEKS.iter().enumerate() { pilih(&blok, k, &v.get((i + ISIAN_TEKS.len()) as u32).as_string().unwrap_or_default()); }
    }
    let p = Array::from(&get(&d, "panel"));
    for (i, k) in ISIAN_PANEL.iter().enumerate() { isi(&panel, k, &p.get(i as u32)); }
    set(&q(&panel, ".bingkai"), "checked", get(&d, "bingkai"));
    pilih(&panel, ".penutup", &str_(&d, "penutup"));
    pilih(&panel, ".rasio", &str_(&d, "rasio"));
    s.borrow_mut().gambar_ulang();
    for id in siap { spawn_local(siapkan(s.clone(), id)); }
}
