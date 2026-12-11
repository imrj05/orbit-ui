//! Cached OKLCH color tokens for Orbit UI components. The built-in palettes are
//! resolved to sRGB once on first use; custom accents are resolved when set.

mod density;
mod loader;
pub mod motion;
mod palette;
mod registry;
mod typography;

#[cfg(test)]
mod theme_file_tests;

use std::sync::LazyLock;

pub use density::Density;
pub use loader::{ThemeDocument, ThemeError};
pub use registry::ThemeRegistry;
pub use typography::TextSize;

pub use colorsys::Oklch;
use colorsys::{
    Rgb,
    named::{BLACK, WHITE},
};
use gpui::{App, Global, Rgba, Window, WindowAppearance};

/// Resolved colors for one button variant.
#[derive(Clone, Copy, Debug)]
pub struct ButtonColors {
    /// Background at rest.
    pub background: Rgba,
    /// Text and icon color in all enabled states.
    pub foreground: Rgba,
    /// Background on hover.
    pub hover: Rgba,
    /// Background while pressed.
    pub pressed: Rgba,
}

/// Resolved semantic colors for Orbit UI components.
#[derive(Clone, Debug)]
pub struct Theme {
    /// Window background.
    pub background: Rgba,
    /// Background for grouped content such as cards.
    pub surface: Rgba,
    /// Default text and icon color.
    pub foreground: Rgba,
    /// Secondary text color on neutral surfaces.
    pub muted_foreground: Rgba,
    /// Default border color.
    pub border: Rgba,
    /// Color of the subtle shadow beneath elevated controls and surfaces.
    pub surface_shadow: Rgba,
    /// Text-field background.
    pub input_background: Rgba,
    /// Subtle border for outlined buttons and badges.
    pub input_border: Rgba,
    /// High-contrast boundary for editable fields.
    pub field_border: Rgba,
    /// Navigation sidebar background.
    pub sidebar: Rgba,
    /// Navigation sidebar border.
    pub sidebar_border: Rgba,
    /// Focus ring color.
    pub focus: Rgba,
    /// Disabled text and icon color.
    pub disabled_foreground: Rgba,
    /// High-emphasis neutral button colors.
    pub primary: ButtonColors,
    /// Lower-emphasis filled button colors.
    pub secondary: ButtonColors,
    /// Destructive button colors.
    pub destructive: ButtonColors,
    /// Accent-filled button colors.
    pub accent: ButtonColors,
    /// Bordered button colors for the outline variant.
    pub outline: ButtonColors,
    /// Unfilled button colors for the ghost variant.
    pub quiet: ButtonColors,
    /// Unfilled button colors with accent text.
    pub link: ButtonColors,
}

impl Global for Theme {}

impl Theme {
    /// Returns the cached built-in light theme.
    pub fn light() -> &'static Self {
        static LIGHT: LazyLock<Theme> = LazyLock::new(|| palette::neutral(false));
        &LIGHT
    }

    /// Returns the cached built-in dark theme.
    pub fn dark() -> &'static Self {
        static DARK: LazyLock<Theme> = LazyLock::new(|| palette::neutral(true));
        &DARK
    }

    /// Returns the cached Orbit Dark preset from PRD §11.
    pub fn orbit_dark() -> &'static Self {
        static ORBIT_DARK: LazyLock<Theme> = LazyLock::new(|| {
            // The PRD example extends neutral dark with these five colors.
            let base = Theme::dark();
            let foreground = to_rgba(Rgb::from(Oklch::from(Rgb::from([237, 237, 237]))));
            let surface = to_rgba(Rgb::from(Oklch::new(0.222, 0.006, 60.)));
            let border = to_rgba(Rgb::from(Oklch::new(0.321, 0.008, 60.)));
            Theme {
                background: to_rgba(Rgb::from(Oklch::new(0.191, 0.004, 60.))),
                surface,
                border,
                input_background: surface,
                input_border: border,
                foreground,
                outline: ButtonColors {
                    background: surface,
                    foreground,
                    ..base.outline
                },
                quiet: ButtonColors {
                    foreground,
                    ..base.quiet
                },
                ..base.clone()
            }
            .with_accent(Oklch::from(Rgb::from([226, 121, 91])))
        });
        &ORBIT_DARK
    }

    /// Returns the installed theme or the cached default for the window's appearance.
    pub fn get<'a>(window: &Window, cx: &'a App) -> &'a Self {
        cx.try_global::<Self>()
            .unwrap_or_else(|| match window.appearance() {
                WindowAppearance::Light | WindowAppearance::VibrantLight => Self::light(),
                WindowAppearance::Dark | WindowAppearance::VibrantDark => Self::dark(),
            })
    }

    /// Returns the opaque selection fill and text color for an input field.
    pub fn input_selection(&self) -> (Rgba, Rgba) {
        (self.foreground, self.input_background)
    }

    /// Returns a theme with a new opaque accent, link foreground, and focus ring.
    /// Accent text and link tones are adjusted for contrast against the built-in palettes.
    #[must_use]
    pub fn with_accent(&self, accent: Oklch) -> Self {
        let accent = accent.with_alpha(1.0);
        let ink = accent_ink(
            accent,
            [
                self.background,
                self.surface,
                self.sidebar,
                self.input_background,
                self.quiet.hover,
                self.quiet.pressed,
            ],
        );
        Self {
            accent: filled_color(accent),
            focus: ink,
            link: ButtonColors {
                foreground: ink,
                ..self.quiet
            },
            ..self.clone()
        }
    }
}

