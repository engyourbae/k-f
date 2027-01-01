//! Render video: transisi, teks, bingkai sinema, dan campuran suara
use crate::dom::*;
use crate::latar::{gambar, kanvas};
use js_sys::{Array, Error, Float32Array, Function, Promise, Reflect};
use std::{cell::Cell, rc::Rc};
use wasm_bindgen::{prelude::*, JsCast};
use wasm_bindgen_futures::JsFuture;

const RATE: f64 = 44100.0;

/// Titik kunci zoom: (detik di file asal, besar, posisi x, posisi y)
pub type Kunci = (f64, f64, f64, f64);
pub struct Bagian { pub kunci: Vec<Kunci>, pub dasar: (f64, f64, f64), pub file: JsValue, pub mulai: f64, pub selesai: f64, pub masuk: String, pub keluar: String, pub laju: f64, pub vol: f64 }
/// Zoom pada detik s: diperhalus di antara dua titik kunci
pub fn zoom_di(kunci: &[Kunci], dasar: (f64, f64, f64), s: f64) -> (f64, f64, f64) {
    let (Some(a), Some(z)) = (kunci.first(), kunci.last()) else { return dasar };
    if s <= a.0 { return (a.1, a.2, a.3); }
    let ambil = |k: &Kunci, c: usize| [k.1, k.2, k.3][c];
    let miring = |i: usize, c: usize| -> f64 {
        if i == 0 || i + 1 >= kunci.len() { return 0.0; }
        let (a, b, d) = (&kunci[i - 1], &kunci[i], &kunci[i + 1]);
        let kiri = (ambil(b, c) - ambil(a, c)) / (b.0 - a.0).max(0.001);
        let kanan = (ambil(d, c) - ambil(b, c)) / (d.0 - b.0).max(0.001);
        if kiri * kanan <= 0.0 { 0.0 } else { 2.0 * kiri * kanan / (kiri + kanan) }
    };
    for i in 0..kunci.len() - 1 {
        let (a, b) = (kunci[i], kunci[i + 1]);
        if s <= b.0 {
            let h = (b.0 - a.0).max(0.001);
            let p = (s - a.0) / h;
            let (p2, p3) = (p * p, p * p * p);
            let v = |c: usize| (2.0 * p3 - 3.0 * p2 + 1.0) * ambil(&a, c) + (p3 - 2.0 * p2 + p) * h * miring(i, c)
                + (-2.0 * p3 + 3.0 * p2) * ambil(&b, c) + (p3 - p2) * h * miring(i + 1, c);
            return (v(0), v(1), v(2));
        }
    }
    (z.1, z.2, z.3)
}
pub fn perbesar(x: &JsValue, src: &JsValue, w: f64, h: f64, (z, px, py): (f64, f64, f64)) {
    kotak_hitam(x, 0.0, w, h);
    // geser bisa di zoom berapa pun, termasuk 1x (sama persis dengan rumus lama saat zoom >= 2x atau posisi tengah)
    let k = (z - 1.0).abs().max(1.0);
    gambar(x, src, (w - w * z) / 2.0 + (0.5 - px) * w * k, (h - h * z) / 2.0 + (0.5 - py) * h * k, w * z, h * z);
}

/// Zoom dan geser video utama, ditambah putaran (derajat) yang disimpan per file
pub fn perbesar_putar(x: &JsValue, src: &JsValue, w: f64, h: f64, z: (f64, f64, f64), file: &JsValue) {
    let sudut: f64 = crate::overlay::baca(file).gaya[7].parse().unwrap_or(0.0);
    if sudut == 0.0 { return perbesar(x, src, w, h, z); }
    let (z, px, py) = z;
    let k = (z - 1.0).abs().max(1.0);
    kotak_hitam(x, 0.0, w, h);
    call(x, "save", &[]);
    call(x, "translate", &[(w / 2.0).into(), (h / 2.0).into()]);
    call(x, "rotate", &[sudut.to_radians().into()]);
    call(x, "translate", &[(-w / 2.0).into(), (-h / 2.0).into()]);
    gambar(x, src, (w - w * z) / 2.0 + (0.5 - px) * w * k, (h - h * z) / 2.0 + (0.5 - py) * h * k, w * z, h * z);
    call(x, "restore", &[]);
}

