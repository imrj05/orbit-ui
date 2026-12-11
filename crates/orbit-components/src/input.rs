use std::ops::Range;

use gpui::{
    App, ClipboardItem, Context, CursorStyle, FocusHandle, Focusable, FontWeight, Global,
    InteractiveElement, IntoElement, KeyBinding, MouseButton, MouseDownEvent, MouseMoveEvent,
    ParentElement, Render, SharedString, Styled, Window, actions, div, px,
};
use orbit_theme::{Density, TextSize, Theme};
use unicode_segmentation::UnicodeSegmentation;

use crate::{
    chrome::{RADIUS_LG, surface_shadow},
    primitives::{focus_ring, keyboard_focus_visible, tab_stop},
};

mod element;
mod ime;
#[cfg(test)]
mod tests;

use element::{InputLine, LineGeometry};
use ime::single_line;

const KEY_CONTEXT: &str = "OrbitInput";
struct InputKeysBound;
impl Global for InputKeysBound {}

actions!(
    orbit_input,
    [
        Left,
        Right,
        Home,
        End,
        SelectLeft,
        SelectRight,
        SelectHome,
        SelectEnd,
        SelectAll,
        Backspace,
        Delete,
        Copy,
        Cut,
        Paste,
    ]
);

/// A stateful, single-line text field. Create it in a GPUI entity and retain the entity
/// across renders. Call [`Self::bind_keys`] at app startup to enable editing shortcuts.
///
/// Text and composition are handled by GPUI's platform text-input bridge. Native macOS
/// IME interaction and screen-reader behavior are unverified; no native accessibility
/// role or label is set. Undo/redo and word movement are not implemented.
///
/// ```
/// use gpui::{App, AppContext, Entity};
/// use orbit_components::Input;
///
/// fn project_name_field(cx: &mut App) -> Entity<Input> {
///     Input::bind_keys(cx);
///     cx.new(|cx| Input::new(cx, "Untitled project"))
/// }
/// ```
pub struct Input {
    focus: FocusHandle,
    text: String,
    placeholder: SharedString,
    density: Density,
    // Selection endpoints are UTF-8 byte offsets. Only the platform bridge uses UTF-16.
    anchor: usize,
    caret: usize,
    marked: Option<Range<usize>>,
    geometry: Option<LineGeometry>,
    dragging: bool,
}

impl Input {
    /// Creates an empty field with the given placeholder text.
    pub fn new(cx: &mut Context<Self>, placeholder: impl Into<SharedString>) -> Self {
        let placeholder = placeholder.into();
        Self {
            focus: cx.focus_handle().tab_stop(true),
            text: String::new(),
            placeholder: match single_line(&placeholder) {
                std::borrow::Cow::Borrowed(_) => placeholder,
                std::borrow::Cow::Owned(text) => text.into(),
            },
            density: Density::default(),
            anchor: 0,
            caret: 0,
            marked: None,
            geometry: None,
            dragging: false,
        }
    }

    /// Updates control spacing without changing the input's contents or selection.
    pub fn set_density(&mut self, density: Density, cx: &mut Context<Self>) {
        if self.density != density {
            self.density = density;
            cx.notify();
        }
    }

    /// Registers the default shortcuts once per app, scoped to focused Orbit inputs.
    /// Clipboard and Select All use Command on macOS and Control elsewhere.
    pub fn bind_keys(cx: &mut App) {
        if cx.has_global::<InputKeysBound>() {
            return;
        }
        cx.set_global(InputKeysBound);
        let scope = Some(KEY_CONTEXT);
        let [select_all, copy, cut, paste] = if cx.platform_info().is_mac() {
            ["cmd-a", "cmd-c", "cmd-x", "cmd-v"]
        } else {
            ["ctrl-a", "ctrl-c", "ctrl-x", "ctrl-v"]
        };
        cx.bind_keys([
            KeyBinding::new("left", Left, scope),
            KeyBinding::new("right", Right, scope),
            KeyBinding::new("home", Home, scope),
            KeyBinding::new("end", End, scope),
            KeyBinding::new("shift-left", SelectLeft, scope),
            KeyBinding::new("shift-right", SelectRight, scope),
            KeyBinding::new("shift-home", SelectHome, scope),
            KeyBinding::new("shift-end", SelectEnd, scope),
            KeyBinding::new("backspace", Backspace, scope),
            KeyBinding::new("delete", Delete, scope),
            KeyBinding::new(select_all, SelectAll, scope),
            KeyBinding::new(copy, Copy, scope),
            KeyBinding::new(cut, Cut, scope),
            KeyBinding::new(paste, Paste, scope),
        ]);
    }

    /// Returns the current contents, including any active composition.
    pub fn text(&self) -> &str {
        &self.text
    }

    fn selection(&self) -> Range<usize> {
        self.anchor.min(self.caret)..self.anchor.max(self.caret)
    }

    fn set_caret(&mut self, caret: usize, extend: bool, cx: &mut Context<Self>) {
        if !extend {
            self.anchor = caret;
        }
        self.caret = caret;
        self.marked = None;
        cx.notify();
    }

    fn previous_boundary(&self, offset: usize) -> usize {
        self.text
            .grapheme_indices(true)
            .rev()
            .find_map(|(start, _)| (start < offset).then_some(start))
            .unwrap_or(0)
    }

    fn next_boundary(&self, offset: usize) -> usize {
        self.text
            .grapheme_indices(true)
            .find_map(|(start, _)| (start > offset).then_some(start))
            .unwrap_or(self.text.len())
    }

    fn boundary_at_or_before(&self, offset: usize) -> usize {
        if offset == self.text.len() {
            offset
        } else {
            self.previous_boundary(offset + 1)
        }
    }

