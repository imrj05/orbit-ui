//! Typed SVG icons for Orbit UI, rendered through GPUI's SVG pipeline.
//!
//! Install [`IconAssets`] with `Application::with_assets` before rendering
//! [`Icon`]s. Wrap your application's existing asset source with [`IconAssets::new`]
//! to keep its other assets available.

mod assets;

pub use assets::{IconAssets, IconPackError};
use gpui::{App, IntoElement, Pixels, RenderOnce, SharedString, Styled, Window, px, svg};

// Keep each variant, path, and embedded file in one list.
macro_rules! bundled_icons {
    ($($(#[$doc:meta])* $variant:ident => $filename:literal),+ $(,)?) => {
        /// An icon bundled with Orbit UI.
        #[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
        #[non_exhaustive]
        pub enum IconName {
            $($(#[$doc])* $variant),+
        }

        impl IconName {
            /// Every bundled icon.
            pub const ALL: &'static [Self] = &[$(Self::$variant),+];

            /// The canonical asset path for this icon.
            pub const fn path(self) -> &'static str {
                match self {
                    $(Self::$variant => concat!("orbit/icons/builtin/", $filename, ".svg")),+
                }
            }

            const fn bytes(self) -> &'static [u8] {
                match self {
                    $(Self::$variant => include_bytes!(concat!("../assets/", $filename, ".svg"))),+
                }
            }
        }
    };
}

bundled_icons! {
    /// Plus sign.
    Plus => "plus",
    /// Minus sign.
    Minus => "minus",
    /// Close mark.
    Close => "close",
    /// Checkmark.
    Check => "check",
    /// Upward chevron.
    ChevronUp => "chevron-up",
    /// Downward chevron.
    ChevronDown => "chevron-down",
    /// Leftward chevron.
    ChevronLeft => "chevron-left",
    /// Rightward chevron.
    ChevronRight => "chevron-right",
    /// Leftward arrow.
    ArrowLeft => "arrow-left",
    /// Rightward arrow.
    ArrowRight => "arrow-right",
    /// Search magnifier.
    Search => "search",
    /// Settings gear.
    Settings => "settings",
    /// Menu lines.
    Menu => "menu",
    /// Horizontal ellipsis.
    MoreHorizontal => "more-horizontal",
    /// Refresh arrow.
    Refresh => "refresh",
    /// Download arrow.
    Download => "download",
    /// Upload arrow.
    Upload => "upload",
    /// Trash can.
    Trash => "trash",
    /// Information mark.
    Info => "info",
    /// Warning mark.
    Warning => "warning",
}

/// A square SVG icon tinted with the surrounding text color.
#[derive(IntoElement)]
pub struct Icon {
    path: SharedString,
    size: Pixels,
}

impl Icon {
    /// Creates a 16px icon from the bundled set.
    pub fn new(name: IconName) -> Self {
        Self::custom(name.path())
    }

    /// Creates a 16px icon from a registered path: `orbit/icons/<pack>/<name>.svg`.
    pub fn custom(path: impl Into<SharedString>) -> Self {
        Self {
            path: path.into(),
            size: px(16.),
        }
    }

    /// Sets both the icon's width and height.
    pub fn size(mut self, size: Pixels) -> Self {
        self.size = size;
        self
    }
}

impl RenderOnce for Icon {
    fn render(self, window: &mut Window, _cx: &mut App) -> impl IntoElement {
        svg()
            .path(self.path)
            .size(self.size)
            .flex_none()
            .text_color(window.text_style().color)
    }
}