pub struct Teks { pub isi: String, pub gaya: String, pub font: String, pub warna: String, pub ukuran: f64, pub posisi: f64, pub mulai: f64, pub selesai: f64, pub animasi: String, pub keluar_anim: String, pub loop_anim: String, pub x: f64 }
pub struct Lapis { pub file: JsValue, pub di: f64, pub mulai: f64, pub selesai: f64, pub x: f64, pub y: f64, pub skala: f64 }
/// Gambar video lapisan di atas video utama (pusat x,y dalam %, lebar = skala% layar)
pub fn tempel(x: &JsValue, src: &JsValue, w: f64, h: f64, (px, py, s): (f64, f64, f64)) {
    let sw = angka(&get(src, "videoWidth")).max(angka(&get(src, "width")));
    let sh = angka(&get(src, "videoHeight")).max(angka(&get(src, "height")));
    if sw <= 0.0 || sh <= 0.0 { return; }
    let lw = w * s / 100.0;
    let lh = lw * sh / sw;
    gambar(x, src, w * px / 100.0 - lw / 2.0, h * py / 100.0 - lh / 2.0, lw, lh);
}
/// Hentakan di tiap titik beat: zoom sekejap atau kilat putih
pub fn hentak(x: &JsValue, c: &JsValue, w: f64, h: f64, t: f64, beat: &[f64], kilat: bool) {
    const LAMA: f64 = 0.25;
    let Some(d) = beat.iter().map(|b| t - b).find(|d| (0.0..LAMA).contains(d)) else { return };
    let sisa = (1.0 - d / LAMA).powi(2);
    if kilat {
        set(x, "globalAlpha", 0.75 * sisa);
        set(x, "fillStyle", "#fff");
        call(x, "fillRect", &[0.0.into(), 0.0.into(), w.into(), h.into()]);
        set(x, "globalAlpha", 1.0);
    } else {
        let s = 1.0 + 0.12 * sisa;
        gambar(x, c, -(w * s - w) / 2.0, -(h * s - h) / 2.0, w * s, h * s);
    }
}
pub struct Musik { pub file: JsValue, pub volume: f64, pub jeda: f64, pub masuk: f64, pub keluar: f64, pub ulang: bool, pub geser: f64 }
pub struct Proyek { pub beat: Vec<f64>, pub kilat: bool, pub lapis: Vec<Lapis>, pub bagian: Vec<Bagian>, pub teks: Vec<Teks>, pub musik: Option<Musik>, pub suara_video: f64, pub durasi: f64, pub bingkai: bool, pub sisi: f64, pub fps: f64, pub rasio: f64 }

async fn janji(v: JsValue) -> Result<JsValue, JsValue> { JsFuture::from(Promise::resolve(&v)).await }
async fn panggil(o: &JsValue, m: &str, a: &[JsValue]) -> Result<JsValue, JsValue> { janji(call_hasil(o, m, a)?).await }
fn baru(k: &JsValue, a: &[JsValue]) -> Result<JsValue, JsValue> { Reflect::construct(k.unchecked_ref::<Function>(), &a.iter().collect::<Array>()) }
fn angka(v: &JsValue) -> f64 { v.as_f64().unwrap_or(0.0) }
pub fn halus(p: f64) -> f64 { let p = p.clamp(0.0, 1.0); p * p * p * (p * (p * 6.0 - 15.0) + 10.0) }
fn galat(m: &str) -> JsValue { Error::new(m).into() }

async fn suara(file: &JsValue) -> Option<[Vec<f32>; 2]> {
    let ctx = baru(&global("OfflineAudioContext"), &[2.into(), 1.into(), RATE.into()]).ok()?;
    let buf = panggil(file, "arrayBuffer", &[]).await.ok()?;
    let a = panggil(&ctx, "decodeAudioData", &[buf]).await.ok()?;
    let n = angka(&get(&a, "numberOfChannels")) as u32;
    Some([0, 1u32].map(|c| call(&a, "getChannelData", &[c.min(n.saturating_sub(1)).into()]).unchecked_into::<Float32Array>().to_vec()))
}

