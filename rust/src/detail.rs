use crate::{luma, pas};
use wasm_bindgen::prelude::*;

fn mulus(src: &[u8], w: isize, h: isize, amount: f32) -> Vec<u8> {
    let mut out = src.to_vec();
    let (limit, mix) = (12.0 + amount * 0.6, (amount / 50.0).min(1.0));
    let near = [-1, 1, -w, w, -w - 1, -w + 1, w - 1, w + 1, -2, 2, -2 * w, 2 * w];
    for y in 2..h - 2 {
        for x in 2..w - 2 {
            let i = ((y * w + x) * 4) as usize;
            let c = [src[i] as f32, src[i + 1] as f32, src[i + 2] as f32];
            let (mut sum, mut total) = (c, 1.0);
            for o in near {
                let j = (i as isize + o * 4) as usize;
                let beda: f32 = (0..3).map(|n| (src[j + n] as f32 - c[n]).abs()).sum();
                let k = 1.0 - beda / (limit * 3.0);
                if k > 0.0 {
                    for n in 0..3 { sum[n] += src[j + n] as f32 * k; }
                    total += k;
                }
            }
            for n in 0..3 { out[i + n] = pas(c[n] + (sum[n] / total - c[n]) * mix); }
        }
    }
    out
}

fn blur(src: &[f32], w: usize, h: usize, r: isize) -> Vec<f32> {
    let pass = |from: &[f32], len: usize, lines: usize, step: usize, line: usize| {
        let mut to = vec![0.0; w * h];
        for l in 0..lines {
            let at = |i: isize| from[l * line + i.clamp(0, len as isize - 1) as usize * step];
            let mut sum: f64 = (-r..=r).map(|i| at(i) as f64).sum();
            for i in 0..len {
                to[l * line + i * step] = (sum / (2 * r + 1) as f64) as f32;
                let i = i as isize;
                sum += at(i + r + 1) as f64 - at(i - r) as f64;
            }
        }
        to
    };
    let tmp = pass(src, w, h, 1, w);
    pass(&tmp, h, w, w, 1)
}

#[wasm_bindgen]
pub fn detail(data: &[u8], w: usize, h: usize, sharp: f32, smooth: f32, clarity: f32) -> Vec<u8> {
    let mut d = if smooth != 0.0 { mulus(data, w as isize, h as isize, smooth) } else { data.to_vec() };
    if sharp == 0.0 && clarity == 0.0 { return d; }
    let l: Vec<f32> = (0..w * h).map(|p| luma(&d, p * 4)).collect();
    let pilih = |on: bool, r: isize| if on { blur(&l, w, h, r) } else { l.clone() };
    let (small, mid) = (pilih(sharp != 0.0, 1), pilih(sharp != 0.0, 3));
    let jari = ((w.max(h) as f32 / 60.0).round() as isize).max(1);
    let big = pilih(clarity != 0.0, jari);
    for y in 1..h.saturating_sub(1) {
        for x in 1..w.saturating_sub(1) {
            let p = y * w + x;
            let v = l[p];
            let selisih = v - small[p];
            // bintik halus dibiarkan
            let diff = selisih.signum() * (selisih.abs() - 1.5).max(0.0);
            let next = v + diff * sharp / 24.0 + (small[p] - mid[p]) * sharp / 110.0;
            // batasi supaya tidak muncul garis halo di tepi
            let n = [v, l[p - 1], l[p + 1], l[p - w], l[p + w]];
            let lo = n.iter().copied().fold(f32::MAX, f32::min) - 10.0;
            let hi = n.iter().copied().fold(f32::MIN, f32::max) + 10.0;
            let add = next.max(lo).min(hi) - v + (v - big[p]) * clarity / 160.0;
            for c in 0..3 { d[p * 4 + c] = pas(d[p * 4 + c] as f32 + add); }
        }
    }
    d
}
