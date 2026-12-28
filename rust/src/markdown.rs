//! Susun baris PDF menjadi Markdown mengikuti ukuran dan tebal huruf asli
use crate::dom::get;
use js_sys::Array;
use wasm_bindgen::prelude::*;

fn runs(baris: &JsValue) -> Vec<(String, f64, bool)> {
    Array::from(&get(baris, "runs")).iter()
        .map(|r| (get(&r, "text").as_string().unwrap_or_default(), get(&r, "size").as_f64().unwrap_or(11.0), get(&r, "bold").is_truthy()))
        .collect()
}

/// Ukuran huruf isi = ukuran yang paling banyak dipakai
#[wasm_bindgen]
pub fn ukuran_isi(lines: Array) -> f64 {
    let mut n: Vec<(f64, usize)> = Vec::new();
    for l in lines.iter() {
        for (t, size, _) in runs(&l) {
            let (s, len) = ((size + 0.5).floor(), t.trim().encode_utf16().count());
            match n.iter_mut().find(|x| x.0 == s) { Some(x) => x.1 += len, None => n.push((s, len)) }
        }
    }
    n.sort_by(|a, b| b.1.cmp(&a.1));
    n.first().map(|x| x.0).filter(|s| *s != 0.0).unwrap_or(11.0)
}

#[wasm_bindgen]
pub fn baris_markdown(baris: JsValue, body: f64) -> String {
    let runs = runs(&baris);
    let gabung: String = runs.iter().map(|r| r.0.as_str()).collect();
    let text = gabung.trim();
    if text.is_empty() { return String::new(); }
    let besar = runs.iter().filter(|r| !r.0.trim().is_empty()).fold(0.0f64, |m, r| m.max(r.1)) / body;
    let mut level = get(&baris, "level").as_f64().unwrap_or(0.0) as usize;
    if level == 0 && text.encode_utf16().count() < 160 {
        level = if besar >= 1.6 { 1 } else if besar >= 1.3 { 2 } else if besar >= 1.12 { 3 } else { 0 };
    }
    if level > 0 { return format!("{} {text}", "#".repeat(level.min(6))); }
    let mut grup: Vec<(bool, String)> = Vec::new();
    for (t, _, bold) in &runs {
        match grup.last_mut() {
            Some(g) if g.0 == *bold || t.trim().is_empty() => g.1.push_str(t),
            _ => grup.push((*bold, t.clone())),
        }
    }
    let out: String = grup.iter().map(|(bold, t)| {
        let isi = t.trim();
        if !*bold || isi.is_empty() { return t.clone(); }
        let awal = &t[..t.len() - t.trim_start().len()];
        format!("{awal}**{isi}**{}", &t[t.trim_end().len()..])
    }).collect();
    format!("{}{}", if get(&baris, "list").is_truthy() { "- " } else { "" }, out.trim())
}