    fn boundary_at_or_after(&self, offset: usize) -> usize {
        if offset == 0 {
            0
        } else {
            self.next_boundary(offset - 1)
        }
    }

    fn move_horizontal(&mut self, right: bool, extend: bool, cx: &mut Context<Self>) {
        let selection = self.selection();
        let offset = match (right, extend || selection.is_empty()) {
            (false, true) => self.previous_boundary(self.caret),
            (true, true) => self.next_boundary(self.caret),
            (false, false) => self.boundary_at_or_before(selection.start),
            (true, false) => self.boundary_at_or_after(selection.end),
        };
        self.set_caret(offset, extend, cx);
    }

    fn delete(&mut self, forward: bool, cx: &mut Context<Self>) {
        let mut range = self.selection();
        if range.is_empty() {
            if forward {
                range.end = self.next_boundary(self.caret);
            } else {
                range.start = self.previous_boundary(self.caret);
            }
        }
        if !range.is_empty() {
            // A platform selection can start or end inside a grapheme cluster.
            range = self.boundary_at_or_before(range.start)..self.boundary_at_or_after(range.end);
            self.replace(range, "", cx);
        }
    }

    fn replace(&mut self, range: Range<usize>, text: &str, cx: &mut Context<Self>) {
        let end = range.start + text.len();
        self.text.replace_range(range, text);
        self.set_caret(end, false, cx);
    }

    fn select_all(&mut self, cx: &mut Context<Self>) {
        self.anchor = 0;
        self.set_caret(self.text.len(), true, cx);
    }

    fn copy(&self, cx: &mut App) {
        let selection = self.selection();
        if !selection.is_empty() {
            cx.write_to_clipboard(ClipboardItem::new_string(self.text[selection].to_owned()));
        }
    }

    fn cut(&mut self, cx: &mut Context<Self>) {
        let selection = self.selection();
        if !selection.is_empty() {
            self.copy(cx);
            self.replace(selection, "", cx);
        }
    }

    fn paste(&mut self, cx: &mut Context<Self>) {
        if let Some(text) = cx.read_from_clipboard().and_then(|item| item.text()) {
            self.replace(self.replacement_range(None), &single_line(&text), cx);
        }
    }

    fn on_mouse_down(
        &mut self,
        event: &MouseDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.focus.focus(window, cx);
        self.dragging = true;
        self.set_caret(self.index_at_x(event.position.x), event.modifiers.shift, cx);
    }

    fn on_mouse_move(
        &mut self,
        event: &MouseMoveEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.dragging
            && event.pressed_button == Some(MouseButton::Left)
            && self.focus.is_focused(window)
        {
            self.set_caret(self.index_at_x(event.position.x), true, cx);
        }
    }

    fn end_drag(&mut self) {
        self.dragging = false;
    }
}

impl Focusable for Input {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Render for Input {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::get(window, cx);
        let focus = theme.focus;
        let keyboard = keyboard_focus_visible(window, cx);
        let spacing = self.density.spacing_delta();
        tab_stop(div().id("orbit-input"), Some(&self.focus))
            .key_context(KEY_CONTEXT)
            .cursor(CursorStyle::IBeam)
            .on_action(cx.listener(|this, _: &Left, _, cx| this.move_horizontal(false, false, cx)))
            .on_action(cx.listener(|this, _: &Right, _, cx| this.move_horizontal(true, false, cx)))
            .on_action(cx.listener(|this, _: &Home, _, cx| this.set_caret(0, false, cx)))
            .on_action(
                cx.listener(|this, _: &End, _, cx| this.set_caret(this.text.len(), false, cx)),
            )
            .on_action(
                cx.listener(|this, _: &SelectLeft, _, cx| this.move_horizontal(false, true, cx)),
            )
            .on_action(
                cx.listener(|this, _: &SelectRight, _, cx| this.move_horizontal(true, true, cx)),
            )
            .on_action(cx.listener(|this, _: &SelectHome, _, cx| this.set_caret(0, true, cx)))
            .on_action(
                cx.listener(|this, _: &SelectEnd, _, cx| this.set_caret(this.text.len(), true, cx)),
            )
            .on_action(cx.listener(|this, _: &SelectAll, _, cx| this.select_all(cx)))
            .on_action(cx.listener(|this, _: &Backspace, _, cx| this.delete(false, cx)))
            .on_action(cx.listener(|this, _: &Delete, _, cx| this.delete(true, cx)))
            .on_action(cx.listener(|this, _: &Copy, _, cx| this.copy(cx)))
            .on_action(cx.listener(|this, _: &Cut, _, cx| this.cut(cx)))
            .on_action(cx.listener(|this, _: &Paste, _, cx| this.paste(cx)))
            .on_mouse_down(MouseButton::Left, cx.listener(Self::on_mouse_down))
            .on_mouse_move(cx.listener(Self::on_mouse_move))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(|this, _, _, _| this.end_drag()),
            )
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(|this, _, _, _| this.end_drag()),
            )
            .w_full()
            .min_w_0()
            .h(px(30. + 2. * spacing))
            .flex()
            .items_center()
            .px(px(11. + spacing))
            .rounded(RADIUS_LG)
            .border_1()
            .border_color(theme.field_border)
            .shadow(surface_shadow(theme.surface_shadow))
            .focus(move |style| {
                let style = style.border_color(focus);
                if keyboard {
                    style.shadow(focus_ring(focus.into(), px(2.)))
                } else {
                    style
                }
            })
            .bg(theme.input_background)
            .text_color(theme.foreground)
            .text_size(TextSize::Md.pixels())
            .font_weight(FontWeight::NORMAL)
            .line_height(px(20.))
            .child(InputLine(cx.entity()))
    }
}
