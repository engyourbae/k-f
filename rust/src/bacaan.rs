//! Buka PDF, Word, dan PowerPoint lalu ubah menjadi Markdown
use crate::{dokumen::{docx_md, pptx_md}, dom::*, ekstra::{baru, janji}, markdown::{baris_markdown, ukuran_isi}};
use js_sys::{Array, Function, Object, Uint8Array};
use wasm_bindgen::{prelude::*, JsCast};

const CDN: &str = "https://cdn.jsdelivr.net/npm/";

async fn muat(impor: &Function, path: &str) -> Result<JsValue, JsValue> {
    tunggu(impor.call1(&JsValue::NULL, &format!("{CDN}{path}").into())?).await
}
fn angka(v: &JsValue) -> f64 { v.as_f64().unwrap_or(0.0) }
fn teks(o: &JsValue, k: &str) -> String { get(o, k).as_string().unwrap_or_default() }

struct Potongan { x: f64, akhir: f64, teks: String, size: f64, bold: bool }

#[wasm_bindgen]
pub async fn pdf_markdown(file: JsValue, impor: Function) -> Result<String, JsValue> {
    let p = muat(&impor, "pdfjs-dist@4.10.38/build/pdf.min.mjs").await?;
    set(&get(&p, "GlobalWorkerOptions"), "workerSrc", format!("{CDN}pdfjs-dist@4.10.38/build/pdf.worker.min.mjs"));
    let data = janji(&file, "arrayBuffer", &[]).await?;
    let tugas = call_hasil(&p, "getDocument", &[obj(&[("data", data), ("isEvalSupported", false.into())])])?;
    let pdf = tunggu(get(&tugas, "promise")).await?;
    let mut halaman: Vec<Vec<JsValue>> = Vec::new();
    for n in 1..=angka(&get(&pdf, "numPages")) as u32 {
        let page = janji(&pdf, "getPage", &[n.into()]).await?;
        janji(&page, "getOperatorList", &[]).await?;
        let isi = janji(&page, "getTextContent", &[]).await?;
        let mut baris: Vec<(f64, Vec<Potongan>)> = Vec::new();
        for t in Array::from(&get(&isi, "items")).iter() {
            let s = teks(&t, "str");
            if s.trim().is_empty() { continue; }
            let m = Array::from(&get(&t, "transform"));
            let (x, y) = (angka(&m.get(4)), angka(&m.get(5)));
            let size = Some(angka(&m.get(2)).hypot(angka(&m.get(3)))).filter(|v| *v > 0.0).unwrap_or(11.0);
            let font = call_hasil(&get(&page, "commonObjs"), "get", &[get(&t, "fontName")]).map(|f| teks(&f, "name").to_lowercase()).unwrap_or_default();
            let bold = ["bold", "black", "heavy"].iter().any(|k| font.contains(k));
            let potongan = Potongan { x, akhir: x + angka(&get(&t, "width")), teks: s, size, bold };
            match baris.iter_mut().find(|r| (r.0 - y).abs() < size * 0.4) {
                Some(r) => r.1.push(potongan),
                None => baris.push((y, vec![potongan])),
            }
        }
        baris.sort_by(|a, b| b.0.total_cmp(&a.0));
        halaman.push(baris.into_iter().map(|(_, mut runs)| {
            runs.sort_by(|a, b| a.x.total_cmp(&b.x));
            let mut akhir = None;
            let out: Array = runs.into_iter().map(|r| {
                let jarak = akhir.map_or(0.0, |a| r.x - a);
                akhir = Some(r.akhir);
                let awal = if jarak > r.size * 1.2 { "    " } else if jarak > r.size * 0.15 { " " } else { "" };
                obj(&[("text", format!("{awal}{}", r.teks).into()), ("size", r.size.into()), ("bold", r.bold.into())])
            }).collect();
            obj(&[("runs", out.into())])
        }).collect());
    }
    let body = ukuran_isi(halaman.iter().flatten().cloned().collect());
    Ok(halaman.into_iter()
        .map(|h| h.into_iter().map(|b| baris_markdown(b, body)).collect::<Vec<_>>().join("\n\n"))
        .filter(|h| !h.is_empty())
        .collect::<Vec<_>>().join("\n\n---\n\n"))
}

/// Isi Zip dokumen: daftar nama file dan pembaca XML
async fn buka(file: &JsValue, impor: &Function) -> Result<(Vec<String>, impl Fn(&str) -> JsValue), JsValue> {
    let f = muat(impor, "fflate@0.8.2/+esm").await?;
    let bytes = baru("Uint8Array", &[janji(file, "arrayBuffer", &[]).await?])?.unchecked_into::<Uint8Array>();
    let files = call_hasil(&f, "unzipSync", &[bytes.into()])?;
    let nama = Object::keys(files.unchecked_ref::<Object>()).iter().filter_map(|k| k.as_string()).collect();
    let xml = move |n: &str| {
        let data = get(&files, n);
        if data.is_undefined() { return JsValue::NULL; }
        let parser = baru("DOMParser", &[]).unwrap_or_default();
        call(&parser, "parseFromString", &[call(&f, "strFromU8", &[data]), "application/xml".into()])
    };
    Ok((nama, xml))
}

#[wasm_bindgen]
pub async fn docx_markdown(file: JsValue, impor: Function) -> Result<String, JsValue> {
    let (_, xml) = buka(&file, &impor).await?;
    Ok(docx_md(xml("word/document.xml"), xml("word/styles.xml")))
}

#[wasm_bindgen]
pub async fn pptx_markdown(file: JsValue, impor: Function) -> Result<String, JsValue> {
    let (nama, xml) = buka(&file, &impor).await?;
    let mut slide: Vec<(u32, String)> = nama.into_iter().filter_map(|n| {
        let no = n.strip_prefix("ppt/slides/slide")?.strip_suffix(".xml")?.parse().ok()?;
        Some((no, n))
    }).collect();
    slide.sort();
    Ok(pptx_md(slide.iter().map(|(_, n)| xml(n)).collect()))
}
