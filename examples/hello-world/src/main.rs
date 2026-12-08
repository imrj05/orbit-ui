//! The smallest Orbit UI application. Run with `cargo run -p hello-world`.
//!
//! It depends on `orbit-ui` only, and reaches GPUI through Orbit's re-export.

use orbit_ui::gpui::{App, Application, Context, Window, WindowOptions, div};
use orbit_ui::prelude::*;

struct Hello;

impl Render for Hello {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .child("Hello, Orbit UI")
    }
}

fn main() {
    Application::new().run(|cx: &mut App| {
        cx.open_window(WindowOptions::default(), |_window, cx| cx.new(|_cx| Hello))
            .expect("failed to open the hello-world window");
        cx.activate(true);
    });
}
