//! **Orbit UI — beautiful interfaces, native by design.**
//!
//! A composable, themeable component library for desktop applications built
//! with Rust and [GPUI](https://crates.io/crates/gpui). This is the single
//! consumer-facing crate: depend on `orbit-ui` alone and reach everything else
//! through the re-exports below.
//!
//! ```toml
//! [dependencies]
//! orbit-ui = { path = "../orbit-ui/crates/orbit-ui" }
//! ```
//!
//! Orbit UI pins `gpui` exactly (`=0.2.2`). Use the re-exported [`gpui`] rather
//! than adding your own, so your application and Orbit UI share one set of
//! GPUI types.

pub use gpui;
pub use orbit_components as components;
pub use orbit_icons as icons;
pub use orbit_theme as theme;

/// The common imports for an Orbit UI application.
///
/// Currently re-exports GPUI's own prelude; Orbit components join it as they
/// ship.
pub mod prelude {
    pub use gpui::prelude::*;
}
