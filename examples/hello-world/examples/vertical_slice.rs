//! A path-only consumer using themed components without any app-side styling.

use orbit_ui::{gpui::WindowOptions, prelude::*};

fn main() {
    orbit_ui::run(|cx| {
        let opening =
            cx.open_window(WindowOptions::default(), |window, cx| {
                let name = cx.new(|cx| Input::new(cx, "Untitled project"));
                cx.new(|cx| {
                    Root::new(window, cx, move || {
                        Card::new()
                            .child(CardHeader::new().title("New project"))
                            .child(CardContent::new().child(name.clone()))
                            .child(CardFooter::new().child(
                                Button::new("create").label("Create").on_click(|_, _, _| {}),
                            ))
                    })
                })
            });
        cx.spawn(async move |cx| {
            opening.await.expect("open vertical slice window");
            cx.update(|cx| cx.activate(true));
        })
        .detach();
    });
}
