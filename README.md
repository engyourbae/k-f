# Kecilin

**Kompres, edit, dan rapikan file langsung di HP. Diproses di perangkatmu.**

[Buka aplikasi](https://engyourbae.github.io/k-f/) · PWA, bisa dipasang ke layar utama · Rust + WebAssembly

## Kegunaan

| Bidang | Yang bisa dilakukan |
|---|---|
| Video | Potong, gabung, overlay, kecepatan 0,25–3×, animasi zoom, transisi, teks, musik, pisah suara ke MP3, undo/redo, ekspor |
| Foto | Kompres, hapus latar, filter, detail dan warna |
| Dokumen | PDF, Word, Excel, PPT ke teks, konversi Excel dan PDF |
| File | Zip dengan folder dan pratinjau, gabung MP3 dan MP4 |
| Tanda tangan | Gambar atau foto tanda tangan, QR dengan logo sendiri (tidak tersertifikasi PSrE) |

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