/// Teks dengan gaya; a = seberapa muncul (0..1)
fn tulis_teks(x: &JsValue, t: &Teks, w: f64, h: f64, a: f64, anim: &str, waktu: f64) {
    let kecil = if t.gaya == "kecil" { 0.6 } else { 1.0 };
    let px = (w.min(h) * t.ukuran / 100.0 * kecil).max(10.0);
    let tebal = if matches!(t.gaya.as_str(), "tebal" | "3d" | "garis") { "700" } else { "400" };
    call(x, "save", &[]);
    set(x, "font", format!("{tebal} {px}px {}", t.font).as_str());
    set(x, "textAlign", "center");
    set(x, "textBaseline", "middle");
    set(x, "lineJoin", "round");
    set(x, "globalAlpha", a);
    let mut geser = if anim == "naik" { (1.0 - a) * px } else { 0.0 };
    if t.loop_anim == "layang" { geser += (waktu * 3.0).sin() * px * 0.18; }
    call(x, "translate", &[(w * t.x / 100.0).into(), (h * t.posisi / 100.0 + geser).into()]);
    let mut s = if anim == "zoom" { 0.6 + 0.4 * a } else { 1.0 };
    if t.loop_anim == "denyut" { s *= 1.0 + 0.06 * (waktu * 6.0).sin(); }
    call(x, "scale", &[s.into(), s.into()]);
    if t.loop_anim == "goyang" { call(x, "rotate", &[((waktu * 5.0).sin() * 0.05).into()]); }
    let baris: Vec<&str> = t.isi.lines().collect();
    for (i, s) in baris.iter().enumerate() {
        let y = (i as f64 - (baris.len() as f64 - 1.0) / 2.0) * px * 1.25;
        let isi = |dx: f64, dy: f64| { call(x, "fillText", &[(*s).into(), dx.into(), (y + dy).into(), (w * 0.92).into()]); };
        match t.gaya.as_str() {
            "3d" => {
                set(x, "fillStyle", "#1b1b1b");
                for d in (1..=(px / 9.0).ceil() as i32).rev() { isi(d as f64, d as f64); }
            }
            "neon" => { set(x, "shadowColor", t.warna.as_str()); set(x, "shadowBlur", px * 0.5); set(x, "fillStyle", t.warna.as_str()); isi(0.0, 0.0); }
            "garis" => {
                set(x, "strokeStyle", "#000"); set(x, "lineWidth", px * 0.16);
                call(x, "strokeText", &[(*s).into(), 0.into(), y.into(), (w * 0.92).into()]);
            }
            "kotak" => {
                let l = angka(&get(&call(x, "measureText", &[(*s).into()]), "width")).min(w * 0.92) + px * 0.6;
                set(x, "fillStyle", "rgba(0,0,0,.65)");
                call(x, "fillRect", &[(-l / 2.0).into(), (y - px * 0.65).into(), l.into(), (px * 1.3).into()]);
            }
            _ => { set(x, "shadowColor", "rgba(0,0,0,.6)"); set(x, "shadowBlur", px * 0.12); }
        }
        set(x, "fillStyle", t.warna.as_str());
        isi(0.0, 0.0);
    }
    call(x, "restore", &[]);
}

fn kotak_hitam(x: &JsValue, y: f64, w: f64, h: f64) { set(x, "fillStyle", "#000"); call(x, "fillRect", &[0.into(), y.into(), w.into(), h.into()]); }

/// Volume suara klip pada detik t dari klip sepanjang len
pub fn gain_klip(masuk: &str, keluar: &str, durasi: f64, t: f64, len: f64) -> f64 {
    let tepi = |efek: &str| if efek == "tidak" { 0.01 } else { durasi };
    halus(t / tepi(masuk)) * halus((len - t) / tepi(keluar))
}

