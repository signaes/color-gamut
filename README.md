# color-space

Pure `f64` colour math: sRGB ↔ linear ↔ XYZ ↔ Lab/LCh ↔ OKLab/OKLCH, HSL/HWB, mixing in a
chosen space with CSS hue arcs, ΔE (OKLab and CIEDE2000), WCAG luminance, contrast ratio and
the palette ink picker. Zero dependencies, no string parsing, no I/O, no CLI,
`#![forbid(unsafe_code)]`.

Version 0.1.0. Forgejo (`Quiescente/color-space`) is the source of truth; consumers pin a tag.

## Conventions

- **Channels.** All channels are `f64`. `Srgb` is straight (non-premultiplied) sRGB in
  `0..=1`; `Xyz` is D65 with `Y = 1`; `Lab`/`LCh` are D50 per CSS Color 4 (L* in `0..=100`);
  `OKLab`/`OKLCh` use Björn Ottosson's axes with `l` in `0..=1`; `Hsl`/`Hwb` use fractions
  `0..=1` and hue in degrees. Out-of-range inputs are the caller's contract.
- **Gamut clamping.** Every conversion *into* `Srgb` clamps each encoded channel to `0..=1`
  after the transfer function (mrk-css `lab_to_srgb` / `oklab_to_srgb` behaviour).
  Conversions into the other spaces never clamp, and `Srgb::to_linear` / `linear_to_srgb` do
  not clamp. `gamut_map_srgb` is the chroma-reduction alternative for out-of-gamut triples.
  `Srgb::from_linear` clamps too, so a caller that wants unclamped linear values keeps them
  as `[f64; 3]`.
- **Alpha.** There is no alpha channel: every colour here is opaque and straight, never
  premultiplied. mrk-css `resolve_color_mix` interpolates alpha straight
  (`alpha_a * (1 - t) + alpha_b * t`) without premultiplying channels, which is a deviation
  from CSS Color 4's premultiplied interpolation; a caller that carries alpha should do the
  same and keep alpha out of `mix`.
- **Rounding.** `Srgb::to_rgb8` clamps to `0..=1`, multiplies by 255 and rounds half away
  from zero (`f64::round`), then casts: `0.5 -> 128`, `0.5 / 255 -> 1`. `from_rgb8` is
  `channel / 255.0`. Both directions round-trip every byte.
- **Hues.** Degrees. Inputs are normalized with `rem_euclid(360.0)`; polar spaces report
  hue `0` when chroma is below `1e-10`.
- **Errors.** `Srgb::new` returns `Result<_, ColorError>` and rejects non-finite channels;
  `ColorError::NonFinite { channel }` is the only error. Nothing panics on caller input.

## API

Types (all `Debug + Clone + Copy + PartialEq`, fields public):

| type | fields | meaning |
| --- | --- | --- |
| `Srgb` | `r, g, b` | straight sRGB, `0..=1` |
| `Xyz` | `x, y, z` | CIE XYZ D65, `Y = 1` at white |
| `Lab` | `l, a, b` | CIE Lab D50, `l` in `0..=100` |
| `LCh` | `l, c, h` | CIE LCh D50, `h` degrees |
| `OKLab` | `l, a, b` | OKLab, `l` in `0..=1` |
| `OKLCh` | `l, c, h` | OKLCH, `h` degrees |
| `Hsl` | `h, s, l` | HSL, `h` degrees, `s`/`l` in `0..=1` |
| `Hwb` | `h, w, b` | HWB, `h` degrees, `w`/`b` in `0..=1` |

Inherent methods:

- `Srgb::new(r, g, b) -> Result<Srgb, ColorError>` — checked construction (finite values).
- `Srgb::from_rgb8(r, g, b) -> Srgb`, `Srgb::to_rgb8(&self) -> [u8; 3]`.
- `Srgb::to_linear(&self) -> [f64; 3]`, `Srgb::from_linear([r, g, b]) -> Srgb`.
- `srgb_to_linear(c) -> f64`, `linear_to_srgb(c) -> f64` (free functions, unclamped).

Conversions are `From` impls in both directions:

- `Xyz <-> Srgb`
- `Lab <-> Xyz` (D65 XYZ in, Bradford D65 → D50 inside), `Lab <-> Srgb`
- `LCh <-> Lab`, `LCh <-> Srgb`
- `OKLab <-> Srgb`, `OKLCh <-> OKLab`, `OKLCh <-> Srgb`
- `Hsl <-> Srgb`, `Hwb <-> Srgb`

Functions and constants:

