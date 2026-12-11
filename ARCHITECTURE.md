# Orbit UI architecture

Orbit UI is a macOS-first, native Rust component library built on the exact GPUI 0.3.0 pin. Consumers depend on `orbit-ui` and use its GPUI re-export to share the same types.

| Workspace path | Responsibility |
|---|---|
| [`crates/orbit-ui`](crates/orbit-ui) | Public facade and prelude; re-exports GPUI, components, themes, and icons. |
| [`crates/orbit-components`](crates/orbit-components) | Themed controls and layout components. Uses the theme and icon crates directly. |
| [`crates/orbit-theme`](crates/orbit-theme) | Author palette values in OKLCH, resolve them to cached sRGB, and expose semantic colors and the typography scale. |
| [`crates/orbit-icons`](crates/orbit-icons) | Typed SVG icons, bundled assets, and custom icon-pack registration. Composes with the host asset source and uses GPUI for rasterization. |
| [`apps/playground`](apps/playground) | Sidebar navigation, one live story per alpha component, and persistent theme selection. Consumes only the facade. |
| [`examples/hello-world`](examples/hello-world) | Minimal path-dependency consumer and a Button/Card/Input example. `scripts/check-path-consumer.sh` builds both outside the workspace without its lockfile. |

[`spikes/`](spikes) contains standalone probes. They are excluded from the workspace and are not runtime dependencies.

## Runtime flow

`orbit_ui::run` starts the native backend through `gpui_platform` and installs `IconAssets` before launch and calls `orbit_ui::init` to register bundled Inter and Geist Mono and bind Input's editing shortcuts. The [design fidelity notes](docs/DESIGN-FIDELITY.md) pin the coss reference and record the native deviations. The playground and hello-world mount content in a `Root`, which applies theme colors and handles Tab traversal. Theme selection installs a resolved GPUI app global; `Root` observes theme and window appearance changes. Components read it with `Theme::get`; without a global, the current window appearance selects a cached light or dark theme. Icons inherit the surrounding text tint. Most components are `RenderOnce`; Input retains text, focus, and selection in a GPUI entity and uses [`input/element.rs`](crates/orbit-components/src/input/element.rs) and [`input/ime.rs`](crates/orbit-components/src/input/ime.rs) to bridge painting and platform text input.

## Planned boundaries and verification

The [alpha component list](docs/decisions/0002-release-scope.md) is implemented but not signed off. The JSON theme loader and registry resolve color overrides before rendering; other imported settings are kept for export only. Button, IconButton, and Input have explicit density controls; JSON density is preserved for export but does not change runtime spacing. Shared tab-stop and focus-ring helpers live in `orbit_components::primitives`, alongside native activation policy. Input owns its editing behavior. Root installs window-local input tracking; keyboard navigation gets a stronger focus ring, while pointer focus keeps a lighter cue. The motion engine and managed overlays are later milestones.

GPUI tests exercise editing, layout, and interaction. Use the running playground for visual baselines and native IME checks. Button and IconButton expose native semantics through GPUI 0.3.0's AccessKit bridge. Orbit does not yet use GPUI's pixel readback for screenshot tests. See [documented limits](docs/ACCESSIBILITY.md). `PLAN.md` tracks the verification gates.
