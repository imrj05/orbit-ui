use gpui::{
    App, FontWeight, IntoElement, ParentElement, RenderOnce, Rgba, SharedString, Styled, Window,
    div, px,
};
use orbit_theme::{TextSize, Theme};

use crate::chrome::RADIUS_SM;

/// The emphasis of a [`Badge`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BadgeVariant {
    /// The high-emphasis filled style.
    #[default]
    Default,
    /// A lower-emphasis filled style.
    Secondary,
    /// An unfilled style with a visible border.
    Outline,
}

/// A compact, noninteractive label for short metadata and counts.
///
/// Use a flex row or a start-aligned column to keep it at its intrinsic width.
/// A badge is not a control, and screen-reader exposure is unverified.
#[derive(IntoElement)]
pub struct Badge {
    label: SharedString,
    variant: BadgeVariant,
}

impl Badge {
    /// Creates a badge from a short label, folding line breaks to spaces.
    pub fn new(label: impl Into<SharedString>) -> Self {
        let label = label.into();
        let label = if label.contains(['\r', '\n']) {
            label.replace(['\r', '\n'], " ").into()
        } else {
            label
        };
        Self {
            label,
            variant: BadgeVariant::default(),
        }
    }

    /// Sets the badge's visual emphasis.
    pub fn variant(mut self, variant: BadgeVariant) -> Self {
        self.variant = variant;
        self
    }
}

impl RenderOnce for Badge {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::get(window, cx);
        let (background, foreground, border) = match self.variant {
            BadgeVariant::Default => (
                theme.primary.background,
                theme.primary.foreground,
                Rgba::default(),
            ),
            BadgeVariant::Secondary => (
                theme.secondary.background,
                theme.secondary.foreground,
                Rgba::default(),
            ),
            BadgeVariant::Outline => (
                theme.outline.background,
                theme.foreground,
                theme.input_border,
            ),
        };
        div()
            .flex()
            .flex_shrink_0()
            .items_center()
            .justify_center()
            .h(px(18.))
            .min_w(px(18.))
            .px(px(3.))
            .rounded(RADIUS_SM)
            .border_1()
            .border_color(border)
            .bg(background)
            .text_color(foreground)
            .text_size(TextSize::Sm.pixels())
            .line_height(px(16.))
            .font_weight(FontWeight::MEDIUM)
            .whitespace_nowrap()
            .child(self.label)
    }
}

#[cfg(test)]
mod tests {
    use std::{cell::RefCell, rc::Rc};

    use gpui::{Empty, TestAppContext, point, size};

    use super::*;

    #[gpui::test]
    fn badges_keep_their_height_and_size_to_their_labels(cx: &mut TestAppContext) {
        let (_, cx) = cx.add_window_view(|_, _| Empty);
        let bounds = Rc::new(RefCell::new(Vec::new()));
        let observed = Rc::clone(&bounds);
        cx.draw(point(px(0.), px(0.)), size(px(240.), px(120.)), |_, _| {
            div()
                .flex()
                .flex_col()
                .items_start()
                .children([
                    Badge::new("1"),
                    Badge::new("Local draft").variant(BadgeVariant::Secondary),
                    Badge::new("Local\ndraft").variant(BadgeVariant::Outline),
                ])
                .on_children_prepainted(move |children, _, _| *observed.borrow_mut() = children)
        });
        let bounds = bounds.borrow();
        assert_eq!(bounds.len(), 3);
        assert_eq!(bounds[0].size, size(px(18.), px(18.)));
        assert_eq!(bounds[1].size.height, px(18.));
        assert!(bounds[1].size.width > bounds[0].size.width);
        assert_eq!(bounds[1].size, bounds[2].size);
    }
}
