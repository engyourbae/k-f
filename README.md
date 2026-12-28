# Kecilin
Upload SEMUA isi folder ini ke root repository GitHub, lalu buka Settings > Pages > Deploy from a branch > main / (root).
Buka link Pages di Chrome, lalu pilih "Instal aplikasi" / "Tambahkan ke layar utama".
Setelah mengubah file, naikkan versi CACHE di sw.js.
Library: Mediabunny (MPL-2.0, lihat vendor/LICENSE.txt).

Struktur: js/ (antarmuka), css/, rust/ (sumber mesin filter), wasm/ (hasil build, ikut di-upload).
Build ulang: cd rust && cargo build --release --target wasm32-unknown-unknown && wasm-bindgen --target web --weak-refs --no-typescript --out-dir ../wasm target/wasm32-unknown-unknown/release/kecilin.wasm
