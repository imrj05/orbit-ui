//! The smallest Orbit UI application. Run with `cargo run -p hello-world`.

use orbit_ui::{gpui::WindowOptions, prelude::*};
fn main() {
    orbit_ui::run(|cx| {
        let opening = cx.open_window(WindowOptions::default(), |window, cx| {
            cx.new(|cx| Root::new(window, cx, || Button::new("hello").label("Hello")))
        });
        cx.spawn(async move |cx| {
            opening.await.expect("open hello window");
            cx.update(|cx| cx.activate(true));
        })
        .detach();
    });
}
