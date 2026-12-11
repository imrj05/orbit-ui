use gpui::{
    App, Div, FontWeight, IntoElement, ParentElement, RenderOnce, SharedString, Styled, Window,
    div, px, relative,
};
use orbit_theme::{TextSize, Theme};

/// Semantic foreground color for [`Text`].
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum TextTone {
    /// Standard foreground color.
    #[default]
    Default,
    /// Secondary foreground color.
    Muted,
}

/// Nonselectable body text that wraps by default and inherits the GPUI font family.
#[derive(IntoElement)]
pub struct Text {
    content: SharedString,
    size: TextSize,
    tone: TextTone,
    truncate: bool,
}

impl Text {
    /// Creates normal-weight text at [`TextSize::Md`] in the standard foreground color.
    pub fn new(content: impl Into<SharedString>) -> Self {
        Self {
            content: content.into(),
            size: TextSize::Md,
            tone: TextTone::default(),
            truncate: false,
        }
    }

    /// Sets the font size.
    pub fn size(mut self, size: TextSize) -> Self {
        self.size = size;
        self
    }

    /// Sets the semantic foreground color.
    pub fn tone(mut self, tone: TextTone) -> Self {
        self.tone = tone;
        self
    }

    /// Uses a single line with an ellipsis when the available width is too small.
    /// When enabled, explicit line breaks are replaced with spaces.
    pub fn truncate(mut self, truncate: bool) -> Self {
        self.truncate = truncate;
        self
    }

    fn render_styled(self, theme: &Theme, weight: FontWeight, leading: f32) -> Div {
        let color = match self.tone {
            TextTone::Default => theme.foreground,
            TextTone::Muted => theme.muted_foreground,
        };
        let element = div()
            // Let flex rows shrink text below its unwrapped width.
            .min_w(px(0.))
            .text_size(self.size.pixels())
            .font_weight(weight)
            .line_height(relative(leading))
            .text_color(color);
        if self.truncate {
            // GPUI's no-wrap style still respects explicit newlines.
            let content = if self.content.contains(['\r', '\n']) {
                self.content.replace(['\r', '\n'], " ").into()
            } else {
                self.content
            };
            element.truncate().child(content)
        } else {
            element.whitespace_normal().child(self.content)
        }
    }
}

impl RenderOnce for Text {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        self.render_styled(Theme::get(window, cx), FontWeight::NORMAL, 1.5)
    }
}

/// A visual heading that wraps by default and inherits the GPUI font family.
/// It is nonselectable and does not expose a semantic accessibility heading role.
#[derive(IntoElement)]
pub struct Heading(Text);

impl Heading {
    /// Creates a semibold heading at [`TextSize::Xl`] in the standard foreground color.
    pub fn new(content: impl Into<SharedString>) -> Self {
        Self(Text::new(content).size(TextSize::Xl))
    }

    /// Sets the font size.
    pub fn size(mut self, size: TextSize) -> Self {
        self.0 = self.0.size(size);
        self
    }

    /// Uses a single line with an ellipsis when the available width is too small.
    /// When enabled, explicit line breaks are replaced with spaces.
    pub fn truncate(mut self, truncate: bool) -> Self {
        self.0 = self.0.truncate(truncate);
        self
    }
}

impl RenderOnce for Heading {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        self.0
            .render_styled(Theme::get(window, cx), FontWeight::SEMIBOLD, 1.25)
    }
}

#[cfg(test)]
mod tests;
