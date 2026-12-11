use std::{cell::Cell, rc::Rc};

use gpui::{
    Empty, FontWeight, IntoElement, ParentElement, Pixels, Size, Styled, TestAppContext,
    VisualTestContext, div, point, px, size,
};

use super::{Heading, Text, TextSize};

fn measure(cx: &mut VisualTestContext, width: f32, child: impl IntoElement) -> Size<Pixels> {
    let measured = Rc::new(Cell::new(None));
    let layout = Rc::clone(&measured);
    cx.draw(point(px(0.), px(0.)), size(px(width), px(200.)), |_, _| {
        div()
            .w(px(width))
            .flex()
            .items_start()
            .child(child)
            .on_children_prepainted(move |bounds, _, _| layout.set(Some(bounds[0].size)))
    });
    measured.get().expect("text prepainted")
}

#[gpui::test]
fn text_sizes_and_leading_match_gpui_layout(cx: &mut TestAppContext) {
    let (_, cx) = cx.add_window_view(|_, _| Empty);
    let sample = "Orbit typography";
    for (token, pixels) in [
        (TextSize::Xs, 11.),
        (TextSize::Sm, 12.),
        (TextSize::Base, 13.),
        (TextSize::Md, 14.),
        (TextSize::Lg, 16.),
        (TextSize::Xl, 18.),
        (TextSize::Xl2, 20.),
        (TextSize::Xl3, 24.),
        (TextSize::Xl4, 30.),
    ] {
        let body = measure(cx, 500., Text::new(sample).size(token));
        let heading = measure(cx, 500., Heading::new(sample).size(token));
        // At intrinsic width, the measured glyph advances verify font size separately from leading.
        let native = |leading: f32| {
            div()
                .text_size(px(pixels))
                .line_height(px(pixels * leading))
                .child(sample)
        };
        assert_eq!(
            body,
            measure(cx, 500., native(1.5).font_weight(FontWeight::NORMAL)),
            "{token:?} body"
        );
        assert_eq!(
            heading,
            measure(cx, 500., native(1.25).font_weight(FontWeight::SEMIBOLD)),
            "{token:?} heading"
        );
    }
    assert_eq!(TextSize::default(), TextSize::Base);
    assert_eq!(
        measure(cx, 500., Text::new(sample)),
        measure(cx, 500., Text::new(sample).size(TextSize::Md))
    );
    assert_eq!(
        measure(cx, 500., Heading::new(sample)),
        measure(cx, 500., Heading::new(sample).size(TextSize::Xl))
    );
}

#[gpui::test]
fn truncating_text_stays_on_one_line(cx: &mut TestAppContext) {
    let (_, cx) = cx.add_window_view(|_, _| Empty);
    let sample = "The quick brown fox jumps over the lazy dog";
    let one_line = measure(cx, 500., Text::new(sample));
    let wrapped = measure(cx, 100., Text::new(sample));
    let truncated = measure(cx, 100., Text::new(sample).truncate(true));
    assert!(wrapped.height > one_line.height);
    assert_eq!(truncated.height, one_line.height);
    assert!(truncated.width <= px(100.));
    assert_eq!(
        measure(cx, 500., Heading::new("One\nTwo").truncate(true)),
        measure(cx, 500., Heading::new("One Two"))
    );
}
