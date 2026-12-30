<p align="center"><img src="assets/banner.svg" alt="Kecilin: kompres, edit video, PDF, Zip, tanda tangan" width="100%"></p>

<p align="center">
<a href="https://engyourbae.github.io/k-f/"><img alt="Coba sekarang" src="https://img.shields.io/badge/COBA_SEKARANG-b94a30?style=for-the-badge"></a>
<img alt="Rust" src="https://img.shields.io/badge/Rust-16142b?style=for-the-badge&logo=rust">
<img alt="WebAssembly" src="https://img.shields.io/badge/WebAssembly-5b4bd6?style=for-the-badge&logo=webassembly&logoColor=white">
<img alt="PWA" src="https://img.shields.io/badge/PWA-3d7a57?style=for-the-badge&logo=pwa">
</p>

## Kegunaan

<p align="center"><img src="assets/fitur.svg" alt="Edit video, foto, dokumen, Zip, tanda tangan, privat" width="100%"></p>

Tanda tangan QR tidak tersertifikasi PSrE.

## Kenapa Kecilin
- **Privat:** file diolah di browser, tidak perlu akun.
- **Ringan:** bagian berat ditulis dengan Rust.
- **Praktis:** draf video tersimpan otomatis.

## Catatan
Sebagian pustaka diunduh dari CDN saat pertama dipakai, jadi perlu internet. Format video yang didukung tergantung browser.

## Pengembangan
```
cd rust && cargo build --release --target wasm32-unknown-unknown
wasm-bindgen --target web --weak-refs --no-typescript --out-dir ../wasm target/wasm32-unknown-unknown/release/kecilin.wasm
```
`wasm-bindgen` versi 0.2.131. Naikkan versi cache di `sw.js` setiap ada perubahan.

Struktur: `js/` antarmuka, `css/` gaya, `rust/` sumber, `wasm/` hasil build. Untuk rilis, unggah ke GitHub Pages (branch `main`, folder root).

## Lisensi
Aplikasi **bebas dipakai**, tetapi kode, desain, dan asetnya **tidak boleh disalin atau diterbitkan ulang** tanpa izin. Lihat [LICENSE](LICENSE). © 2026 Yee (engyourbae). Pustaka pihak ketiga memakai lisensinya masing-masing, misalnya Mediabunny (MPL-2.0, lihat `vendor/LICENSE.txt`).
