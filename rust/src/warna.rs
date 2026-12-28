use crate::{luma, pas};
use wasm_bindgen::prelude::*;

/// look: [auto, exposure, contrast, saturation, temp, tint, shadows, highlights, fade, vignette]
#[wasm_bindgen]
pub fn color(src: &[u8], w: usize, h: usize, look: &[f32], power: f32) -> Vec<u8> {
    let v: Vec<f32> = look.iter().map(|x| x * power / 100.0).collect();
    let (auto, exp, con, sat, temp) = (v[0], v[1], v[2], v[3], v[4]);
    let (tint, sh, hi, fade, vig) = (v[5], v[6], v[7], v[8], v[9]);
    let (mut low, mut high) = (0usize, 255usize);
    if auto != 0.0 {
        let mut hist = [0u32; 256];
        for i in (0..src.len()).step_by(4) { hist[luma(src, i) as usize] += 1; }
        let cut = (w * h) as f32 * 0.006;
        let mut s = 0;
        while low < 255 { s += hist[low]; if s as f32 >= cut { break; } low += 1; }
        s = 0;
        while high > 0 { s += hist[high]; if s as f32 >= cut { break; } high -= 1; }
        if (high as isize - low as isize) < 40 { low = 0; high = 255; }
    }
    let stretch = 255.0 / (high - low) as f32;
    let a = (auto / 100.0).min(1.0);
    let (c, e, s) = (1.0 + con / 150.0, 1.0 + exp / 200.0, (1.0 + sat / 100.0).max(0.0));
    let mut out = src.to_vec();
    for (i, px) in out.chunks_exact_mut(4).enumerate() {
        let mut p = [px[0] as f32, px[1] as f32, px[2] as f32];
        if a != 0.0 { for n in &mut p { *n += ((*n - low as f32) * stretch - *n) * a; } }
        let abu = |p: &[f32; 3]| p[0] * 0.299 + p[1] * 0.587 + p[2] * 0.114;
        let t = (abu(&p) / 255.0).clamp(0.0, 1.0);
        let light = sh * 0.6 * (1.0 - t) * (1.0 - t) + hi * 0.6 * t * t;
        let geser = [temp * 0.35, -tint * 0.25, -temp * 0.35];
        for n in 0..3 { p[n] = (p[n] * e + light - 128.0) * c + 128.0 + geser[n]; }
        let l = abu(&p);
        for n in &mut p { *n = l + (*n - l) * s; }
        if fade != 0.0 { for n in &mut p { *n = *n * (1.0 - fade / 350.0) + fade * 0.4; } }
        if vig != 0.0 {
            let dx = (i % w) as f32 / w as f32 - 0.5;
            let dy = (i / w) as f32 / h as f32 - 0.5;
            for n in &mut p { *n *= 1.0 - vig / 70.0 * (dx * dx + dy * dy); }
        }
        for n in 0..3 { px[n] = pas(p[n]); }
    }
    out
}
