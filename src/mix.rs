//! Interpolation following CSS Color 4 `color-mix()`, lifted from mrk-css `resolve_color_mix`.

use crate::hsl::Hsl;
use crate::hue::{HueMethod, interpolate_hue};
use crate::lab::Lab;
use crate::lch::LCh;
use crate::oklab::{OKLCh, OKLab};
use crate::srgb::{Srgb, clamp01};

/// Interpolation space for [`mix`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MixSpace {
    /// Encoded sRGB.
    Srgb,
    /// HSL.
    Hsl,
    /// CIE Lab (D50).
    Lab,
    /// CIE LCh (D50).
    Lch,
    /// OKLab.
    Oklab,
    /// OKLCH; mrk-css's default.
    #[default]
    Oklch,
}

fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a * (1.0 - t) + b * t
}

/// Mix `a` and `b` in `space`: `t = 0` is `a`, `t = 1` is `b`, `t` is the weight of `b`.
///
/// `t` is not clamped (CSS extrapolates). In `Srgb` the encoded channels are blended
/// and clamped; in every other space the channels are blended unclamped and the result
/// is converted into sRGB, which clamps to `0..=1`.
///
/// Alpha: [`Srgb`] carries none, so both inputs are opaque. mrk-css
/// `resolve_color_mix` blends alpha straight (`alpha_a * (1 - t) + alpha_b * t`) and
/// never premultiplies channels; a caller with alpha should do the same and keep it
/// out of the channels mixed here.
pub fn mix(a: Srgb, b: Srgb, t: f64, space: MixSpace, hue: HueMethod) -> Srgb {
    match space {
        MixSpace::Srgb => Srgb {
            r: clamp01(lerp(a.r, b.r, t)),
            g: clamp01(lerp(a.g, b.g, t)),
            b: clamp01(lerp(a.b, b.b, t)),
        },
        MixSpace::Hsl => {
            let (x, y) = (Hsl::from(a), Hsl::from(b));
            Hsl {
                h: interpolate_hue(x.h, y.h, t, hue),
                s: lerp(x.s, y.s, t),
                l: lerp(x.l, y.l, t),
            }
            .into()
        }
        MixSpace::Lab => {
            let (x, y) = (Lab::from(a), Lab::from(b));
            Lab {
                l: lerp(x.l, y.l, t),
                a: lerp(x.a, y.a, t),
                b: lerp(x.b, y.b, t),
            }
            .into()
        }
        MixSpace::Lch => {
            let (x, y) = (LCh::from(a), LCh::from(b));
            LCh {
                l: lerp(x.l, y.l, t),
                c: lerp(x.c, y.c, t),
                h: interpolate_hue(x.h, y.h, t, hue),
            }
            .into()
        }
        MixSpace::Oklab => {
            let (x, y) = (OKLab::from(a), OKLab::from(b));
            OKLab {
                l: lerp(x.l, y.l, t),
                a: lerp(x.a, y.a, t),
                b: lerp(x.b, y.b, t),
            }
            .into()
        }
        MixSpace::Oklch => {
            let (x, y) = (OKLCh::from(a), OKLCh::from(b));
            OKLCh {
                l: lerp(x.l, y.l, t),
                c: lerp(x.c, y.c, t),
                h: interpolate_hue(x.h, y.h, t, hue),
            }
            .into()
        }
    }
}

#[cfg(test)]
mod tests;
