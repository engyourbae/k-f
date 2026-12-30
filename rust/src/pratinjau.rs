//! Pratinjau file sebelum diunduh
use crate::{dom::*, ekstra::{baru, janji}, popup::icon};
use js_sys::{Array, Function, Uint8Array};
use wasm_bindgen::{prelude::*, JsCast};

const CDN: &str = "https://cdn.jsdelivr.net/npm/";

fn tebal(mut s: &str) -> String {
    let mut out = String::new();
    while let Some(a) = s.find("**") {
        let sisa = &s[a + 2..];
        // isi minimal satu huruf
        let Some(b) = sisa.char_indices().skip(1).find(|&(i, _)| sisa[i..].starts_with("**")).map(|x| x.0) else { break };
        out.push_str(&s[..a]);
        out.push_str(&format!("<b>{}</b>", &sisa[..b]));
        s = &sisa[b + 2..];
    }
    out + s
}

/// Tampilan rapi untuk markdown: judul, tebal, daftar, dan tabel
#[wasm_bindgen]
pub fn md_html(teks: &str) -> String {
    let aman = teks.replace('&', "&amp;").replace('<', "&lt;");
    aman.split('\n').map(|asli| {
        let l = tebal(asli);
        let n = l.len() - l.trim_start_matches('#').len();
        if (1..=6).contains(&n) && l[n..].starts_with(' ') { return format!("<h{n}>{}</h{n}>", &l[n + 1..]); }
        let garis = l.len() > 2 && l.starts_with('|') && l.ends_with('|') && l[1..l.len() - 1].split('|').all(|c| {
            let c = c.strip_prefix(' ').unwrap_or(c);
            let c = c.strip_suffix(' ').unwrap_or(c);
            !c.is_empty() && c.chars().all(|x| x == '-')
        });
        if garis { return String::new(); }
        if l.starts_with('|') {
            let mut isi = l.chars();
            isi.next();
            isi.next_back();
            let sel: String = isi.as_str().split(" | ").map(|c| format!("<td>{c}</td>")).collect();
            return format!("<table width=\"100%\" style=\"border-collapse:collapse;table-layout:fixed\"><tr>{sel}</tr></table>");
        }
        if let Some(r) = l.strip_prefix("- ").or_else(|| l.strip_prefix("1. ")) { return format!("<div style=\"margin-left:1em\">• {r}</div>"); }
        if l.is_empty() { l } else { format!("<p>{l}</p>") }
    }).collect()
}

fn bingkai(html: &str) -> JsValue {
    let isi = format!("<style>body{{font-family:sans-serif;background:#fff}}img{{max-width:100%}}td{{border:1px solid #999;padding:3px}}</style>{html}");
    el("iframe", &[("sandbox", "".into()), ("srcdoc", isi.into())], &[])
}
fn pre(teks: JsValue) -> JsValue { el("pre", &[("textContent", teks)], &[]) }

