use super::*;
use crate::srgb::Srgb;

const SAMPLES: [Srgb; 6] = [
    Srgb {
        r: 0.0,
        g: 0.0,
        b: 0.0,
    },
    Srgb {
        r: 1.0,
        g: 1.0,
        b: 1.0,
    },
    Srgb {
        r: 0.2,
        g: 0.6,
        b: 0.7,
    },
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
        r: 0.22745098039215686,
        g: 0.22745098039215686,
        b: 0.22745098039215686,
    },
];

#[test]
fn white_sits_on_the_d65_white_point() {
    // CSS Color 4 D65 white: (0.9504559271, 1.0, 1.0890577508).
    let xyz = Xyz::from(Srgb::from_rgb8(255, 255, 255));
    assert!((xyz.x - 0.9504559271).abs() < 1e-9, "{}", xyz.x);
    assert!((xyz.y - 1.0).abs() < 1e-9, "{}", xyz.y);
    assert!((xyz.z - 1.0890577508).abs() < 1e-9, "{}", xyz.z);
}

#[test]
fn black_is_the_origin() {
    let xyz = Xyz::from(Srgb::from_rgb8(0, 0, 0));
    assert_eq!(
        xyz,
        Xyz {
            x: 0.0,
            y: 0.0,
            z: 0.0
        }
    );
}

#[test]
fn srgb_round_trips_through_xyz() {
    for c in SAMPLES {
        let back = Srgb::from(Xyz::from(c));
        assert!((back.r - c.r).abs() < 1e-9, "{} vs {}", back.r, c.r);
        assert!((back.g - c.g).abs() < 1e-9, "{} vs {}", back.g, c.g);
        assert!((back.b - c.b).abs() < 1e-9, "{} vs {}", back.b, c.b);
    }
}

#[test]
fn out_of_gamut_xyz_clamps() {
    let c = Srgb::from(Xyz {
        x: 2.0,
        y: 2.0,
        z: 2.0,
    });
    assert!((0.0..=1.0).contains(&c.r));
    assert!((0.0..=1.0).contains(&c.g));
    assert!((0.0..=1.0).contains(&c.b));
}

#[test]
fn bradford_adaptation_round_trips() {
    // mrk-css keeps the Bradford matrices to seven digits, so the inverse pair loses ~1e-4.
    let v = Xyz {
        x: 0.3,
        y: 0.4,
        z: 0.5,
    };
    let back = d50_to_d65(d65_to_d50(v));
    assert!((back.x - v.x).abs() < 1e-4, "{}", back.x);
    assert!((back.y - v.y).abs() < 1e-4, "{}", back.y);
    assert!((back.z - v.z).abs() < 1e-4, "{}", back.z);
}

#[test]
fn d50_white_adapts_to_d65_white() {
    // mrk-css's D50 white point, adapted back with the lifted inverse matrix.
    let d65 = d50_to_d65(Xyz {
        x: 0.964212,
        y: 1.0,
        z: 0.825188,
    });
    assert!((d65.x - 0.95047).abs() < 2e-4, "{}", d65.x);
    assert!((d65.y - 1.0).abs() < 2e-5, "{}", d65.y);
    assert!((d65.z - 1.08906).abs() < 2e-4, "{}", d65.z);
}
