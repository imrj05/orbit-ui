//! Does a deferred overlay escape an ANCESTOR scroll container's clip?
//! The overlay is a child of the scrolling column and is positioned above the
//! scroll viewport's top edge. If ~40px of the orange box is visible above the
//! scroller's border, deferred draws are not clipped by ancestors.
use gpui::{
    deferred, div, prelude::*, px, rgb, size, App, Bounds, Context, Window,
    WindowBounds, WindowOptions,
};

struct Spike;

impl Render for Spike {
    fn render(&mut self, _w: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .size_full()
            .bg(rgb(0x141414))
            .text_color(rgb(0xEDEDED))
            .text_size(px(13.0))
            .p_4()
            .gap_4()
            .child("Overlay straddles the scroller BOTTOM edge (120..200 in a 160px viewport).")
            .child(
                div()
                    .id("scroller")
                    .overflow_y_scroll()
                    .h(px(160.))
                    .w_full()
                    .bg(rgb(0x1B1B1B))
                    .border_1()
                    .border_color(rgb(0x555555))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .children((0..5).map(|i| div().h(px(22.)).px_2().child(format!("row {i}"))))
                            // deferred overlay INSIDE the scroller, above its top edge
                            .child(
                                deferred(
                                    div()
                                        .absolute()
                                        .top(px(120.))
                                        .left(px(60.))
                                        .w(px(260.))
                                        .h(px(80.))
                                        .bg(rgb(0xE2795B))
                                        .border_1()
                                        .border_color(gpui::white())
                                        .flex()
                                        .items_center()
                                        .justify_center()
                                        .child("NESTED overlay, top:120 (crosses 160 bottom edge)"),
                                )
                                .with_priority(10),
                            ),
                    ),
            )
            .child("If the orange box is fully visible past the grey border, it escaped the scroll clip.")
    }
}

fn main() {
    gpui_platform::application().run(|cx: &mut App| {
        let b = Bounds::centered(None, size(px(680.), px(420.)), cx);
        let opening = cx.open_window(
            WindowOptions { window_bounds: Some(WindowBounds::Windowed(b)), ..Default::default() },
            |_w, cx| cx.new(|_cx| Spike),
        );
        cx.spawn(async move |cx| {
            opening.await.unwrap();
            cx.update(|cx| cx.activate(true));
        })
        .detach();
    });
}
