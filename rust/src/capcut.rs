//! Tata letak ala CapCut: tombol Ekspor di atas, baris audio/teks, toolbar geser, panel bawah
use crate::dom::*;
use wasm_bindgen::JsValue;

fn q(o: &JsValue, s: &str) -> JsValue { call(o, "querySelector", &[s.into()]) }
fn tombol(kelas: &str, atribut: &str, nilai: &str, isi: &str) -> JsValue {
    let b = el("button", &[("type", "button".into()), ("className", kelas.into()), ("innerHTML", isi.into())], &[]);
    call(&b, "setAttribute", &[atribut.into(), nilai.into()]);
    b
}

pub fn pasang(panel: &JsValue) {
    call(&get(panel, "classList"), "add", &["capcut".into()]);
    call(&q(panel, ".atas"), "append", &[tombol("cc-ekspor", "data-tab", "ekspor", "Ekspor")]);
    let jalur = q(panel, ".jalur");
    for (tab, isi) in [("musik", "♪ &nbsp;+ Tambahkan audio"), ("teks", "T &nbsp;+ Tambahkan teks")] {
        call(&jalur, "append", &[tombol("cc-baris", "data-tab", tab, isi)]);
    }
    let bar = q(panel, ".alat-edit");
    for (aksi, isi) in [("belah", "<b>][</b><small>Bagi</small>"), ("ganda", "<b>⧉</b><small>Duplikat</small>"), ("hapus", "<b>🗑</b><small>Hapus</small>")] {
        call(&bar, "append", &[tombol("", "data-a", aksi, isi)]);
    }
    call(panel, "append", &[tombol("cc-tutup", "aria-label", "Selesai", "✓")]);
    let p = panel.clone();
    call(panel, "addEventListener", &["click".into(), cb(move |e| {
        let t = get(&e, "target");
        let kelas = get(&p, "classList");
        if call(&t, "closest", &[".cc-tutup".into()]).is_object() { call(&kelas, "remove", &["buka".into()]); }
        else if call(&t, "closest", &["[data-tab],.blok-teks-jalur,.sambung".into()]).is_object() { call(&kelas, "add", &["buka".into()]); }
    })]);
}
