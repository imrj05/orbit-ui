use serde::{Deserialize, Serialize};

/// Spacing mode for controls. Density does not change typography or icon size.
#[derive(Clone, Copy, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Density {
    /// Tighter spacing for dense interfaces.
    Compact,
    /// The standard control dimensions.
    #[default]
    Default,
    /// More room around control content.
    Comfortable,
}

impl Density {
    /// The spacing adjustment in logical pixels: −2, 0, or +2.
    /// Controls apply it to horizontal padding per side and twice to height.
    pub const fn spacing_delta(self) -> f32 {
        match self {
            Self::Compact => -2.,
            Self::Default => 0.,
            Self::Comfortable => 2.,
        }
    }
}
