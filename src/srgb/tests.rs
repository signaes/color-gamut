use super::*;

fn close(a: f64, b: f64, tolerance: f64) -> bool {
    (a - b).abs() <= tolerance
}

#[test]
fn rgb8_round_trips_every_byte() {
    for v in 0..=255u8 {
        assert_eq!(Srgb::from_rgb8(v, v, v).to_rgb8(), [v, v, v]);
    }
}

#[test]
fn to_rgb8_rounds_half_away_from_zero_then_clamps() {
    // 0.5 * 255 = 127.5 -> 128; 0.25 * 255 = 63.75 -> 64; 0.125 * 255 = 31.875 -> 32.
    let c = Srgb {
        r: 0.5,
        g: 0.25,
        b: 0.125,
    };
    assert_eq!(c.to_rgb8(), [128, 64, 32]);
    // Exactly .5 rounds up: 1.5 -> 2, 0.5 -> 1.
    let c = Srgb {
        r: 1.5 / 255.0,
        g: 0.5 / 255.0,
        b: 0.0,
    };
    assert_eq!(c.to_rgb8(), [2, 1, 0]);
    // Out-of-range channels clamp to 0 and 255.
    let c = Srgb {
        r: 1.2,
        g: -0.2,
        b: 2.0,
    };
    assert_eq!(c.to_rgb8(), [255, 0, 255]);
}

#[test]
fn new_rejects_non_finite_channels() {
    assert_eq!(
        Srgb::new(f64::NAN, 0.0, 0.0),
        Err(ColorError::NonFinite { channel: "r" })
    );
    assert_eq!(
        Srgb::new(0.0, f64::INFINITY, 0.0),
        Err(ColorError::NonFinite { channel: "g" })
    );
    assert_eq!(
        Srgb::new(0.0, 0.0, f64::NEG_INFINITY),
        Err(ColorError::NonFinite { channel: "b" })
    );
    assert_eq!(
        Srgb::new(0.1, 0.2, 0.3),
        Ok(Srgb {
            r: 0.1,
            g: 0.2,
            b: 0.3
        })
    );
}

#[test]
fn gamma_round_trips() {
    for step in 0..=100 {
        let c = f64::from(step) / 100.0;
        assert!(close(linear_to_srgb(srgb_to_linear(c)), c, 1e-12));
        assert!(close(srgb_to_linear(linear_to_srgb(c)), c, 1e-12));
    }
}

#[test]
fn linear_anchors() {
    assert!(close(srgb_to_linear(0.0), 0.0, 0.0));
    assert!(close(srgb_to_linear(1.0), 1.0, 1e-12));
    // The linear midpoint encodes to 0.735357, and the linear segment is a plain scale.
    assert!(close(linear_to_srgb(0.5), 0.7353569830524495, 1e-12));
    assert!(close(linear_to_srgb(0.002), 0.002 * 12.92, 1e-15));
    assert!(close(srgb_to_linear(0.03), 0.03 / 12.92, 1e-15));
}

#[test]
fn from_linear_clamps_into_the_gamut() {
    let c = Srgb::from_linear([1.5, -0.2, 0.5]);
    assert!(close(c.r, 1.0, 0.0));
    assert!(close(c.g, 0.0, 0.0));
    assert!(close(c.b, 0.7353569830524495, 1e-12));
}

#[test]
fn from_linear_encoding_of_linear_white_is_white() {
    let c = Srgb::from_linear([1.0, 1.0, 1.0]);
    assert!(close(c.r, 1.0, 1e-12));
    assert!(close(c.g, 1.0, 1e-12));
    assert!(close(c.b, 1.0, 1e-12));
}
