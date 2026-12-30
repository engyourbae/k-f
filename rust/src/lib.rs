//! Mesin Kecilin: Filter-in, scanner, pemilih halaman
mod detail;
mod warna;
mod pindai;
mod halaman;
mod dom;
mod capcut;
mod overlay;
mod roda;
mod gerak;
mod balok;
mod latarfoto;
mod db;
mod riwayat;
mod popup;
mod alat;
mod dokumen;
mod ekstra;
mod pratinjau;
mod bacaan;
mod markdown;
mod filter;
mod hd;
mod latar;
mod editor;
mod media;
mod render;
mod studio;
mod folder;
mod teksfile;
mod tte;
mod galeri;

pub(crate) fn luma(d: &[u8], i: usize) -> f32 {
    d[i] as f32 * 0.299 + d[i + 1] as f32 * 0.587 + d[i + 2] as f32 * 0.114
}
/// Sama dengan Uint8ClampedArray: dibulatkan ke genap, dibatasi 0..255
pub(crate) fn pas(v: f32) -> u8 {
    v.round_ties_even().clamp(0.0, 255.0) as u8
}
