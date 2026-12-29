//! Kompres foto, MP3, dan Zip untuk menu Alat (gabung video tetap di js/alat-media.js)
use crate::dom::*;
use crate::latar::{gambar, kanvas};
use js_sys::{Array, Error, Float32Array, Function, Int16Array, Object, Promise, Reflect, Uint8Array};
use wasm_bindgen::{prelude::*, JsCast};

const RATE: u32 = 44100;
const LAME: &str = "https://cdn.jsdelivr.net/npm/@breezystack/lamejs@1.2.7/+esm";
const FFLATE: &str = "https://cdn.jsdelivr.net/npm/fflate@0.8.2/+esm";

fn teks(o: &JsValue, k: &str) -> String { get(o, k).as_string().unwrap_or_default() }
fn angka(o: &JsValue, k: &str) -> f64 { get(o, k).as_f64().unwrap_or(0.0) }
fn baru(kelas: &str, a: &[JsValue]) -> Result<JsValue, JsValue> {
    Reflect::construct(global(kelas).unchecked_ref::<Function>(), &a.iter().collect::<Array>())
}
async fn impor_modul(impor: &Function, url: &str) -> Result<JsValue, JsValue> { tunggu(impor.call1(&JsValue::NULL, &url.into())?).await }
fn hasil(nama: &str, blob: JsValue) -> JsValue { obj(&[("name", nama.into()), ("blob", blob)]) }
fn blob(isi: &Array, jenis: &str) -> Result<JsValue, JsValue> { baru("Blob", &[isi.into(), obj(&[("type", jenis.into())])]) }
async fn isi_file(f: &JsValue) -> Result<JsValue, JsValue> { tunggu(call_hasil(f, "arrayBuffer", &[])?).await }

async fn suara(f: &JsValue) -> Result<JsValue, JsValue> {
    let ctx = baru("OfflineAudioContext", &[2.into(), 1.into(), RATE.into()])?;
    let buf = isi_file(f).await?;
    tunggu(call_hasil(&ctx, "decodeAudioData", &[buf])?).await
}

/// Float -1..1 ke PCM 16 bit
fn pcm(data: &Float32Array, dari: u32, sampai: u32) -> Int16Array {
    let v: Vec<i16> = data.subarray(dari, sampai).to_vec().iter().map(|s| (s.clamp(-1.0, 1.0) * 32767.0) as i16).collect();
    Int16Array::from(v.as_slice())
}

#[wasm_bindgen]
pub async fn buat_mp3(files: Array, say: Function, name: Option<String>, impor: Function) -> Result<JsValue, JsValue> {
    let lib = impor_modul(&impor, LAME).await?;
    let enc = Reflect::construct(get(&lib, "Mp3Encoder").unchecked_ref::<Function>(), &Array::of3(&2.into(), &RATE.into(), &128.into()))?;
    let parts = Array::new();
    let tambah = |x: JsValue| { parts.push(&Uint8Array::new(&x)); };
    let total = files.length();
    for (n, f) in files.iter().enumerate() {
        let a = suara(&f).await.map_err(|_| JsValue::from(Error::new(&format!("{} tidak punya suara yang bisa dibaca", teks(&f, "name")))))?;
        let kanal = (angka(&a, "numberOfChannels") as u32).max(1);
        let ch = [0, 1u32].map(|c| call(&a, "getChannelData", &[c.min(kanal - 1).into()]).unchecked_into::<Float32Array>());
        let panjang = angka(&a, "length") as u32;
        let mut i = 0;
        while i < panjang {
            let j = (i + 1152).min(panjang);
            tambah(call_hasil(&enc, "encodeBuffer", &[pcm(&ch[0], i, j).into(), pcm(&ch[1], i, j).into()])?);
            if i % (1152 * 300) == 0 {
                let _ = say.call1(&JsValue::NULL, &format!("File {}/{total}: {}%", n + 1, (i as f64 / panjang as f64 * 100.0).round()).into());
                // beri napas supaya layar tidak macet
                let jeda = Promise::new(&mut |res, _| { call(&js_sys::global(), "setTimeout", &[res.into()]); });
                tunggu(jeda.into()).await?;
            }
            i = j;
        }
    }
    tambah(call_hasil(&enc, "flush", &[])?);
    // nama kosong = pakai nama file pertama
    let nama = name.unwrap_or_else(|| format!("{}.mp3", tanpa_ekstensi(&teks(&files.get(0), "name"))));
    Ok(Array::of1(&hasil(&nama, blob(&parts, "audio/mpeg")?)).into())
}