| item | meaning |
| --- | --- |
| `mix(a, b, t, space, hue) -> Srgb` | `t = 0` is `a`, `t = 1` is `b`: channel blend in `space` (`MixSpace::{Srgb, Hsl, Lab, Lch, Oklab, Oklch}`), hue arc `hue` (`HueMethod::{Shorter, Longer, Increasing, Decreasing}`); `t` not clamped |
| `interpolate_hue(h1, h2, t, method) -> f64` | hue interpolation alone, normalized to `0..360` |
| `delta_e_ok(a: OKLab, b: OKLab) -> f64` | Euclidean OKLab distance |
| `delta_e_2000(a: Lab, b: Lab) -> f64` | CIEDE2000, `kL = kC = kH = 1`, symmetric |
| `luminance(Srgb) -> f64` | WCAG relative luminance, `0..=1` |
| `contrast_ratio(Srgb, Srgb) -> f64` | WCAG ratio, clamped to `1..=21`, symmetric |
| `ink(palette, background, preferred, minimum) -> Srgb` | preferred ink when it passes, else the strongest passing ink on the far side of the background, else preferred |
| `BODY = 4.5`, `LARGE = 3.0` | WCAG thresholds |
| `gamut_map_srgb(r, g, b, max_iters) -> Srgb` | OKLCH chroma bisection into the sRGB gamut |
| `ColorError` | `NonFinite { channel: &'static str }` |

`ink` returns `preferred` when its ratio reaches `minimum`. Otherwise it considers palette
entries whose luminance is strictly on the far side of the background (`<` when the
background luminance is above `0.5`, `>` otherwise) and whose ratio reaches `minimum`, and
returns the one with the highest ratio; the earliest entry wins a tie. If nothing passes,
or the palette is empty, `preferred` is returned. This is design_bridge's rule with
`BTreeMap<String, String>` replaced by `&[Srgb]` (ties there followed key order).

```rust
use color_space::{BODY, Hsl, MixSpace, HueMethod, OKLab, Srgb, contrast_ratio, ink, mix};

let red = Srgb { r: 1.0, g: 0.0, b: 0.0 };
let oklab = OKLab::from(red);
assert!((oklab.l - 0.62796).abs() < 1e-4);

let mid = mix(red, Srgb { r: 0.0, g: 0.0, b: 1.0 }, 0.5, MixSpace::Hsl, HueMethod::Shorter);
assert_eq!(mid.to_rgb8(), [255, 0, 255]);

let white = Srgb::from_rgb8(255, 255, 255);
let palette = [Srgb::from_rgb8(0x3A, 0x3A, 0x3A), Srgb::from_rgb8(0xBB, 0xBB, 0xBB)];
assert_eq!(ink(&palette, white, palette[1], BODY), palette[0]);
assert!((contrast_ratio(Srgb { r: 0.0, g: 0.0, b: 0.0 }, white) - 21.0).abs() < 1e-9);

let back = Srgb::from(Hsl::from(red));
assert!((back.r - red.r).abs() < 1e-9);
```

## Tests

`cargo test` runs 62 unit tests (one `src/<module>/tests.rs` per module) plus one doc example. Anchors:

- OKLab white `(1, 0, 0)` within `1e-6`, black `(0, 0, 0)`; sRGB red OKLCH `(0.62796, 0.25768, 29.234)`
  (CSS Color 4).
- Lab D50 white `L* = 100` (a, b within 0.05; the lifted 7-digit matrices leave ~0.016),
  sRGB red `lab(54.29 80.81 69.88)`.
- OKLCH round-trips within `1e-3`; Lab/LCh round-trips within `1e-3` (same 7-digit reason).
- CIEDE2000 against all 34 published pairs of Sharma, Wu & Dalal (2005), tolerance `1e-4`,
  plus symmetry; data source `ciede2000testdata.txt` (Gaurav Sharma, University of Rochester),
  cited in `src/delta_e/tests.rs`.
- Black/white contrast 21; `#777777` on white 4.478; ink rerouting on light and dark
  backgrounds, wrong-side inks ignored, nothing-passing fallback, exact-threshold pass.
- Mix midpoints: sRGB midpoint 0.5; OKLab black/white midpoint `L = 0.5` → sRGB `0.388573`;
  HSL red/blue shorter arc → magenta, longer arc → green; hue arcs for all four methods.

## Provenance

Lifted from `~/Trabalho/Lib/mrk-css/src/css/values/color.rs` (read-only source), converted
from `f32` to `f64`, with the CSS parser and value wrappers left behind:

