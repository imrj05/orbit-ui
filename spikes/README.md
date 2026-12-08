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
