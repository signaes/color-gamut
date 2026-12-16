//! CIE LCh (D50), the polar form of [`Lab`].

use crate::lab::Lab;
use crate::srgb::Srgb;

/// CIE LCh (D50). `l` is L* in `0..=100`; `h` is degrees in `0..360`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LCh {
    /// L*.
    pub l: f64,
    /// Chroma, `>= 0`.
    pub c: f64,
    /// Hue angle in degrees.
    pub h: f64,
}

impl From<Lab> for LCh {
    /// Rectangular to polar (mrk-css `lab_to_lch`).
    fn from(lab: Lab) -> Self {
        let c = (lab.a * lab.a + lab.b * lab.b).sqrt();
        let h = if c < 1e-10 {
            0.0
        } else {
            lab.b.atan2(lab.a).to_degrees().rem_euclid(360.0)
        };
        Self { l: lab.l, c, h }
    }
}

impl From<LCh> for Lab {
    /// Polar to rectangular (mrk-css `lch_to_lab`).
    fn from(lch: LCh) -> Self {
        let h = lch.h.to_radians();
        Self {
            l: lch.l,
            a: lch.c * h.cos(),
            b: lch.c * h.sin(),
        }
    }
}

impl From<Srgb> for LCh {
    fn from(color: Srgb) -> Self {
        Self::from(Lab::from(color))
    }
}

impl From<LCh> for Srgb {
    fn from(lch: LCh) -> Self {
        Self::from(Lab::from(lch))
    }
}

#[cfg(test)]
mod tests;