fn adjust(color: Oklch, delta: f64) -> Oklch {
    color.with_lightness(color.lightness() + delta)
}

fn neutral_button(background: Oklch, foreground: Oklch, direction: f64) -> ButtonColors {
    ButtonColors {
        background: to_rgba(Rgb::from(background)),
        foreground: to_rgba(Rgb::from(foreground)),
        hover: to_rgba(Rgb::from(adjust(background, direction * 0.04))),
        pressed: to_rgba(Rgb::from(adjust(background, direction * 0.08))),
    }
}

// A small margin accounts for the final conversion to GPUI's f32 channels.
const TEXT_CONTRAST: f64 = 4.5001;

fn filled_color(color: Oklch) -> ButtonColors {
    let background = Rgb::from(color);
    let (foreground, direction) = if background.is_light() {
        (BLACK, 1.0)
    } else {
        (WHITE, -1.0)
    };
    let state = |delta: f64| {
        // Move away from the text tone where possible, but reverse near black or white.
        let direction = if (0.08..=0.92).contains(&color.lightness()) {
            direction
        } else {
            -direction
        };
        let adjusted = adjust(color, direction * delta).with_chroma(color.chroma() * (1.0 - delta));
        let state = Rgb::from(adjusted);
        to_rgba(if foreground.contrast_ratio(&state) >= TEXT_CONTRAST {
            state
        } else {
            background
        })
    };
    ButtonColors {
        background: to_rgba(background),
        foreground: to_rgba(foreground),
        hover: state(0.04),
        pressed: state(0.08),
    }
}

fn accent_ink(accent: Oklch, surfaces: [Rgba; 6]) -> Rgba {
    let surfaces = surfaces.map(from_rgba);
    let contrast = |ink: &Rgb| {
        surfaces
            .iter()
            .map(|bg| ink.contrast_ratio(bg))
            .fold(f64::INFINITY, f64::min)
    };
    let (endpoint, lightness) = if contrast(&BLACK) >= contrast(&WHITE) {
        (BLACK, 0.0)
    } else {
        (WHITE, 1.0)
    };
    // Walk lightness toward the more legible endpoint without changing hue.
    for step in 0..20 {
        let l = accent.lightness() + (lightness - accent.lightness()) * f64::from(step) / 20.0;
        let ink = Rgb::from(accent.with_lightness(l));
        if contrast(&ink) >= TEXT_CONTRAST {
            return to_rgba(ink);
        }
    }
    to_rgba(endpoint)
}

// Rgb::from(Oklch) applies colorsys's CSS Color 4 gamut mapping before this normalization.
fn to_rgba(color: Rgb) -> Rgba {
    let [r, g, b] = color.to_array().map(|channel| (channel / 255.0) as f32);
    Rgba {
        r,
        g,
        b,
        a: color.alpha() as f32,
    }
}

