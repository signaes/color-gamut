//! HSL in sRGB: hue in degrees, saturation and lightness in `0..=1`.

use crate::srgb::{Srgb, clamp01};

/// HSL. `h` is degrees (any real number, normalized mod 360); `s` and `l` are `0..=1`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Hsl {
    /// Hue angle in degrees.
    pub h: f64,
    /// Saturation, `0..=1`.
    pub s: f64,
    /// Lightness, `0..=1`.
    pub l: f64,
}

impl From<Hsl> for Srgb {
    /// HSL -> sRGB (mrk-css `hsl_to_srgb`, with s and l as fractions).
    fn from(hsl: Hsl) -> Self {
        let a = hsl.s * hsl.l.min(1.0 - hsl.l);
        let h = hsl.h.rem_euclid(360.0) / 360.0;
        let f = |n: f64| {
            let k = (n + h * 12.0) % 12.0;
            hsl.l - a * (k - 3.0).min(9.0 - k).clamp(-1.0, 1.0)
        };
        Self {
            r: clamp01(f(0.0)),
            g: clamp01(f(8.0)),
            b: clamp01(f(4.0)),
        }
    }
}

impl From<Srgb> for Hsl {
    /// sRGB -> HSL (mrk-css `srgb_to_hsl`, returned as fractions).
    fn from(color: Srgb) -> Self {
        let max = color.r.max(color.g).max(color.b);
        let min = color.r.min(color.g).min(color.b);
        let l = (max + min) / 2.0;
        if max == min {
            return Self { h: 0.0, s: 0.0, l };
        }
        let d = max - min;
        let s = if l > 0.5 {
            d / (2.0 - max - min)
        } else {
            d / (max + min)
        };
        let h = if max == color.r {
            (color.g - color.b) / d + if color.g < color.b { 6.0 } else { 0.0 }
        } else if max == color.g {
            (color.b - color.r) / d + 2.0
        } else {
            (color.r - color.g) / d + 4.0
        };
        Self { h: h * 60.0, s, l }
    }
}

#[cfg(test)]
mod tests;
