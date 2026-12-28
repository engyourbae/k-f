//! Canvas scanner, OCR, ambil halaman PDF, dan pembuat QR
use crate::{dom::*, halaman::pilih_halaman, pindai};
use js_sys::{Array, Function, Promise, Reflect, Uint8Array, Uint8ClampedArray};
use wasm_bindgen::{prelude::*, JsCast};

pub(crate) fn baru(kelas: &str, a: &[JsValue]) -> Result<JsValue, JsValue> {
    Reflect::construct(&global(kelas).unchecked_into::<Function>(), &a.iter().collect::<Array>())
}
fn kanvas(w: f64, h: f64) -> JsValue { el("canvas", &[("width", w.round().into()), ("height", h.round().into())], &[]) }
fn konteks(c: &JsValue) -> JsValue { call(c, "getContext", &["2d".into(), obj(&[("willReadFrequently", true.into())])]) }
fn ukur(c: &JsValue) -> (usize, usize) {
    let n = |k: &str| get(c, k).as_f64().unwrap_or(0.0) as usize;
    (n("width"), n("height"))
}
fn piksel(c: &JsValue) -> Vec<u8> {
    let (w, h) = ukur(c);
    let data = get(&call(&konteks(c), "getImageData", &[0.into(), 0.into(), (w as u32).into(), (h as u32).into()]), "data");
    data.unchecked_into::<Uint8ClampedArray>().to_vec()
}
fn tempel(px: &[u8], w: u32, h: u32) -> Result<JsValue, JsValue> {
    let c = kanvas(w as f64, h as f64);
    let gambar = baru("ImageData", &[Uint8ClampedArray::from(px).into(), w.into(), h.into()])?;
    call(&konteks(&c), "putImageData", &[gambar, 0.into(), 0.into()]);
    Ok(c)
}
fn kecilkan(sumber: &JsValue, w: f64, h: f64) -> JsValue {
    let c = kanvas(w, h);
    call(&konteks(&c), "drawImage", &[sumber.clone(), 0.into(), 0.into(), get(&c, "width"), get(&c, "height")]);
    c
}
fn datar(pts: &Array) -> Vec<f64> { pts.iter().flat_map(|p| Array::from(&p).iter().map(|v| v.as_f64().unwrap_or(0.0)).collect::<Vec<_>>()).collect() }

#[wasm_bindgen]
pub fn sudut_foto(sumber: JsValue, sw: f64, sh: f64) -> Array {
    let k = 160.0 / sw.max(sh);
    let c = kecilkan(&sumber, sw * k, sh * k);
    let (w, h) = ukur(&c);
    let p = pindai::sudut(&piksel(&c), w, h);
    let titik: Vec<(f64, f64)> = if p.is_empty() {
        [(0.05, 0.05), (0.95, 0.05), (0.95, 0.95), (0.05, 0.95)].iter().map(|&(a, b)| (a * sw, b * sh)).collect()
    } else {
        p.chunks(2).map(|q| (q[0] / k, q[1] / k)).collect()
    };
    titik.into_iter().map(|(x, y)| Array::of2(&x.into(), &y.into())).collect()
}

#[wasm_bindgen]
pub fn warp_foto(src: JsValue, pts: Array) -> Result<JsValue, JsValue> {
    let p = datar(&pts);
    let ukuran = pindai::ukuran_lurus(&p);
    let (sw, sh) = ukur(&src);
    let (w, h) = (ukuran[0], ukuran[1]);
    tempel(&pindai::luruskan(&piksel(&src), sw, sh, &p, w as usize, h as usize), w, h)
}

#[wasm_bindgen]
pub fn terangkan_foto(page: JsValue, mode: &str) -> Result<JsValue, JsValue> {
    let (w, h) = ukur(&page);
    let kecil = kecilkan(&page, 24.0, (24.0 * h as f64 / w as f64).max(1.0));
    let belakang = kanvas(w as f64, h as f64);
    let x = konteks(&belakang);
    set(&x, "imageSmoothingQuality", "high");
    call(&x, "drawImage", &[kecil, 0.into(), 0.into(), (w as u32).into(), (h as u32).into()]);
    tempel(&pindai::terangkan(&piksel(&page), &piksel(&belakang), w, mode), w as u32, h as u32)
}

