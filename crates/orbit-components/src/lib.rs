//! Styled native GPUI components for Orbit UI.
//!
//! Every component consumes semantic tokens from [`orbit_theme`]; none contains
//! a literal colour. Shared focus and activation helpers live in the internal
//! `primitives` module until a second consumer
//! justifies an `orbit-primitives` crate (`PLAN.md` D0).

mod badge;
mod button;
mod card;
mod chrome;
mod icon_button;
mod input;
mod primitives;
mod separator;
mod spinner;
mod text;

pub use badge::{Badge, BadgeVariant};
pub use button::{Button, ButtonVariant, Size};
pub use card::{Card, CardContent, CardFooter, CardHeader};
pub use icon_button::IconButton;
pub use input::Input;
pub use orbit_theme::TextSize;
#[doc(hidden)]
pub use primitives::{focus_input_observer, install_focus_tracking};
pub use separator::{Separator, SeparatorOrientation};
pub use spinner::Spinner;
pub use text::{Heading, Text, TextTone};
