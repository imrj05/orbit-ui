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
//! Orbit UI pins `gpui` exactly (`=0.3.0`). Use the re-exported [`gpui`] rather
//! than adding your own, so your application and Orbit UI share one set of
//! GPUI types.
//!
//! ```no_run
//! use orbit_ui::{gpui::WindowOptions, prelude::*};
//!
//! orbit_ui::run(|cx| {
//!     let opening = cx.open_window(WindowOptions::default(), |window, cx| {
//!         cx.new(|cx| Root::new(window, cx, || Button::new("hello").label("Hello")))
//!     });
//!     cx.spawn(async move |cx| {
//!         opening.await.expect("open hello window");
//!         cx.update(|cx| cx.activate(true));
//!     })
//!     .detach();
//! });
//! ```

mod fonts;
mod root;

pub use gpui;
pub use orbit_components as components;
pub use orbit_icons as icons;
pub use orbit_theme as theme;
pub use root::Root;

/// The bundled Geist Mono face for code and other monospace content.
/// Call [`init`] before requesting this family through GPUI.
pub const MONOSPACE_FONT_FAMILY: &str = "Geist Mono";

/// Starts GPUI with Orbit's bundled fonts, icon assets and editing shortcuts.
///
/// If you configure your own GPUI application, install [`icons::IconAssets`]
/// with `Application::with_assets` and call [`init`] at launch instead.
pub fn run(launch: impl FnOnce(&mut gpui::App) + 'static) {
    gpui_platform::application()
        .with_assets(icons::IconAssets::default())
        .run(|cx| {
            init(cx);
            launch(cx);
        });
}

/// Registers Orbit's bundled fonts and component key bindings in an existing GPUI app.
/// Call at startup before rendering. Calling this again has no effect.
pub fn init(cx: &mut gpui::App) {
    fonts::register(cx);
    components::Input::bind_keys(cx);
}

/// The common imports for an Orbit UI application.
pub mod prelude {
    pub use crate::Root;
    pub use gpui::prelude::*;
    pub use orbit_components::{
        Badge, BadgeVariant, Button, ButtonVariant, Card, CardContent, CardFooter, CardHeader,
        Heading, IconButton, Input, Separator, SeparatorOrientation, Size, Spinner, Text, TextSize,
        TextTone,
    };
    pub use orbit_icons::{Icon, IconAssets, IconName};
    pub use orbit_theme::Density;
}
