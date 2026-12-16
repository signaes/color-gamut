//! CIE XYZ (D65, `Y = 1`) and the Bradford D65 <-> D50 adaptation.

use crate::srgb::Srgb;

/// CIE XYZ under D65, `Y = 1` at white.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Xyz {
    /// X.
    pub x: f64,
    /// Y (luminance).
    pub y: f64,
    /// Z.
    pub z: f64,
}

impl From<Srgb> for Xyz {
    /// Linear sRGB -> XYZ D65 (matrix: CSS Color 4, mrk-css `srgb_to_lab`).
    fn from(color: Srgb) -> Self {
        let [r, g, b] = color.to_linear();
        Self {
            x: 0.4123907993 * r + 0.3575843394 * g + 0.1804807884 * b,
            y: 0.2126390059 * r + 0.7151686788 * g + 0.0721923154 * b,
            z: 0.0193308187 * r + 0.1191947798 * g + 0.9505321523 * b,
        }
    }
}

impl From<Xyz> for Srgb {
    /// XYZ D65 -> linear sRGB -> encoded, clamped to `0..=1`
    /// (matrix: CSS Color 4, mrk-css `lab_to_linear_srgb`).
    fn from(v: Xyz) -> Self {
        let r = 3.2409699419 * v.x - 1.5373831776 * v.y - 0.4986107603 * v.z;
        let g = -0.9692436363 * v.x + 1.8759675015 * v.y + 0.0415550574 * v.z;
        let b = 0.0556300797 * v.x - 0.2039769589 * v.y + 1.0569715142 * v.z;
        Self::from_linear([r, g, b])
    }
}

/// Bradford chromatic adaptation D65 -> D50 (mrk-css `srgb_to_lab`).
pub(crate) fn d65_to_d50(v: Xyz) -> Xyz {
    Xyz {
        x: 1.0478112 * v.x + 0.0228866 * v.y - 0.0501270 * v.z,
        y: 0.0295424 * v.x + 0.9904844 * v.y - 0.0170491 * v.z,
        z: -0.0092345 * v.x + 0.0150436 * v.y + 0.7521317 * v.z,
    }
}

/// Bradford chromatic adaptation D50 -> D65 (mrk-css `lab_to_linear_srgb`).
pub(crate) fn d50_to_d65(v: Xyz) -> Xyz {
    Xyz {
        x: 0.9554735 * v.x - 0.0230985 * v.y + 0.0632592 * v.z,
        y: -0.0283697 * v.x + 1.0099954 * v.y + 0.0210419 * v.z,
        z: 0.0123141 * v.x - 0.0205076 * v.y + 1.3301219 * v.z,
    }
}

#[cfg(test)]
mod tests;
