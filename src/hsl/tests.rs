use super::*;
use crate::srgb::Srgb;

fn srgb(r: f64, g: f64, b: f64) -> Srgb {
    Srgb { r, g, b }
}

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}

#[test]
fn hsl_primaries_and_secondaries() {
    let cases = [
        (0.0, srgb(1.0, 0.0, 0.0)),
        (60.0, srgb(1.0, 1.0, 0.0)),
        (120.0, srgb(0.0, 1.0, 0.0)),
        (180.0, srgb(0.0, 1.0, 1.0)),
        (240.0, srgb(0.0, 0.0, 1.0)),
        (300.0, srgb(1.0, 0.0, 1.0)),
    ];
    for (h, expected) in cases {
        let c = Srgb::from(Hsl { h, s: 1.0, l: 0.5 });
        assert!(close(c.r, expected.r), "{h}: {}", c.r);
        assert!(close(c.g, expected.g), "{h}: {}", c.g);
        assert!(close(c.b, expected.b), "{h}: {}", c.b);
    }
}

#[test]
fn hsl_normalizes_hue_and_scales_lightness() {
    // -120 and 480 are the same angles as 240 and 120.
    let blue = Srgb::from(Hsl {
        h: -120.0,
        s: 1.0,
        l: 0.5,
    });
    assert!(close(blue.b, 1.0) && close(blue.r, 0.0) && close(blue.g, 0.0));
    let green = Srgb::from(Hsl {
        h: 480.0,
        s: 1.0,
        l: 0.5,
    });
    assert!(close(green.g, 1.0) && close(green.r, 0.0) && close(green.b, 0.0));
    // hsl(240, 100%, 25%) is navy (0, 0, 0.5).
    let navy = Srgb::from(Hsl {
        h: 240.0,
        s: 1.0,
        l: 0.25,
    });
    assert!(close(navy.r, 0.0) && close(navy.g, 0.0) && close(navy.b, 0.5));
    // s = 0 is grey at any hue.
    let grey = Srgb::from(Hsl {
        h: 137.0,
        s: 0.0,
        l: 0.4,
    });
    assert!(close(grey.r, 0.4) && close(grey.g, 0.4) && close(grey.b, 0.4));
}

#[test]
fn srgb_to_hsl_anchors() {
    let red = Hsl::from(srgb(1.0, 0.0, 0.0));
    assert!(close(red.h, 0.0));
    assert!(close(red.s, 1.0));
    assert!(close(red.l, 0.5));
    // (255, 0, 1): hue wraps just under 360.
    let pink = Hsl::from(Srgb::from_rgb8(255, 0, 1));
    assert!(pink.h > 359.0 && pink.h < 360.0, "{}", pink.h);
    assert!(close(pink.s, 1.0));
    let grey = Hsl::from(srgb(0.3, 0.3, 0.3));
    assert!(close(grey.h, 0.0));
    assert!(close(grey.s, 0.0));
    assert!(close(grey.l, 0.3));
}

#[test]
fn hsl_round_trips() {
    for c in [
        srgb(1.0, 0.0, 0.0),
        srgb(0.0, 1.0, 0.0),
        srgb(0.2, 0.6, 0.7),
        srgb(0.9, 0.1, 0.4),
        srgb(0.5, 0.5, 0.5),
    ] {
        let back = Srgb::from(Hsl::from(c));
        assert!(close(back.r, c.r), "{} vs {}", back.r, c.r);
        assert!(close(back.g, c.g), "{} vs {}", back.g, c.g);
        assert!(close(back.b, c.b), "{} vs {}", back.b, c.b);
    }
}
