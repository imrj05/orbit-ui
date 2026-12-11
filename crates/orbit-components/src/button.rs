use gpui::{
    AnyElement, App, AppContext, ClickEvent, Context, ElementId, FocusHandle, FontWeight,
    InteractiveElement, IntoElement, ParentElement, Render, RenderOnce, Rgba, SharedString,
    StatefulInteractiveElement, Styled, Window, div, px,
};
use orbit_icons::{Icon, IconName};
use orbit_theme::{ButtonColors, Density, Theme};

use crate::{
    chrome::{RADIUS_LG, RADIUS_MD, surface_shadow},
    primitives::{Activation, ClickHandler, focus_ring, keyboard_focus_visible},
};

/// The visual treatment of a [`Button`].
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum ButtonVariant {
    /// The main action in a group or view.
    #[default]
    Primary,
    /// A lower-emphasis filled action.
    Secondary,
    /// A quiet action with a visible border.
    Outline,
    /// A quiet action without a border.
    Ghost,
    /// An action with destructive consequences.
    Destructive,
    /// An underlined, text-style action.
    Link,
    /// A filled action with accent emphasis.
    Accent,
}

/// Standard component sizes, in logical pixels.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum Size {
    /// 24px tall with a 12px adornment slot.
    ExtraSmall,
    /// 28px tall with a 14px adornment slot.
    Small,
    /// 32px tall with a 16px adornment slot.
    #[default]
    Medium,
    /// 36px tall with an 18px adornment slot.
    Large,
    /// 40px tall with a 20px adornment slot.
    ExtraLarge,
}

impl Size {
    fn button_metrics(self) -> (f32, f32, f32, f32) {
        // Height, adornment slot, label size, horizontal padding.
        match self {
            Self::ExtraSmall => (24., 12., 12., 7.),
            Self::Small => (28., 14., 14., 9.),
            Self::Medium => (32., 16., 14., 11.),
            Self::Large => (36., 18., 14., 13.),
            Self::ExtraLarge => (40., 20., 16., 15.),
        }
    }
}

enum Adornment {
    Element(AnyElement),
    Icon(IconName),
}

impl Adornment {
    fn into_element(self, side: f32) -> AnyElement {
        match self {
            Self::Element(element) => element,
            Self::Icon(name) => Icon::new(name).size(px(side)).into_any_element(),
        }
    }
}

/// A themed, single-action control with native GPUI pointer and keyboard activation.
///
/// In an Orbit Root, keyboard focus uses a stronger outline than pointer focus.
/// Exposes a button role, using its label (or tooltip) as the accessible name.
#[derive(IntoElement)]
pub struct Button {
    id: ElementId,
    variant: ButtonVariant,
    size: Size,
    density: Density,
    label: Option<SharedString>,
    leading: Option<Adornment>,
    trailing: Option<Adornment>,
    icon_only: bool,
    full_width: bool,
    loading: bool,
    disabled: bool,
    tooltip: Option<SharedString>,
    focus_handle: Option<FocusHandle>,
    on_click: Option<ClickHandler>,
}