fn tanpa_ekstensi(n: &str) -> &str {
    match n.rsplit_once('.') { Some((a, b)) if !b.is_empty() => a, _ => n }
}

#[wasm_bindgen]
pub async fn kompres_foto(files: Array, say: Function, kb: JsValue) -> Result<JsValue, JsValue> {
    let out = Array::new();
    let kb = kb.as_f64().or_else(|| kb.as_string().and_then(|s| s.parse().ok())).filter(|v| *v > 0.0).unwrap_or(200.0);
    let limit = kb * 1024.0;
    for f in files.iter() {
        let nama = teks(&f, "name");
        let _ = say.call1(&JsValue::NULL, &format!("Mengompres {nama}").into());
        let pic = tunggu(call_hasil(&js_sys::global(), "createImageBitmap", &[f.clone()])?).await?;
        let (w, h) = (angka(&pic, "width"), angka(&pic, "height"));
        let (mut k, mut q) = ((2560.0 / w.max(h)).min(1.0), 0.9f64);
        let mut jadi = JsValue::NULL;
        for _ in 0..14 {
            let c = kanvas(w * k, h * k);
            let x = call(&c, "getContext", &["2d".into()]);
            let (cw, ch) = (angka(&c, "width"), angka(&c, "height"));
            set(&x, "fillStyle", "#fff");
            call(&x, "fillRect", &[0.into(), 0.into(), cw.into(), ch.into()]);
            gambar(&x, &pic, 0.0, 0.0, cw, ch);
            let p = Promise::new(&mut |res, _| { call(&c, "toBlob", &[res.into(), "image/jpeg".into(), q.into()]); });
            jadi = tunggu(p.into()).await?;
            if angka(&jadi, "size") <= limit { break; }
            if q > 0.6 { q -= 0.1 } else { k *= 0.85 }
        }
        call(&pic, "close", &[]);
        out.push(&hasil(&format!("{}-kecil.jpg", tanpa_ekstensi(&nama)), jadi));
    }
    Ok(out.into())
}

#[wasm_bindgen]
pub async fn buat_zip(files: Array, impor: Function) -> Result<JsValue, JsValue> {
    let lib = impor_modul(&impor, FFLATE).await?;
    let data: JsValue = Object::new().into();
    for (i, f) in files.iter().enumerate() {
        let asli = teks(&f, "name");
        let jenis = teks(&f, "type");
        let ext = asli.rsplit('.').next().unwrap_or("").to_lowercase();
        let folder = match jenis.split('/').next().unwrap_or("") {
            "image" => "foto", "video" => "video", "audio" => "musik",
            _ if matches!(ext.as_str(), "txt" | "md" | "pdf" | "doc" | "docx" | "xls" | "xlsx" | "ppt" | "pptx" | "csv") => "dokumen",
            _ => "lainnya",
        };
        let pilihan = get(&f, "folder").as_string();
        let folder = pilihan.as_deref().unwrap_or(folder);
        let asli = if folder.is_empty() { asli } else { format!("{folder}/{asli}") };
        let mut nama = asli.clone();
        let mut n = i + 1;
        while !get(&data, &nama).is_undefined() { nama = match asli.rsplit_once('/') { Some((d, b)) => format!("{d}/{n}-{b}"), None => format!("{n}-{asli}") }; n += 1; }
        set(&data, &nama, Uint8Array::new(&isi_file(&f).await?));
    }
    let zip = get(&lib, "zipSync").unchecked_into::<Function>().call2(&JsValue::NULL, &data, &obj(&[("level", 0.into())]))?;
    Ok(Array::of1(&hasil("kumpulan.zip", blob(&Array::of1(&zip), "application/zip")?)).into())
}
