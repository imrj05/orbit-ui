use std::collections::BTreeMap;

use colorsys::Rgb;
use serde::{Deserialize, Serialize};

use crate::{Density, Oklch};

/// A theme document or registry validation error.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum ThemeError {
    /// The JSON could not be read as a theme document or written back out.
    #[error("invalid theme JSON: {0}")]
    Json(#[from] serde_json::Error),
    /// Only schema version 1 is supported.
    #[error("unsupported theme schema version {0}")]
    SchemaVersion(u32),
    /// The theme name must not be empty or have surrounding whitespace.
    #[error("invalid theme name {0:?}")]
    InvalidName(String),
    /// A color was not opaque hex or OKLCH.
    #[error("invalid color for {token}: {value:?}; expected opaque hex or oklch()")]
    InvalidColor {
        /// The semantic token.
        token: &'static str,
        /// The rejected value.
        value: String,
    },
    /// Typography settings require a nonempty family and a positive size.
    #[error("typography requires a nonempty font family and a positive font size")]
    InvalidTypography,
    /// The inherited theme does not exist in this registry.
    #[error("unknown base theme {0:?}")]
    UnknownBase(String),
    /// The name already belongs to a built-in or registered theme.
    #[error("theme {0:?} is already registered")]
    DuplicateName(String),
    /// Resolved normal-size text does not meet the minimum contrast ratio.
    #[error(
        "theme {0:?} needs 4.5:1 contrast for foreground and muted text on background and surface"
    )]
    TextContrast(String),
}

#[derive(Clone, Copy, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Appearance {
    Light,
    Dark,
}

#[derive(Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Typography {
    font_family: String,
    font_size: u16,
}

#[derive(Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Radius {
    sm: u16,
    md: u16,
    lg: u16,
}

#[derive(Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Motion {
    enabled: bool,
    fast_ms: u32,
    normal_ms: u32,
    slow_ms: u32,
}

#[derive(Clone, Copy, Deserialize, Serialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub(crate) enum Token {
    Background,
    Foreground,
    Surface,
    Border,
    Accent,
    MutedForeground,
    DisabledForeground,
}

impl Token {
    fn name(self) -> &'static str {
        match self {
            Self::Background => "background",
            Self::Foreground => "foreground",
            Self::Surface => "surface",
            Self::Border => "border",
            Self::Accent => "accent",
            Self::MutedForeground => "muted_foreground",
            Self::DisabledForeground => "disabled_foreground",
        }
    }
}

#[derive(Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct ThemeFile {
    schema_version: u32,
    name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    appearance: Option<Appearance>,
    #[serde(skip_serializing_if = "Option::is_none")]
    extends: Option<String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    colors: BTreeMap<Token, String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    typography: Option<Typography>,
    #[serde(skip_serializing_if = "Option::is_none")]
    radius: Option<Radius>,
    #[serde(skip_serializing_if = "Option::is_none")]
    density: Option<Density>,
    #[serde(skip_serializing_if = "Option::is_none")]
    motion: Option<Motion>,
}

/// A validated schema-v1 theme document. Register it to resolve inheritance.
///
/// Typography, radius, density and motion settings are preserved for export;
/// this version resolves only color overrides at runtime.
pub struct ThemeDocument {
    file: ThemeFile,
    pub(crate) colors: BTreeMap<Token, Oklch>,
}

impl ThemeDocument {
    /// Parses a theme without installing it or resolving its base.
    pub fn from_json(json: &str) -> Result<Self, ThemeError> {
        let mut file: ThemeFile = serde_json::from_str(json)?;
        if file.schema_version != 1 {
            return Err(ThemeError::SchemaVersion(file.schema_version));
        }
        if file.name.is_empty() || file.name.trim() != file.name {
            return Err(ThemeError::InvalidName(file.name));
        }
        if file.typography.as_ref().is_some_and(|settings| {
            settings.font_family.trim().is_empty() || settings.font_size == 0
        }) {
            return Err(ThemeError::InvalidTypography);
        }
        let mut colors = BTreeMap::new();
        for (&token, value) in &mut file.colors {
            let color = parse_color(value).ok_or_else(|| ThemeError::InvalidColor {
                token: token.name(),
                value: value.clone(),
            })?;
            let [r, g, b] = Rgb::from(color).to_u8();
            *value = format!("#{r:02X}{g:02X}{b:02X}");
            colors.insert(token, color);
        }
        Ok(Self { file, colors })
    }

    /// The key used to register this theme and refer to it from `extends`.
    pub fn name(&self) -> &str {
        &self.file.name
    }

    /// Exports this document's overrides as hex without flattening inheritance.
    pub fn to_json(&self) -> Result<String, ThemeError> {
        Ok(serde_json::to_string_pretty(&self.file)?)
    }

    pub(crate) fn base(&self) -> &str {
        self.file
            .extends
            .as_deref()
            .unwrap_or(match self.file.appearance {
                Some(Appearance::Dark) => "neutral-dark",
                _ => "neutral-light",
            })
    }
}

fn parse_color(value: &str) -> Option<Oklch> {
    let value = value.trim();
    let color = if value.starts_with('#') {
        Oklch::from(Rgb::from_hex(value).ok()?)
    } else {
        value.parse::<Oklch>().ok()?
    };
    let [lightness, chroma, hue] = color.to_array();
    (lightness.is_finite() && chroma.is_finite() && hue.is_finite() && color.alpha() == 1.0)
        .then_some(color)
}
