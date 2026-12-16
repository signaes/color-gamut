//! OKLab and OKLCH with Björn Ottosson's matrices (adopted by CSS Color 4).

use crate::srgb::Srgb;

/// OKLab. `l` is in `0..=1`; `a` (green/red) and `b` (blue/yellow) are unbounded.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OKLab {
    /// Lightness, `0..=1`.
    pub l: f64,
    /// Green (-) to red (+).
    pub a: f64,
    /// Blue (-) to yellow (+).
    pub b: f64,
}

/// OKLCH, the polar form of [`OKLab`]. `l` in `0..=1`, `h` in degrees `0..360`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OKLCh {
    /// Lightness, `0..=1`.
    pub l: f64,
    /// Chroma, `>= 0`.
    pub c: f64,
    /// Hue angle in degrees.
    pub h: f64,
}

impl From<Srgb> for OKLab {
    /// Linear sRGB -> LMS -> cube root -> OKLab (mrk-css `srgb_to_oklab`).
    fn from(color: Srgb) -> Self {
        let [rl, gl, bl] = color.to_linear();
        let lms_l = 0.4122214708 * rl + 0.5363325363 * gl + 0.0514459929 * bl;
        let lms_m = 0.2119034982 * rl + 0.6806995451 * gl + 0.1073969566 * bl;
        let lms_s = 0.0883024619 * rl + 0.2817188376 * gl + 0.6299787005 * bl;
        let (l_, m_, s_) = (lms_l.cbrt(), lms_m.cbrt(), lms_s.cbrt());
        Self {
            l: 0.2104542553 * l_ + 0.7936177850 * m_ - 0.0040720468 * s_,
            a: 1.9779984951 * l_ - 2.4285922050 * m_ + 0.4505937099 * s_,
            b: 0.0259040371 * l_ + 0.7827717662 * m_ - 0.8086757660 * s_,
        }
    }
}

/// OKLab -> linear sRGB (mrk-css `oklab_to_linear_srgb`); unclamped.
pub(crate) fn oklab_to_linear_srgb(l: f64, a: f64, b: f64) -> [f64; 3] {
    let l_ = l + 0.3963377774 * a + 0.2158037573 * b;
    let m_ = l - 0.1055613458 * a - 0.0638541728 * b;
    let s_ = l - 0.0894841775 * a - 1.2914855480 * b;
    let lms_l = l_ * l_ * l_;
    let lms_m = m_ * m_ * m_;
    let lms_s = s_ * s_ * s_;
    [
        4.0767416621 * lms_l - 3.3077115913 * lms_m + 0.2309699292 * lms_s,
        -1.2684380046 * lms_l + 2.6097574011 * lms_m - 0.3413193965 * lms_s,
        -0.0041960863 * lms_l - 0.7034186147 * lms_m + 1.7076147010 * lms_s,
    ]
}

impl From<OKLab> for Srgb {
    /// OKLab -> linear sRGB -> encoded, clamped to `0..=1` (mrk-css `oklab_to_srgb`).
    fn from(v: OKLab) -> Self {
        Self::from_linear(oklab_to_linear_srgb(v.l, v.a, v.b))
    }
}

impl From<OKLab> for OKLCh {
    /// Rectangular to polar (mrk-css `oklab_to_oklch`).
    fn from(v: OKLab) -> Self {
        let c = (v.a * v.a + v.b * v.b).sqrt();
        let h = if c < 1e-10 {
            0.0
        } else {
            v.b.atan2(v.a).to_degrees().rem_euclid(360.0)
        };
        Self { l: v.l, c, h }
    }
}

impl From<OKLCh> for OKLab {
    /// Polar to rectangular (mrk-css `oklch_to_oklab`).
    fn from(v: OKLCh) -> Self {
        let h = v.h.to_radians();
        Self {
            l: v.l,
            a: v.c * h.cos(),
            b: v.c * h.sin(),
        }
    }
}

impl From<Srgb> for OKLCh {
    fn from(color: Srgb) -> Self {
        Self::from(OKLab::from(color))
    }
}

impl From<OKLCh> for Srgb {
    fn from(v: OKLCh) -> Self {
        Self::from(OKLab::from(v))
    }
}

#[cfg(test)]
mod tests;
