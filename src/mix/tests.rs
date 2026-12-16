use super::*;
use crate::srgb::Srgb;

const BLACK: Srgb = Srgb {
    r: 0.0,
    g: 0.0,
    b: 0.0,
};
const WHITE: Srgb = Srgb {
    r: 1.0,
    g: 1.0,
    b: 1.0,
};
const RED: Srgb = Srgb {
    r: 1.0,
    g: 0.0,
    b: 0.0,
};
const BLUE: Srgb = Srgb {
    r: 0.0,
    g: 0.0,
    b: 1.0,
};

fn close(a: Srgb, b: Srgb, tolerance: f64) -> bool {
    (a.r - b.r).abs() <= tolerance
        && (a.g - b.g).abs() <= tolerance
        && (a.b - b.b).abs() <= tolerance
}

#[test]
fn srgb_midpoint_is_the_arithmetic_mean() {
    let mid = mix(BLACK, WHITE, 0.5, MixSpace::Srgb, HueMethod::Shorter);
    assert!(close(
        mid,
        Srgb {
            r: 0.5,
            g: 0.5,
            b: 0.5
        },
        1e-12
    ));
    let quarter = mix(BLACK, WHITE, 0.25, MixSpace::Srgb, HueMethod::Shorter);
    assert!(close(
        quarter,
        Srgb {
            r: 0.25,
            g: 0.25,
            b: 0.25
        },
        1e-12
    ));
}

#[test]
fn oklab_midpoint_is_the_oklab_mean() {
    // Black -> white in OKLab: the midpoint is L = 0.5, a = b = 0, which encodes to
    // sRGB 0.388573, visibly darker than the sRGB midpoint 0.5.
    let mid = mix(BLACK, WHITE, 0.5, MixSpace::Oklab, HueMethod::Shorter);
    let expected = Srgb::from(OKLab {
        l: 0.5,
        a: 0.0,
        b: 0.0,
    });
    assert!(close(mid, expected, 1e-6));
    assert!((mid.r - 0.3885728590463344).abs() < 1e-6, "{}", mid.r);
    assert!((mid.g - mid.r).abs() < 1e-6, "{} vs {}", mid.g, mid.r);
    assert!((mid.b - mid.r).abs() < 1e-6, "{} vs {}", mid.b, mid.r);
    assert!(mid.r < 0.5);
}

#[test]
fn hsl_shorter_hue_from_red_to_blue_is_magenta() {
    // 0 -> 240 the short way passes 300, so the midpoint is hsl(300, 100%, 50%).
    let mid = mix(RED, BLUE, 0.5, MixSpace::Hsl, HueMethod::Shorter);
    assert!(close(
        mid,
        Srgb {
            r: 1.0,
            g: 0.0,
            b: 1.0
        },
        1e-9
    ));
    // Going the long way passes 120: green.
    let long = mix(RED, BLUE, 0.5, MixSpace::Hsl, HueMethod::Longer);
    assert!(close(
        long,
        Srgb {
            r: 0.0,
            g: 1.0,
            b: 0.0
        },
        1e-9
    ));
}

#[test]
fn oklab_and_oklch_midpoints_differ_for_red_and_blue() {
    let cartesian = mix(RED, BLUE, 0.5, MixSpace::Oklab, HueMethod::Shorter);
    let polar = mix(RED, BLUE, 0.5, MixSpace::Oklch, HueMethod::Shorter);
    let longer = mix(RED, BLUE, 0.5, MixSpace::Oklch, HueMethod::Longer);
    assert!(!close(polar, cartesian, 1e-3));
    assert!(!close(polar, longer, 1e-3));
}

#[test]
fn endpoints_return_the_inputs_in_every_space() {
    let a = Srgb {
        r: 0.8,
        g: 0.2,
        b: 0.4,
    };
    let b = Srgb {
        r: 0.1,
        g: 0.5,
        b: 0.9,
    };
    // Tolerances follow the matrices: sRGB and HSL are exact, OKLab/OKLCH carry the
    // 7-digit Ottosson matrices (~1e-6), Lab/LCh the 7-digit D50/Bradford ones (~1e-3).
    let spaces = [
        (MixSpace::Srgb, 1e-12),
        (MixSpace::Hsl, 1e-12),
        (MixSpace::Lab, 1e-3),
        (MixSpace::Lch, 1e-3),
        (MixSpace::Oklab, 1e-6),
        (MixSpace::Oklch, 1e-6),
    ];
    for (space, tolerance) in spaces {
        assert!(
            close(mix(a, b, 0.0, space, HueMethod::Shorter), a, tolerance),
            "{space:?} at t = 0"
        );
        assert!(
            close(mix(a, b, 1.0, space, HueMethod::Shorter), b, tolerance),
            "{space:?} at t = 1"
        );
    }
}
