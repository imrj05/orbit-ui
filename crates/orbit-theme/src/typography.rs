use gpui::{Pixels, px};

/// Orbit's font-size scale in logical pixels.
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub enum TextSize {
    /// 11 px.
    Xs,
    /// 12 px.
    Sm,
    /// 13 px, the default body size.
    #[default]
    Base,
    /// 14 px.
    Md,
    /// 16 px.
    Lg,
    /// 18 px.
    Xl,
    /// 20 px.
    Xl2,
    /// 24 px.
    Xl3,
    /// 30 px.
    Xl4,
}

impl TextSize {
    /// Returns the font size in GPUI logical pixels.
    pub const fn pixels(self) -> Pixels {
        px(match self {
            Self::Xs => 11.,
            Self::Sm => 12.,
            Self::Base => 13.,
            Self::Md => 14.,
            Self::Lg => 16.,
            Self::Xl => 18.,
            Self::Xl2 => 20.,
            Self::Xl3 => 24.,
            Self::Xl4 => 30.,
        })
    }
}