/// Volume musik pada detik t; mulai/akhir = rentang musik di video
pub fn gain_musik(mu: &Musik, t: f64, mulai: f64, akhir: f64) -> f64 {
    if crate::balok::bisu(t - mulai) { return 0.0; }
    let masuk = if mu.masuk > 0.0 { halus((t - mulai) / mu.masuk) } else { 1.0 };
    let keluar = if mu.keluar > 0.0 { halus((akhir - t) / mu.keluar) } else { 1.0 };
    mu.volume * masuk * keluar
}

pub struct Adegan<'a> { pub masuk: &'a str, pub keluar: &'a str, pub ada_lalu: bool, pub t: f64, pub len: f64, pub global: f64, pub total: f64, pub langkah: f64, pub durasi: f64, pub bingkai: bool, pub teks: &'a [Teks] }

/// Satu gambar jadi: dipakai pratinjau dan ekspor supaya hasilnya sama
pub fn lukis(x: &JsValue, bersih: &JsValue, lalu: &JsValue, w: f64, h: f64, s: &Adegan) {
    // efek tidak boleh lebih dari setengah panjang klip
    let dur = s.durasi.min(s.len / 2.0).max(s.langkah);
    // 0 = tertutup penuh, 1 = normal
    let pm = halus(s.t / dur);
    let pk = halus((s.len - s.langkah - s.t) / dur);
    let level = |efek: &str| -> f64 {
        let a = if s.masuk == efek { pm } else { 1.0 };
        let z = if s.keluar == efek { pk } else { 1.0 };
        a.min(z)
    };
    kotak_hitam(x, 0.0, w, h);
    let kabur = (1.0 - level("blur")) * w.min(h) * 0.08;
    if kabur > 0.3 {
        let k = kanvas((w / 4.0).ceil(), (h / 4.0).ceil());
        let kx = call(&k, "getContext", &["2d".into()]);
        let r = kabur / 4.0;
        set(&kx, "filter", format!("blur({r:.2}px)").as_str());
        gambar(&kx, bersih, -2.0 * r, -2.0 * r, w / 4.0 + 4.0 * r, h / 4.0 + 4.0 * r);
        gambar(x, &k, 0.0, 0.0, w, h);
    } else {
        gambar(x, bersih, 0.0, 0.0, w, h);
    }
    if s.masuk == "halus" && s.ada_lalu && pm < 1.0 {
        set(x, "globalAlpha", 1.0 - pm);
        let z = 0.06 * pm;
        gambar(x, lalu, -w * z / 2.0, -h * z / 2.0, w * (1.0 + z), h * (1.0 + z));
        set(x, "globalAlpha", 1.0);
    }
    let gelap = 1.0 - level("gelap");
    if gelap > 0.0 {
        set(x, "globalAlpha", gelap);
        kotak_hitam(x, 0.0, w, h);
        set(x, "globalAlpha", 1.0);
    }
    let dasar = if s.bingkai { h * 0.11 * halus(s.global / 1.2) * halus((s.total - s.langkah - s.global) / 1.2) } else { 0.0 };
    let tirai = dasar + (h / 2.0 - dasar) * (1.0 - level("tirai"));
    if tirai > 0.0 {
        kotak_hitam(x, 0.0, w, tirai.ceil());
        kotak_hitam(x, h - tirai.ceil(), w, tirai.ceil());
    }
    for tx in s.teks {
        let akhir = if tx.selesai > tx.mulai { tx.selesai } else { s.total };
        if s.global < tx.mulai || s.global >= akhir { continue; }
        let (muncul, sisa) = (s.global - tx.mulai, akhir - s.global);
        let anim = if muncul <= sisa { &tx.animasi } else { &tx.keluar_anim };
        let a = if anim == "tidak" { 1.0 } else { halus(muncul.min(sisa) / 0.6) };
        tulis_teks(x, tx, w, h, a, anim, muncul);
    }
}

struct Klip { foto: bool, track: JsValue, awal: f64, mulai: f64, n: usize, w: f64, h: f64 }

