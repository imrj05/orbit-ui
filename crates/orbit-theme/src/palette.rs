use colorsys::Rgb;
use gpui::Rgba;

use crate::{ButtonColors, Oklch, Theme, filled_color, from_rgba, neutral_button, to_rgba};

// coss style registry (30e2d2b). Resolve its sRGB mixes once, then use OKLCH
// for the native interaction-state steps. Reference: docs/DESIGN-FIDELITY.md.
pub(super) fn neutral(dark: bool) -> Theme {
    let gray = |value| to_rgba(Rgb::new(value, value, value));
    let oklch = |color| Oklch::from(from_rgba(color));
    let black = gray(0.);
    let white = gray(255.);
    let overlay = if dark { white } else { black };
    let background = if dark {
        mix(gray(10.), white, 0.05)
    } else {
        white
    };
    let surface = if dark {
        mix(background, white, 0.02)
    } else {
        white
    };
    let foreground = gray(if dark { 245. } else { 38. });
    let primary_text = gray(if dark { 38. } else { 250. });
    let secondary_fill = mix(background, overlay, 0.04);
    let direction = if dark { 1. } else { -1. };
    let secondary = neutral_button(oklch(secondary_fill), oklch(foreground), direction);
    let quiet = ButtonColors {
        background: Rgba::default(),
        foreground,
        hover: secondary.background,
        pressed: secondary.hover,
    };
    let input_background = if dark {
        mix(background, white, 0.08 * 0.32)
    } else {
        background
    };
    let outline_hover = mix(background, overlay, if dark { 0.08 * 0.64 } else { 0.02 });
    let red = Oklch::new(0.637, 0.237, 25.331); // Tailwind red-500.
    let destructive = if dark {
        oklch(mix(to_rgba(Rgb::from(red)), white, 0.10))
    } else {
        red
    };
    Theme {
        background,
        surface,
        foreground,
        // Coss's dark muted mix falls below 4.5:1 on the card surface.
        muted_foreground: if dark {
            gray(132.)
        } else {
            mix(gray(115.), black, 0.10)
        },
        border: Rgba {
            a: if dark { 0.06 } else { 0.08 },
            ..overlay
        },
        surface_shadow: Rgba { a: 0.05, ..black },
        input_background,
        input_border: Rgba {
            a: if dark { 0.08 } else { 0.10 },
            ..overlay
        },
        field_border: gray(if dark { 110. } else { 139. }),
        sidebar: if dark {
            mix(gray(10.), white, 0.03)
        } else {
            gray(250.)
        },
        sidebar_border: Rgba {
            a: if dark { 0.05 } else { 0.06 },
            ..overlay
        },
        // Use neutral-500 in light as well: neutral-400 is below 3:1 on white.
        focus: gray(115.),
        disabled_foreground: mix(background, foreground, 0.64),
        primary: neutral_button(oklch(foreground), oklch(primary_text), -direction),
        secondary,
        destructive: filled_color(destructive),
        accent: secondary,
        outline: ButtonColors {
            background: input_background,
            foreground,
            hover: outline_hover,
            pressed: outline_hover,
        },
        quiet,
        link: quiet,
    }
}

fn mix(base: Rgba, tint: Rgba, weight: f32) -> Rgba {
    let channel = |from: f32, to: f32| from + (to - from) * weight;
    Rgba {
        r: channel(base.r, tint.r),
        g: channel(base.g, tint.g),
        b: channel(base.b, tint.b),
        a: 1.,
    }
}
