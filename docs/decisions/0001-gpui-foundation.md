# 0001 — Pin GPUI and own the primitive layer

**Accepted:** 2026-12-09 · **Decisions:** D0, D2

## Decision

Use the official crates.io releases, initially `gpui = "=0.2.2"` and now `gpui = "=0.3.0"` with `gpui_platform = "=0.3.0"` for native startup. Orbit UI re-exports it as `orbit_ui::gpui` so consumers can use the same GPUI types without selecting a separate version.

We considered `gpui-pre` 0.3.16 with `gpui-base` or `gpui-kit` to reuse more primitives. That would tie consumers to an exact third-party snapshot with incompatible types. Stay on official GPUI and own the interaction code we need.

## Evidence and limits

The [D0 spike](../../spikes/README.md) demonstrated the AppKit text-input bridge, deferred overlay stacking, and text measurement. It confirmed Orbit needs its own OKLCH conversion. The [hosted scaffold build](https://github.com/imrj05/orbit-ui/actions/runs/48126037977) compiled GPUI and its Metal shaders. Those results are from 0.2.2; they do not establish native IME behavior in the finished Input or [VoiceOver semantics](../ACCESSIBILITY.md). GPUI 0.3.0 provides an AccessKit bridge and test-enabled pixel readback on macOS. Orbit still uses macOS window capture for visual sign-off until a readback baseline is verified.

## Primitive boundary

For alpha, keep shared focus handles and focus-visible rings, keyboard activation, and hover, press and disabled state resolution in `orbit_components::primitives`. This is a planned module boundary, not a separate crate. Focus trapping, the overlay manager and virtualisation are outside alpha. Revisit extraction only when a second consumer needs the shared code.

## Swap-out plan

1. Change the pinned dependency in the workspace and the standalone GPUI spike, refresh both lockfiles, and preserve the `orbit_ui::gpui` re-export.
2. Port the APIs that cross the boundary: focus and events, Input shaping/IME, rendering and overlays, theme appearance, and SVG asset loading.
3. Rerun the D0 probes and macOS CI. Check a fresh path-only consumer and its dependency tree for a single GPUI. Reverify native IME, accessibility capabilities, and visual baselines before accepting the new pin.
