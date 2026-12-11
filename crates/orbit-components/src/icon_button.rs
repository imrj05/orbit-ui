use gpui::{
    App, ClickEvent, ElementId, FocusHandle, IntoElement, RenderOnce, SharedString, Window,
};

use orbit_icons::IconName;
use orbit_theme::Density;

use crate::{Button, ButtonVariant, Size};

/// A square, icon-only [`Button`] with a required action description.
///
/// Focus cues follow [`Button`]: a stronger outline for keyboard navigation. Enter
/// and Space activate the focused control on key release. The action description
/// is both the accessible name and the hover tooltip.
#[derive(IntoElement)]
pub struct IconButton(Button);

impl IconButton {
    /// Creates a primary medium icon button. Use a stable ID unique among
    /// siblings, and describe the action (for example, "Close"), not the icon.
    pub fn new(
        id: impl Into<ElementId>,
        icon: impl IntoElement,
        action_label: impl Into<SharedString>,
    ) -> Self {
        Self(
            Button::new(id)
                .icon(icon)
                .icon_only(true)
                .tooltip(action_label),
        )
    }

    /// Creates an icon button whose bundled icon follows the button's size.
    pub fn named(
        id: impl Into<ElementId>,
        icon: IconName,
        action_label: impl Into<SharedString>,
    ) -> Self {
        Self(
            Button::new(id)
                .icon_name(icon)
                .icon_only(true)
                .tooltip(action_label),
        )
    }

    /// Sets the visual treatment.
    pub fn variant(self, variant: ButtonVariant) -> Self {
        Self(self.0.variant(variant))
    }

    /// Sets the side length and icon slot size.
    pub fn size(self, size: Size) -> Self {
        Self(self.0.size(size))
    }

    /// Adjusts the square control's spacing without resizing the icon.
    pub fn density(self, density: Density) -> Self {
        Self(self.0.density(density))
    }

    /// Blocks activation and removes the button from keyboard navigation.
    pub fn disabled(self, disabled: bool) -> Self {
        Self(self.0.disabled(disabled))
    }

    /// Replaces the icon with a progress mark without resizing the button.
    /// Blocks activation but keeps the button in keyboard navigation.
    pub fn loading(self, loading: bool) -> Self {
        Self(self.0.loading(loading))
    }

    /// Uses a view-owned handle for programmatic focus. Otherwise, GPUI
    /// manages focus using the button's stable element ID.
    pub fn track_focus(self, handle: &FocusHandle) -> Self {
        Self(self.0.track_focus(handle))
    }

    /// Registers one callback for pointer, Enter, Space, and native accessibility activation.
    pub fn on_click(self, handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        Self(self.0.on_click(handler))
    }
}

impl RenderOnce for IconButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        self.0.render(window, cx)
    }
}

#[cfg(test)]
mod tests;
