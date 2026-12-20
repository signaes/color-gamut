//! Pure numeric colour math in `f64`: no parsing, no I/O, no dependencies.
//!
//! Conventions, applied everywhere:
//!
//! - [`Srgb`] channels are straight (non-premultiplied) sRGB in `0..=1`. There is no
//!   alpha channel: every colour in this crate is opaque. A caller that carries alpha
//!   must interpolate it itself, straight, never premultiplied.
//! - Conversions *into* [`Srgb`] clamp each encoded channel to `0..=1` (the documented
//!   sRGB gamut clamp). Conversions into the other spaces do not clamp.
//! - Hues are degrees; inputs are normalized with `rem_euclid(360.0)`. Polar spaces
//!   report a hue of `0` for colours whose chroma is below `1e-10`.
//! - [`Xyz`] is D65 with `Y = 1` at white. [`Lab`]/[`LCh`] are D50 (CSS Color 4);
//!   [`OKLab`]/[`OKLCh`] are Björn Ottosson's, where `l` is in `0..=1`.
//! - [`Srgb::to_rgb8`] clamps to `0..=1`, multiplies by 255 and rounds half away from
//!   zero (`f64::round`).
//!
//! Matrices, white points and thresholds are lifted verbatim from
//! `mrk-css/src/css/values/color.rs`; see `README.md` for the provenance table.
//!
//! ```
//! use color_gamut::{BODY, Hsl, HueMethod, MixSpace, OKLab, Srgb, contrast_ratio, ink, mix};
//!
//! let red = Srgb { r: 1.0, g: 0.0, b: 0.0 };
//! let blue = Srgb { r: 0.0, g: 0.0, b: 1.0 };
//! let white = Srgb::from_rgb8(255, 255, 255);
//!
//! // Conversions: white -> OKLab (1, 0, 0); red -> OKLCH (0.62796, 0.25768, 29.234).
//! let ok = OKLab::from(Srgb { r: 1.0, g: 1.0, b: 1.0 });
//! assert!((ok.l - 1.0).abs() < 1e-6 && ok.a.abs() < 1e-6 && ok.b.abs() < 1e-6);
//! assert!((OKLab::from(red).l - 0.62796).abs() < 1e-4);
//!
//! // Mixing: red -> blue in HSL the short way is magenta, the long way green.
//! let mid = mix(red, blue, 0.5, MixSpace::Hsl, HueMethod::Shorter);
//! assert_eq!(mid.to_rgb8(), [255, 0, 255]);
//! let back = Srgb::from(Hsl::from(red));
//! assert!((back.r - red.r).abs() < 1e-9);
//!
//! // WCAG: black on white is 21:1; a failing preferred ink reroutes.
//! let black = Srgb { r: 0.0, g: 0.0, b: 0.0 };
//! assert!((contrast_ratio(black, white) - 21.0).abs() < 1e-9);
//! let palette = [Srgb::from_rgb8(0x3A, 0x3A, 0x3A), Srgb::from_rgb8(0xBB, 0xBB, 0xBB)];
//! assert_eq!(ink(&palette, white, palette[1], BODY), palette[0]);
//! ```

#![forbid(unsafe_code)]

mod contrast;
mod delta_e;
mod error;
mod gamut;
mod hsl;
mod hue;
mod hwb;
mod lab;
mod lch;
mod mix;
mod oklab;
mod srgb;
mod xyz;

pub use contrast::{BODY, LARGE, contrast_ratio, ink, luminance};
pub use delta_e::{delta_e_2000, delta_e_ok};
pub use error::ColorError;
pub use gamut::gamut_map_srgb;
pub use hsl::Hsl;
pub use hue::{HueMethod, interpolate_hue};
pub use hwb::Hwb;
pub use lab::Lab;
pub use lch::LCh;
pub use mix::{MixSpace, mix};
pub use oklab::{OKLCh, OKLab};
pub use srgb::{Srgb, linear_to_srgb, srgb_to_linear};
pub use xyz::Xyz;
