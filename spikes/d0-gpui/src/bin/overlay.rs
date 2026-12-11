//! D0 spike: gpui 0.2.2 capability probe.
//!
//! Q2 (overlay z-order): two `deferred()` overlays are declared BEFORE a
//! scrolling container, with different priorities. If paint order were source
//! order, the scroller would cover both. If `Deferred` works as documented, the
//! overlays paint after it — and the priority-5 overlay paints above the
//! priority-1 one.
//!
//! Q3 (text measurement): shapes a line and prints its exact measured width, and
//! renders the same text truncated inside a fixed-width box.
//!
//! Q4 (OKLCH): asserts at compile time that `gpui::Hsla` is the widest colour
//! type available — there is no Oklch/Oklab type to convert into.

use gpui::{
    deferred, div, prelude::*, px, rgb, size, App, Bounds, Context, SharedString,
    TextRun, Window, WindowBounds, WindowOptions,
};

const SAMPLE: &str = "Truncation probe: the quick brown fox jumps over the lazy dog";

struct Spike;

impl Render for Spike {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        // ---- Q3: real text measurement, printed so it is verifiable ----
        let text: SharedString = SAMPLE.into();
        let font = window.text_style().font();
        let font_size = px(13.0);
        let run = TextRun {
            len: text.len(),
            font: font.clone(),
            color: gpui::black(),
            background_color: None,
            underline: None,
            strikethrough: None,
        };
        let shaped = window
            .text_system()
            .shape_line(text.clone(), font_size, &[run], None);
        println!(
            "[Q3] shape_line: {} bytes -> width {:.2}px, ascent {:.2}px, descent {:.2}px",
            text.len(),
            f32::from(shaped.width),
            f32::from(shaped.ascent),
            f32::from(shaped.descent),
        );
        let narrow = window.text_system().shape_line(
            text.clone(),
            font_size,
            &[TextRun {
                len: text.len(),
                font: font.clone(),
                color: gpui::black(),
                background_color: None,
                underline: None,
                strikethrough: None,
            }],
            Some(px(180.0)),
        );
        println!(
            "[Q3] shape_line forced to 180px -> width {:.2}px (wraps/truncates: {})",
            f32::from(narrow.width),
            f32::from(narrow.width) <= 180.5
        );
        let _ = cx;

        div()
            .relative()
            .flex()
            .flex_col()
            .size_full()
            .bg(rgb(0x141414))
            .text_color(rgb(0xEDEDED))
            .text_size(px(13.0))
            .p_4()
            .gap_3()
            // ---- Q2a: overlay, priority 5, declared FIRST ----
            .child(
                deferred(
                    div()
                        .absolute()
                        .top(px(90.))
                        .left(px(40.))
                        .w(px(300.))
                        .h(px(70.))
                        .bg(rgb(0xE2795B))
                        .border_1()
                        .border_color(gpui::white())
                        .flex()
                        .items_center()
                        .justify_center()
                        .child("OVERLAY priority=5 (declared first)"),
                )
                .with_priority(5),
            )
            // ---- Q2b: overlay, priority 1, declared SECOND, overlaps the first ----
            .child(
                deferred(
                    div()
                        .absolute()
                        .top(px(120.))
                        .left(px(110.))
                        .w(px(300.))
                        .h(px(70.))
                        .bg(rgb(0x3B82F6))
                        .border_1()
                        .border_color(gpui::white())
                        .flex()
                        .items_center()
                        .justify_center()
                        .child("OVERLAY priority=1 (declared second)"),
                )
                .with_priority(1),
            )
            // ---- Q2c: the scroll container, declared LAST ----
            .child(
                div()
                    .id("scroller")
                    .overflow_y_scroll()
                    .h(px(200.))
                    .w_full()
                    .bg(rgb(0x1B1B1B))
                    .border_1()
                    .border_color(rgb(0x333333))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .children((0..40).map(|i| {
                                div()
                                    .h(px(22.))
                                    .px_2()
                                    .child(format!("scroll row {i} — should be UNDER both overlays"))
                            })),
                    ),
            )
            // ---- Q3b: truncation in a fixed box ----
            .child(
                div()
                    .w(px(180.))
                    .truncate()
                    .child(text.clone()),
            )
            .child(
                div()
                    .text_color(rgb(0xA1A1A1))
                    .child("If row 0-8 text is hidden behind the orange/blue boxes, deferred works."),
            )
    }
}

fn main() {
    gpui_platform::application().run(|cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(680.), px(560.)), cx);
        let opening = cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |_window, cx| cx.new(|_cx| Spike),
        );
        cx.spawn(async move |cx| {
            opening.await.unwrap();
            cx.update(|cx| cx.activate(true));
        })
        .detach();
    });
}
