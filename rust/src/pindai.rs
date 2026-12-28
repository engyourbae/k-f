//! Scanner dokumen: cari sudut kertas, luruskan perspektif, ratakan cahaya, tajamkan
use crate::pas;
use wasm_bindgen::prelude::*;

/// Empat sudut [x0,y0,..] dalam koordinat gambar kecil; kosong bila kertas tidak ketemu
#[wasm_bindgen]
pub fn sudut(d: &[u8], w: usize, h: usize) -> Vec<f64> {
    let n = w * h;
    let g: Vec<f32> = (0..n).map(|i| (d[i * 4] as f64 * 0.3 + d[i * 4 + 1] as f64 * 0.59 + d[i * 4 + 2] as f64 * 0.11) as f32).collect();
    let rata = |it: &mut dyn Iterator<Item = f32>| {
        let (s, c) = it.fold((0.0f64, 0usize), |(s, c), v| (s + v as f64, c + 1));
        s / c.max(1) as f64
    };
    let mut t = rata(&mut g.iter().copied());
    for _ in 0..4 {
        let hi = rata(&mut g.iter().copied().filter(|&v| v as f64 > t));
        let lo = rata(&mut g.iter().copied().filter(|&v| v as f64 <= t));
        t = (hi + lo) / 2.0;
    }
    let terang = |i: usize| g[i] as f64 > t;
    let mut seen = vec![false; n];
    let mut best: Vec<usize> = Vec::new();
    for s in 0..n {
        if seen[s] || !terang(s) { continue; }
        let (mut stack, mut part) = (vec![s], Vec::new());
        seen[s] = true;
        while let Some(p) = stack.pop() {
            part.push(p);
            let x = p % w;
            for q in [(x > 0).then(|| p - 1), (x + 1 < w).then(|| p + 1), p.checked_sub(w), Some(p + w)].into_iter().flatten() {
                if q < n && !seen[q] && terang(q) { seen[q] = true; stack.push(q); }
            }
        }
        if part.len() > best.len() { best = part; }
    }
    if (best.len() as f64) < n as f64 * 0.15 { return Vec::new(); }
    let skor: [fn(i64, i64) -> i64; 4] = [|x, y| -x - y, |x, y| x - y, |x, y| x + y, |x, y| y - x];
    let mut out = Vec::with_capacity(8);
    for f in skor {
        let nilai = |p: usize| f((p % w) as i64, (p / w) as i64);
        let jauh = best.iter().copied().reduce(|a, b| if nilai(b) > nilai(a) { b } else { a }).unwrap_or(0);
        out.extend([(jauh % w) as f64, (jauh / w) as f64]);
    }
    out
}

#[wasm_bindgen]
pub fn ukuran_lurus(p: &[f64]) -> Vec<u32> {
    let len = |a: usize, b: usize| (p[a * 2] - p[b * 2]).hypot(p[a * 2 + 1] - p[b * 2 + 1]);
    let (w, h) = (len(0, 1).max(len(3, 2)), len(0, 3).max(len(1, 2)));
    let k = (3000.0 / w.max(h)).min(1.0);
    vec![(w * k).round() as u32, (h * k).round() as u32]
}

#[wasm_bindgen]
pub fn luruskan(s: &[u8], sw: usize, sh: usize, p: &[f64], w: usize, h: usize) -> Vec<u8> {
    let [x0, y0, x1, y1, x2, y2, x3, y3]: [f64; 8] = std::array::from_fn(|i| p[i]);
    let (sx, sy) = (x0 - x1 + x2 - x3, y0 - y1 + y2 - y3);
    let (dx1, dx2, dy1, dy2) = (x1 - x2, x3 - x2, y1 - y2, y3 - y2);
    let den = dx1 * dy2 - dx2 * dy1;
    let (g, hh) = ((sx * dy2 - dx2 * sy) / den, (dx1 * sy - sx * dy1) / den);
    let row = sw * 4;
    let mut out = vec![255u8; w * h * 4];
    for j in 0..h {
        for i in 0..w {
            let (u, v) = (i as f64 / w as f64, j as f64 / h as f64);
            let z = g * u + hh * v + 1.0;
            let x = (((x1 - x0 + g * x1) * u + (x3 - x0 + hh * x3) * v + x0) / z).min(sw as f64 - 1.001).max(0.0);
            let y = (((y1 - y0 + g * y1) * u + (y3 - y0 + hh * y3) * v + y0) / z).min(sh as f64 - 1.001).max(0.0);
            let (ix, iy) = (x as usize, y as usize);
            let (fx, fy) = (x - ix as f64, y - iy as f64);
            let a = (iy * sw + ix) * 4;
            let at = |k: usize| s[k] as f64;
            for c in 0..3 {
                let val = (at(a + c) * (1.0 - fx) + at(a + 4 + c) * fx) * (1.0 - fy) + (at(a + row + c) * (1.0 - fx) + at(a + row + 4 + c) * fx) * fy;
                out[(j * w + i) * 4 + c] = pas(val as f32);
            }
        }
    }
    out
}

/// mode: "color", "bright", atau "bw"; bg = gambar buram untuk perkiraan terang kertas
#[wasm_bindgen]
pub fn terangkan(src: &[u8], bg: &[u8], w: usize, mode: &str) -> Vec<u8> {
    let mut d = src.to_vec();
    if mode != "color" {
        for (px, b) in d.chunks_exact_mut(4).zip(bg.chunks_exact(4)) {
            let abu = |p: &[u8]| p[0] as f64 * 0.3 + p[1] as f64 * 0.59 + p[2] as f64 * 0.11;
            let gain = 235.0 / abu(b).max(60.0);
            if mode == "bw" {
                let l = pas(((abu(px) * gain - 175.0) * 2.4 + 175.0) as f32);
                px[..3].fill(l);
            } else {
                for c in &mut px[..3] { *c = pas((*c as f64 * gain) as f32); }
            }
        }
    }
    // penajaman ringan untuk huruf; bintik sangat kecil dibiarkan
    let s = d.clone();
    let row = w * 4;
    for i in row + 4..d.len().saturating_sub(row + 4) {
        if i % 4 == 3 { continue; }
        let diff = s[i] as f64 - (s[i - 4] as f64 + s[i + 4] as f64 + s[i - row] as f64 + s[i + row] as f64) / 4.0;
        if diff.abs() > 3.0 { d[i] = pas((s[i] as f64 + diff * 0.7) as f32); }
    }
    d
}
