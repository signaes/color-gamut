//! CIE Lab under D50 (CSS Color 4), lifted from mrk-css.

use crate::srgb::Srgb;
use crate::xyz::{Xyz, d50_to_d65, d65_to_d50};

/// D50 white point on the `0..1` XYZ scale (mrk-css `srgb_to_lab`).
const XN: f64 = 0.964212;
/// D50 white Y.
const YN: f64 = 1.0;
/// D50 white Z.
const ZN: f64 = 0.825188;
/// `(6/29)^3` (CIE).
const EPSILON: f64 = 216.0 / 24389.0;
/// `(29/3)^3` (CIE).
const KAPPA: f64 = 24389.0 / 27.0;

/// CIE Lab (D50). `l` is L* in `0..=100`; `a` and `b` are unbounded.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Lab {
    /// L*.
    pub l: f64,
    /// Green (-) to red (+).
    pub a: f64,
    /// Blue (-) to yellow (+).
    pub b: f64,
}

impl From<Xyz> for Lab {
    /// XYZ D65 -> Bradford D65 -> D50 -> Lab (mrk-css `srgb_to_lab`).
    fn from(v: Xyz) -> Self {
        let w = d65_to_d50(v);
        let f = |t: f64| {
            if t > EPSILON {
                t.cbrt()
            } else {
                (KAPPA * t + 16.0) / 116.0
            }
        };
        let (fx, fy, fz) = (f(w.x / XN), f(w.y / YN), f(w.z / ZN));
        Self {
            l: 116.0 * fy - 16.0,
            a: 500.0 * (fx - fy),
            b: 200.0 * (fy - fz),
        }
    }
}

impl From<Lab> for Xyz {
    /// Lab -> XYZ D50 -> Bradford D50 -> D65 (mrk-css `lab_to_linear_srgb`).
    fn from(lab: Lab) -> Self {
        let fy = (lab.l + 16.0) / 116.0;
        let fx = fy + lab.a / 500.0;
        let fz = fy - lab.b / 200.0;
        let f_inv = |t: f64| {
            let t3 = t * t * t;
            if t3 > EPSILON {
                t3
            } else {
                (116.0 * t - 16.0) / KAPPA
            }
        };
        let xr = f_inv(fx);
        let yr = if lab.l > KAPPA * EPSILON {
            fy * fy * fy
        } else {
            lab.l / KAPPA
        };
        let zr = f_inv(fz);
        d50_to_d65(Xyz {
            x: xr * XN,
            y: yr * YN,
            z: zr * ZN,
        })
    }
}

impl From<Srgb> for Lab {
    fn from(color: Srgb) -> Self {
        Self::from(Xyz::from(color))
    }
}

impl From<Lab> for Srgb {
    fn from(lab: Lab) -> Self {
        Self::from(Xyz::from(lab))
    }
}

#[cfg(test)]
mod tests;
