# 0004 — Author colors in OKLCH, render cached sRGB

**Accepted:** 2026-12-09 · **Decision:** D6 (product choice 2026-12-08)

## Decision

Author primitive palette values in OKLCH and derive semantic colors and interaction states before rendering. The coss-aligned neutral presets use achromatic values; Orbit Dark remains warm. Pinned coss sRGB mixes are resolved at theme setup and converted into OKLCH for state derivation. See [design fidelity](../DESIGN-FIDELITY.md). Hover and pressed colors shift lightness; filled accents also adjust chroma. Custom accent foreground and link colors are chosen against the surfaces they appear on.

At theme resolution, use `Rgb::from(Oklch)` for sRGB conversion and gamut mapping, then normalize channels into `gpui::Rgba`, preserving alpha. `colorsys` supplies the CSS Color 4 mapping rather than Orbit maintaining a separate loop. It reduces chroma with a perceptual clipping tolerance; do not substitute naïve clipping or assume the mapped result has identical hue.

The built-in palettes are cached with `LazyLock` after first use. `Theme::with_accent` resolves a custom palette on demand. Rendering reads resolved colors from the installed theme or a cached appearance default; no per-frame OKLCH conversion is needed.

## Alternatives

Hex is useful for interchange but not for deriving perceptually consistent states. Keep `colorsys` 1.2 for its focused OKLCH, CSS and contrast APIs. `palette` 0.7.7 with default features off is the fallback if needed, not a second dependency. A migration would also need to account for the public `Oklch` re-export and accent API.

## Verification

The JSON loader accepts both hex and `oklch()` and exports deterministic hex. The PRD sample passes the export/import round-trip test. Conversion tests match four [published csscolorparser fixtures](https://docs.rs/crate/csscolorparser/0.9.2/source/tests/) within one sRGB byte per channel. An out-of-gamut `oklch(0.85 0.4 190)` accent stays within 1° after mapping. This is a regression bound for that fixture, not for all hues. The [PLAN.md §5.4](../../PLAN.md#54-m0-dependency-tasks) contrast gate tests the currently shipped text and required control pairs, including alpha composition before contrast is measured. Decorative and disabled treatments are excluded.
