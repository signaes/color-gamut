//! Straight sRGB in `0..=1` and the sRGB transfer function.

use crate::error::ColorError;

/// Straight sRGB with channels in `0..=1` (D65). No alpha channel.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Srgb {
    /// Red, `0..=1`.
    pub r: f64,
    /// Green, `0..=1`.
    pub g: f64,
    /// Blue, `0..=1`.
    pub b: f64,
}

impl Srgb {
    /// Checked constructor: rejects non-finite channels. Range is the caller's contract.
    ///
    /// # Errors
    ///
    /// [`ColorError::NonFinite`] when any of `r`, `g`, `b` is `NaN` or infinite.
    pub fn new(r: f64, g: f64, b: f64) -> Result<Self, ColorError> {
        let channels = [("r", r), ("g", g), ("b", b)];
        for (channel, value) in channels {
            if !value.is_finite() {
                return Err(ColorError::NonFinite { channel });
            }
        }
        Ok(Self { r, g, b })
    }

    /// 8-bit sRGB to floats: `channel / 255.0`.
    pub fn from_rgb8(r: u8, g: u8, b: u8) -> Self {
        Self {
            r: f64::from(r) / 255.0,
            g: f64::from(g) / 255.0,
            b: f64::from(b) / 255.0,
        }
    }

    /// Nearest 8-bit channels: clamp to `0..=1`, multiply by 255, round half away from
    /// zero (`f64::round`), cast. `0.5` becomes `128`, `0.5 / 255` becomes `1`.
    pub fn to_rgb8(&self) -> [u8; 3] {
        let byte = |c: f64| (c.clamp(0.0, 1.0) * 255.0).round() as u8;
        [byte(self.r), byte(self.g), byte(self.b)]
    }

    /// Linear-light sRGB (the sRGB EOTF, mrk-css `srgb_to_linear`); unclamped.
    pub fn to_linear(&self) -> [f64; 3] {
        [
            srgb_to_linear(self.r),
            srgb_to_linear(self.g),
            srgb_to_linear(self.b),
        ]
    }

    /// Encoded sRGB from linear-light channels; each channel is clamped to `0..=1`
    /// after encoding, as mrk-css `lab_to_srgb` / `oklab_to_srgb` do.
    pub fn from_linear([r, g, b]: [f64; 3]) -> Self {
        Self {
            r: clamp01(linear_to_srgb(r)),
            g: clamp01(linear_to_srgb(g)),
            b: clamp01(linear_to_srgb(b)),
        }
    }
}

/// sRGB gamma decode, threshold `0.04045` (mrk-css `srgb_to_linear`).
pub fn srgb_to_linear(c: f64) -> f64 {
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

/// sRGB gamma encode, threshold `0.0031308` (mrk-css `srgb_inv_gamma`).
pub fn linear_to_srgb(c: f64) -> f64 {
    if c <= 0.0031308 {
        c * 12.92
    } else {
        1.055 * c.powf(1.0 / 2.4) - 0.055
    }
}

pub(crate) fn clamp01(c: f64) -> f64 {
    c.clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests;
