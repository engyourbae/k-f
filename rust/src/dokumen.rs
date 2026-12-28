//! Word, PowerPoint, dan tabel menjadi Markdown
use crate::{dom::*, markdown::{baris_markdown, ukuran_isi}};
use js_sys::Array;
use std::collections::HashMap;
use wasm_bindgen::prelude::*;

fn all(n: &JsValue, tag: &str) -> Vec<JsValue> {
    if !n.is_object() { return Vec::new(); }
    Array::from(&call(n, "getElementsByTagName", &[tag.into()])).iter().collect()
}
fn first(n: &JsValue, tag: &str) -> JsValue { all(n, tag).into_iter().next().unwrap_or(JsValue::UNDEFINED) }
fn attr(n: &JsValue, a: &str) -> Option<String> { if n.is_object() { call(n, "getAttribute", &[a.into()]).as_string() } else { None } }
fn val(n: &JsValue, tag: &str) -> Option<String> { attr(&first(n, tag), "w:val") }
fn angka(v: Option<String>) -> Option<f64> { v.and_then(|s| s.parse().ok()).filter(|n| *n != 0.0) }
fn flag(n: &JsValue, tag: &str) -> Option<bool> {
    let e = first(n, tag);
    e.is_object().then(|| !matches!(attr(&e, "w:val").as_deref(), Some("0" | "false" | "none")))
}
fn teks(n: &JsValue) -> String { get(n, "textContent").as_string().unwrap_or_default() }
fn tag(n: &JsValue) -> String { get(n, "tagName").as_string().unwrap_or_default() }
fn anak(n: &JsValue) -> Vec<JsValue> { if n.is_object() { Array::from(&get(n, "children")).iter().collect() } else { Vec::new() } }

struct Gaya { peta: HashMap<String, JsValue>, utama: Option<String>, dasar: f64 }
impl Gaya {
    /// Cari nilai pada gaya, lalu naik ke gaya induknya
    fn waris<T>(&self, mut id: Option<String>, baca: impl Fn(&JsValue) -> Option<T>) -> Option<T> {
        for _ in 0..8 {
            let s = self.peta.get(&id?)?;
            if let Some(v) = baca(s) { return Some(v); }
            id = val(s, "w:basedOn");
        }
        None
    }
    fn paragraf(&self, p: &JsValue) -> JsValue {
        let ppr = first(p, "w:pPr");
        let id = val(&ppr, "w:pStyle").or_else(|| self.utama.clone());
        let nama = id.as_ref().and_then(|i| self.peta.get(i)).and_then(|s| val(s, "w:name")).unwrap_or_default().to_lowercase();
        let judul = nama.strip_prefix("heading ").and_then(|r| r.chars().next()?.to_digit(10));
        let level = judul.unwrap_or(u32::from(nama == "title"));
        let runs = Array::new();
        for r in all(p, "w:r") {
            let rpr = first(&r, "w:rPr");
            let own = val(&rpr, "w:rStyle");
            let isi: String = anak(&r).iter().map(|c| match tag(c).as_str() { "w:t" => teks(c), "w:tab" => "    ".into(), "w:br" => " ".into(), _ => String::new() }).collect();
            if isi.is_empty() { continue; }
            let ukuran = |s: &JsValue| angka(val(&first(s, "w:rPr"), "w:sz"));
            let tebal = |s: &JsValue| flag(&first(s, "w:rPr"), "w:b");
            let size = angka(val(&rpr, "w:sz")).or_else(|| self.waris(own.clone(), ukuran)).or_else(|| self.waris(id.clone(), ukuran)).unwrap_or(self.dasar);
            let bold = flag(&rpr, "w:b").or_else(|| self.waris(own.clone(), tebal)).or_else(|| self.waris(id.clone(), tebal)).unwrap_or(false);
            runs.push(&obj(&[("text", isi.into()), ("size", size.into()), ("bold", bold.into())]));
        }
        obj(&[("runs", runs.into()), ("level", level.into()), ("list", first(p, "w:numPr").is_object().into())])
    }
    fn telusuri(&self, n: &JsValue, out: &mut Vec<Result<JsValue, String>>) {
        for c in anak(n) {
            match tag(&c).as_str() {
                "w:p" => out.push(Ok(self.paragraf(&c))),
                "w:tbl" => {
                    let rows: Array = all(&c, "w:tr").iter().map(|tr| all(tr, "w:tc").iter().map(|tc| {
                        JsValue::from(all(tc, "w:p").iter().map(|p| all(p, "w:t").iter().map(teks).collect::<String>()).collect::<Vec<_>>().join(" "))
                    }).collect::<Array>()).collect();
                    out.push(Err(tabel(rows)));
                }
                _ => self.telusuri(&c, out),
            }
        }
    }
}

