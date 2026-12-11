//! Shared GPUI interaction policy for Orbit controls.

use std::collections::HashSet;

use gpui::{
    App, BoxShadow, ClickEvent, DispatchPhase, Div, FocusHandle, Global, Hsla, InteractiveElement,
    IntoElement, MouseButton, MouseDownEvent, Pixels, Point, Stateful, StatefulInteractiveElement,
    Styled, Window, WindowId, canvas, px,
};
use orbit_theme::ButtonColors;

#[cfg(test)]
mod tests;

#[derive(Default)]
struct PointerWindows(HashSet<WindowId>);

impl Global for PointerWindows {}

/// Installs the keyboard half of Orbit's focus-visible tracking once per app.
pub fn install_focus_tracking(cx: &mut App) {
    if cx.has_global::<PointerWindows>() {
        return;
    }
    cx.set_global(PointerWindows::default());
    cx.intercept_keystrokes(|_, window, cx| {
        let id = window.window_handle().window_id();
        if !keyboard_focus_visible(window, cx) {
            cx.global_mut::<PointerWindows>().0.remove(&id);
            window.refresh();
        }
    })
    .detach();
    cx.on_window_closed(|cx, id| {
        cx.global_mut::<PointerWindows>().0.remove(&id);
    })
    .detach();
}

/// Mount before interactive content so pointer presses are observed in capture,
/// even if a child stops propagation. Does not take up space or intercept clicks.
pub fn focus_input_observer() -> impl IntoElement {
    canvas(
        |_, _, _| {},
        |_, (), window, _| {
            window.on_mouse_event(|_: &MouseDownEvent, phase, window, cx| {
                if phase == DispatchPhase::Capture
                    && cx.has_global::<PointerWindows>()
                    && keyboard_focus_visible(window, cx)
                {
                    cx.global_mut::<PointerWindows>()
                        .0
                        .insert(window.window_handle().window_id());
                    window.refresh();
                }
            });
        },
    )
    .absolute()
    .size(px(0.))
}

pub(crate) fn keyboard_focus_visible(window: &Window, cx: &App) -> bool {
    cx.try_global::<PointerWindows>()
        .is_none_or(|pointer| !pointer.0.contains(&window.window_handle().window_id()))
}

pub(crate) type ClickHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

type Control = Stateful<Div>;

pub(crate) fn tab_stop(control: Control, focus: Option<&FocusHandle>) -> Control {
    if let Some(focus) = focus {
        control.track_focus(&focus.clone().tab_stop(true))
    } else {
        control.focusable().tab_stop(true)
    }
}

pub(crate) fn focus_ring(color: Hsla, width: Pixels) -> Vec<BoxShadow> {
    vec![BoxShadow {
        color,
        offset: Point::default(),
        blur_radius: px(0.),
        spread_radius: width,
        inset: false,
    }]
}

pub(crate) enum Activation {
    Enabled,
    Loading,
    Disabled,
}

impl Activation {
    pub(crate) fn new(disabled: bool, loading: bool) -> Self {
        match (disabled, loading) {
            (true, _) => Self::Disabled,
            (false, true) => Self::Loading,
            (false, false) => Self::Enabled,
        }
    }

    pub(crate) fn bind(
        self,
        mut control: Control,
        focus: Option<&FocusHandle>,
        colors: ButtonColors,
        handler: Option<ClickHandler>,
    ) -> Control {
        if !matches!(self, Self::Disabled) {
            control = tab_stop(control, focus);
        }
        match self {
            Self::Enabled => {
                if let Some(handler) = handler {
                    // GPUI dispatches pointer, Enter and Space through on_click.
                    control = control
                        .cursor_pointer()
                        .hover(move |style| style.bg(colors.hover))
                        .active(move |style| style.bg(colors.pressed))
                        .on_click(handler);
                }
                control
            }
            Self::Loading | Self::Disabled => {
                // Retain mouse-up cleanup when a control becomes unavailable
                // mid-gesture, without arming new presses while unavailable.
                control
                    .capture_any_mouse_down(|event, _, cx| {
                        if event.button == MouseButton::Left {
                            cx.stop_propagation();
                        }
                    })
                    .on_click(|_, _, _| {})
            }
        }
    }
}
