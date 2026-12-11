use std::{cell::Cell, rc::Rc};

use gpui::{AppContext, Entity, EntityInputHandler, Modifiers, MouseButton, TestAppContext, point};

use super::*;

#[gpui::test]
fn marked_selection_is_relative_to_composition_and_unmark_notifies(cx: &mut TestAppContext) {
    let (input, cx) = cx.add_window_view(|_, cx| Input::new(cx, "Placeholder"));
    let notifications = Rc::new(Cell::new(0));
    let _subscription = input.update(cx, |_, cx| {
        let notifications = notifications.clone();
        cx.observe_self(move |_, _| notifications.set(notifications.get() + 1))
    });
    cx.update(|window, app| {
        input.update(app, |input, cx| {
            input.replace_text_in_range(None, "😀ab!", window, cx);
            input.replace_and_mark_text_in_range(Some(3..4), "に🦀", Some(1..3), window, cx);
            assert_eq!(input.text(), "😀aに🦀!");
            assert_eq!(input.marked_text_range(window, cx), Some(3..6));
            let selection = input.selected_text_range(false, window, cx).unwrap();
            assert_eq!(selection.range, 4..6);
            assert!(!selection.reversed);
            input.set_density(Density::Comfortable, cx);
            assert_eq!(input.marked_text_range(window, cx), Some(3..6));
            assert_eq!(
                input.selected_text_range(false, window, cx).unwrap().range,
                4..6
            );
            let mut actual = None;
            assert_eq!(
                input
                    .text_for_range(4..6, &mut actual, window, cx)
                    .as_deref(),
                Some("🦀")
            );
            assert_eq!(actual, Some(4..6));

            input.replace_and_mark_text_in_range(None, "本", Some(0..1), window, cx);
            assert_eq!(input.text(), "😀a本!");
            assert_eq!(input.marked_text_range(window, cx), Some(3..4));
            assert_eq!(
                input.selected_text_range(false, window, cx).unwrap().range,
                3..4
            );
        });
    });
    let before = notifications.get();
    cx.update(|window, app| {
        input.update(app, |input, cx| {
            input.unmark_text(window, cx);
            assert_eq!(input.marked_text_range(window, cx), None);
            assert_eq!(input.text(), "😀a本!");
        });
    });
    assert_eq!(notifications.get(), before + 1);
}

#[gpui::test]
fn committing_composition_replaces_the_marked_text_not_just_its_selection(cx: &mut TestAppContext) {
    let (input, cx) = cx.add_window_view(|_, cx| Input::new(cx, ""));
    cx.update(|window, app| {
        input.update(app, |input, cx| {
            input.replace_text_in_range(None, "🦀 tail", window, cx);
            input.replace_and_mark_text_in_range(Some(2..2), "にほん", Some(1..2), window, cx);
            input.replace_text_in_range(None, "日本", window, cx);

            assert_eq!(input.text(), "🦀日本 tail");
            assert_eq!(input.marked_text_range(window, cx), None);
            assert_eq!(
                input
                    .selected_text_range(false, window, cx)
                    .map(|selection| selection.range),
                Some(4..4),
            );
        });
    });
}

#[gpui::test]
fn arrow_and_delete_actions_treat_graphemes_as_atomic(cx: &mut TestAppContext) {
    let (input, cx) = cx.add_window_view(|_, cx| {
        Input::bind_keys(cx);
        Input::new(cx, "")
    });
    let family = "👩‍👩‍👧‍👦";
    cx.update(|window, app| {
        input.update(app, |input, cx| {
            input.focus.focus(window, cx);
            input.replace_text_in_range(None, &format!("ae\u{301}{family}z"), window, cx);
        });
    });
    cx.run_until_parked();
    cx.simulate_keystrokes("home right right shift-right");
    input.read_with(cx, |input, _| {
        assert_eq!(&input.text()[input.selection()], family)
    });
    cx.simulate_keystrokes("left delete");
    input.read_with(cx, |input, _| assert_eq!(input.text(), "ae\u{301}z"));
    cx.simulate_keystrokes("backspace");
    input.read_with(cx, |input, _| assert_eq!(input.text(), "az"));
}

struct Pair {
    first: Entity<Input>,
    second: Entity<Input>,
}

impl Render for Pair {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .w(px(100.))
            .flex()
            .flex_col()
            .child(self.first.clone())
            .child(self.second.clone())
    }
}