async fn isi(blob: &JsValue, ext: &str, url: &JsValue, impor: &Function) -> Result<Vec<JsValue>, JsValue> {
    let muat = |u: String| tunggu(impor.call1(&JsValue::NULL, &u.into()).unwrap_or_default());
    let media = |t: &str| el(t, &[("src", url.clone()), ("controls", true.into()), ("controlsList", "nodownload noplaybackrate noremoteplayback".into()), ("disablePictureInPicture", true.into())], &[]);
    let buffer = || janji(blob, "arrayBuffer", &[]);
    Ok(match ext {
        "mp3" | "wav" | "m4a" | "ogg" => vec![media("audio")],
        "mp4" | "webm" | "mov" => vec![media("video")],
        "jpg" | "jpeg" | "png" | "webp" | "gif" => vec![media("img")],
        "md" => vec![bingkai(&md_html(&janji(blob, "text", &[]).await?.as_string().unwrap_or_default()))],
        "txt" | "csv" => vec![pre(janji(blob, "text", &[]).await?)],
        "pdf" => {
            let p = muat(format!("{CDN}pdfjs-dist@4.10.38/build/pdf.min.mjs")).await?;
            set(&get(&p, "GlobalWorkerOptions"), "workerSrc", format!("{CDN}pdfjs-dist@4.10.38/build/pdf.worker.min.mjs"));
            let tugas = call_hasil(&p, "getDocument", &[obj(&[("data", buffer().await?), ("isEvalSupported", false.into())])])?;
            let pdf = tunggu(get(&tugas, "promise")).await?;
            let jumlah = get(&pdf, "numPages").as_f64().unwrap_or(0.0) as u32;
            let mut out = Vec::new();
            for n in 1..=jumlah.min(10) {
                let page = janji(&pdf, "getPage", &[n.into()]).await?;
                let view = call(&page, "getViewport", &[obj(&[("scale", 1.2.into())])]);
                let c = el("canvas", &[("width", get(&view, "width")), ("height", get(&view, "height"))], &[]);
                let tugas = call(&page, "render", &[obj(&[("canvasContext", call(&c, "getContext", &["2d".into()])), ("viewport", view)])]);
                tunggu(get(&tugas, "promise")).await?;
                out.push(c);
            }
            if jumlah > 10 { out.push(format!("Menampilkan 10 dari {jumlah} halaman.").into()); }
            out
        }
        "docx" => {
            let m = muat(format!("{CDN}mammoth@1.9.0/+esm")).await?;
            let utama = get(&m, "default");
            let m = if utama.is_truthy() { utama } else { m };
            let h = janji(&m, "convertToHtml", &[obj(&[("arrayBuffer", buffer().await?)])]).await?;
            vec![bingkai(&get(&h, "value").as_string().unwrap_or_default())]
        }
        "xlsx" | "xls" => {
            let x = muat("https://cdn.sheetjs.com/xlsx-0.20.3/package/xlsx.mjs".into()).await?;
            let book = call_hasil(&x, "read", &[buffer().await?])?;
            let html: String = Array::from(&get(&book, "SheetNames")).iter()
                .map(|s| call(&get(&x, "utils"), "sheet_to_html", &[get(&get(&book, "Sheets"), &s.as_string().unwrap_or_default())]).as_string().unwrap_or_default())
                .collect();
            vec![bingkai(&html)]
        }
        "zip" => {
            let f = muat(format!("{CDN}fflate@0.8.2/+esm")).await?;
            let names = Array::new();
            let n2 = names.clone();
            let saring = Closure::<dyn Fn(JsValue) -> bool>::new(move |x| { n2.push(&get(&x, "name")); false }).into_js_value();
            let bytes: Uint8Array = baru("Uint8Array", &[buffer().await?])?.unchecked_into();
            call_hasil(&f, "unzipSync", &[bytes.into(), obj(&[("filter", saring)])])?;
            vec![pre(names.join("\n").into())]
        }
        _ => vec!["Jenis file ini tidak bisa dipratinjau.".into()],
    })
}

#[wasm_bindgen]
pub async fn pratinjau(blob: JsValue, nama: String, impor: Function) {
    let ext = nama.rsplit('.').next().unwrap_or("").to_lowercase();
    let url = call(&global("URL"), "createObjectURL", &[blob.clone()]);
    let body = el("div", &[("textContent", "Memuat…".into())], &[]);
    let d = el("dialog", &[("id", "preview".into())], &[]);
    let dd = d.clone();
    let tutup = el("button", &[("textContent", "Tutup".into()), ("className", "wide".into()), ("onclick", cb(move |_| { call(&dd, "close", &[]); }))], &[]);
    let (dd, u) = (d.clone(), url.clone());
    set(&d, "onclose", cb(move |_| { call(&global("URL"), "revokeObjectURL", &[u.clone()]); call(&dd, "remove", &[]); }));
    for n in [icon("eye"), body.clone(), tutup] { call(&d, "append", &[n]); }
    call(&get(&global("document"), "body"), "append", &[d.clone()]);
    call(&d, "showModal", &[]);
    match isi(&blob, &ext, &url, &impor).await {
        Ok(nodes) => {
            call(&body, "replaceChildren", &nodes);
            let gambar = Array::from(&call(&body, "querySelectorAll", &["img,canvas".into()]));
            for p in gambar.iter() {
                let q = p.clone();
                set(&p, "onclick", cb(move |_| { call(&get(&q, "classList"), "toggle", &["zoom".into()]); }));
            }
            if gambar.length() > 0 { call(&body, "prepend", &["Ketuk gambar untuk memperbesar, lalu geser.".into()]); }
        }
        Err(e) => set(&body, "textContent", format!("Pratinjau gagal: {}", get(&e, "message").as_string().unwrap_or_default())),
    }
}
