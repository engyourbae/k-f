//! Pemilih warna roda (logikanya di js/studio-tambahan.js)
pub fn pasang() { crate::dom::call(&js_sys::global(), "kecilinRoda", &[]); }
