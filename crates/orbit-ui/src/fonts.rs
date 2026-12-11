use std::borrow::Cow;

use gpui::{App, Global};

const INTER: &str = "Inter";
const SYSTEM: &str = ".SystemUIFont";

struct FontRegistration(bool);

impl Global for FontRegistration {}

pub(crate) fn register(cx: &mut App) {
    if cx.has_global::<FontRegistration>() {
        return;
    }

    let faces: [&[u8]; 4] = [
        include_bytes!("../assets/fonts/inter/Inter-Regular.ttf"),
        include_bytes!("../assets/fonts/inter/Inter-Medium.ttf"),
        include_bytes!("../assets/fonts/inter/Inter-SemiBold.ttf"),
        include_bytes!("../assets/fonts/geist-mono/GeistMono-Regular.ttf"),
    ];
    let result = cx.text_system().add_fonts(faces.map(Cow::Borrowed).into());
    if let Err(error) = &result {
        eprintln!("Orbit UI: could not register the bundled fonts: {error}");
    }
    cx.set_global(FontRegistration(result.is_ok()));
}

pub(crate) fn ui_family(cx: &App) -> &'static str {
    if cx
        .try_global::<FontRegistration>()
        .is_some_and(|fonts| fonts.0)
    {
        INTER
    } else {
        SYSTEM
    }
}
