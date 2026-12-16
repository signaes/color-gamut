//! Hue arc selection for polar interpolation (CSS Color 4 hue interpolation).

/// Hue arc for the polar spaces (CSS Color 4 hue interpolation).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum HueMethod {
    /// Shorter arc (default).
    #[default]
    Shorter,
    /// Longer arc.
    Longer,
    /// Always increasing hue.
    Increasing,
    /// Always decreasing hue.
    Decreasing,
}

/// Interpolate two hue angles (degrees) at `t`, taking the arc `method` chooses.
///
/// Same branches as mrk-css `interpolate_hue`; the result is normalized with
/// `rem_euclid(360.0)` instead of a single `+ 360.0` fix-up.
pub fn interpolate_hue(h1: f64, h2: f64, t: f64, method: HueMethod) -> f64 {
    let mut h2_adj = h2;
    match method {
        HueMethod::Shorter => {
            let diff = h2_adj - h1;
            if diff > 180.0 {
                h2_adj -= 360.0;
            } else if diff < -180.0 {
                h2_adj += 360.0;
            }
        }
        HueMethod::Longer => {
            let diff = h2_adj - h1;
            if (0.0..180.0).contains(&diff) {
                h2_adj += 360.0;
            } else if (-180.0..0.0).contains(&diff) {
                h2_adj -= 360.0;
            }
        }
        HueMethod::Increasing => {
            if h2_adj < h1 {
                h2_adj += 360.0;
            }
        }
        HueMethod::Decreasing => {
            if h2_adj > h1 {
                h2_adj -= 360.0;
            }
        }
    }
    (h1 * (1.0 - t) + h2_adj * t).rem_euclid(360.0)
}

#[cfg(test)]
mod tests;
