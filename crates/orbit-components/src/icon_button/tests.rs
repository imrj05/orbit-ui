use std::{cell::RefCell, rc::Rc};

use gpui::{
    Bounds, ClickEvent, Context, FocusHandle, IntoElement, KeyDownEvent, KeyUpEvent,
    KeyboardButton, Keystroke, Modifiers, ParentElement, Pixels, Render, Styled, TestAppContext,
    VisualTestContext, Window, div, point, px, size,
};

use orbit_icons::IconName;

use super::IconButton;
use crate::{ButtonVariant, Size};

struct SizeStory {
    button_size: Size,
    bounds: Rc<RefCell<Vec<Bounds<Pixels>>>>,
}

impl Render for SizeStory {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let bounds = Rc::clone(&self.bounds);
        div()
            .flex()
            .children([("ready", false), ("loading", true)].map(|(id, loading)| {
                IconButton::named(id, IconName::Refresh, "Refresh")
                    .variant(ButtonVariant::Outline)
                    .size(self.button_size)
                    .loading(loading)
            }))
            .on_children_prepainted(move |children, _, _| *bounds.borrow_mut() = children)
    }
}

#[gpui::test]
fn icon_button_stays_square_at_every_size_while_loading(cx: &mut TestAppContext) {
    for (button_size, side) in [
        (Size::ExtraSmall, 24.),
        (Size::Small, 28.),
        (Size::Medium, 32.),
        (Size::Large, 36.),
        (Size::ExtraLarge, 40.),
    ] {
        let bounds = Rc::new(RefCell::new(Vec::new()));
        let (_, window) = cx.add_window_view(|_, _| SizeStory {
            button_size,
            bounds: Rc::clone(&bounds),
        });
        window.run_until_parked();
        let bounds = bounds.borrow();
        assert_eq!(bounds.len(), 2);
        assert_eq!(bounds[0].size, size(px(side), px(side)), "{button_size:?}");
        assert_eq!(bounds[1].size, bounds[0].size, "{button_size:?} loading");
    }
}

struct Controls {
    enabled_focus: FocusHandle,
    loading_focus: FocusHandle,
    activations: Vec<Option<KeyboardButton>>,
}

impl Render for Controls {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let button = |id| {
            IconButton::new(id, div().size(px(16.)), "Refresh").on_click(cx.listener(
                |this, event: &ClickEvent, _, _| {
                    this.activations.push(match event {
                        ClickEvent::Mouse(_) | ClickEvent::Touch(_) => None,
                        ClickEvent::Keyboard(event) => Some(event.button),
                    });
                },
            ))
        };
        div()
            .flex()
            .flex_col()
            .child(button("enabled").track_focus(&self.enabled_focus))
            .child(button("disabled").disabled(true))
            .child(
                button("loading")
                    .loading(true)
                    .track_focus(&self.loading_focus),
            )
    }
}

#[gpui::test]
fn icon_button_delegates_activation_and_focus(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(|_, cx| Controls {
        enabled_focus: cx.focus_handle(),
        loading_focus: cx.focus_handle(),
        activations: Vec::new(),
    });
    let click = |cx: &mut VisualTestContext, y| {
        let target = point(px(16.), px(y));
        cx.simulate_mouse_move(target, None, Modifiers::none());
        cx.simulate_click(target, Modifiers::none());
    };
    let press_enter = |cx: &mut VisualTestContext| {
        let keystroke = Keystroke::parse("enter").expect("valid Enter keystroke");
        cx.simulate_event(KeyDownEvent {
            keystroke: keystroke.clone(),
            is_held: false,
            prefer_character_input: false,
        });
        cx.simulate_event(KeyUpEvent { keystroke });
    };

    let assert_activations = |cx: &VisualTestContext, expected: &[Option<KeyboardButton>]| {
        view.read_with(cx, |view, _| assert_eq!(view.activations, expected));
    };
    click(cx, 48.); // Disabled.
    assert!(cx.update(|window, app| window.focused(app).is_none()));
    assert_activations(cx, &[]);

    click(cx, 16.); // Enabled.
    let enabled_focus = view.read_with(cx, |view, _| view.enabled_focus.clone());
    assert!(cx.update(|window, _| enabled_focus.is_focused(window)));
    press_enter(cx);
    let expected = [None, Some(KeyboardButton::Enter)];
    assert_activations(cx, &expected);

    cx.update(|window, cx| window.focus_next(cx)); // Skips disabled.
    let loading_focus = view.read_with(cx, |view, _| view.loading_focus.clone());
    assert!(cx.update(|window, _| loading_focus.is_focused(window)));
    cx.run_until_parked();
    press_enter(cx);
    click(cx, 80.); // Loading.

    assert_activations(cx, &expected);
}
