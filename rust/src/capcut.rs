//! Tata letak ala CapCut: tombol Ekspor di atas, baris audio/teks, toolbar geser, panel bawah
use crate::dom::*;
use wasm_bindgen::{JsCast, JsValue};

fn q(o: &JsValue, s: &str) -> JsValue { call(o, "querySelector", &[s.into()]) }
fn tombol(kelas: &str, atribut: &str, nilai: &str, isi: &str) -> JsValue {
    let b = el("button", &[("type", "button".into()), ("className", kelas.into()), ("innerHTML", isi.into())], &[]);
    call(&b, "setAttribute", &[atribut.into(), nilai.into()]);
    b
}

pub fn pasang(panel: &JsValue) {
    crate::roda::pasang();
    call(&get(panel, "classList"), "add", &["capcut".into()]);
    call(&q(panel, ".atas"), "append", &[tombol("cc-ekspor", "data-tab", "ekspor", "Ekspor")]);
    let tema = tombol("cc-tema", "aria-label", "Ganti tema gelap atau terang", r#"<svg viewBox="0 0 24 24" width="20" height="20" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M12 3a9 9 0 1 0 9 9 7 7 0 0 1-9-9z"/></svg>"#);
    call(&q(panel, ".atas"), "append", &[tema]);
    let jalur = q(panel, ".jalur");
    for (tab, isi) in [("musik", r#"<svg viewBox="0 0 24 24" width="20" height="20" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M9 18V5l10-2v13M9 18a3 3 0 1 1-6 0 3 3 0 0 1 6 0M19 16a3 3 0 1 1-6 0 3 3 0 0 1 6 0"/></svg> + Tambahkan audio"#), ("teks", r#"<svg viewBox="0 0 24 24" width="20" height="20" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M5 6V4h14v2M12 4v16M9 20h6"/></svg> + Tambahkan teks"#)] {
        call(&jalur, "append", &[tombol("cc-baris", "data-tab", tab, isi)]);
    }
    let ov = el("section", &[("hidden", true.into()), ("innerHTML", r##"<label class="tambah">+ Video / foto overlay<input type="file" class="file-ov" accept="video/*,image/*" hidden></label><label>Ukuran<input type="range" class="ov-besar" min="5" max="300" value="50"></label><label><input type="checkbox" class="ov-krom"> Kroma key</label><label>Warna dibuang<input type="color" class="ov-warna" value="#00ff00"></label><label>Kekuatan<input type="range" class="ov-tol" min="10" max="200" value="90"></label><button type="button" data-a="kunci"><svg viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M12 4l7 8-7 8-7-8z"/></svg> Titik kunci</button><button type="button" data-a="ov-gerak">Hapus gerak</button><button type="button" data-a="ov-hapus">Hapus overlay</button><p>Seret overlay di preview, lalu tekan Titik kunci. Pindah waktu, seret lagi, tekan lagi.</p>"##.into())], &[]);
    set(&get(&ov, "dataset"), "p", "overlay");
    call(panel, "append", &[ov]);
    call(panel, "append", &[el("div", &[("className", "cc-maju".into()), ("hidden", true.into()), ("innerHTML", r#"<div><b>0%</b><progress max="100" value="0"></progress><p></p><button type="button" data-a="henti">Batal</button><button type="button" data-a="ov-tutup">Tutup</button></div>"#.into())], &[])]);
    let kunci = tombol("cc-kunci", "data-a", "kunci", r#"<svg viewBox="0 0 24 24" width="18" height="18" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M12 4l7 8-7 8-7-8z"/></svg> Titik kunci"#);
    call(&q(panel, ".urung"), "prepend", &[tombol("cc-saklar", "data-a", "kunci-saklar", "")]);
    call(&q(panel, ".urung"), "prepend", &[kunci]);
    let bar = q(panel, ".alat-edit");
    call(&bar, "prepend", &[tombol("", "data-tab", "overlay", r#"<svg viewBox="0 0 24 24" width="20" height="20" fill="none" stroke="currentColor" stroke-width="2"><path d="M3 3h12v12H3zM9 9h12v12H9z"/></svg><small>Overlay</small>"#)]);
    for (aksi, isi) in [("belah", "<svg viewBox=\"0 0 24 24\" width=\"20\" height=\"20\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2\" stroke-linecap=\"round\" stroke-linejoin=\"round\"><path d=\"M12 3v18M8 7H4v10h4M16 7h4v10h-4\"/></svg><small>Bagi</small>"), ("ganda", "<svg viewBox=\"0 0 24 24\" width=\"20\" height=\"20\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2\" stroke-linecap=\"round\" stroke-linejoin=\"round\"><path d=\"M9 9h11v11H9zM5 15H4V4h11v1\"/></svg><small>Duplikat</small>"), ("hapus", "<svg viewBox=\"0 0 24 24\" width=\"20\" height=\"20\" fill=\"none\" stroke=\"currentColor\" stroke-width=\"2\" stroke-linecap=\"round\" stroke-linejoin=\"round\"><path d=\"M4 7h16M9 7V4h6v3M6 7l1 13h10l1-13M10 11v5M14 11v5\"/></svg><small>Hapus</small>")] {
        call(&bar, "append", &[tombol("", "data-a", aksi, isi)]);
    }
    call(panel, "append", &[tombol("cc-tutup", "aria-label", "Selesai", r#"<svg viewBox="0 0 24 24" width="20" height="20" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M5 13l4 4L19 7"/></svg>"#)]);
    let p = panel.clone();
    call(panel, "addEventListener", &["click".into(), cb(move |e| {
        let t = get(&e, "target");
        // tombol tema memakai pengatur tema aplikasi supaya pilihannya tersimpan
        if call(&t, "closest", &[".cc-tema".into()]).is_object() { call(&call(&global("document"), "getElementById", &["theme".into()]), "click", &[]); }
        let (p2, t2) = (p.clone(), t.clone());
        nanti(move || {
            let b = call(&t2, "closest", &["button".into()]);
            if b.is_object() && get(&get(&b, "dataset"), "a").as_string().as_deref() == Some("t-baru") { pakai(&p2); }
            else if call(&t2, "closest", &[".blok-teks".into()]).is_object() { ingat(&call(&t2, "closest", &[".blok-teks".into()])); }
            nilai(&p2);
        });
        let kelas = get(&p, "classList");
        if call(&t, "closest", &[".cc-tutup".into()]).is_object() { call(&kelas, "remove", &["buka".into()]); }
        else if call(&t, "closest", &["[data-tab],.blok-teks-jalur,.sambung".into()]).is_object() { call(&kelas, "add", &["buka".into()]); }
    })]);
    let p = panel.clone();
    call(panel, "addEventListener", &["input".into(), cb(move |e| {
        let t = get(&e, "target");
        let blok = call(&t, "closest", &[".blok-teks".into()]);
        if blok.is_object() { ingat(&blok); }
        let p = p.clone();
        nanti(move || nilai(&p));
    })]);
}

const PILIHAN: [&str; 6] = [".gaya", ".font", ".warna", ".animasi", ".keluar-a", ".loop-a"];
const GESER: [&str; 2] = [".ukuran", ".posisi"];

fn nanti(f: impl FnMut() + 'static) {
    let mut f = f;
    call(&js_sys::global(), "setTimeout", &[cb(move |_| f()), 0.into()]);
}
fn isi(o: &JsValue, s: &str) -> String { get(&q(o, s), "value").as_string().unwrap_or_default() }

/// Persen di atas bar kecepatan, suara, dan ukuran teks
fn nilai(panel: &JsValue) {
    let semua = js_sys::Array::from(&call(panel, "querySelectorAll", &[".laju,.vol-klip,.ukuran".into()]));
    for i in semua.iter() {
        let mut b = get(&i, "previousElementSibling");
        if get(&b, "className").as_string().as_deref() != Some("persen") {
            b = el("b", &[("className", "persen".into())], &[]);
            call(&i, "before", &[b.clone()]);
        }
        let v: f64 = get(&i, "value").as_string().and_then(|v| v.parse().ok()).unwrap_or(0.0);
        let t = if get(&i, "className").as_string().as_deref() == Some("laju") { format!("{:.0}% ({v}×)", v * 100.0) } else { format!("{v}%") };
        set(&b, "textContent", t);
    }
}

/// Simpan gaya teks terakhir
fn ingat(blok: &JsValue) {
    let data: Vec<String> = PILIHAN.iter().chain(GESER.iter()).map(|s| isi(blok, s)).collect();
    call(&global("localStorage"), "setItem", &["kecilin-teks".into(), data.join("|").into()]);
}
/// Terapkan gaya tersimpan ke teks baru
fn pakai(panel: &JsValue) {
    let Some(data) = call(&global("localStorage"), "getItem", &["kecilin-teks".into()]).as_string() else { return };
    let blok = q(panel, ".daftar-teks .blok-teks");
    let v: Vec<&str> = data.split('|').collect();
    if !blok.is_object() || v.len() != 8 { return; }
    for (s, x) in PILIHAN.iter().zip(&v) {
        let tombol = q(&blok, &format!("{s} [data-val='{x}']"));
        if tombol.is_object() { call(&tombol, "click", &[]); }
    }
    for (s, x) in GESER.iter().zip(&v[6..]) {
        let n = q(&blok, s);
        set(&n, "value", *x);
        let ev = js_sys::Reflect::construct(global("Event").unchecked_ref::<js_sys::Function>(), &js_sys::Array::of2(&"input".into(), &obj(&[("bubbles", true.into())])));
        if let Ok(ev) = ev { call(&n, "dispatchEvent", &[ev]); }
    }
}
