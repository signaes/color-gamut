use super::*;
use crate::srgb::Srgb;

fn srgb(r: f64, g: f64, b: f64) -> Srgb {
    Srgb { r, g, b }
}

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-9
}

#[test]
fn hwb_anchors() {
    let red = Srgb::from(Hwb {
        h: 0.0,
        w: 0.0,
        b: 0.0,
    });
    assert!(close(red.r, 1.0) && close(red.g, 0.0) && close(red.b, 0.0));
    // Equal whiteness and blackness cancel to the grey between them.
    let grey = Srgb::from(Hwb {
        h: 0.0,
        w: 0.5,
        b: 0.5,
    });
    assert!(close(grey.r, 0.5) && close(grey.g, 0.5) && close(grey.b, 0.5));
    // w + b >= 1 is grey at w / (w + b).
    let light = Srgb::from(Hwb {
        h: 0.0,
        w: 0.75,
        b: 0.5,
    });
    assert!(close(light.r, 0.6) && close(light.g, 0.6) && close(light.b, 0.6));
    // hwb(120, 20%, 20%) = 0.2 + 0.6 * (0, 1, 0).
    let green = Srgb::from(Hwb {
        h: 120.0,
        w: 0.2,
        b: 0.2,
    });
    assert!(close(green.r, 0.2) && close(green.g, 0.8) && close(green.b, 0.2));
}

#[test]
fn hwb_round_trips_for_chromatic_colours() {
    for hwb in [
        Hwb {
            h: 0.0,
            w: 0.0,
            b: 0.0,
        },
        Hwb {
            h: 120.0,
            w: 0.2,
            b: 0.2,
        },
        Hwb {
            h: 210.0,
            w: 0.1,
            b: 0.3,
        },
        Hwb {
            h: 300.0,
            w: 0.4,
            b: 0.05,
        },
    ] {
        let back = Hwb::from(Srgb::from(hwb));
        assert!((back.h - hwb.h).abs() < 1e-9, "{} vs {}", back.h, hwb.h);
        assert!((back.w - hwb.w).abs() < 1e-9, "{} vs {}", back.w, hwb.w);
        assert!((back.b - hwb.b).abs() < 1e-9, "{} vs {}", back.b, hwb.b);
    }
}

#[test]
fn srgb_greys_become_hwb_greys() {
    let grey = Hwb::from(srgb(0.4, 0.4, 0.4));
    assert_eq!(grey.h, 0.0);
    assert!(close(grey.w, 0.4));
    assert!(close(grey.b, 0.6));
    let back = Srgb::from(grey);
    assert!(close(back.r, 0.4) && close(back.g, 0.4) && close(back.b, 0.4));
}
