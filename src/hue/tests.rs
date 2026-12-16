use super::*;

#[test]
fn interpolate_hue_arcs() {
    let mid = |h1, h2, method| interpolate_hue(h1, h2, 0.5, method);
    // 10 -> 350: short way through 0, long way through 180.
    assert!((mid(10.0, 350.0, HueMethod::Shorter) - 0.0).abs() < 1e-12);
    assert!((mid(10.0, 350.0, HueMethod::Longer) - 180.0).abs() < 1e-12);
    assert!((mid(10.0, 350.0, HueMethod::Increasing) - 180.0).abs() < 1e-12);
    assert!((mid(10.0, 350.0, HueMethod::Decreasing) - 0.0).abs() < 1e-12);
    // 350 -> 10: increasing wraps through 360, decreasing passes 180.
    assert!((mid(350.0, 10.0, HueMethod::Increasing) - 0.0).abs() < 1e-12);
    assert!((mid(350.0, 10.0, HueMethod::Decreasing) - 180.0).abs() < 1e-12);
    assert!((mid(350.0, 10.0, HueMethod::Shorter) - 0.0).abs() < 1e-12);
    // A gap under 180 stays direct under every method except longer.
    assert!((mid(0.0, 90.0, HueMethod::Shorter) - 45.0).abs() < 1e-12);
    assert!((mid(0.0, 90.0, HueMethod::Longer) - 225.0).abs() < 1e-12);
    // Longer with no gap goes the full circle; shorter stays put.
    assert!((mid(90.0, 90.0, HueMethod::Longer) - 270.0).abs() < 1e-12);
    assert!((mid(90.0, 90.0, HueMethod::Shorter) - 90.0).abs() < 1e-12);
    // t = 0 is the first hue, t = 1 the second, whatever the arc.
    for method in [
        HueMethod::Shorter,
        HueMethod::Longer,
        HueMethod::Increasing,
        HueMethod::Decreasing,
    ] {
        assert!((interpolate_hue(10.0, 350.0, 0.0, method) - 10.0).abs() < 1e-12);
        assert!((interpolate_hue(10.0, 350.0, 1.0, method) - 350.0).abs() < 1e-12);
    }
    // The result is always in 0..360.
    let h = interpolate_hue(350.0, 10.0, 0.75, HueMethod::Increasing);
    assert!((0.0..360.0).contains(&h), "{h}");
}
