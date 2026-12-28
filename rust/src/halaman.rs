use wasm_bindgen::prelude::*;

/// "1-3,5" menjadi indeks halaman mulai dari 0; bagian yang tidak valid dilewati
#[wasm_bindgen]
pub fn pilih_halaman(teks: &str, jumlah: u32) -> Vec<u32> {
    let angka = |s: &str| s.trim().parse::<u32>().ok();
    let mut out = Vec::new();
    for bagian in teks.split(',') {
        let (a, b) = bagian.split_once('-').unwrap_or((bagian, bagian));
        if let (Some(a), Some(b)) = (angka(a), angka(b)) {
            if a >= 1 && b >= a && b <= jumlah { out.extend(a - 1..b); }
        }
    }
    out
}
