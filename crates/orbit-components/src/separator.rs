use gpui::{AlignSelf, App, IntoElement, RenderOnce, Styled, Window, div, px};
use orbit_theme::Theme;

/// The direction of a [`Separator`] line.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SeparatorOrientation {
    /// Runs across the available width.
    #[default]
    Horizontal,
    /// Runs along the height of its enclosing flex row.
    Vertical,
}

/// A decorative, one-logical-pixel line in the theme's border color.
///
/// A horizontal separator spans the available width. Place a vertical separator
/// directly inside a flex row with a height set by the row or its other children.
/// This component is not focusable and does not expose a native separator role.
#[derive(Default, IntoElement)]
pub struct Separator {
    orientation: SeparatorOrientation,
}

impl Separator {
    /// Creates a horizontal separator.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the direction of the line.
    pub fn orientation(mut self, orientation: SeparatorOrientation) -> Self {
        self.orientation = orientation;
        self
    }
}

impl RenderOnce for Separator {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let line = div().flex_shrink_0().bg(Theme::get(window, cx).border);
        match self.orientation {
            SeparatorOrientation::Horizontal => line.w_full().h(px(1.)),
            SeparatorOrientation::Vertical => {
                let mut line = line.w(px(1.));
                line.style().align_self = Some(AlignSelf::Stretch);
                line
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::{cell::Cell, rc::Rc};

    use gpui::{
        Div, Empty, ParentElement, Pixels, Size, TestAppContext, VisualTestContext, point, size,
    };

    use super::*;

    fn measure(cx: &mut VisualTestContext, parent: Div, separator: Separator) -> Size<Pixels> {
        let bounds = Rc::new(Cell::new(None));
        let observed = Rc::clone(&bounds);
        cx.draw(point(px(0.), px(0.)), size(px(200.), px(80.)), |_, _| {
            parent
                .child(separator)
                .on_children_prepainted(move |children, _, _| {
                    observed.set(children.last().map(|child| child.size));
                })
        });
        bounds.get().expect("separator prepainted")
    }

    #[gpui::test]
    fn horizontal_separator_spans_the_column_at_one_pixel(cx: &mut TestAppContext) {
        let (_, cx) = cx.add_window_view(|_, _| Empty);
        let column = div().flex().flex_col().w(px(200.));
        assert_eq!(
            measure(cx, column, Separator::new()),
            size(px(200.), px(1.))
        );
    }

    #[gpui::test]
    fn vertical_separator_stretches_in_centered_rows(cx: &mut TestAppContext) {
        let (_, cx) = cx.add_window_view(|_, _| Empty);
        let row = || div().flex().items_center();
        let separator = || Separator::new().orientation(SeparatorOrientation::Vertical);
        assert_eq!(
            measure(cx, row().h(px(32.)), separator()),
            size(px(1.), px(32.))
        );
        assert_eq!(
            measure(cx, row().child(div().h(px(24.))), separator()),
            size(px(1.), px(24.)),
        );
    }
}
