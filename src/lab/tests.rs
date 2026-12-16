use super::*;
use crate::srgb::Srgb;

const SAMPLES: [Srgb; 5] = [
    Srgb {
        r: 1.0,
        g: 1.0,
        b: 1.0,
    },
    Srgb {
        r: 0.0,
        g: 0.0,
        b: 0.0,
    },
    Srgb {
        r: 1.0,
        g: 0.0,
        b: 0.0,
    },
    Srgb {
        r: 0.2,
        g: 0.6,
        b: 0.7,
    },
    Srgb {
        r: 0.22745098039215686,
        g: 0.22745098039215686,
        b: 0.22745098039215686,
    },
];

#[test]
fn d50_white_has_l_100() {
    let white = Srgb {
        r: 1.0,
        g: 1.0,
        b: 1.0,
    };
    let lab = Lab::from(white);
    assert!((lab.l - 100.0).abs() < 0.01, "{}", lab.l);
    // The lifted 7-digit matrices leave a ~0.016 residual in b.
    assert!(lab.a.abs() < 0.05, "{}", lab.a);
    assert!(lab.b.abs() < 0.05, "{}", lab.b);
}

#[test]
fn black_is_zero() {
    let lab = Lab::from(Srgb {
        r: 0.0,
        g: 0.0,
        b: 0.0,
    });
    assert!(lab.l.abs() < 1e-12, "{}", lab.l);
    assert!(lab.a.abs() < 1e-12, "{}", lab.a);
    assert!(lab.b.abs() < 1e-12, "{}", lab.b);
}

#[test]
fn red_matches_css_color_4() {
    // CSS Color 4 conversion of sRGB red to Lab (D50): lab(54.29% 80.81 69.88).
    let lab = Lab::from(Srgb {
        r: 1.0,
        g: 0.0,
        b: 0.0,
    });
    assert!((lab.l - 54.29).abs() < 0.01, "{}", lab.l);
    assert!((lab.a - 80.81).abs() < 0.01, "{}", lab.a);
    assert!((lab.b - 69.88).abs() < 0.01, "{}", lab.b);
}

#[test]
fn srgb_round_trips_through_lab_within_1e_3() {
    for c in SAMPLES {
        let back = Srgb::from(Lab::from(c));
        assert!((back.r - c.r).abs() < 1e-3, "{} vs {}", back.r, c.r);
        assert!((back.g - c.g).abs() < 1e-3, "{} vs {}", back.g, c.g);
        assert!((back.b - c.b).abs() < 1e-3, "{} vs {}", back.b, c.b);
    }
}

#[test]
fn lab_round_trips_through_xyz() {
    for lab in [
        Lab {
            l: 50.0,
            a: 20.0,
            b: -30.0,
        },
        Lab {
            l: 54.29,
            a: 80.81,
            b: 69.88,
        },
        Lab {
            l: 0.0,
            a: 0.0,
            b: 0.0,
        },
    ] {
        let back = Lab::from(Xyz::from(lab));
        assert!((back.l - lab.l).abs() < 0.01, "{} vs {}", back.l, lab.l);
        assert!((back.a - lab.a).abs() < 0.05, "{} vs {}", back.a, lab.a);
        assert!((back.b - lab.b).abs() < 0.05, "{} vs {}", back.b, lab.b);
    }
}

#[test]
fn out_of_gamut_lab_clamps_into_srgb() {
    let high = Srgb::from(Lab {
        l: 50.0,
        a: 200.0,
        b: 200.0,
    });
    let low = Srgb::from(Lab {
        l: 50.0,
        a: -200.0,
        b: -200.0,
    });
    for c in [high, low] {
        assert!((0.0..=1.0).contains(&c.r), "{}", c.r);
        assert!((0.0..=1.0).contains(&c.g), "{}", c.g);
        assert!((0.0..=1.0).contains(&c.b), "{}", c.b);
    }
    // Saturated, light Lab colours that leave the sRGB gamut clamp at the edges:
    // (50, 200, 200) encodes to (1, 0, 0) before clamping; (50, -200, -200) to (0, 0.71, 1).
    assert_eq!(high.r, 1.0);
    assert_eq!(high.b, 0.0);
    assert_eq!(low.r, 0.0);
    assert_eq!(low.b, 1.0);
}