impl Button {
    /// Creates a primary medium button. Use an ID that is stable across renders
    /// and unique among its siblings.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            variant: ButtonVariant::default(),
            size: Size::default(),
            density: Density::default(),
            label: None,
            leading: None,
            trailing: None,
            icon_only: false,
            full_width: false,
            loading: false,
            disabled: false,
            tooltip: None,
            focus_handle: None,
            on_click: None,
        }
    }

    /// Sets the visual treatment.
    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.variant = variant;
        self
    }

    /// Selects the primary visual treatment.
    pub fn primary(self) -> Self {
        self.variant(ButtonVariant::Primary)
    }

    /// Sets the height, label size, and adornment size.
    pub fn size(mut self, size: Size) -> Self {
        self.size = size;
        self
    }

    /// Sets the control spacing without changing text or icon size.
    pub fn density(mut self, density: Density) -> Self {
        self.density = density;
        self
    }

    /// Sets the visible text label and accessible name. Icon-only mode hides the text visually.
    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Sets the decorative element before the label.
    pub fn leading(mut self, adornment: impl IntoElement) -> Self {
        self.leading = Some(Adornment::Element(adornment.into_any_element()));
        self
    }

    /// Sets the decorative element after the label.
    pub fn trailing(mut self, adornment: impl IntoElement) -> Self {
        self.trailing = Some(Adornment::Element(adornment.into_any_element()));
        self
    }

    /// Sets a bundled leading icon sized to the button's icon slot.
    pub fn icon_name(mut self, name: IconName) -> Self {
        self.leading = Some(Adornment::Icon(name));
        self
    }

    /// Sets a bundled trailing icon sized to the button's icon slot.
    pub fn trailing_icon(mut self, name: IconName) -> Self {
        self.trailing = Some(Adornment::Icon(name));
        self
    }

    /// Sets the leading adornment, including the icon shown in icon-only mode.
    pub fn icon(self, icon: impl IntoElement) -> Self {
        self.leading(icon)
    }

    /// Shows only the leading adornment (or trailing as a fallback) in a square
    /// control, unless full width is requested. Supply a tooltip for a visible description.
    pub fn icon_only(mut self, icon_only: bool) -> Self {
        self.icon_only = icon_only;
        self
    }

    /// Fills the available width of the parent.
    pub fn full_width(mut self, full_width: bool) -> Self {
        self.full_width = full_width;
        self
    }

    /// Shows a static progress mark and blocks activation without removing the
    /// button from keyboard navigation.
    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    /// Blocks activation and removes the button from keyboard navigation.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Sets the hover tooltip, including while disabled. Also names buttons without a label.
    pub fn tooltip(mut self, text: impl Into<SharedString>) -> Self {
        self.tooltip = Some(text.into());
        self
    }

    /// Uses a view-owned focus handle for programmatic focus. Without one, GPUI
    /// manages focus for the button's stable element ID.
    pub fn track_focus(mut self, handle: &FocusHandle) -> Self {
        self.focus_handle = Some(handle.clone());
        self
    }

    /// Registers the callback for pointer, Enter, Space, and native accessibility activation.
    /// Keyboard activation fires on release after a matching key press with unchanged focus.
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Box::new(handler));
        self
    }
}

impl ButtonVariant {
    fn colors(self, theme: &Theme) -> &ButtonColors {
        match self {
            ButtonVariant::Primary => &theme.primary,
            ButtonVariant::Secondary => &theme.secondary,
            ButtonVariant::Outline => &theme.outline,
            ButtonVariant::Ghost => &theme.quiet,
            ButtonVariant::Destructive => &theme.destructive,
            ButtonVariant::Link => &theme.link,
            ButtonVariant::Accent => &theme.accent,
        }
    }
}

mod a11y;

impl RenderOnce for Button {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let accessible_name = self.label.clone().or_else(|| self.tooltip.clone());
        let theme = Theme::get(window, cx);
        let colors = self.variant.colors(theme);
        let foreground = if self.disabled {
            theme.disabled_foreground
        } else {
            colors.foreground
        };
        let (height, slot_size, font_size, padding) = self.size.button_metrics();
        let spacing = self.density.spacing_delta();
        let height = height + 2. * spacing;
        let gap = match self.size {
            Size::ExtraSmall => 4.,
            Size::Small => 6.,
            _ => 8.,
        };
        let leading = self.leading.map(|icon| icon.into_element(slot_size));
        let trailing = self.trailing.map(|icon| icon.into_element(slot_size));
        let slot = |child: AnyElement| {
            div()
                .size(px(slot_size))
                .flex_none()
                .flex()
                .items_center()
                .justify_center()
                .child(child)
        };
        let progress = || {
            div()
                .size(px(slot_size - 2.))
                .rounded_full()
                .border_2()
                .border_color(foreground)
                .flex()
                .items_center()
                .justify_center()
                .child(div().size(px(3.)).rounded_full().bg(foreground))
                .into_any_element()
        };