pub async fn render(p: &Proyek, m: &JsValue, say: impl Fn(&str), batal: Rc<Cell<bool>>) -> Result<JsValue, JsValue> {
    let fps = p.fps;
    let mut klip = Vec::new();
    for (i, b) in p.bagian.iter().enumerate() {
        say(&format!("Membaca bagian {}…", i + 1));
        if get(&b.file, "type").as_string().is_some_and(|t| t.starts_with("image/")) {
            let pic = janji(call_hasil(&js_sys::global(), "createImageBitmap", &[b.file.clone()])?).await?;
            let (w, h) = (angka(&get(&pic, "width")), angka(&get(&pic, "height")));
            klip.push(Klip { foto: true, track: pic, awal: 0.0, mulai: 0.0, n: ((b.selesai - b.mulai).max(0.1) / b.laju * fps).round() as usize, w, h });
            continue;
        }
        let input = baru(&get(m, "Input"), &[obj(&[("formats", get(m, "ALL_FORMATS")), ("source", baru(&get(m, "BlobSource"), &[b.file.clone()])?)])])?;
        let track = panggil(&input, "getPrimaryVideoTrack", &[]).await?;
        if !track.is_object() { return Err(galat(&format!("Bagian {} tidak punya gambar video", i + 1))); }
        let total = angka(&panggil(&input, "computeDuration", &[]).await?);
        let awal = angka(&panggil(&track, "getFirstTimestamp", &[]).await?);
        let mulai = b.mulai.clamp(0.0, total);
        let selesai = if b.selesai > mulai { b.selesai.min(total) } else { total };
        let n = ((selesai - mulai) / b.laju * fps).round() as usize;
        if n == 0 { return Err(galat(&format!("Bagian {}: waktu mulai dan selesai kosong", i + 1))); }
        let w = angka(&panggil(&track, "getDisplayWidth", &[]).await?);
        let h = angka(&panggil(&track, "getDisplayHeight", &[]).await?);
        klip.push(Klip { foto: false, track, awal, mulai, n, w, h });
    }
    let jumlah: usize = klip.iter().map(|k| k.n).sum();
    let total = jumlah as f64 / fps;
    let (bw, bh) = if p.rasio > 0.0 { (p.rasio * 1e4, 1e4) } else { (klip[0].w, klip[0].h) };
    let k = (p.sisi / bw.max(bh)).min(1.0);
    let genap = |v: f64| ((v * k / 2.0).round() * 2.0).max(2.0);
    let (w, h) = (genap(bw), genap(bh));

    // suara: video tiap bagian lalu musik, dicampur dulu
    say("Mencampur suara…");
    let panjang = (total * RATE).round() as usize;
    let mut mix = [vec![0f32; panjang], vec![0f32; panjang]];
    let mut geser = 0usize;
    for (b, c) in p.bagian.iter().zip(&klip) {
        let len = (c.n as f64 / fps * RATE).round() as usize;
        if p.suara_video > 0.0 && !c.foto {
            if let Some(src) = suara(&b.file).await {
                let dari = (c.mulai * RATE) as usize;
                for i in 0..len.min(panjang - geser.min(panjang)) {
                    let g = (b.vol * p.suara_video * gain_klip(&b.masuk, &b.keluar, p.durasi, i as f64 / RATE, len as f64 / RATE)) as f32;
                    for ch in 0..2 { if let Some(v) = src[ch].get(dari + (i as f64 * b.laju) as usize) { mix[ch][geser + i] += v * g; } }
                }
            }
        }
        geser += len;
    }
    for l in &p.lapis {
        if p.suara_video <= 0.0 { break; }
        if let Some(src) = suara(&l.file).await {
            let (awal, dari) = ((l.di * RATE) as usize, (l.mulai * RATE) as usize);
            for i in 0..((l.selesai - l.mulai) * RATE) as usize {
                if awal + i >= panjang { break; }
                for ch in 0..2 { if let Some(v) = src[ch].get(dari + i) { mix[ch][awal + i] += v * p.suara_video as f32; } }
            }
        }
    }
    if let Some(mu) = &p.musik {
        let src = suara(&mu.file).await.ok_or_else(|| galat("File musik tidak bisa dibaca"))?;
        let mulai = ((mu.jeda * RATE) as usize).min(panjang);
        let ln = src[0].len();
        let akhir = if mu.ulang { panjang } else { panjang.min(mulai + ln) };
        for i in mulai..akhir {
            if ln == 0 { break; }
            let g = gain_musik(mu, i as f64 / RATE, mulai as f64 / RATE, akhir as f64 / RATE) as f32;
            for ch in 0..2 { mix[ch][i] += src[ch][(i - mulai + (mu.geser * RATE) as usize) % ln] * g; }
        }
    }
    for c in &mut mix { for v in c.iter_mut() { *v = v.clamp(-1.0, 1.0); } }

    let c = kanvas(w, h);
    let x = call(&c, "getContext", &["2d".into()]);
    let lalu = kanvas(w, h);
    let lx = call(&lalu, "getContext", &["2d".into()]);
    let bersih = kanvas(w, h);
    let bx = call(&bersih, "getContext", &["2d".into()]);

    let vc = panggil(m, "getFirstEncodableVideoCodec", &[Array::of3(&"avc".into(), &"vp9".into(), &"vp8".into()).into(), obj(&[("width", w.into()), ("height", h.into())])]).await?;
    let ac = panggil(m, "getFirstEncodableAudioCodec", &[Array::of2(&"aac".into(), &"opus".into()).into()]).await?;
    if !vc.is_string() || !ac.is_string() { return Err(galat("HP/browser ini tidak bisa membuat video")); }
    let target = baru(&get(m, "BufferTarget"), &[])?;
    let format = baru(&get(m, "Mp4OutputFormat"), &[obj(&[("fastStart", "in-memory".into())])])?;
    let out = baru(&get(m, "Output"), &[obj(&[("format", format), ("target", target.clone())])])?;
    let video = baru(&get(m, "CanvasSource"), &[c.clone(), obj(&[("codec", vc), ("bitrate", get(m, "QUALITY_HIGH"))])])?;
    let audio = baru(&get(m, "AudioBufferSource"), &[obj(&[("codec", ac), ("bitrate", 128000.into())])])?;
    call_hasil(&out, "addVideoTrack", &[video.clone()])?;
    call_hasil(&out, "addAudioTrack", &[audio.clone()])?;
    panggil(&out, "start", &[]).await?;

    // (gambar diam atau sink video, detik pertama)
    let mut atas = Vec::new();
    for l in &p.lapis {
        if get(&l.file, "type").as_string().is_some_and(|t| t.starts_with("image/")) {
            atas.push((janji(call_hasil(&js_sys::global(), "createImageBitmap", &[l.file.clone()])?).await?, JsValue::UNDEFINED, 0.0));
        } else {
            let input = baru(&get(m, "Input"), &[obj(&[("formats", get(m, "ALL_FORMATS")), ("source", baru(&get(m, "BlobSource"), &[l.file.clone()])?)])])?;
            let track = panggil(&input, "getPrimaryVideoTrack", &[]).await?;
            if !track.is_object() { return Err(galat("Video lapisan tidak punya gambar")); }
            let awal = angka(&panggil(&track, "getFirstTimestamp", &[]).await?);
            atas.push((JsValue::UNDEFINED, baru(&get(m, "CanvasSink"), &[track, obj(&[("poolSize", 1.into())])])?, awal));
        }
    }
    let besar = kanvas(w, h);
    let zx = call(&besar, "getContext", &["2d".into()]);
    let mut frame = 0usize;
    // (sink, detik akhir, zoom) klip sebelumnya
    let mut lama: Option<(JsValue, f64, usize)> = None;
    for (bi, (b, clip)) in p.bagian.iter().zip(&klip).enumerate() {
        let gen = if clip.foto { JsValue::UNDEFINED } else {
        let sink = baru(&get(m, "CanvasSink"), &[clip.track.clone(), obj(&[("width", w.into()), ("height", h.into()), ("fit", "contain".into()), ("poolSize", 2.into())])])?;
        let waktu: Array = (0..clip.n).map(|i| JsValue::from(clip.awal + clip.mulai + i as f64 * b.laju / fps)).collect();
        call_hasil(&sink, "canvasesAtTimestamps", &[waktu.into()])? };
        for i in 0..clip.n {
            if batal.get() { let _ = panggil(&out, "cancel", &[]).await; return Err(galat("dibatalkan")); }
            if clip.foto {
                let k = (w / clip.w).min(h / clip.h);
                kotak_hitam(&bx, 0.0, w, h);
                gambar(&bx, &clip.track, (w - clip.w * k) / 2.0, (h - clip.h * k) / 2.0, clip.w * k, clip.h * k);
            } else {
                let hasil = panggil(&gen, "next", &[]).await?;
                let isi = get(&get(&hasil, "value"), "canvas");
                if isi.is_object() { gambar(&bx, &isi, 0.0, 0.0, w, h); }
            }
            perbesar_putar(&zx, &bersih, w, h, zoom_di(&b.kunci, b.dasar, clip.mulai + i as f64 * b.laju / fps), &b.file);
            if let Some((sink, akhir, j)) = &lama {
                let lewat = i as f64 / fps;
                if b.masuk == "halus" && lewat < p.durasi {
                    let isi = get(&panggil(sink, "getCanvas", &[(akhir + lewat).into()]).await?, "canvas");
                    let a = &p.bagian[*j];
                    if isi.is_object() { perbesar_putar(&lx, &isi, w, h, zoom_di(&a.kunci, a.dasar, klip[*j].mulai + klip[*j].n as f64 * a.laju / fps), &a.file); }
                }
            }
            let global_t = frame as f64 / fps;
            for (l, (pic, sink, awal)) in p.lapis.iter().zip(&atas) {
                let lewat = global_t - l.di;
                if lewat < 0.0 || lewat >= l.selesai - l.mulai { continue; }
                let src = if pic.is_object() { pic.clone() } else { get(&panggil(sink, "getCanvas", &[(awal + l.mulai + lewat).into()]).await?, "canvas") };
                if src.is_object() { crate::overlay::lukis(&zx, &src, &l.file, w, h, crate::overlay::posisi(&l.file, lewat + l.mulai).unwrap_or((l.x, l.y, l.skala)), (lewat, l.selesai - l.mulai)); }
            }
            hentak(&zx, &besar, w, h, global_t, &p.beat, p.kilat);
            lukis(&x, &besar, &lalu, w, h, &Adegan { masuk: &b.masuk, keluar: &b.keluar, ada_lalu: bi > 0, t: i as f64 / fps, len: clip.n as f64 / fps,
                global: global_t, total, langkah: 1.0 / fps, durasi: p.durasi, bingkai: p.bingkai, teks: &p.teks });
            panggil(&video, "add", &[global_t.into(), (1.0 / fps).into()]).await?;
            // suara ditambahkan per detik, sejalan dengan gambar
            if frame % fps as usize == 0 {
                let a = (global_t * RATE).round() as usize;
                let z = ((global_t + 1.0) * RATE).round().min(panjang as f64) as usize;
                if z > a {
                    let buf = baru(&global("AudioBuffer"), &[obj(&[("numberOfChannels", 2.into()), ("length", ((z - a) as u32).into()), ("sampleRate", RATE.into())])])?;
                    for ch in 0..2 { call(&buf, "copyToChannel", &[Float32Array::from(&mix[ch][a..z]).into(), (ch as u32).into()]); }
                    panggil(&audio, "add", &[buf]).await?;
                }
                say(&format!("Membuat video {}%", frame * 100 / jumlah));
            }
            frame += 1;
        }
        gambar(&lx, &besar, 0.0, 0.0, w, h);
        lama = if clip.foto { None } else {
            let sink = baru(&get(m, "CanvasSink"), &[clip.track.clone(), obj(&[("width", w.into()), ("height", h.into()), ("fit", "contain".into()), ("poolSize", 1.into())])])?;
            Some((sink, clip.awal + clip.mulai + clip.n as f64 * b.laju / fps, bi))
        };
    }
    panggil(&out, "finalize", &[]).await?;
    let isi = Array::of1(&get(&target, "buffer"));
    baru(&global("Blob"), &[isi.into(), obj(&[("type", "video/mp4".into())])])
}
