//! Orbit UI Playground. Run with `cargo run -p orbit-playground`.
//!
//! In `0.1.0-alpha.0` this only opens the playground window; the sidebar,
//! stories and theme switcher arrive with the M1 components.

use orbit_ui::gpui::{
    App, Application, Bounds, Context, Window, WindowBounds, WindowOptions, div, px, size,
};
use orbit_ui::prelude::*;

struct Playground;

impl Render for Playground {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .child("Orbit UI Playground")
    }
}

fn main() {
    Application::new().run(|cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(1100.), px(720.)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |_window, cx| cx.new(|_cx| Playground),
        )
        .expect("failed to open the playground window");
        cx.activate(true);
    });
}
