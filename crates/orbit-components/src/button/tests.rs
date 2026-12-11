use gpui::{
    KeyDownEvent, KeyUpEvent, KeyboardButton, Keystroke, Modifiers, MouseButton, TestAppContext,
    VisualTestContext, point,
};

use super::*;

#[test]
fn variants_resolve_to_their_theme_roles() {
    let theme = Theme::light();
    for (variant, expected) in [
        (ButtonVariant::Primary, &theme.primary),
        (ButtonVariant::Secondary, &theme.secondary),
        (ButtonVariant::Outline, &theme.outline),
        (ButtonVariant::Ghost, &theme.quiet),
        (ButtonVariant::Destructive, &theme.destructive),
        (ButtonVariant::Link, &theme.link),
        (ButtonVariant::Accent, &theme.accent),
    ] {
        assert!(std::ptr::eq(variant.colors(theme), expected), "{variant:?}");
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Activation {
    Pointer,
    Keyboard(KeyboardButton),
}

struct Buttons {
    activations: Vec<Activation>,
    loading_focus: FocusHandle,
    first_loading: bool,
}

impl Render for Buttons {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let handler = || {
            cx.listener(|this, event: &ClickEvent, _, _| {
                this.activations.push(match event {
                    ClickEvent::Mouse(_) | ClickEvent::Touch(_) => Activation::Pointer,
                    ClickEvent::Keyboard(event) => Activation::Keyboard(event.button),
                });
            })
        };
        div()
            .flex()
            .flex_col()
            .child(
                Button::new("enabled")
                    .label("Enabled")
                    .loading(self.first_loading)
                    .full_width(true)
                    .on_click(handler()),
            )
            .child(
                Button::new("disabled")
                    .label("Disabled")
                    .full_width(true)
                    .disabled(true)
                    .on_click(handler()),
            )
            .child(
                Button::new("loading")
                    .label("Loading")
                    .full_width(true)
                    .loading(true)
                    .track_focus(&self.loading_focus)
                    .on_click(handler()),
            )
    }
}

#[gpui::test]
fn native_pointer_and_keyboard_release_use_the_same_handler(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(|_, cx| Buttons {
        activations: Vec::new(),
        loading_focus: cx.focus_handle(),
        first_loading: false,
    });
    let target = point(px(16.), px(16.));
    let activations =
        |cx: &VisualTestContext| view.read_with(cx, |view, _| view.activations.clone());
    let enter = Keystroke::parse("enter").expect("valid GPUI Enter keystroke");
    let space = Keystroke::parse("space").expect("valid GPUI Space keystroke");

    cx.simulate_event(KeyUpEvent {
        keystroke: enter.clone(),
    });
    cx.simulate_mouse_move(target, None, Modifiers::none());
    cx.simulate_mouse_down(target, MouseButton::Left, Modifiers::none());
    assert!(activations(cx).is_empty());
    assert!(cx.update(|window, app| window.focused(app).is_some()));
    cx.simulate_mouse_up(target, MouseButton::Left, Modifiers::none());
    assert_eq!(activations(cx), [Activation::Pointer]);

    for keystroke in [enter, space] {
        let previous = activations(cx);
        cx.simulate_event(KeyDownEvent {
            keystroke: keystroke.clone(),
            is_held: false,
            prefer_character_input: false,
        });
        assert_eq!(activations(cx), previous);
        cx.simulate_event(KeyUpEvent { keystroke });
    }
    assert_eq!(
        activations(cx),
        [
            Activation::Pointer,
            Activation::Keyboard(KeyboardButton::Enter),
            Activation::Keyboard(KeyboardButton::Space)
        ]
    );
}

#[gpui::test]
fn disabled_skips_focus_and_loading_keeps_focus_without_activation(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(|_, cx| Buttons {
        activations: Vec::new(),
        loading_focus: cx.focus_handle(),
        first_loading: false,
    });
    let loading_focus = view.read_with(cx, |view, _| view.loading_focus.clone());
    let disabled = point(px(16.), px(48.));
    let loading = point(px(16.), px(80.));

    cx.simulate_mouse_move(disabled, None, Modifiers::none());
    cx.simulate_click(disabled, Modifiers::none());
    assert!(cx.update(|window, app| window.focused(app).is_none()));
    press_activation_keys(cx);

    cx.update(|window, cx| window.focus_next(cx)); // Enabled.
    assert!(cx.update(|window, app| window.focused(app).is_some()));
    cx.update(|window, cx| window.focus_next(cx)); // Loading, skipping disabled.
    assert!(cx.update(|window, _| loading_focus.is_focused(window)));
    cx.run_until_parked();

    press_activation_keys(cx);
    cx.simulate_mouse_move(loading, None, Modifiers::none());
    cx.simulate_click(loading, Modifiers::none());
    view.read_with(cx, |view, _| assert!(view.activations.is_empty()));
    assert!(cx.update(|window, _| loading_focus.is_focused(window)));
}

#[gpui::test]
fn pointer_press_is_canceled_if_released_during_loading(cx: &mut TestAppContext) {
    let (view, cx) = cx.add_window_view(|_, cx| Buttons {
        activations: Vec::new(),
        loading_focus: cx.focus_handle(),
        first_loading: false,
    });
    let set_loading = |cx: &mut VisualTestContext, loading| {
        view.update(cx, |view, cx| {
            view.first_loading = loading;
            cx.notify();
        });
        cx.run_until_parked();
    };
    let target = point(px(16.), px(16.));
    let outside = point(px(16.), px(128.));
    let modifiers = Modifiers::none();
    cx.simulate_mouse_move(target, None, modifiers);
    cx.simulate_mouse_down(target, MouseButton::Left, modifiers);
    set_loading(cx, true);
    cx.simulate_mouse_up(target, MouseButton::Left, modifiers);
    set_loading(cx, false);
    cx.simulate_mouse_move(outside, None, modifiers);
    cx.simulate_mouse_down(outside, MouseButton::Left, modifiers);
    cx.simulate_mouse_move(target, Some(MouseButton::Left), modifiers);
    cx.simulate_mouse_up(target, MouseButton::Left, modifiers);
    view.read_with(cx, |view, _| assert!(view.activations.is_empty()));

    set_loading(cx, true);
    cx.simulate_mouse_down(target, MouseButton::Left, modifiers);
    set_loading(cx, false);
    cx.simulate_mouse_up(target, MouseButton::Left, modifiers);
    view.read_with(cx, |view, _| assert!(view.activations.is_empty()));
}

#[gpui::test]
fn button_and_icon_button_expose_names_in_the_tree(cx: &mut TestAppContext) {
    let (_, cx) = cx.add_window_view(|_, _| AccessibilityStory);
    cx.simulate_accessibility_activation();
    cx.run_until_parked();
    let tree = cx.update(|window, _| window.debug_a11y_tree_json().expect("accessibility tree"));
    assert_eq!(tree.matches(r#""role": "Button""#).count(), 2, "{tree}");
    for name in ["Save document", "Close preview"] {
        assert!(tree.contains(&format!(r#""label": "{name}""#)), "{tree}");
    }
    assert!(!tree.contains("Tooltip only"), "{tree}");
}

struct AccessibilityStory;

impl Render for AccessibilityStory {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .child(
                Button::new("save")
                    .label("Save document")
                    .tooltip("Tooltip only")
                    .on_click(|_, _, _| {}),
            )
            .child(crate::IconButton::new("close", div(), "Close preview"))
    }
}

fn press_activation_keys(cx: &mut VisualTestContext) {
    for key in ["enter", "space"] {
        let keystroke = Keystroke::parse(key).expect("valid activation keystroke");
        cx.simulate_event(KeyDownEvent {
            keystroke: keystroke.clone(),
            is_held: false,
            prefer_character_input: false,
        });
        cx.simulate_event(KeyUpEvent { keystroke });
    }
}
