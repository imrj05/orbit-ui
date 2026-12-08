//! Design tokens and the runtime theme engine for Orbit UI.
//!
//! Colours are authored and held in OKLCH, and converted to `gpui::Rgba` once,
//! at theme-resolution time — never per frame. See `docs/decisions/` (ADR 0004)
//! and `PLAN.md` §2 D6 for the colour model.
//!
//! This crate is scaffolding in `0.1.0-alpha.0`: the token types land in M1.
