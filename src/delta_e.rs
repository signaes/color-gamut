//! Colour difference: Euclidean OKLab and CIEDE2000.

use crate::lab::Lab;
use crate::oklab::OKLab;

/// Euclidean distance in OKLab: `sqrt(dL^2 + da^2 + db^2)`.
pub fn delta_e_ok(a: OKLab, b: OKLab) -> f64 {
    let dl = a.l - b.l;
    let da = a.a - b.a;
    let db = a.b - b.b;
    (dl * dl + da * da + db * db).sqrt()
}

/// CIEDE2000 colour difference with `kL = kC = kH = 1`
/// (Sharma, Wu & Dalal 2005, "The CIEDE2000 color-difference formula").
///
/// Symmetric in its arguments.
pub fn delta_e_2000(a: Lab, b: Lab) -> f64 {
    let c1 = a.a.hypot(a.b);
    let c2 = b.a.hypot(b.b);
    let c_bar = (c1 + c2) / 2.0;
    let c_bar7 = c_bar.powi(7);
    let g = 0.5 * (1.0 - (c_bar7 / (c_bar7 + 25.0_f64.powi(7))).sqrt());
    let a1p = (1.0 + g) * a.a;
    let a2p = (1.0 + g) * b.a;
    let c1p = a1p.hypot(a.b);
    let c2p = a2p.hypot(b.b);
    let hue = |a_prime: f64, b_prime: f64, c_prime: f64| {
        if c_prime == 0.0 {
            0.0
        } else {
            b_prime.atan2(a_prime).to_degrees().rem_euclid(360.0)
        }
    };
    let h1p = hue(a1p, a.b, c1p);
    let h2p = hue(a2p, b.b, c2p);
    let d_l_prime = b.l - a.l;
    let d_c_prime = c2p - c1p;
    let c_prod = c1p * c2p;
    let d_h_prime = if c_prod == 0.0 {
        0.0
    } else {
        let diff = h2p - h1p;
        if diff > 180.0 {
            diff - 360.0
        } else if diff < -180.0 {
            diff + 360.0
        } else {
            diff
        }
    };
    let delta_h = 2.0 * c_prod.sqrt() * (d_h_prime.to_radians() / 2.0).sin();
    let l_bar = (a.l + b.l) / 2.0;
    let c_bar_p = (c1p + c2p) / 2.0;
    let h_bar_p = if c_prod == 0.0 {
        h1p + h2p
    } else if (h1p - h2p).abs() <= 180.0 {
        (h1p + h2p) / 2.0
    } else if h1p + h2p < 360.0 {
        (h1p + h2p + 360.0) / 2.0
    } else {
        (h1p + h2p - 360.0) / 2.0
    };
    let t = 1.0 - 0.17 * (h_bar_p - 30.0).to_radians().cos()
        + 0.24 * (2.0 * h_bar_p).to_radians().cos()
        + 0.32 * (3.0 * h_bar_p + 6.0).to_radians().cos()
        - 0.20 * (4.0 * h_bar_p - 63.0).to_radians().cos();
    let delta_theta = 30.0 * (-((h_bar_p - 275.0) / 25.0).powi(2)).exp();
    let c_bar_p7 = c_bar_p.powi(7);
    let r_c = 2.0 * (c_bar_p7 / (c_bar_p7 + 25.0_f64.powi(7))).sqrt();
    let s_l = 1.0 + (0.015 * (l_bar - 50.0).powi(2)) / (20.0 + (l_bar - 50.0).powi(2)).sqrt();
    let s_c = 1.0 + 0.045 * c_bar_p;
    let s_h = 1.0 + 0.015 * c_bar_p * t;
    let r_t = -(2.0 * delta_theta).to_radians().sin() * r_c;
    let term_l = d_l_prime / s_l;
    let term_c = d_c_prime / s_c;
    let term_h = delta_h / s_h;
    (term_l.powi(2) + term_c.powi(2) + term_h.powi(2) + r_t * term_c * term_h).sqrt()
}

#[cfg(test)]
mod tests;
