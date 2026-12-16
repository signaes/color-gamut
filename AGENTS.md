# Agent instructions for `color-space`

Pure numeric colour math: sRGB ↔ linear ↔ XYZ ↔ Lab/LCh ↔ OKLab/OKLCH, HSL/HWB,
interpolation in a chosen space, ΔE (OKLab and CIEDE2000), WCAG luminance,
contrast ratio and the palette ink picker.

## What belongs here, and what does not

Belongs: colour types with `f64` channels, colour-space conversions, mixing with
hue interpolation, ΔE, WCAG contrast and ink selection. Does not belong: CSS or
hex string parsing (that is `tokens-color` / `mrk-css`), the CSS cascade,
rendering, a CLI, or I/O. Out-of-range channels are the caller's contract; gamut
clamping to sRGB is explicit and documented.

## Rules specific to this crate

- Zero dependencies. `#![forbid(unsafe_code)]`.
- Every matrix, white point and constant is written out and attributed in
  docs/comments (CSS Color 4 uses D50 Lab; OKLab is derived from linear sRGB
  with the published matrices). Do not guess constants from memory — read them
  from `~/Trabalho/Lib/mrk-css/src/css/values/color.rs` and cite the function
  names in the README provenance section.
- Alpha is straight, never premultiplied; mixing inherits CSS Color 4 rules and
  documents what happens with different alphas.
- `to_rgb8` has one explicit rounding rule; conversions never silently clamp
  intermediate values except where the spec says so.
- WCAG thresholds are exported constants: `BODY = 4.5`, `LARGE = 3.0`.
- Tests anchor on reference values: white → OKLab (1, 0, 0), Lab D50 white
  L* = 100, black/white contrast 21, at least three CIEDE2000 pairs from the
  Sharma et al. reference data, OKLCH round-trips within 1e-3.

## Commands

- `./scripts/check.sh` — fmt check, clippy `-D warnings`, tests.

## Layout

```
src/lib.rs        facade and re-exports only
src/<module>.rs   one idea per file; tests in src/<module>/tests.rs
```

## Release policy

Forgejo (`Quiescente/color-space`) is the source of truth. Consumers pin a tag.