fn from_rgba(color: Rgba) -> Rgb {
    Rgb::new(
        f64::from(color.r) * 255.0,
        f64::from(color.g) * 255.0,
        f64::from(color.b) * 255.0,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn over(paint: Rgba, backdrop: Rgba) -> Rgba {
        let channel = |top, bottom| top * paint.a + bottom * (1. - paint.a);
        Rgba {
            r: channel(paint.r, backdrop.r),
            g: channel(paint.g, backdrop.g),
            b: channel(paint.b, backdrop.b),
            a: 1.,
        }
    }

    fn ratio(ink: Rgba, background: Rgba) -> f64 {
        from_rgba(over(ink, background)).contrast_ratio(&from_rgba(background))
    }

    fn assert_contrast(ink: Rgba, background: Rgba) {
        let measured = ratio(ink, background);
        assert!(
            measured >= 4.5,
            "4.5:1 text minimum: {ink:?} on {background:?} measured {measured:.2}:1"
        );
    }

    fn assert_ui_contrast(role: &str, cue: Rgba, background: Rgba) {
        let measured = ratio(cue, background);
        assert!(
            measured >= 3.,
            "3:1 control minimum for {role}: {measured:.2}:1"
        );
    }

    #[test]
    fn shipped_button_and_badge_ink_passes_on_resolved_fills() {
        let custom = Theme::dark().with_accent(Oklch::new(0.75, 0.17, 185.));
        for theme in [Theme::light(), Theme::dark(), Theme::orbit_dark(), &custom] {
            for button in [
                theme.primary,
                theme.secondary,
                theme.outline,
                theme.destructive,
                theme.accent,
                theme.quiet,
                theme.link,
            ] {
                for fill in [button.background, button.hover, button.pressed] {
                    for host in [theme.background, theme.surface, theme.sidebar] {
                        assert_contrast(button.foreground, over(fill, host));
                    }
                }
            }
        }
    }

    #[test]
    fn neutral_palettes_resolve_coss_canvas_and_surface_tokens() {
        let light = Theme::light();
        let dark = Theme::dark();
        let channels = |color| from_rgba(color).to_u8();
        assert_eq!(channels(light.background), [255; 3]);
        assert_eq!(channels(light.surface), [255; 3]);
        assert_eq!(channels(light.sidebar), [250; 3]);
        assert_eq!(channels(light.foreground), [38; 3]);
        assert_eq!(channels(dark.background), [22; 3]);
        assert_eq!(channels(dark.surface), [27; 3]);
        assert_eq!(channels(dark.sidebar), [17; 3]);
        assert_eq!(channels(dark.foreground), [245; 3]);
        assert_eq!(light.border.a, 0.08);
        assert_eq!(dark.input_border.a, 0.08);
        assert_eq!(light.accent.background, light.secondary.background);
        assert_ne!(
            Theme::orbit_dark().accent.background,
            dark.accent.background
        );
    }

    #[test]
    fn shipped_text_and_control_cues_pass_on_their_adjacent_surfaces() {
        let custom = Theme::dark().with_accent(Oklch::new(0.75, 0.17, 185.));
        for theme in [Theme::light(), Theme::dark(), Theme::orbit_dark(), &custom] {
            for host in [theme.background, theme.surface, theme.sidebar] {
                assert_contrast(theme.foreground, host);
                assert_contrast(theme.muted_foreground, host);
                assert_ui_contrast("spinner", theme.foreground, host);
                assert_ui_contrast("outer focus ring", theme.focus, host);
                assert_ui_contrast(
                    "field boundary outside",
                    over(theme.field_border, theme.input_background),
                    host,
                );
            }
            let field = theme.input_background;
            let (selection, selected_text) = theme.input_selection();
            assert_contrast(theme.foreground, field);
            assert_contrast(theme.muted_foreground, field);
            assert_contrast(selected_text, selection);
            assert_ui_contrast("field boundary inside", theme.field_border, field);
            assert_ui_contrast("field focus edge", theme.focus, field);
            assert_ui_contrast("caret and marked underline", theme.foreground, field);
            assert_ui_contrast("selected range", selection, field);
        }
    }

    #[test]
    #[should_panic(expected = "3:1 control minimum for field boundary")]
    fn contrast_gate_rejects_a_subtle_border_on_a_white_field() {
        let theme = Theme::light();
        assert_ui_contrast("field boundary", theme.input_border, theme.input_background);
    }

    #[test]
    fn custom_accent_preserves_contrast_for_fills_and_ink() {
        for base in [Theme::light(), Theme::dark()] {
            for accent in [
                Oklch::new(0.0, 0.0, 0.0),
                Oklch::new(1.0, 0.0, 0.0),
                Oklch::new(0.56, 0.0, 0.0),
                Oklch::new(0.65, 0.5, 145.0).with_alpha(0.25),
            ] {
                let theme = base.with_accent(accent);
                assert_eq!(theme.background, base.background);
                for state in [
                    theme.accent.background,
                    theme.accent.hover,
                    theme.accent.pressed,
                ] {
                    assert_eq!(state.a, 1.0);
                    assert_contrast(theme.accent.foreground, state);
                }
                for surface in [
                    theme.background,
                    theme.surface,
                    theme.link.hover,
                    theme.link.pressed,
                ] {
                    assert_contrast(theme.link.foreground, surface);
                }
                assert_contrast(theme.focus, theme.background);
            }
        }
    }

    #[test]
    fn oklch_round_trips_match_published_srgb_pairs() {
        // Independent fixtures: csscolorparser v0.9.2 tests/{parser,oklch,relative_color}.rs.
        for (hex, coordinates) in [
            ("#FF0000", [0.62796, 0.25768, 29.23388]),
            ("#00FF00", [0.86644, 0.29483, 142.49535]),
            ("#BA7D11", [0.638, 0.131, 74.]),
            ("#66C3A4", [0.75, 0.1, 170.]),
        ] {
            let [l, c, h] = coordinates;
            let expected = Rgb::from_hex(hex).expect("valid published fixture");
            let imported = Oklch::from(expected);
            let [actual_l, actual_c, actual_h] = imported.to_array();
            assert!(
                (actual_l - l).abs() < 0.002,
                "lightness for {hex}: {actual_l}"
            );
            assert!((actual_c - c).abs() < 0.002, "chroma for {hex}: {actual_c}");
            assert!(hue_distance(actual_h, h) < 0.6, "hue for {hex}: {actual_h}");

            for input in [Oklch::new(l, c, h), imported] {
                let output = to_rgba(Rgb::from(input));
                for (actual, expected) in [output.r, output.g, output.b]
                    .into_iter()
                    .zip(expected.to_array())
                {
                    assert!(
                        (f64::from(actual) * 255. - expected).abs() <= 1.,
                        "sRGB channel for {hex}: {actual} vs {}",
                        expected / 255.
                    );
                }
            }
        }
    }

    fn hue_distance(a: f64, b: f64) -> f64 {
        ((a - b + 180.).rem_euclid(360.) - 180.).abs()
    }

    #[test]
    fn out_of_gamut_accent_stays_within_one_degree_of_reference_hue() {
        let input = Oklch::new(0.85, 0.4, 190.);
        assert!(!input.is_in_rgb_gamut());
        let accent = Theme::dark().with_accent(input).accent.background;
        assert!(
            [accent.r, accent.g, accent.b]
                .iter()
                .all(|channel| (0.0..=1.0).contains(channel))
        );
        let mapped = Oklch::from(from_rgba(accent));
        assert!(mapped.chroma() > 0.01 && mapped.chroma() < input.chroma());
        let difference = hue_distance(mapped.hue(), input.hue());
        assert!(difference <= 1., "hue drift: {difference}°");
    }

    #[test]
    fn oklch_resolution_maps_gamut_and_normalizes_rgba() {
        let input = Oklch::new(0.65, 0.5, 145.0).with_alpha(0.25);
        assert!(!input.is_in_rgb_gamut());
        let rgba = to_rgba(Rgb::from(input));
        assert_eq!(rgba.a, 0.25);
        assert!(
            [rgba.r, rgba.g, rgba.b]
                .iter()
                .all(|channel| (0.0..=1.0).contains(channel))
        );
        let mapped = Oklch::from(from_rgba(rgba));
        assert!(mapped.chroma() < input.chroma());
        assert!((mapped.lightness() - input.lightness()).abs() < 0.02);
    }
}