        let mut button = div()
            .id(self.id)
            .flex()
            .items_center()
            .justify_center()
            .h(px(height))
            .flex_shrink_0()
            .rounded(if self.size == Size::ExtraSmall {
                RADIUS_MD
            } else {
                RADIUS_LG
            })
            .border_1()
            .border_color(if self.variant == ButtonVariant::Outline {
                theme.input_border
            } else {
                Rgba::default()
            })
            .bg(if self.disabled {
                theme.quiet.background
            } else {
                colors.background
            })
            .text_color(foreground)
            .text_size(px(font_size))
            .line_height(px(match self.size {
                Size::ExtraSmall => 16.,
                Size::ExtraLarge => 24.,
                _ => 20.,
            }))
            .font_weight(FontWeight::MEDIUM);
        if !self.disabled
            && matches!(
                self.variant,
                ButtonVariant::Primary | ButtonVariant::Destructive | ButtonVariant::Outline
            )
        {
            button = button.shadow(surface_shadow(theme.surface_shadow));
        }
        if self.icon_only {
            button = button.w(px(height));
            let icon = if self.loading {
                Some(progress())
            } else {
                leading.or(trailing)
            };
            button = button.children(icon.map(slot));
        } else {
            button = button.px(px(padding + spacing));
            let overlay_progress = self.loading && leading.is_none();
            let leading = if self.loading && !overlay_progress {
                Some(progress())
            } else {
                leading
            };
            let content = div()
                .flex()
                .items_center()
                .gap(px(gap + spacing))
                .children(leading.map(slot))
                .children(self.label.map(|label| {
                    let text = div().truncate().child(label);
                    if self.variant == ButtonVariant::Link {
                        text.underline()
                    } else {
                        text
                    }
                }))
                .children(trailing.map(slot));
            if overlay_progress {
                // Preserve the original width instead of inserting a new leading slot.
                button = button.relative().child(content.invisible()).child(
                    div()
                        .absolute()
                        .inset_0()
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(progress()),
                );
            } else {
                button = button.child(content);
            }
        }

        if self.full_width {
            button = button.w_full();
        }
        let focus = theme.focus;
        let keyboard = keyboard_focus_visible(window, cx);
        button = Activation::new(self.disabled, self.loading).bind(
            button.focus(move |style| {
                // The cue contrasts with the host surface, not the changing button fill.
                style.shadow(focus_ring(focus.into(), px(if keyboard { 2. } else { 1. })))
            }),
            self.focus_handle.as_ref(),
            *colors,
            self.on_click,
        );
        if let Some(name) = accessible_name {
            button = button.aria_label(name);
        }
        if let Some(text) = self.tooltip {
            let family = window.text_style().font_family;
            button = button.tooltip(move |_, cx| {
                cx.new(|_| ButtonTooltip {
                    text: text.clone(),
                    family: family.clone(),
                })
                .into()
            });
        }
        a11y::ButtonElement::new(button, self.disabled, self.loading)
    }
}

struct ButtonTooltip {
    text: SharedString,
    family: SharedString,
}

impl Render for ButtonTooltip {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::get(window, cx);
        div()
            .px(px(8.))
            .py(px(4.))
            .rounded(RADIUS_MD)
            .border_1()
            .border_color(theme.border)
            .bg(theme.surface)
            .shadow(surface_shadow(theme.surface_shadow))
            .text_color(theme.foreground)
            .font_family(self.family.clone())
            .font_weight(FontWeight::NORMAL)
            .text_size(px(12.))
            .line_height(px(16.))
            .child(self.text.clone())
    }
}

#[cfg(test)]
mod tests;
