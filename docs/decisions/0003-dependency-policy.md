# 0003 — Keep the dependency surface small

**Accepted:** 2026-12-09 · **Decision:** D5

## Allowed

- `gpui = "=0.3.0"` supplies the text system, layout and events. `gpui_platform = "=0.3.0"` supplies native app startup and pulls in the renderer; only the facade and standalone spike use it directly. Enable its `font-kit` feature explicitly: without it the macOS backend measures text but does not rasterize glyphs. Keep GPUI's exact pin and re-export rather than allowing conflicting GPUI versions. Use its `test-support` feature only in dev dependencies.
- `colorsys` 1.2 supplies conversions, gamut mapping and contrast. The current lockfile enables no optional `colorsys` dependencies. See [0004](0004-oklch-colour-system.md).
- `serde` (derive) and `serde_json` support the theme schema and JSON loader.
- `unicode-segmentation` 1.13.3 is a direct component dependency for grapheme-aware Input movement and deletion. Use the existing lockfile version.
- Reuse GPUI’s SVG support through its public API instead of depending directly on `usvg` or `resvg`. Locked versions of both are `Apache-2.0 OR MIT`; include them in the M7 attribution review along with asset origins.
- Use `thiserror` for typed theme-validation errors. Defer `image` as a direct dev dependency until there is a PNG diff to run. Consider `smallvec`, `parking_lot`, `itertools`, `strum`, or `schemars` only for a demonstrated need; being transitive is not a reason to add a crate.

Declare crates directly when using their API. Require an ADR for anything outside this policy. Use Rust 1.100.1 or later for this workspace. GPUI 0.3.0 follows stable Rust without an MSRV guarantee and does not compile on the previously tested Rust 1.94.

## Not added

No competing color, icon, animation, or snapshot crate. Use the existing color library, original SVGs, GPUI’s animation wrapper and a future image-based diff. `palette` is a fallback, not a second color engine. No alternate renderer (`egui`, `iced`, `slint`, `dioxus`), webview or JavaScript runtime; this is a native GPUI library. No YAML or TOML themes; JSON is the interchange format. Hex is not the canonical token space, and naïve clipping and render-time color conversion are out of scope.
