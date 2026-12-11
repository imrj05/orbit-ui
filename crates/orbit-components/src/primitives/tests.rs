use std::{cell::Cell, rc::Rc};

use gpui::{
    AppContext, Context, Entity, Focusable, Modifiers, ParentElement, Render, TestAppContext, div,
    point,
};

use super::*;
use crate::Input;

struct FieldPreview {
    input: Entity<Input>,
    keyboard_visible: Rc<Cell<bool>>,
}

impl Render for FieldPreview {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.keyboard_visible
            .set(keyboard_focus_visible(window, cx));
        div()
            .w(px(200.))
            .child(focus_input_observer())
            .child(self.input.clone())
    }
}

#[gpui::test]
fn pointer_and_key_input_switch_focus_visibility_only_in_their_window(cx: &mut TestAppContext) {
    let first_visible = Rc::new(Cell::new(false));
    let second_visible = Rc::new(Cell::new(false));
    let preview = |cx: &mut Context<FieldPreview>, keyboard_visible: Rc<Cell<bool>>| {
        install_focus_tracking(cx);
        Input::bind_keys(cx);
        FieldPreview {
            input: cx.new(|cx| Input::new(cx, "Edit")),
            keyboard_visible,
        }
    };
    let (first, first_cx) = cx.add_window_view(|_, cx| preview(cx, first_visible.clone()));
    let mut first_cx = first_cx.clone();
    let (_, second_cx) = cx.add_window_view(|_, cx| preview(cx, second_visible.clone()));
    assert!(first_visible.get() && second_visible.get());

    let target = point(px(16.), px(16.));
    first_cx.simulate_mouse_move(target, None, Modifiers::none());
    assert!(first_visible.get(), "hover does not switch modality");
    first_cx.simulate_click(target, Modifiers::none());
    assert!(
        !first_visible.get(),
        "a pointer press selects the lighter cue"
    );
    assert!(
        second_visible.get(),
        "a different window stays in keyboard mode"
    );

    let input = first.read_with(&first_cx, |view, _| view.input.clone());
    let focused = |cx: &mut gpui::VisualTestContext| {
        cx.update(|window, app| input.read(app).focus_handle(app).is_focused(window))
    };
    assert!(
        focused(&mut first_cx),
        "pointer focus still activates the field"
    );
    second_cx.simulate_keystrokes("tab");
    assert!(
        !first_visible.get(),
        "keyboard activity in a different window is ignored"
    );
    first_cx.simulate_keystrokes("end");
    assert!(
        first_visible.get(),
        "a consumed editing key restores the keyboard ring"
    );
    assert!(focused(&mut first_cx));
    first_cx.simulate_input("z");
    input.read_with(&first_cx, |input, _| assert_eq!(input.text(), "z"));
}
