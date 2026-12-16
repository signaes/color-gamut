use super::*;
use crate::lab::Lab;
use crate::srgb::Srgb;

const SAMPLES: [Srgb; 5] = [
    Srgb {
        r: 1.0,
        g: 0.0,
        b: 0.0,
    },
    Srgb {
        r: 0.0,
        g: 1.0,
        b: 0.0,
    },
    Srgb {
        r: 0.0,
        g: 0.0,
        b: 1.0,
    },
    Srgb {
        r: 0.2,
        g: 0.6,
        b: 0.7,
    },
    Srgb {
        r: 1.0,
        g: 1.0,
        b: 1.0,
    },
];

#[test]
fn red_has_hue_near_zero() {
    let lch = LCh::from(Srgb {
        r: 1.0,
        g: 0.0,
        b: 0.0,
    });
    assert!((lch.l - 54.29).abs() < 0.01, "{}", lch.l);
    assert!((lch.c - 106.84).abs() < 0.05, "{}", lch.c);
    assert!((lch.h - 40.85).abs() < 0.05, "{}", lch.h);
}

#[test]
fn lab_lch_round_trips() {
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
            l: 10.0,
            a: -5.0,
            b: -5.0,
        },
    ] {
        let back = Lab::from(LCh::from(lab));
        assert!((back.l - lab.l).abs() < 1e-12, "{}", back.l);
        assert!((back.a - lab.a).abs() < 1e-12, "{}", back.a);
        assert!((back.b - lab.b).abs() < 1e-12, "{}", back.b);
    }
}

#[test]
fn achromatic_has_zero_chroma_and_zero_hue() {
    let lch = LCh::from(Lab {
        l: 50.0,
        a: 0.0,
        b: 0.0,
    });
    assert_eq!(lch.c, 0.0);
    assert_eq!(lch.h, 0.0);
}

#[test]
fn srgb_round_trips_through_lch_within_1e_3() {
    for c in SAMPLES {
        let back = Srgb::from(LCh::from(c));
        assert!((back.r - c.r).abs() < 1e-3, "{} vs {}", back.r, c.r);
        assert!((back.g - c.g).abs() < 1e-3, "{} vs {}", back.g, c.g);
        assert!((back.b - c.b).abs() < 1e-3, "{} vs {}", back.b, c.b);
    }
}