/// Panggil fungsi JavaScript dan tunggu hasilnya, error diteruskan
pub(crate) async fn janji(o: &JsValue, m: &str, a: &[JsValue]) -> Result<JsValue, JsValue> {
    tunggu(Promise::resolve(&call_hasil(o, m, a)?).into()).await
}
async fn pustaka(impor: &Function, nama: &str) -> Result<JsValue, JsValue> {
    tunggu(impor.call1(&JsValue::NULL, &nama.into())?).await
}
fn hasil(nama: &str, blob: JsValue) -> JsValue { Array::of1(&obj(&[("name", nama.into()), ("blob", blob)])).into() }
fn blob(isi: JsValue, jenis: &str) -> Result<JsValue, JsValue> { baru("Blob", &[Array::of1(&isi).into(), obj(&[("type", jenis.into())])]) }
fn salah(pesan: &str) -> JsValue { js_sys::Error::new(pesan).into() }
async fn isi_file(files: &Array) -> Result<JsValue, JsValue> { janji(&files.get(0), "arrayBuffer", &[]).await }

#[wasm_bindgen]
pub async fn jalankan_ocr(files: Array, lapor: Function, impor: Function) -> Result<JsValue, JsValue> {
    let t = get(&pustaka(&impor, "tesseract.js@5.1.1").await?, "default");
    let logger = cb(move |m| {
        let p = get(&m, "progress").as_f64().unwrap_or(0.0);
        let _ = lapor.call1(&JsValue::NULL, &format!("{}%", (p * 100.0).round()).into());
    });
    let pekerja = janji(&t, "createWorker", &["ind+eng".into(), 1.into(), obj(&[("logger", logger)])]).await?;
    let baca = janji(&pekerja, "recognize", &[files.get(0)]).await;
    let _ = janji(&pekerja, "terminate", &[]).await;
    let teks = get(&get(&baca?, "data"), "text");
    Ok(hasil("teks.txt", blob(teks, "text/plain")?))
}

#[wasm_bindgen]
pub async fn ambil_halaman(files: Array, rentang: String, impor: Function) -> Result<JsValue, JsValue> {
    let pdf = get(&pustaka(&impor, "pdf-lib@1.17.1").await?, "PDFDocument");
    let src = janji(&pdf, "load", &[isi_file(&files).await?]).await?;
    let doc = janji(&pdf, "create", &[]).await?;
    let jumlah = call(&src, "getPageCount", &[]).as_f64().unwrap_or(0.0) as u32;
    let pages = pilih_halaman(&rentang, jumlah);
    if pages.is_empty() { return Err(salah(&format!("halaman tidak valid, PDF ini punya {jumlah} halaman"))); }
    let pages: Array = pages.into_iter().map(JsValue::from).collect();
    let salinan = janji(&doc, "copyPages", &[src, pages.into()]).await?;
    for p in Array::from(&salinan).iter() { call(&doc, "addPage", &[p]); }
    let bytes: Uint8Array = janji(&doc, "save", &[]).await?.unchecked_into();
    Ok(hasil("halaman.pdf", blob(bytes.into(), "application/pdf")?))
}

#[wasm_bindgen]
pub async fn buat_qr(teks: String, impor: Function) -> Result<JsValue, JsValue> {
    if teks.trim().is_empty() { return Err(salah("teks masih kosong")); }
    let q = pustaka(&impor, "qrcode@1.5.4").await?;
    let utama = get(&q, "default");
    let q = if utama.is_truthy() { utama } else { q };
    let opsi = obj(&[("width", 800.into()), ("margin", 2.into())]);
    let url = janji(&q, "toDataURL", &[teks.into(), opsi]).await?;
    let jawab = janji(&js_sys::global(), "fetch", &[url]).await?;
    Ok(hasil("qr.png", janji(&jawab, "blob", &[]).await?))
}
