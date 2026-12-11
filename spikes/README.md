# Spikes

Throwaway probes that settle a foundation question. Each is a standalone Cargo
project (its own `[workspace]` and lockfile), excluded from the Orbit UI
workspace, never published, and never depended on.

## `d0-gpui/` — D0 GPUI foundation, run 2026-12-08

Results are recorded in `PLAN.md` §2 (D0 spike results). Re-run whenever the
`gpui` pin changes:

```bash
cd spikes/d0-gpui
cargo run --bin overlay          # overlay z-order above a scroll container
cargo run --bin overlay_nested   # deferred child escaping an ancestor clip
cargo run --bin ime              # text input + IME
cargo run --bin ime_marked       # preset marked range renders underlined
```

`src/bin/ime.rs` and `src/bin/ime_marked.rs` are adapted from gpui's
`examples/input.rs` (Copyright Zed Industries, Inc., Apache-2.0).

## Pixel capture — M0 spike 3

GPUI 0.2.2 did not provide window pixel readback. GPUI 0.3.0 adds
`Window::render_to_image()` with `test-support` and a macOS implementation,
but Orbit has not validated it for baselines. For M1, capture the actual
playground window on a Mac:

1. Run `cargo run -p orbit-playground`. Keep the default window size and use the
   same display scale for each capture.
2. Select the story in the sidebar and set the control state. Choose **Neutral light**,
   **Neutral dark**, or **Custom accent** in the theme bar. Use synthetic values only.
3. Use the macOS Screenshot toolbar (`Shift-Command-5`, **Capture Selected
   Window**) and select only the playground. Save a PNG per theme and state.
   Record the commit, macOS version, display scale, and state with the captures.

To verify live appearance switching, leave the playground open and select
**System**. Switch between Light and Dark in macOS System Settings → Appearance
and confirm the preview updates both ways. Then select **Orbit Dark** and
confirm that further macOS appearance changes no longer affect the preview.

## M1 native sign-off

Use the same build for these checks. Record the screenshot paths and note any failures.

| Story | What to verify |
|---|---|
| Button and IconButton | Inspect all Button sizes and variants in default, hover, pressed, pointer-focused, keyboard-focused, disabled, and loading states. Check spacing across densities and confirm the bundled icons stay centered and use the control's foreground. |
| Input | Compare placeholder, focus, and selection in all three densities. Type, drag-select, copy, Tab to the second field, and paste. With Japanese Hiragana, type `nihongo`, open the candidate panel, and commit `日本語`; confirm the panel stays near the caret and the text is inserted once, without marked styling. |
| Typography and Icon | Inspect all nine sizes in Text, heading hierarchy, the Geist Mono specimen, and the icon gallery for glyph fallback, sizing, and tint. |
| Card, Separator, Badge, Spinner | Review each story in light, dark, and custom accent. Check Spinner's Start, Stop, and Reduced Motion controls. |

Compare representative screenshots with the [pinned coss reference](../docs/DESIGN-FIDELITY.md), accounting for the documented native deviations. Screenshots do not verify interaction, and headless tests do not replace this pass. Leave the affected gates open until the results are recorded.
