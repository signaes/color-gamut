use super::*;
use crate::srgb::Srgb;

const WHITE: Srgb = Srgb {
    r: 1.0,
    g: 1.0,
    b: 1.0,
};
const BLACK: Srgb = Srgb {
    r: 0.0,
    g: 0.0,
    b: 0.0,
};
const RED: Srgb = Srgb {
    r: 1.0,
    g: 0.0,
    b: 0.0,
};

const SAMPLES: [Srgb; 6] = [
    WHITE,
    BLACK,
    RED,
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
];

#[test]
fn white_is_one_zero_zero() {
    let ok = OKLab::from(WHITE);
    assert!((ok.l - 1.0).abs() < 1e-6, "{}", ok.l);
    assert!(ok.a.abs() < 1e-6, "{}", ok.a);
    assert!(ok.b.abs() < 1e-6, "{}", ok.b);
}

#[test]
fn black_is_zero() {
    let ok = OKLab::from(BLACK);
    assert!(ok.l.abs() < 1e-12, "{}", ok.l);
    assert!(ok.a.abs() < 1e-12, "{}", ok.a);
    assert!(ok.b.abs() < 1e-12, "{}", ok.b);
}

#[test]
fn red_matches_published_oklch() {
    // CSS Color 4: sRGB red is oklch(62.80% 0.2577 29.23).
    let red = OKLCh::from(RED);
    assert!((red.l - 0.62796).abs() < 1e-4, "{}", red.l);
    assert!((red.c - 0.25768).abs() < 1e-4, "{}", red.c);
    assert!((red.h - 29.234).abs() < 0.01, "{}", red.h);
}

#[test]
fn oklch_round_trips_within_1e_3() {
    for c in SAMPLES {
        let back = Srgb::from(OKLCh::from(c));
        assert!((back.r - c.r).abs() < 1e-3, "{} vs {}", back.r, c.r);
        assert!((back.g - c.g).abs() < 1e-3, "{} vs {}", back.g, c.g);
        assert!((back.b - c.b).abs() < 1e-3, "{} vs {}", back.b, c.b);
    }
    for (l, c, h) in [(0.6, 0.15, 270.0), (0.7, 0.1, 30.0), (0.5, 0.1, 140.0)] {
        let back = Srgb::from(OKLCh { l, c, h });
        let round = OKLCh::from(back);
        assert!((round.l - l).abs() < 1e-3, "{} vs {}", round.l, l);
        assert!((round.c - c).abs() < 1e-3, "{} vs {}", round.c, c);
        assert!((round.h - h).abs() < 0.1, "{} vs {}", round.h, h);
    }
}

#[test]
fn oklab_oklch_round_trips() {
    for v in [
        OKLab {
            l: 0.6,
            a: 0.1,
            b: -0.2,
        },
        OKLab {
            l: 0.3,
            a: -0.05,
            b: 0.07,
        },
    ] {
        let back = OKLab::from(OKLCh::from(v));
        assert!((back.l - v.l).abs() < 1e-12, "{}", back.l);
        assert!((back.a - v.a).abs() < 1e-12, "{}", back.a);
        assert!((back.b - v.b).abs() < 1e-12, "{}", back.b);
    }
}

#[test]
fn achromatic_oklch_has_hue_zero() {
    let grey = OKLCh::from(OKLab {
        l: 0.5,
        a: 1e-12,
        b: 1e-12,
    });
    assert!((grey.c - 1.414e-12).abs() < 1e-15, "{}", grey.c);
    assert_eq!(grey.h, 0.0);
    let exact = OKLCh::from(OKLab {
        l: 0.5,
        a: 0.0,
        b: 0.0,
    });
    assert_eq!(exact.c, 0.0);
    assert_eq!(exact.h, 0.0);
}

#[test]
fn out_of_gamut_oklch_clamps_into_srgb() {
    let c = Srgb::from(OKLCh {
        l: 0.7,
        c: 0.4,
        h: 150.0,
    });
    assert!((0.0..=1.0).contains(&c.r), "{}", c.r);
    assert!((0.0..=1.0).contains(&c.g), "{}", c.g);
    assert!((0.0..=1.0).contains(&c.b), "{}", c.b);
}
