//! Buat file teks sendiri (txt, md, pdf, docx) untuk dimasukkan ke Zip
use crate::dom::*;
use js_sys::{Array, Function, Reflect, Uint8Array};
use wasm_bindgen::{prelude::*, JsCast};

fn crc(d: &[u8]) -> u32 {
    !d.iter().fold(!0u32, |c, b| (0..8).fold(c ^ *b as u32, |c, _| (c >> 1) ^ (0xEDB8_8320 & (0u32.wrapping_sub(c & 1)))))
}
/// Zip tanpa kompresi, cukup untuk docx
fn zip(files: &[(&str, String)]) -> Vec<u8> {
    let (mut out, mut dir) = (Vec::new(), Vec::new());
    let u16le = |v: &mut Vec<u8>, n: usize| v.extend((n as u16).to_le_bytes());
    let u32le = |v: &mut Vec<u8>, n: u32| v.extend(n.to_le_bytes());
    for (nama, isi) in files {
        let (d, at) = (isi.as_bytes(), out.len() as u32);
        let inti = |v: &mut Vec<u8>| {
            for n in [20, 0x0800, 0, 0, 0x21] { u16le(v, n); }
            u32le(v, crc(d)); u32le(v, d.len() as u32); u32le(v, d.len() as u32);
            u16le(v, nama.len()); u16le(v, 0);
        };
        u32le(&mut out, 0x04034b50); inti(&mut out); out.extend(nama.bytes()); out.extend(d);
        u32le(&mut dir, 0x02014b50); u16le(&mut dir, 20); inti(&mut dir);
        for _ in 0..3 { u16le(&mut dir, 0); }
        u32le(&mut dir, 0); u32le(&mut dir, at); dir.extend(nama.bytes());
    }
    let (at, len) = (out.len() as u32, dir.len() as u32);
    out.extend(dir);
    u32le(&mut out, 0x06054b50); u16le(&mut out, 0); u16le(&mut out, 0); u16le(&mut out, files.len()); u16le(&mut out, files.len());
    u32le(&mut out, len); u32le(&mut out, at); u16le(&mut out, 0);
    out
}
fn docx(t: &str) -> Vec<u8> {
    let p: String = t.lines().map(|l| format!("<w:p><w:r><w:t xml:space=\"preserve\">{}</w:t></w:r></w:p>", l.replace('&', "&amp;").replace('<', "&lt;"))).collect();
    zip(&[
        ("[Content_Types].xml", r#"<?xml version="1.0"?><Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/></Types>"#.into()),
        ("_rels/.rels", r#"<?xml version="1.0"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="r1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/></Relationships>"#.into()),
        ("word/document.xml", format!(r#"<?xml version="1.0"?><w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:body>{p}</w:body></w:document>"#)),
    ])
}
/// PDF sederhana huruf Latin (Helvetica); huruf di luar Latin-1 jadi "?"
fn pdf(t: &str) -> Vec<u8> {
    let mut baris: Vec<Vec<char>> = Vec::new();
    for l in t.lines() {
        let c: Vec<char> = l.chars().collect();
        if c.is_empty() { baris.push(c); } else { baris.extend(c.chunks(80).map(|x| x.to_vec())); }
    }
    let hal: Vec<&[Vec<char>]> = if baris.is_empty() { vec![&[]] } else { baris.chunks(50).collect() };
    let mut obj: Vec<Vec<u8>> = vec![b"<</Type/Catalog/Pages 2 0 R>>".to_vec()];
    let kids: String = (0..hal.len()).map(|i| format!("{} 0 R ", 4 + i * 2)).collect();
    obj.push(format!("<</Type/Pages/Kids[{kids}]/Count {}>>", hal.len()).into_bytes());
    obj.push(b"<</Type/Font/Subtype/Type1/BaseFont/Helvetica/Encoding/WinAnsiEncoding>>".to_vec());
    for (i, h) in hal.iter().enumerate() {
        obj.push(format!("<</Type/Page/Parent 2 0 R/MediaBox[0 0 595 842]/Resources<</Font<</F 3 0 R>>>>/Contents {} 0 R>>", 5 + i * 2).into_bytes());
        let mut s = b"BT /F 11 Tf 15 TL 50 790 Td ".to_vec();
        for l in h.iter() {
            s.push(b'(');
            for &c in l { if matches!(c, '(' | ')' | '\\') { s.push(b'\\'); } s.push(if (c as u32) < 256 { c as u8 } else { b'?' }); }
            s.extend(b")' ");
        }
        s.extend(b"ET");
        let mut o = format!("<</Length {}>>stream\n", s.len()).into_bytes();
        o.extend(s); o.extend(b"\nendstream"); obj.push(o);
    }
    let mut out = b"%PDF-1.4\n".to_vec();
    let mut at = Vec::new();
    for (i, o) in obj.iter().enumerate() { at.push(out.len()); out.extend(format!("{} 0 obj\n", i + 1).bytes()); out.extend(o); out.extend(b"\nendobj\n"); }
    let x = out.len();
    out.extend(format!("xref\n0 {}\n0000000000 65535 f \n", obj.len() + 1).bytes());
    for a in at { out.extend(format!("{a:010} 00000 n \n").bytes()); }
    out.extend(format!("trailer\n<</Size {}/Root 1 0 R>>\nstartxref\n{x}\n%%EOF", obj.len() + 1).bytes());
    out
}

/// Panel "tulis teks"; `terima` menerima File yang jadi
pub fn panel(terima: Function) -> JsValue {
    let p = el("div", &[("innerHTML", r#"<h3>Tulis file teks</h3><input type="text" class="n" placeholder="Nama file, mis. catatan"><textarea rows="4" placeholder="Ketik isinya di sini"></textarea><div class="grid4"><button type="button">txt</button><button type="button">md</button><button type="button">pdf</button><button type="button">docx</button></div><p class="note">Ketuk jenisnya untuk menambahkan ke daftar. Di dalam Zip, file dipisah otomatis ke folder foto, video, musik, dokumen, dan lainnya.</p>"#.into())], &[]);
    let p2 = p.clone();
    set(&p, "onclick", cb(move |e| {
        let b = call(&get(&e, "target"), "closest", &["button".into()]);
        if !b.is_object() { return; }
        let q = |s: &str| call(&p2, "querySelector", &[s.into()]);
        let (ta, nm) = (q("textarea"), q(".n"));
        let isi = get(&ta, "value").as_string().unwrap_or_default();
        if isi.trim().is_empty() { call(&ta, "focus", &[]); return; }
        let jenis = get(&b, "textContent").as_string().unwrap_or_default();
        let data = match jenis.as_str() { "pdf" => pdf(&isi), "docx" => docx(&isi), _ => isi.into_bytes() };
        let nama = get(&nm, "value").as_string().filter(|s| !s.trim().is_empty()).unwrap_or_else(|| "catatan".into());
        let mime = match jenis.as_str() { "pdf" => "application/pdf", "docx" => "application/vnd.openxmlformats-officedocument.wordprocessingml.document", "md" => "text/markdown", _ => "text/plain" };
        let args = Array::of3(&Array::of1(&Uint8Array::from(data.as_slice())), &format!("{}.{jenis}", nama.trim().replace('/', "-")).into(), &obj(&[("type", mime.into())]));
        if let Ok(f) = Reflect::construct(global("File").unchecked_ref::<Function>(), &args) {
            let _ = terima.call1(&JsValue::NULL, &f);
            set(&ta, "value", "");
            set(&nm, "value", "");
        }
    }));
    p
}
