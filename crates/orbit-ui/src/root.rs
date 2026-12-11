use gpui::{
    AnyElement, Context, FocusHandle, FontWeight, InteractiveElement, IntoElement, ParentElement,
    Render, Styled, Window, div, px,
};
use orbit_components::{focus_input_observer, install_focus_tracking};
use orbit_theme::{TextSize, Theme};

/// A window's themed content root, with Tab navigation and keyboard focus rings.
///
/// Create one `Root` per window in an entity. Its factory is called on render;
/// create any stateful child entities once and return cloned handles from the
/// factory. Unless the app installs a [`Theme`] global, the root follows the
/// window's system appearance. Until GPUI sees a pointer press, programmatic
/// focus uses the keyboard ring; afterwards it follows the last input method.
pub struct Root {
    content: Box<dyn Fn() -> AnyElement>,
    focus: FocusHandle,
}

impl Root {
    /// Mounts content and tracks theme and system appearance changes.
    pub fn new<E: IntoElement>(
        window: &mut Window,
        cx: &mut Context<Self>,
        content: impl Fn() -> E + 'static,
    ) -> Self {
        // Either appearance can be selected on the very first frame.
        let _ = (Theme::light(), Theme::dark());
        install_focus_tracking(cx);
        let focus = cx.focus_handle();
        // Put the shell on GPUI's keyboard dispatch path before the first Tab.
        focus.focus(window, cx);
        // Some descendants read Theme directly, so refresh cached views even
        // when their inherited text style has not changed.
        cx.observe_global_in::<Theme>(window, |_, window, _| window.refresh())
            .detach();
        cx.observe_window_appearance(window, |_, window, cx| {
            if !cx.has_global::<Theme>() {
                window.refresh();
            }
        })
        .detach();
        Self {
            content: Box::new(move || content().into_any_element()),
            focus,
        }
    }
}

impl Render for Root {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::get(window, cx);
        div()
            .size_full()
            .bg(theme.background)
            .text_color(theme.foreground)
            .font_family(crate::fonts::ui_family(cx))
            .font_weight(FontWeight::NORMAL)
            .text_size(TextSize::Md.pixels())
            .line_height(px(20.))
            .track_focus(&self.focus)
            .on_key_down(|event, window, cx| {
                let modifiers = event.keystroke.modifiers;
                if event.keystroke.key == "tab"
                    && !modifiers.control
                    && !modifiers.alt
                    && !modifiers.platform
                {
                    if modifiers.shift {
                        window.focus_prev(cx);
                    } else {
                        window.focus_next(cx);
                    }
                    window.prevent_default();
                    cx.stop_propagation();
                }
            })
            .child(focus_input_observer())
            .child((self.content)())
    }
}
