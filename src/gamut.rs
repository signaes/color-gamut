//! sRGB gamut mapping by OKLCH chroma reduction, lifted from mrk-css `gamut_map_srgb`.

use crate::oklab::{OKLCh, OKLab, oklab_to_linear_srgb};
use crate::srgb::{Srgb, clamp01};

/// Gamut test slack, as in mrk-css `gamut_map_srgb`.
const TOLERANCE: f64 = 1e-6;

fn in_gamut(r: f64, g: f64, b: f64) -> bool {
    let range = -TOLERANCE..=1.0 + TOLERANCE;
    range.contains(&r) && range.contains(&g) && range.contains(&b)
}

/// Map a possibly out-of-gamut encoded RGB triple into the sRGB gamut.
///
/// Values already inside the gamut (within `1e-6`) are clamped and returned. Otherwise
/// the OKLab lightness and OKLCH hue are kept and chroma is bisected for at most
/// `max_iters` steps (mrk-css `gamut_map_srgb`; its display-p3 path passes 8), then the
/// reduced-chroma colour is converted to sRGB. The result is always in `0..=1`.
pub fn gamut_map_srgb(r: f64, g: f64, b: f64, max_iters: u32) -> Srgb {
    if in_gamut(r, g, b) {
        return Srgb {
            r: clamp01(r),
            g: clamp01(g),
            b: clamp01(b),
        };
    }
    let (r, g, b) = (clamp01(r), clamp01(g), clamp01(b));
    let oklch = OKLCh::from(OKLab::from(Srgb { r, g, b }));
    let h = oklch.h.to_radians();
    let (mut lo, mut hi) = (0.0, oklch.c);
    for _ in 0..max_iters {
        let mid = (lo + hi) / 2.0;
        let lin = oklab_to_linear_srgb(oklch.l, mid * h.cos(), mid * h.sin());
        if in_gamut(lin[0], lin[1], lin[2]) {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    OKLab {
        l: oklch.l,
        a: lo * h.cos(),
        b: lo * h.sin(),
    }
    .into()
}

#[cfg(test)]
mod tests;
