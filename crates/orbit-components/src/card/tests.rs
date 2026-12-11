use std::{cell::Cell, rc::Rc};

use gpui::{
    Bounds, Canvas, Div, Empty, IntoElement, ParentElement, Pixels, Styled, TestAppContext, canvas,
    div, point, px, size,
};

use super::{Card, CardContent, CardFooter, CardHeader};

type Measurement = Rc<Cell<Option<Bounds<Pixels>>>>;

fn measure_child(child: impl IntoElement, measurement: &Measurement) -> Div {
    let measurement = Rc::clone(measurement);
    div()
        .child(child)
        .on_children_prepainted(move |bounds, _, _| {
            assert_eq!(bounds.len(), 1);
            measurement.set(Some(bounds[0]));
        })
}

fn probe(measurement: &Measurement) -> Canvas<()> {
    let measurement = Rc::clone(measurement);
    canvas(
        move |bounds, _, _| measurement.set(Some(bounds)),
        |_, _, _, _| {},
    )
    .h(px(12.))
}

#[gpui::test]
fn card_sections_stack_in_order_and_footer_children_form_a_row(cx: &mut TestAppContext) {
    let (_, cx) = cx.add_window_view(|_, _| Empty);
    let [header, body, first, second] = std::array::from_fn(|_| Measurement::default());
    cx.draw(point(px(0.), px(0.)), size(px(200.), px(240.)), |_, _| {
        div().child(
            Card::new()
                .child(measure_child(
                    CardHeader::new().title("Storage").description("Local disk"),
                    &header,
                ))
                .child(CardContent::new().child(probe(&body)))
                .child(
                    CardFooter::new()
                        .child(probe(&first).w(px(24.)))
                        .child(probe(&second).w(px(32.))),
                ),
        )
    });

    let [header, body, first, second] = [header, body, first, second]
        .map(|measurement| measurement.get().expect("section prepainted"));
    assert_eq!(header.origin, point(px(25.), px(25.)));
    assert_eq!(
        body.origin,
        point(header.origin.x, header.bottom() + px(16.))
    );
    assert_eq!(first.origin, point(body.origin.x, body.bottom() + px(16.)));
    assert_eq!(second.origin, point(first.right() + px(8.), first.origin.y));
}

#[gpui::test]
fn content_only_card_has_only_padding_and_border_around_body(cx: &mut TestAppContext) {
    let (_, cx) = cx.add_window_view(|_, _| Empty);
    let card = Measurement::default();
    let body = Measurement::default();
    cx.draw(point(px(0.), px(0.)), size(px(200.), px(240.)), |_, _| {
        measure_child(
            Card::new().child(CardContent::new().child(probe(&body))),
            &card,
        )
    });

    let card = card.get().expect("card prepainted");
    let body = body.get().expect("body prepainted");
    let inset = px(25.); // 24px padding plus 1px border.
    assert_eq!(body.origin, card.origin + point(inset, inset));
    assert_eq!(body.right(), card.right() - inset);
    assert_eq!(body.bottom(), card.bottom() - inset);
}
