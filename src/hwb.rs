//! HWB: hue in degrees, whiteness and blackness in `0..=1`.

use crate::hsl::Hsl;
use crate::srgb::{Srgb, clamp01};

/// HWB: `h` degrees, `w` whiteness and `b` blackness in `0..=1`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Hwb {
    /// Hue angle in degrees.
    pub h: f64,
    /// Whiteness, `0..=1`.
    pub w: f64,
    /// Blackness, `0..=1`.
    pub b: f64,
}

impl From<Hwb> for Srgb {
    /// HWB -> sRGB (mrk-css `hwb_to_srgb`).
    fn from(hwb: Hwb) -> Self {
        if hwb.w + hwb.b >= 1.0 {
            let gray = clamp01(hwb.w / (hwb.w + hwb.b));
            return Self {
                r: gray,
                g: gray,
                b: gray,
            };
        }
        let base = Self::from(Hsl {
            h: hwb.h,
            s: 1.0,
            l: 0.5,
        });
        let scale = 1.0 - hwb.w - hwb.b;
        let channel = |c: f64| clamp01(c * scale + hwb.w);
        Self {
            r: channel(base.r),
            g: channel(base.g),
            b: channel(base.b),
        }
    }
}

impl From<Srgb> for Hwb {
    /// sRGB -> HWB, the inverse of the above (CSS Color 4; not lifted from mrk-css).
    fn from(color: Srgb) -> Self {
        let w = color.r.min(color.g).min(color.b);
        let b = 1.0 - color.r.max(color.g).max(color.b);
        let h = if w + b >= 1.0 {
            0.0
        } else {
            Hsl::from(color).h
        };
        Self { h, w, b }
    }
}

#[cfg(test)]
mod tests;
