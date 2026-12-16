use super::*;
use crate::oklab::OKLab;
use crate::srgb::Srgb;

fn close(a: Srgb, b: Srgb, tolerance: f64) -> bool {
    (a.r - b.r).abs() <= tolerance
        && (a.g - b.g).abs() <= tolerance
        && (a.b - b.b).abs() <= tolerance
}

#[test]
fn in_gamut_values_pass_through() {
    let input = [0.2, 0.4, 0.6];
    let mapped = gamut_map_srgb(input[0], input[1], input[2], 8);
    let expected = Srgb {
        r: 0.2,
        g: 0.4,
        b: 0.6,
    };
    assert!(close(mapped, expected, 1e-12));
}

#[test]
fn in_gamut_slack_is_clamped() {
    // 1.0 + 5e-7 is inside the 1e-6 slack, so it is clamped rather than mapped.
    let mapped = gamut_map_srgb(1.0000005, 0.5, 0.5, 8);
    assert_eq!(
        mapped,
        Srgb {
            r: 1.0,
            g: 0.5,
            b: 0.5
        }
    );
}

#[test]
fn out_of_gamut_is_mapped_into_range_keeping_lightness_and_hue() {
    let input = (1.2, -0.3, 0.5);
    let mapped = gamut_map_srgb(input.0, input.1, input.2, 8);
    assert!((0.0..=1.0).contains(&mapped.r), "{}", mapped.r);
    assert!((0.0..=1.0).contains(&mapped.g), "{}", mapped.g);
    assert!((0.0..=1.0).contains(&mapped.b), "{}", mapped.b);
    // mrk-css maps from the clamped input's OKLab lightness and OKLCH hue.
    let clamped = Srgb {
        r: 1.0,
        g: 0.0,
        b: 0.5,
    };
    let before = OKLab::from(clamped);
    let after = OKLab::from(mapped);
    assert!(
        (after.l - before.l).abs() < 0.02,
        "{} vs {}",
        after.l,
        before.l
    );
    assert!(
        (after.a - before.a).abs() < 0.02,
        "{} vs {}",
        after.a,
        before.a
    );
    assert!(
        (after.b - before.b).abs() < 0.02,
        "{} vs {}",
        after.b,
        before.b
    );
}

#[test]
fn oversaturated_red_maps_to_red() {
    // (1.5, 0, 0) clamps to (1, 0, 0), which sits on the gamut boundary.
    let mapped = gamut_map_srgb(1.5, 0.0, 0.0, 8);
    let red = Srgb {
        r: 1.0,
        g: 0.0,
        b: 0.0,
    };
    assert!(close(mapped, red, 0.02), "{mapped:?}");
}
