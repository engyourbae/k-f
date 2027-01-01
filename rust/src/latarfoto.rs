//! Latar Foto & Pas Foto: foto/SVG/PDF -> hapus latar -> warna bebas -> PNG/JPG/WEBP/SVG/PDF/ZIP
use crate::{dom::*, latar::{gambar, hapus_latar, kanvas, ukuran}};
use js_sys::{Array, Function, Uint8Array};
use std::{cell::RefCell, rc::Rc};
use wasm_bindgen::{prelude::*, JsCast};
use wasm_bindgen_futures::spawn_local;

const CDN: &str = "https://cdn.jsdelivr.net/npm/";
const HTML: &str = r##"<div class="atas"><b>Latar Foto</b><span class="lapor" aria-live="polite"></span>
<select class="fmt"><option value="png">PNG</option><option value="jpg">JPG</option><option value="webp">WEBP</option><option value="svg">SVG</option><option value="pdf">PDF</option><option value="zip">ZIP (semua)</option></select><button type="button" class="cc-ekspor" data-l="simpan">Ekspor</button></div>
<div class="lf-layar"><p>Pilih foto, SVG, atau PDF</p></div><div class="lf-daftar"></div>
<div class="lf-warna"><input type="color" class="warna" value="#d81f26" aria-label="Warna bebas"></div>
<div class="alat-edit"><label class="lf-tombol"><svg viewBox="0 0 24 24" width="20" height="20" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M12 5v14M5 12h14"/></svg><small>Foto/PDF</small><input type="file" class="f" accept="image/*,.svg,.pdf" multiple hidden></label>
<button type="button" data-l="hapus"><svg viewBox="0 0 24 24" width="20" height="20" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><path d="M4 20L15 9M15 4v2M20 9h-2M19 5l-1.5 1.5"/></svg><small>Hapus BG</small></button>
<button type="button" data-l="urung"><b><svg viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M9 7L4 12l5 5M4 12h11a5 5 0 010 10"/></svg></b><small>Undo</small></button>
<button type="button" data-l="ulang"><b><svg viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M15 7l5 5-5 5M20 12H9a5 5 0 000 10"/></svg></b><small>Redo</small></button>
<button type="button" data-l="buang"><svg viewBox="0 0 24 24" width="20" height="20" fill="none" stroke="currentColor" stroke-width="2"><path d="M4 7h16M9 7V4h6v3M6 7l1 13h10l1-13"/></svg><small>Hapus foto</small></button>
<button type="button" data-l="kosong"><svg viewBox="0 0 24 24" width="20" height="20" fill="none" stroke="currentColor" stroke-width="2"><path d="M4 7h16M9 7V4h6v3M6 7l1 13h10l1-13"/></svg><small>Hapus semua</small></button>
<button type="button" data-l="bening"><svg viewBox="0 0 24 24" width="20" height="20" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M4 4h16v16H4zM4 12h16M12 4v16"/></svg><small>Transparan</small></button>
<label class="lf-tombol"><svg viewBox="0 0 24 24" width="20" height="20" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M4 7h16M4 12h16M4 17h10"/></svg><small>Warna CSV</small><input type="file" class="csv" accept=".csv,.txt" hidden></label>
<label class="lf-tombol"><select class="rasio"><option value="0">Asli</option><option value="2x3">2×3</option><option value="3x4">3×4</option><option value="4x6">4×6</option></select><small>Pas foto</small></label>
<label class="lf-tombol"><input type="checkbox" class="lembar"><small>Lembar 4R</small></label></div>"##;

struct Snap { foto: Vec<(JsValue, String)>, pilih: usize, warna: String, rasio: String, lembar: bool }
struct St { riwayat: Vec<Snap>, di: usize, jeda: JsValue, akar: JsValue, foto: Vec<(JsValue, String)>, pilih: usize, warna: String, sibuk: bool }
type S = Rc<RefCell<St>>;

fn q(o: &JsValue, s: &str) -> JsValue { call(o, "querySelector", &[s.into()]) }
fn teks(o: &JsValue, k: &str) -> String { get(o, k).as_string().unwrap_or_default() }
fn lapor(s: &S, t: &str) { let n = q(&s.borrow().akar, ".lapor"); set(&n, "textContent", t); }
async fn impor(u: String) -> Result<JsValue, JsValue> { tunggu(call(&js_sys::global(), "kImpor", &[u.into()])).await }

/// Hasil akhir: latar warna, potong sesuai ukuran pas foto, atau disusun di kertas 4R (300 dpi)
fn rakit(st: &St, i: usize) -> JsValue {
    let src = &st.foto[i].0;
    let (w, h) = ukuran(src);
    let rasio = teks(&q(&st.akar, ".rasio"), "value");
    let cm = rasio.split_once('x').and_then(|(a, b)| Some((a.parse::<f64>().ok()?, b.parse::<f64>().ok()?)));
    let (cw, ch) = cm.map_or((w, h), |(a, b)| ((a * 118.11).round(), (b * 118.11).round()));
    let c = kanvas(cw, ch);
    let x = call(&c, "getContext", &["2d".into()]);
    if !st.warna.is_empty() { set(&x, "fillStyle", st.warna.as_str()); call(&x, "fillRect", &[0.into(), 0.into(), cw.into(), ch.into()]); }
    let k = if cm.is_some() { (cw / w).max(ch / h) } else { 1.0 };
    gambar(&x, src, (cw - w * k) / 2.0, (ch - h * k) / 2.0, w * k, h * k);
    if cm.is_none() || !get(&q(&st.akar, ".lembar"), "checked").is_truthy() { return c; }
    let kertas = kanvas(1200.0, 1800.0);
    let y = call(&kertas, "getContext", &["2d".into()]);
    set(&y, "fillStyle", "#fff");
    call(&y, "fillRect", &[0.into(), 0.into(), 1200.into(), 1800.into()]);
    let sela = 12.0;
    let (kol, bar) = (((1200.0 + sela) / (cw + sela)).floor(), ((1800.0 + sela) / (ch + sela)).floor());
    let (l, t) = ((1200.0 - kol * (cw + sela) + sela) / 2.0, (1800.0 - bar * (ch + sela) + sela) / 2.0);
    for n in 0..(kol * bar) as usize {
        let n = n as f64;
        gambar(&y, &c, l + (n % kol) * (cw + sela), t + (n / kol).floor() * (ch + sela), cw, ch);
    }
    kertas
}

fn potret(st: &St) -> Snap {
    Snap { foto: st.foto.clone(), pilih: st.pilih, warna: st.warna.clone(), rasio: teks(&q(&st.akar, ".rasio"), "value"), lembar: get(&q(&st.akar, ".lembar"), "checked").is_truthy() }
}
/// Rekam setelah berhenti berubah 0,4 detik (geser warna tidak jadi ratusan langkah)
fn catat(s: &S) {
    let x = s.clone();
    let lama = s.borrow().jeda.clone();
    call(&js_sys::global(), "clearTimeout", &[lama]);
    let id = call(&js_sys::global(), "setTimeout", &[cb(move |_| {
        let Ok(mut st) = x.try_borrow_mut() else { return };
        let baru = potret(&st);
        let sama = st.riwayat.get(st.di).is_some_and(|a| a.warna == baru.warna && a.rasio == baru.rasio && a.lembar == baru.lembar && a.foto.len() == baru.foto.len() && a.foto.iter().zip(&baru.foto).all(|(p, q)| p.0 == q.0));
        if sama { return; }
        if !st.riwayat.is_empty() { let n = st.di + 1; st.riwayat.truncate(n); }
        st.riwayat.push(baru);
        if st.riwayat.len() > 30 { st.riwayat.remove(0); }
        st.di = st.riwayat.len() - 1;
    }), 400.into()]);
    s.borrow_mut().jeda = id;
}
fn jelajah(s: &S, maju: bool) {
    let mut st = s.borrow_mut();
    if st.sibuk || st.riwayat.is_empty() { return; }
    let di = if maju { (st.di + 1).min(st.riwayat.len() - 1) } else { st.di.saturating_sub(1) };
    st.di = di;
    let a = &st.riwayat[di];
    let (foto, pilih, warna, rasio, lembar) = (a.foto.clone(), a.pilih, a.warna.clone(), a.rasio.clone(), a.lembar);
    st.pilih = pilih.min(foto.len().saturating_sub(1));
    st.foto = foto;
    st.warna = warna;
    set(&q(&st.akar, ".rasio"), "value", rasio.as_str());
    set(&q(&st.akar, ".lembar"), "checked", lembar);
    if st.foto.is_empty() { set(&q(&st.akar, ".lf-layar"), "innerHTML", "<p>Pilih foto, SVG, atau PDF</p>"); }
}

fn segarkan(s: &S) {
    catat(s);
    let st = s.borrow();
    let layar = q(&st.akar, ".lf-layar");
    let daftar = q(&st.akar, ".lf-daftar");
    set(&daftar, "innerHTML", "");
    if st.foto.is_empty() { return; }
    set(&layar, "innerHTML", "");
    call(&layar, "append", &[rakit(&st, st.pilih)]);
    for i in 0..st.foto.len() {
        let b = el("button", &[("type", "button".into()), ("textContent", (i + 1).to_string().into()), ("className", if i == st.pilih { "on" } else { "" }.into())], &[]);
        set(&get(&b, "dataset"), "i", i.to_string().as_str());
        call(&daftar, "append", &[b]);
    }
}

async fn bitmap(blob: &JsValue) -> Result<JsValue, JsValue> {
    // lewat <img> supaya SVG juga terbaca
    let alamat = call(&global("URL"), "createObjectURL", &[blob.clone()]);
    let img = el("img", &[("src", alamat.clone())], &[]);
    let hasil = tunggu(call(&img, "decode", &[])).await;
    call(&global("URL"), "revokeObjectURL", &[alamat]);
    hasil?;
    let (w, h) = (get(&img, "naturalWidth").as_f64().unwrap_or(0.0).max(1.0), get(&img, "naturalHeight").as_f64().unwrap_or(0.0).max(1.0));
    let k = (2400.0 / w.max(h)).min(1.0);
    let c = kanvas((w * k).round(), (h * k).round());
    gambar(&call(&c, "getContext", &["2d".into()]), &img, 0.0, 0.0, (w * k).round(), (h * k).round());
    Ok(c)
}

async fn muat(s: S, file: JsValue) -> Result<(), JsValue> {
    let nama = teks(&file, "name");
    let dasar = nama.rsplit_once('.').map_or(nama.clone(), |a| a.0.to_string());
    if !nama.to_lowercase().ends_with(".pdf") {
        let c = bitmap(&file).await?;
        s.borrow_mut().foto.push((c, dasar));
        return Ok(());
    }
    let lib = impor(format!("{CDN}pdfjs-dist@4.10.38/build/pdf.min.mjs")).await?;
    set(&get(&lib, "GlobalWorkerOptions"), "workerSrc", format!("{CDN}pdfjs-dist@4.10.38/build/pdf.worker.min.mjs"));
    let data = Uint8Array::new(&tunggu(call(&file, "arrayBuffer", &[])).await?);
    let pdf = tunggu(get(&call(&lib, "getDocument", &[obj(&[("data", data.into())])]), "promise")).await?;
    for n in 1..=get(&pdf, "numPages").as_f64().unwrap_or(0.0) as u32 {
        let hal = tunggu(call(&pdf, "getPage", &[n.into()])).await?;
        let vp = call(&hal, "getViewport", &[obj(&[("scale", 2.into())])]);
        let c = kanvas(get(&vp, "width").as_f64().unwrap_or(1.0), get(&vp, "height").as_f64().unwrap_or(1.0));
        let x = call(&c, "getContext", &["2d".into()]);
        tunggu(get(&call(&hal, "render", &[obj(&[("canvasContext", x), ("viewport", vp)])]), "promise")).await?;
        s.borrow_mut().foto.push((c, format!("{dasar}-hal{n}")));
    }
    Ok(())
}

async fn blob_kanvas(c: &JsValue, mime: &str) -> Result<JsValue, JsValue> {
    let (c, mime) = (c.clone(), mime.to_string());
    let p = js_sys::Promise::new(&mut |ok, _| { call(&c, "toBlob", &[ok.into(), mime.as_str().into(), 0.95.into()]); });
    wasm_bindgen_futures::JsFuture::from(p).await
}
async fn byte(blob: &JsValue) -> Result<Vec<u8>, JsValue> { Ok(Uint8Array::new(&tunggu(call(blob, "arrayBuffer", &[])).await?).to_vec()) }
fn jadi_blob(b: &[u8], mime: &str) -> Result<JsValue, JsValue> {
    let a = Array::of1(&Uint8Array::from(b));
    let o = web_sys_blob(&a, mime)?;
    Ok(o)
}
fn web_sys_blob(a: &Array, mime: &str) -> Result<JsValue, JsValue> {
    let f: Function = global("Blob").unchecked_into();
    js_sys::Reflect::construct(&f, &Array::of2(a, &obj(&[("type", mime.into())])))
}

/// JPG tidak punya transparansi, jadi diberi alas putih
fn alas_putih(c: &JsValue) -> JsValue {
    let (w, h) = ukuran(c);
    let d = kanvas(w, h);
    let x = call(&d, "getContext", &["2d".into()]);
    set(&x, "fillStyle", "#fff");
    call(&x, "fillRect", &[0.into(), 0.into(), w.into(), h.into()]);
    gambar(&x, c, 0.0, 0.0, w, h);
    d
}

async fn berkas(c: &JsValue, fmt: &str) -> Result<JsValue, JsValue> {
    let (w, h) = ukuran(c);
    let url = |c: &JsValue| call(c, "toDataURL", &["image/png".into()]).as_string().unwrap_or_default();
    match fmt {
        "jpg" => blob_kanvas(&alas_putih(c), "image/jpeg").await,
        "webp" => blob_kanvas(c, "image/webp").await,
        "svg" => jadi_blob(format!(r#"<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}"><image width="{w}" height="{h}" href="{}"/></svg>"#, url(c)).as_bytes(), "image/svg+xml"),
        "pdf" => {
            let lib = impor(format!("{CDN}pdf-lib@1.17.1/+esm")).await?;
            let doc = tunggu(call(&get(&lib, "PDFDocument"), "create", &[])).await?;
            let img = tunggu(call(&doc, "embedPng", &[url(c).into()])).await?;
            // 300 dpi agar ukuran cetak pas foto tepat
            let (pw, ph) = (w * 0.24, h * 0.24);
            let hal = call(&doc, "addPage", &[Array::of2(&pw.into(), &ph.into()).into()]);
            call(&hal, "drawImage", &[img, obj(&[("x", 0.into()), ("y", 0.into()), ("width", pw.into()), ("height", ph.into())])]);
            let b = Uint8Array::new(&tunggu(call(&doc, "save", &[])).await?).to_vec();
            jadi_blob(&b, "application/pdf")
        }
        _ => blob_kanvas(c, "image/png").await,
    }
}

fn crc(d: &[u8]) -> u32 {
    !d.iter().fold(!0u32, |mut c, b| { c ^= *b as u32; for _ in 0..8 { c = (c >> 1) ^ (0xEDB88320 & 0u32.wrapping_sub(c & 1)); } c })
}
/// ZIP tanpa kompresi (gambar sudah terkompres)
fn zip(isi: &[(String, Vec<u8>)]) -> Vec<u8> {
    let (mut z, mut pusat) = (Vec::new(), Vec::new());
    let p16 = |v: &mut Vec<u8>, n: usize| v.extend((n as u16).to_le_bytes());
    let p32 = |v: &mut Vec<u8>, n: usize| v.extend((n as u32).to_le_bytes());
    for (nama, d) in isi {
        let (awal, c) = (z.len(), crc(d) as usize);
        p32(&mut z, 0x04034b50); for n in [20, 0x800, 0, 0, 0x21] { p16(&mut z, n); }
        for n in [c, d.len(), d.len()] { p32(&mut z, n); }
        p16(&mut z, nama.len()); p16(&mut z, 0); z.extend(nama.as_bytes()); z.extend(d);
        p32(&mut pusat, 0x02014b50); for n in [20, 20, 0x800, 0, 0, 0x21] { p16(&mut pusat, n); }
        for n in [c, d.len(), d.len()] { p32(&mut pusat, n); }
        for n in [nama.len(), 0, 0, 0, 0] { p16(&mut pusat, n); }
        p32(&mut pusat, 0); p32(&mut pusat, awal); pusat.extend(nama.as_bytes());
    }
    let (mulai, pj) = (z.len(), pusat.len());
    z.extend(pusat);
    p32(&mut z, 0x06054b50); for n in [0, 0, isi.len(), isi.len()] { p16(&mut z, n); }
    p32(&mut z, pj); p32(&mut z, mulai); p16(&mut z, 0);
    z
}

fn unduh(blob: &JsValue, nama: &str) {
    let alamat = call(&global("URL"), "createObjectURL", &[blob.clone()]);
    let a = el("a", &[("href", alamat), ("download", nama.into())], &[]);
    call(&a, "click", &[]);
}

async fn simpan(s: S) -> Result<(), JsValue> {
    let (fmt, n, i) = { let st = s.borrow(); (teks(&q(&st.akar, ".fmt"), "value"), st.foto.len(), st.pilih) };
    if n == 0 { return Ok(()); }
    if fmt != "zip" {
        let (c, nama) = { let st = s.borrow(); (rakit(&st, i), st.foto[i].1.clone()) };
        unduh(&berkas(&c, &fmt).await?, &format!("{nama}.{fmt}"));
        return Ok(());
    }
    let mut isi = Vec::new();
    for i in 0..n {
        let (c, nama) = { let st = s.borrow(); (rakit(&st, i), st.foto[i].1.clone()) };
        for f in ["png", "jpg", "pdf"] { isi.push((format!("{}-{nama}.{f}", i + 1), byte(&berkas(&c, f).await?).await?)); }
    }
    unduh(&jadi_blob(&zip(&isi), "application/zip")?, "latar-foto.zip");
    Ok(())
}

async fn buang_latar(s: S) -> Result<(), JsValue> {
    let (c, i) = { let st = s.borrow(); match st.foto.get(st.pilih) { Some(f) => (f.0.clone(), st.pilih), None => return Ok(()) } };
    let x = s.clone();
    let kata: Function = cb(move |t| lapor(&x, &t.as_string().unwrap_or_default())).unchecked_into();
    let mode = if get(&q(&global("document"), "#engine"), "value").is_truthy() { teks(&q(&global("document"), "#engine"), "value") } else { "person".into() };
    let file = blob_kanvas(&c, "image/png").await?;
    let hasil = hapus_latar(file, mode, kata).await?;
    let baru = bitmap(&hasil).await?;
    s.borrow_mut().foto[i].0 = baru;
    Ok(())
}

/// Jalankan tugas berat satu per satu
fn tugas(s: &S, f: impl std::future::Future<Output = Result<(), JsValue>> + 'static) {
    if std::mem::replace(&mut s.borrow_mut().sibuk, true) { return; }
    lapor(s, "Memproses…");
    let s = s.clone();
    spawn_local(async move {
        let r = f.await;
        s.borrow_mut().sibuk = false;
        lapor(&s, if r.is_ok() { "" } else { "Gagal. Cek internet atau file." });
        segarkan(&s);
    });
}

#[wasm_bindgen]
pub fn latar_warna(card: JsValue) {
    crate::roda::pasang();
    let akar = el("div", &[("className", "latarfoto".into()), ("innerHTML", HTML.into())], &[]);
    let s: S = Rc::new(RefCell::new(St { riwayat: Vec::new(), di: 0, jeda: JsValue::UNDEFINED, akar: akar.clone(), foto: Vec::new(), pilih: 0, warna: "#d81f26".into(), sibuk: false }));
    let rak = q(&akar, ".lf-warna");
    for w in ["#d81f26", "#0b5cad", "#ffffff", "#000000", "#2e9e5b", "#ffd21f"] { tambah_warna(&rak, w); }
    let x = s.clone();
    set(&akar, "onclick", cb(move |e| {
        let b = call(&get(&e, "target"), "closest", &["button".into()]);
        if !b.is_object() { return; }
        let d = get(&b, "dataset");
        if let Ok(i) = teks(&d, "i").parse() { x.borrow_mut().pilih = i; }
        if let Some(w) = get(&d, "w").as_string() { x.borrow_mut().warna = w; }
        match teks(&d, "l").as_str() {
            "simpan" => return tugas(&x, simpan(x.clone())),
            "hapus" => return tugas(&x, buang_latar(x.clone())),
            "urung" => jelajah(&x, false),
            "ulang" => jelajah(&x, true),
            "bening" => x.borrow_mut().warna.clear(),
            "buang" | "kosong" => {
                let mut st = x.borrow_mut();
                if st.sibuk || st.foto.is_empty() { return; }
                if teks(&d, "l") == "kosong" { st.foto.clear(); } else { let i = st.pilih; st.foto.remove(i); }
                st.pilih = st.pilih.min(st.foto.len().saturating_sub(1));
                if st.foto.is_empty() { set(&q(&st.akar, ".lf-layar"), "innerHTML", "<p>Pilih foto, SVG, atau PDF</p>"); }
            }
            _ => {}
        }
        segarkan(&x);
    }));
    let x = s.clone();
    set(&akar, "oninput", cb(move |e| {
        let t = get(&e, "target");
        if teks(&t, "className") == "warna" { x.borrow_mut().warna = teks(&t, "value"); segarkan(&x); }
    }));
    let x = s.clone();
    set(&akar, "onchange", cb(move |e| {
        let t = get(&e, "target");
        let kelas = teks(&t, "className");
        if kelas == "rasio" || kelas == "lembar" { return segarkan(&x); }
        if kelas != "f" && kelas != "csv" { return; }
        let files: Vec<JsValue> = Array::from(&get(&t, "files")).iter().collect();
        set(&t, "value", "");
        let y = x.clone();
        tugas(&x, async move {
            for f in files {
                if kelas == "f" { muat(y.clone(), f).await?; continue; }
                // ambil semua kode #RRGGBB dari CSV
                let isi = tunggu(call(&f, "text", &[])).await?.as_string().unwrap_or_default();
                let rak = q(&y.borrow().akar, ".lf-warna");
                for bagian in isi.split('#').skip(1) {
                    let hex: String = bagian.chars().take_while(|c| c.is_ascii_hexdigit()).collect();
                    if hex.len() == 6 { tambah_warna(&rak, &format!("#{hex}")); }
                }
            }
            Ok(())
        });
    }));
    call(&card, "append", &[akar]);
    catat(&s);
}

fn tambah_warna(rak: &JsValue, w: &str) {
    let b = el("button", &[("type", "button".into()), ("title", w.into())], &[]);
    set(&get(&b, "style"), "background", w);
    set(&get(&b, "dataset"), "w", w);
    call(rak, "append", &[b]);
}