#[wasm_bindgen]
pub fn docx_md(doc: JsValue, sheet: JsValue) -> String {
    let styles = all(&sheet, "w:style");
    let utama = styles.iter().find(|s| attr(s, "w:default").as_deref() == Some("1") && attr(s, "w:type").as_deref() == Some("paragraph")).and_then(|s| attr(s, "w:styleId"));
    let gaya = Gaya {
        peta: styles.iter().filter_map(|s| Some((attr(s, "w:styleId")?, s.clone()))).collect(),
        utama,
        dasar: angka(val(&first(&sheet, "w:rPrDefault"), "w:sz")).unwrap_or(22.0),
    };
    let mut items = Vec::new();
    gaya.telusuri(&first(&doc, "w:body"), &mut items);
    let body = ukuran_isi(items.iter().filter_map(|i| i.clone().ok()).collect());
    items.into_iter().map(|i| match i { Ok(p) => baris_markdown(p, body), Err(t) => t }).filter(|s| !s.is_empty()).collect::<Vec<_>>().join("\n\n")
}

#[wasm_bindgen]
pub fn pptx_md(slides: Array) -> String {
    slides.iter().enumerate().map(|(i, slide)| {
        let mut out = Vec::new();
        for shape in all(&slide, "p:sp") {
            let judul = attr(&first(&shape, "p:ph"), "type").unwrap_or_default().to_lowercase().contains("title");
            for p in all(&shape, "a:p") {
                let runs: Array = all(&p, "a:r").iter().map(|r| {
                    let pr = first(r, "a:rPr");
                    let size = angka(attr(&pr, "sz")).unwrap_or(1800.0) / 100.0;
                    obj(&[("text", teks(&first(r, "a:t")).into()), ("size", size.into()), ("bold", (attr(&pr, "b").as_deref() == Some("1")).into())])
                }).collect();
                let baris = baris_markdown(obj(&[("runs", runs.into()), ("level", (if judul { 2 } else { 0 }).into())]), 18.0);
                if !baris.is_empty() { out.push(baris); }
            }
        }
        format!("### Slide {}\n\n{}", i + 1, out.join("\n\n"))
    }).collect::<Vec<_>>().join("\n\n")
}

#[wasm_bindgen]
pub fn tabel(rows: Array) -> String {
    let rows: Vec<Array> = rows.iter().map(|r| Array::from(&r)).collect();
    let n = rows.iter().map(|r| r.length()).max().unwrap_or(0);
    if rows.is_empty() { return String::new(); }
    let sel = |v: JsValue| {
        if v.is_undefined() || v.is_null() { return String::new(); }
        let s = v.as_string().unwrap_or_else(|| call(&js_sys::global(), "String", &[v.clone()]).as_string().unwrap_or_default());
        let mut out = String::new();
        let mut spasi = false;
        for c in s.replace('|', "\\|").chars() {
            if c.is_whitespace() { if !spasi { out.push(' '); } spasi = true; } else { out.push(c); spasi = false; }
        }
        out
    };
    let baris = |r: &Array| format!("| {} |", (0..n).map(|i| sel(r.get(i))).collect::<Vec<_>>().join(" | "));
    let mut out = vec![baris(&rows[0]), format!("|{}", " --- |".repeat(n as usize))];
    out.extend(rows[1..].iter().map(baris));
    out.join("\n")
}
