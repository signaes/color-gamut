//! WCAG 2.x relative luminance, contrast ratio and the palette ink picker.
//!
//! Lifted from `design_bridge/src/insular/contrast.rs` (which took luminance and
//! ratio from `mrk-css` `relative_luminance` / `contrast_ratio`), with hex strings
//! replaced by [`Srgb`] values.

use crate::srgb::Srgb;

/// Body copy needs 4.5:1 (WCAG 1.4.3 AA).
pub const BODY: f64 = 4.5;
/// Large text (a heading at 24px or more) needs 3:1.
pub const LARGE: f64 = 3.0;

/// WCAG relative luminance of an sRGB colour, in `0..=1`.
///
/// Coefficients `0.2126`, `0.7152`, `0.0722` on linearized channels with the
/// `0.04045` sRGB threshold, exactly as mrk-css `relative_luminance` and
/// design_bridge `luminance`.
pub fn luminance(color: Srgb) -> f64 {
    let [r, g, b] = color.to_linear();
    0.2126 * r + 0.7152 * g + 0.0722 * b
}

/// The WCAG contrast ratio between two colours, clamped to `1..=21`; symmetric.
///
/// mrk-css `contrast_ratio` and design_bridge `ratio` return `(lighter + 0.05) /
/// (darker + 0.05)` unclamped; for channels in `0..=1` that is already within `1..=21`.
pub fn contrast_ratio(one: Srgb, other: Srgb) -> f64 {
    let (a, b) = (luminance(one), luminance(other));
    let (dark, light) = if a < b { (a, b) } else { (b, a) };
    ((light + 0.05) / (dark + 0.05)).clamp(1.0, 21.0)
}

/// The colour to write: the design's own when it passes, otherwise the strongest ink
/// that does.
///
/// If `preferred` reaches `minimum` against `background`, it is returned unchanged.
/// Otherwise the palette is searched for entries on the far side of the background
/// (dark ink on a light ground when the background luminance is above `0.5`, light ink
/// on a dark one) whose ratio reaches `minimum`, and the one with the highest ratio
/// wins. On a tie the earliest entry in `palette` wins (design_bridge iterated a
/// `BTreeMap`, so its tie order followed the key strings). When nothing passes, or the
/// palette is empty, `preferred` is returned.
pub fn ink(palette: &[Srgb], background: Srgb, preferred: Srgb, minimum: f64) -> Srgb {
    if contrast_ratio(preferred, background) >= minimum {
        return preferred;
    }
    let ground = luminance(background);
    let darker = ground > 0.5;
    let mut best: Option<(f64, Srgb)> = None;
    for &candidate in palette {
        let ratio = contrast_ratio(candidate, background);
        let candidate_luminance = luminance(candidate);
        let right_side = if darker {
            candidate_luminance < ground
        } else {
            candidate_luminance > ground
        };
        let better = best.is_none_or(|(best_ratio, _)| ratio > best_ratio);
        if ratio >= minimum && right_side && better {
            best = Some((ratio, candidate));
        }
    }
    best.map_or(preferred, |(_, color)| color)
}

#[cfg(test)]
mod tests;
