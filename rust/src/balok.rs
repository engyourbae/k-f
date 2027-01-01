//! Balok terpilih (teks, MP3, overlay) dan potongan MP3
use crate::dom::*;
use std::cell::{Cell, RefCell};
use wasm_bindgen::JsValue;

#[derive(Default)]
struct Lagu { nama: String, potong: Vec<f64>, buang: Vec<f64> }
thread_local!(
    /// (jenis: 0 tidak ada, 1 teks, 2 MP3, 3 overlay; nomor; detik awal potongan MP3)
    pub static PILIH: Cell<(u8, usize, f64)> = Cell::new((0, 0, 0.0));
    static LAGU: RefCell<Lagu> = Default::default();
);
const PPS_AKHIR: f64 = 1e9;

fn simpan(l: &Lagu) {
    let s = |v: &[f64]| v.iter().map(f64::to_string).collect::<Vec<_>>().join(",");
    call(&global("localStorage"), "setItem", &[format!("kecilin-mp3:{}", l.nama).into(), format!("{};{}", s(&l.potong), s(&l.buang)).into()]);
}
pub fn muat(nama: &str) {
    LAGU.with(|l| {
        let mut l = l.borrow_mut();
        if l.nama == nama { return; }
        let s = call(&global("localStorage"), "getItem", &[format!("kecilin-mp3:{nama}").into()]).as_string().unwrap_or_default();
        let (a, b) = s.split_once(';').unwrap_or(("", ""));
        let v = |x: &str| x.split(',').filter_map(|n| n.parse().ok()).collect();
        *l = Lagu { nama: nama.into(), potong: v(a), buang: v(b) };
    });
}
/// Awal dan akhir potongan yang memuat detik t (dihitung dari awal lagu di video)
fn potongan(p: &[f64], t: f64) -> (f64, f64) {
    p.iter().fold((0.0, PPS_AKHIR), |(a, b), &x| if x <= t { (f64::max(a, x), b) } else { (a, f64::min(b, x)) })
}
pub fn awal_potongan(t: f64) -> f64 { LAGU.with(|l| potongan(&l.borrow().potong, t).0) }
pub fn bisu(t: f64) -> bool { LAGU.with(|l| { let l = l.borrow(); l.buang.contains(&potongan(&l.potong, t).0) }) }
pub fn potong(t: f64) { LAGU.with(|l| { let mut l = l.borrow_mut(); if l.buang.contains(&potongan(&l.potong, t).0) { l.buang.push(t); } l.potong.push(t); simpan(&l); }) }
/// Hapus potongan; tekan lagi untuk memunculkan kembali
pub fn buang(a: f64) { LAGU.with(|l| { let mut l = l.borrow_mut(); if l.buang.contains(&a) { l.buang.retain(|&x| x != a); } else { l.buang.push(a); } simpan(&l); }) }

/// Latar bilah MP3: garis potong, bagian dibuang, dan bagian terpilih
fn latar(pps: f64, pilih: Option<f64>) -> String {
    LAGU.with(|l| {
        let l = l.borrow();
        let mut awal = vec![0.0];
        awal.extend(&l.potong);
        awal.sort_by(f64::total_cmp);
        let bagian: Vec<String> = awal.iter().enumerate().map(|(i, &a)| {
            let warna = if l.buang.contains(&a) { "#8884" } else if pilih == Some(a) { "#ffcc00" } else { "#1f9d55" };
            let z = awal.get(i + 1).map_or("100%".to_string(), |b| format!("{}px", b * pps - 3.0));
            format!("{warna} {}px {z},transparent {z} {}", a * pps, awal.get(i + 1).map_or("100%".to_string(), |b| format!("{}px", b * pps)))
        }).collect();
        format!("linear-gradient(90deg,{})", bagian.join(","))
    })
}

/// Tandai balok terpilih; dijalankan berkala karena bilah digambar ulang
pub fn tandai(panel: &JsValue, pps: f64) {
    let (jenis, n, a) = PILIH.with(Cell::get);
    for (j, s) in [(1u8, ".bar-teks span"), (3, ".bar-lapis p>span")] {
        let semua = js_sys::Array::from(&call(panel, "querySelectorAll", &[s.into()]));
        for (i, e) in semua.iter().enumerate() { call(&get(&e, "classList"), "toggle", &["terpilih".into(), (jenis == j && i == n).into()]); }
    }
    let mp3 = call(panel, "querySelector", &[".bar-musik span".into()]);
    if mp3.is_object() {
        set(&get(&mp3, "style"), "backgroundImage", latar(pps, (jenis == 2).then_some(a)));
        call(&get(&mp3, "classList"), "toggle", &["terpilih".into(), (jenis == 2).into()]);
    }
}