#[gpui::test]
fn clipboard_shortcuts_edit_only_the_focused_input(cx: &mut TestAppContext) {
    let (pair, cx) = cx.add_window_view(|_, cx| {
        Input::bind_keys(cx);
        Input::bind_keys(cx);
        Pair {
            first: cx.new(|cx| Input::new(cx, "First")),
            second: cx.new(|cx| Input::new(cx, "Second")),
        }
    });
    let (first, second) = pair.read_with(cx, |pair, _| (pair.first.clone(), pair.second.clone()));
    cx.update(|_, app| {
        app.write_to_clipboard(ClipboardItem::new_string("a\r\nb\nc\rd\u{2028}e".into()))
    });
    cx.simulate_keystrokes("secondary-v");
    first.read_with(cx, |input, _| assert!(input.text().is_empty()));
    second.read_with(cx, |input, _| assert!(input.text().is_empty()));

    cx.simulate_click(point(px(20.), px(16.)), Modifiers::none());
    assert!(cx.update(|window, app| first.read(app).focus_handle(app).is_focused(window)));
    cx.simulate_keystrokes("secondary-v secondary-a secondary-c");
    first.read_with(cx, |input, _| assert_eq!(input.text(), "a b c d e"));
    assert_eq!(
        cx.read_from_clipboard()
            .and_then(|item| item.text())
            .as_deref(),
        Some("a b c d e")
    );

    cx.update(|window, cx| window.focus_next(cx));
    assert!(cx.update(|window, app| second.read(app).focus_handle(app).is_focused(window)));
    cx.simulate_keystrokes("secondary-v end shift-home secondary-x");
    second.read_with(cx, |input, _| assert!(input.text().is_empty()));
    cx.simulate_input("z");
    second.read_with(cx, |input, _| assert_eq!(input.text(), "z"));
    first.read_with(cx, |input, _| assert_eq!(input.text(), "a b c d e"));
}

#[gpui::test]
fn dragging_selects_text_and_typing_replaces_it(cx: &mut TestAppContext) {
    let (input, cx) = cx.add_window_view(|_, cx| Input::new(cx, ""));
    cx.update(|window, app| {
        input.update(app, |input, cx| {
            input.replace_text_in_range(None, "Orbit", window, cx);
        });
    });
    cx.run_until_parked();
    let text_bounds = input.read_with(cx, |input, _| {
        input
            .current_geometry()
            .expect("input was painted")
            .clipped_range_bounds(0..5)
    });
    let start = point(text_bounds.right() + px(1.), text_bounds.center().y);
    let end = point(text_bounds.left(), text_bounds.center().y);
    let modifiers = Modifiers::none();
    cx.simulate_mouse_move(start, None, modifiers);
    cx.simulate_mouse_down(start, MouseButton::Left, modifiers);
    cx.simulate_mouse_move(end, Some(MouseButton::Left), modifiers);
    cx.simulate_mouse_up(end, MouseButton::Left, modifiers);
    input.read_with(cx, |input, _| {
        assert_eq!(input.selection(), 0..5);
        assert_eq!(input.caret, 0);
    });
    cx.simulate_input("new");
    input.read_with(cx, |input, _| assert_eq!(input.text(), "new"));
}

#[gpui::test]
fn long_text_scrolls_to_the_active_endpoint(cx: &mut TestAppContext) {
    let (pair, cx) = cx.add_window_view(|_, cx| {
        Input::bind_keys(cx);
        Pair {
            first: cx.new(|cx| Input::new(cx, "First")),
            second: cx.new(|cx| Input::new(cx, "Second")),
        }
    });
    let input = pair.read_with(cx, |pair, _| pair.first.clone());
    let text = "W".repeat(80);
    cx.update(|window, app| {
        input.update(app, |input, cx| {
            input.focus.focus(window, cx);
            input.replace_text_in_range(None, &text, window, cx);
        });
    });
    cx.run_until_parked();
    let first_glyph_width = |cx: &mut gpui::VisualTestContext| {
        input.read_with(cx, |input, _| {
            input
                .current_geometry()
                .unwrap()
                .clipped_range_bounds(0..1)
                .size
                .width
        })
    };
    assert_eq!(first_glyph_width(cx), px(0.));
    cx.simulate_keystrokes("shift-home");
    assert!(first_glyph_width(cx) > px(0.));
    input.read_with(cx, |input, _| {
        assert_eq!(input.caret, 0);
        assert_eq!(input.selection(), 0..text.len());
    });
}
