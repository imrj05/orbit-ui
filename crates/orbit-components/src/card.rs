use gpui::{
    AnyElement, App, FontWeight, IntoElement, ParentElement, RenderOnce, SharedString, Styled,
    Window, div, px,
};
use orbit_theme::{TextSize, Theme};

use crate::chrome::{RADIUS_2XL, surface_shadow};

/// A noninteractive, bordered surface that stacks its children in insertion order.
/// Header and footer sections are optional; only supplied children take up space.
///
/// ```
/// use gpui::ParentElement;
/// use orbit_components::{Card, CardContent, CardFooter, CardHeader};
///
/// let _card = Card::new()
///     .child(CardHeader::new().title("Storage").description("Local disk"))
///     .child(CardContent::new().child("42 GB available"))
///     .child(CardFooter::new().child("Updated today"));
/// ```
#[derive(Default, IntoElement)]
pub struct Card {
    children: Vec<AnyElement>,
}

impl Card {
    /// Creates an empty card.
    pub fn new() -> Self {
        Self::default()
    }
}

impl ParentElement for Card {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Card {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::get(window, cx);
        div()
            .flex()
            .flex_col()
            .p(px(24.))
            .gap(px(16.))
            .rounded(RADIUS_2XL)
            .shadow(surface_shadow(theme.surface_shadow))
            .border_1()
            .border_color(theme.border)
            .bg(theme.surface)
            .text_color(theme.foreground)
            .children(self.children)
    }
}

/// An optional card section with a semibold title and muted description.
#[derive(Default, IntoElement)]
pub struct CardHeader {
    title: Option<SharedString>,
    description: Option<SharedString>,
}

impl CardHeader {
    /// Creates a header without a title or description.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the header's title.
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Sets the header's supporting text.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }
}

impl RenderOnce for CardHeader {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = Theme::get(window, cx);
        div()
            .flex()
            .flex_col()
            .gap(px(6.))
            .children(self.title.map(|title| {
                div()
                    .text_size(TextSize::Xl.pixels())
                    .line_height(px(18.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(title)
            }))
            .children(self.description.map(|description| {
                div()
                    .text_size(TextSize::Md.pixels())
                    .line_height(px(20.))
                    .font_weight(FontWeight::NORMAL)
                    .text_color(theme.muted_foreground)
                    .child(description)
            }))
    }
}

/// A card body that stacks its children vertically.
#[derive(Default, IntoElement)]
pub struct CardContent {
    children: Vec<AnyElement>,
}

impl CardContent {
    /// Creates an empty body section.
    pub fn new() -> Self {
        Self::default()
    }
}

impl ParentElement for CardContent {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for CardContent {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div().flex().flex_col().children(self.children)
    }
}

/// An optional card section that arranges its children in a left-aligned row.
#[derive(Default, IntoElement)]
pub struct CardFooter {
    children: Vec<AnyElement>,
}

impl CardFooter {
    /// Creates an empty footer section.
    pub fn new() -> Self {
        Self::default()
    }
}

impl ParentElement for CardFooter {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for CardFooter {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        div()
            .flex()
            .flex_row()
            .items_center()
            .justify_start()
            .gap(px(8.))
            .children(self.children)
    }
}

#[cfg(test)]
mod tests;
