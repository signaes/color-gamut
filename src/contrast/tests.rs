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

fn grey(value: u8) -> Srgb {
    Srgb::from_rgb8(value, value, value)
}

#[test]
fn thresholds_are_the_wcag_constants() {
    assert_eq!(BODY, 4.5);
    assert_eq!(LARGE, 3.0);
}

#[test]
fn luminance_of_black_and_white() {
    assert!(
        (luminance(WHITE) - 1.0).abs() < 1e-12,
        "{}",
        luminance(WHITE)
    );
    assert_eq!(luminance(BLACK), 0.0);
    // #777777 linearizes to 0.184475; 0.2126 + 0.7152 + 0.0722 of that is 0.1844.
    assert!((luminance(grey(0x77)) - 0.184475).abs() < 1e-5);
}

#[test]
fn black_on_white_is_the_maximum_ratio() {
    let value = contrast_ratio(BLACK, WHITE);
    assert!((value - 21.0).abs() < 1e-9, "{value}");
    assert_eq!(contrast_ratio(WHITE, BLACK), value);
    assert_eq!(contrast_ratio(WHITE, WHITE), 1.0);
    assert_eq!(contrast_ratio(BLACK, BLACK), 1.0);
    assert!((1.0..=21.0).contains(&value));
}

#[test]
fn passing_preferred_ink_is_kept() {
    let palette = [grey(0x3A), grey(0xBB), WHITE];
    // #3A3A3A on white is 11.37:1, over 4.5:1.
    let chosen = ink(&palette, WHITE, grey(0x3A), BODY);
    assert_eq!(chosen, grey(0x3A));
}

#[test]
fn failing_preferred_ink_reroutes_to_the_strongest_dark_ink() {
    let palette = [grey(0x3A), grey(0xBB), WHITE];
    // #BBBBBB on white is 1.92:1; the darkest ink in the palette wins.
    let chosen = ink(&palette, WHITE, grey(0xBB), BODY);
    assert_eq!(chosen, grey(0x3A));
}

#[test]
fn large_text_is_held_to_the_lower_bar() {
    // #777777 on white is about 4.48:1.
    let ratio = contrast_ratio(grey(0x77), WHITE);
    assert!((ratio - 4.478).abs() < 0.01, "{ratio}");
    let palette = [grey(0x3A), grey(0xBB), WHITE];
    assert_eq!(ink(&palette, WHITE, grey(0x77), LARGE), grey(0x77));
    assert_eq!(ink(&palette, WHITE, grey(0x77), BODY), grey(0x3A));
}

#[test]
fn dark_background_reroutes_to_a_light_ink() {
    let palette = [grey(0x00), grey(0x88), grey(0xF5)];
    let background = grey(0x10);
    // #333333 on #101010 fails 4.5:1; #F5F5F5 (16.4:1) beats #888888 (5.3:1).
    let chosen = ink(&palette, background, grey(0x33), BODY);
    assert_eq!(chosen, grey(0xF5));
    // With a 3:1 bar #888888 still passes but is not the strongest, so #F5F5F5 stays.
    assert_eq!(ink(&palette, background, grey(0x33), LARGE), grey(0xF5));
}

#[test]
fn inks_on_the_wrong_side_are_ignored() {
    // On white, a lighter-than-background ink cannot be chosen even if it were to pass.
    let palette = [WHITE, grey(0xF0), grey(0x3A)];
    let chosen = ink(&palette, WHITE, grey(0xBB), BODY);
    assert_eq!(chosen, grey(0x3A));
}

#[test]
fn strongest_ink_wins_not_first_or_last() {
    let palette = [grey(0x77), grey(0x3A), grey(0x55)];
    let chosen = ink(&palette, WHITE, grey(0xBB), BODY);
    assert_eq!(chosen, grey(0x3A));
}

#[test]
fn nothing_passing_keeps_the_preferred_colour() {
    let palette = [grey(0xBB)];
    assert_eq!(ink(&palette, WHITE, grey(0xBB), BODY), grey(0xBB));
    assert_eq!(ink(&[], WHITE, grey(0xBB), BODY), grey(0xBB));
}

#[test]
fn the_exact_threshold_counts_as_passing() {
    let background = grey(0x80);
    let preferred = grey(0x40);
    let exact = contrast_ratio(preferred, background);
    assert!(exact > 1.0 && exact < 21.0);
    // At minimum == ratio the preferred ink passes; a hair above it reroutes to white
    // (3.95:1 on #808080). The background's luminance is below 0.5, so only lighter
    // inks are considered and a dark ink would not qualify.
    assert_eq!(ink(&[WHITE], background, preferred, exact), preferred);
    assert_eq!(ink(&[WHITE], background, preferred, exact + 1e-9), WHITE);
}