| this crate | source function | source lines |
| --- | --- | --- |
| `srgb_to_linear`, `linear_to_srgb` | `srgb_to_linear`, `srgb_gamma`, `srgb_inv_gamma` | 538-553, 798-804 |
| `From<Hsl> for Srgb` | `hsl_to_srgb` | 557-572 |
| `From<Srgb> for Hsl` | `srgb_to_hsl` | 574-599 |
| `From<Hwb> for Srgb` | `hwb_to_srgb` | 603-613 |
| `From<Xyz> for Srgb`, matrices | `lab_to_linear_srgb` (XYZ → linear sRGB, Bradford D50 → D65) | 661-704 |
| `From<Srgb> for Xyz`, matrices | `srgb_to_lab` (linear sRGB → XYZ D65, Bradford D65 → D50) | 619-658 |
| `From<Xyz> for Lab`, `From<Lab> for Xyz` | `srgb_to_lab`, `lab_to_linear_srgb` | 619-704 |
| `From<Lab> for LCh`, `From<LCh> for Lab` | `lab_to_lch`, `lch_to_lab` | 715-731 |
| `From<Srgb> for OKLab` | `srgb_to_oklab` | 739-753 |
| `oklab_to_linear_srgb`, `From<OKLab> for Srgb` | `oklab_to_linear_srgb`, `oklab_to_srgb` | 756-776 |
| `From<OKLab> for OKLCh`, `From<OKLCh> for OKLab` | `oklab_to_oklch`, `oklch_to_oklab` | 778-794 |
| `luminance` | `relative_luminance` | 808-813 |
| `contrast_ratio` | `contrast_ratio` | 817-822 |
| `interpolate_hue`, `HueMethod` | `interpolate_hue`, `ColorMixMethod` | 855-888, 1238-1248 |
| `mix`, `MixSpace` | `resolve_color_mix` (branches per `ColorMixSpace`), `ColorMixSpace` | 899-1002, 1263-1277 |
| `gamut_map_srgb` | `gamut_map_srgb` | 1008-1045 |
| `to_rgb8` | `Color::into_rgb` rounding | 310-322 |

Lifted from `~/Trabalho/Lib/design_bridge/src/insular/contrast.rs`:

| this crate | source | source lines |
| --- | --- | --- |
| `BODY`, `LARGE` | same constants | 11-14 |
| `luminance` | `luminance` (coefficients, threshold) | 33-43 |
| `contrast_ratio` | `ratio` | 46-50 |
| `ink` | `ink` | 57-83 |

Constants and their attribution:

- sRGB transfer thresholds `0.04045` / `0.0031308`, exponents `2.4`, `1.055`, `0.055`,
  `12.92`: mrk-css `srgb_to_linear`, `srgb_inv_gamma`; WCAG luminance coefficients
  `0.2126`, `0.7152`, `0.0722`: design_bridge `luminance`.
- Linear sRGB → XYZ D65 and inverse matrices: mrk-css `srgb_to_lab` (625-627) and
  `lab_to_linear_srgb` (700-702), CSS Color 4 values.
- Bradford D65 ↔ D50 matrices: mrk-css `srgb_to_lab` (630-632) and `lab_to_linear_srgb`
  (695-697).
- Lab white point D50 `(0.964212, 1.0, 0.825188)`, `EPSILON = 216/24389`,
  `KAPPA = 24389/27`: mrk-css `srgb_to_lab` (636-640) and `lab_to_linear_srgb` (663-667).
- OKLab matrices: mrk-css `srgb_to_oklab` (743-751) and `oklab_to_linear_srgb` (757-765),
  Björn Ottosson's published values adopted by CSS Color 4.
- `mix` space list and defaults (`Oklch` default, `Shorter` default), `1e-6` gamut slack and
  the OKLCH chroma bisection with unclamped linear-sRGB output: mrk-css `ColorMixSpace`,
  `gamut_map_srgb`.

Deliberate differences from the sources:

- Pixel round-trip order is clamp → scale → round; mrk-css rounds and clamps after scaling.
  Same bytes for all inputs in `0..=1`.
- `From<Srgb> for Hwb` is new: the inverse of the lifted `hwb_to_srgb` per CSS Color 4, not
  present in mrk-css.
- HSL saturation and lightness are fractions `0..=1` here; mrk-css passes percentages.
- Hue inputs and `interpolate_hue` use `rem_euclid(360.0)`; mrk-css fed `h` directly into
  `% 12.0` and fixed negative interpolation results with a single `+ 360.0`.
- `contrast_ratio` clamps to `1..=21`; mrk-css and design_bridge return the raw quotient.
- `ink` takes `&[Srgb]` and `Srgb` by value (no hex parsing, no `BTreeMap`), and resolves
  ties by palette order.
- `Srgb::new` rejects non-finite channels; `f32` became `f64` throughout, so tolerances on
  the 7-digit matrices are tighter than the original tests' `f32` margins.

Not lifted: hex, named-colour, `color()`/`color-mix()`/`color-contrast()` parsing, `Ident`,
`Percentage`, `Angle`, `calc()` handling, `Display`, `ColorKind`, `Cursor`, named-colour
tables, system colours, and design_bridge's `rgb(hex)` parser.

## Commands

- `./scripts/check.sh` — `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings`,
  `cargo test`. If cargo is not on `PATH`, the script prepends `$HOME/.cargo/bin`.

## License

MIT (see `LICENSE-MIT`).
