use std::collections::BTreeMap;

use colorsys::Rgb;

use crate::{Oklch, Theme, ThemeDocument, ThemeError, from_rgba, loader::Token, to_rgba};

/// Looks up built-in and registered themes by name. Values are resolved once,
/// on registration, and can be cloned into a GPUI app as a [`Theme`] global.
///
/// ```
/// use orbit_theme::{ThemeDocument, ThemeError, ThemeRegistry};
///
/// fn load(cx: &mut gpui::App, json: &str) -> Result<(), ThemeError> {
///     let document = ThemeDocument::from_json(json)?;
///     let mut themes = ThemeRegistry::new();
///     cx.set_global(themes.register(&document)?.clone());
///     Ok(())
/// }
/// ```
#[derive(Default)]
pub struct ThemeRegistry {
    themes: BTreeMap<String, Theme>,
}

impl ThemeRegistry {
    /// Creates a registry with the three built-in palettes.
    pub fn new() -> Self {
        Self::default()
    }

    /// The resolved theme for `neutral-light`, `neutral-dark`, `orbit-dark`, or a custom name.
    pub fn get(&self, name: &str) -> Option<&Theme> {
        match name {
            "neutral-light" => Some(Theme::light()),
            "neutral-dark" => Some(Theme::dark()),
            "orbit-dark" => Some(Theme::orbit_dark()),
            _ => self.themes.get(name),
        }
    }

    /// Resolves and registers a document. Load custom parents before their
    /// children. A document cannot replace a built-in or previously registered theme.
    /// Returns the resolved theme. On error the registry is unchanged.
    pub fn register(&mut self, document: &ThemeDocument) -> Result<&Theme, ThemeError> {
        let name = document.name();
        if self.get(name).is_some() {
            return Err(ThemeError::DuplicateName(name.into()));
        }
        let base = self
            .get(document.base())
            .ok_or_else(|| ThemeError::UnknownBase(document.base().into()))?;
        let mut theme = base.clone();
        for (&token, &color) in &document.colors {
            if token == Token::Accent {
                continue;
            }
            let rendered = to_rgba(Rgb::from(color));
            match token {
                Token::Background => theme.background = rendered,
                Token::Foreground => {
                    theme.foreground = rendered;
                    theme.outline.foreground = rendered;
                    theme.quiet.foreground = rendered;
                }
                Token::Surface => {
                    theme.surface = rendered;
                    theme.input_background = rendered;
                    theme.outline.background = rendered;
                }
                Token::Border => {
                    theme.border = rendered;
                    theme.input_border = rendered;
                }
                Token::MutedForeground => theme.muted_foreground = rendered,
                Token::DisabledForeground => theme.disabled_foreground = rendered,
                Token::Accent => {}
            }
        }
        if let Some(&accent) = document.colors.get(&Token::Accent) {
            theme = theme.with_accent(accent);
        } else if theme.background != base.background || theme.surface != base.surface {
            // Re-evaluate accent ink on the new surfaces without changing the inherited fills.
            let accent = Oklch::from(from_rgba(base.accent.background));
            let recolored = theme.with_accent(accent);
            theme.focus = recolored.focus;
            theme.link = recolored.link;
        }
        for foreground in [theme.foreground, theme.muted_foreground] {
            for background in [theme.background, theme.surface] {
                if from_rgba(foreground).contrast_ratio(&from_rgba(background)) < 4.5 {
                    return Err(ThemeError::TextContrast(name.into()));
                }
            }
        }
        Ok(self.themes.entry(name.into()).or_insert(theme))
    }
}
