//! Live component stories. Run with `cargo run -p orbit-playground`.

use std::sync::LazyLock;

use orbit_ui::gpui::{
    AnyElement, AppContext, Bounds, Context, Div, ElementId, Entity, InteractiveElement,
    ParentElement, StatefulInteractiveElement, Styled, Window, WindowBounds, WindowOptions, div,
    px, size,
};
use orbit_ui::prelude::*;
use orbit_ui::theme::{Oklch, Theme};

static CUSTOM_ACCENT: LazyLock<Theme> =
    LazyLock::new(|| Theme::dark().with_accent(Oklch::new(0.75, 0.17, 185.)));

const VARIANTS: [(&str, ButtonVariant); 7] = [
    ("Primary", ButtonVariant::Primary),
    ("Secondary", ButtonVariant::Secondary),
    ("Outline", ButtonVariant::Outline),
    ("Ghost", ButtonVariant::Ghost),
    ("Destructive", ButtonVariant::Destructive),
    ("Link", ButtonVariant::Link),
    ("Accent", ButtonVariant::Accent),
];
const SIZES: [(&str, Size); 5] = [
    ("XS", Size::ExtraSmall),
    ("SM", Size::Small),
    ("MD", Size::Medium),
    ("LG", Size::Large),
    ("XL", Size::ExtraLarge),
];

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Story {
    Badge,
    Button,
    Card,
    Heading,
    Icon,
    IconButton,
    #[default]
    Input,
    Separator,
    Spinner,
    Text,
}

impl Story {
    const ALL: [Self; 10] = [
        Self::Badge,
        Self::Button,
        Self::Card,
        Self::Heading,
        Self::Icon,
        Self::IconButton,
        Self::Input,
        Self::Separator,
        Self::Spinner,
        Self::Text,
    ];

    fn title(self) -> &'static str {
        match self {
            Self::Badge => "Badge",
            Self::Button => "Button",
            Self::Card => "Card",
            Self::Heading => "Heading",
            Self::Icon => "Icon",
            Self::IconButton => "IconButton",
            Self::Input => "Input",
            Self::Separator => "Separator",
            Self::Spinner => "Spinner",
            Self::Text => "Text",
        }
    }
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum State {
    #[default]
    Interactive,
    Disabled,
    Loading,
}

struct Playground {
    story: Story,
    theme_label: Option<&'static str>,
    density: Density,
    project_name: Entity<Input>,
    search: Entity<Input>,
    state: State,
    last_activation: Option<String>,
    notifications_enabled: bool,
    spinner_running: bool,
    spinner_reduced_motion: bool,
}

impl Playground {
    fn new(cx: &mut Context<Self>) -> Self {
        // Resolve picker-only palettes before mounting the view.
        let _ = (Theme::orbit_dark(), &*CUSTOM_ACCENT);
        Self {
            story: Story::default(),
            theme_label: None,
            density: Density::default(),
            project_name: cx.new(|cx| Input::new(cx, "Untitled project")),
            search: cx.new(|cx| Input::new(cx, "Search projects")),
            state: State::default(),
            last_activation: None,
            notifications_enabled: false,
            spinner_running: false,
            spinner_reduced_motion: false,
        }
    }

    fn preview(&self, cx: &Context<Self>) -> AnyElement {
        match self.story {
            Story::Badge => div()
                .flex()
                .items_center()
                .gap(px(8.))
                .child(Badge::new("3"))
                .child(Badge::new("Draft").variant(BadgeVariant::Secondary))
                .child(Badge::new("Local").variant(BadgeVariant::Outline))
                .into_any_element(),
            Story::Button | Story::IconButton => self.buttons(cx).into_any_element(),
            Story::Card => div()
                .max_w(px(420.))
                .child(
                    Card::new()
                        .child(
                            CardHeader::new()
                                .title("Project notifications")
                                .description("Choose whether to receive project updates."),
                        )
                        .child(CardContent::new().child(if self.notifications_enabled {
                            "Notifications are on."
                        } else {
                            "Notifications are off."
                        }))
                        .child(
                            CardFooter::new().child(
                                Button::new("toggle-project-notifications")
                                    .label(if self.notifications_enabled {
                                        "Turn off"
                                    } else {
                                        "Turn on"
                                    })
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.notifications_enabled = !this.notifications_enabled;
                                        cx.notify();
                                    })),
                            ),
                        ),
                )
                .into_any_element(),
            Story::Heading => div()
                .flex()
                .flex_col()
                .gap(px(8.))
                .child(Heading::new("Display heading").size(TextSize::Xl4))
                .child(Heading::new("Page heading").size(TextSize::Xl2))
                .child(Heading::new("Panel heading"))
                .child(Heading::new("Section heading").size(TextSize::Lg))
                .into_any_element(),
            Story::Icon => div()
                .flex()
                .flex_wrap()
                .gap(px(8.))
                .children(IconName::ALL.iter().map(|&name| {
                    div()
                        .flex()
                        .items_center()
                        .gap(px(6.))
                        .w(px(128.))
                        .child(Icon::new(name))
                        .child(Text::new(format!("{name:?}")).size(TextSize::Sm))
                }))
                .into_any_element(),
            Story::Input => div()
                .flex()
                .flex_col()
                .max_w(px(360.))
                .gap(px(6.))
                .child(Text::new("Project name"))
                .child(
                    div()
                        .debug_selector(|| "project-input".to_owned())
                        .child(self.project_name.clone()),
                )
                .child(Text::new("Search"))
                .child(
                    div()
                        .debug_selector(|| "search-input".to_owned())
                        .child(self.search.clone()),
                )
                .into_any_element(),
            Story::Separator => div()
                .flex()
                .flex_col()
                .max_w(px(420.))
                .gap(px(8.))
                .child(Separator::new())
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(12.))
                        .child(Text::new("Draft"))
                        .child(Separator::new().orientation(SeparatorOrientation::Vertical))
                        .child(Text::new("Local workspace").tone(TextTone::Muted)),
                )
                .into_any_element(),
            Story::Spinner => self.spinner(cx).into_any_element(),
            Story::Text => typography_story().into_any_element(),
        }
    }

    fn buttons(&self, cx: &Context<Self>) -> Div {
        let state = self.state;
        let column_widths = [76., 84., 96., 104., 116.];
        let cell = |width| {
            div()
                .w(px(width))
                .flex_none()
                .flex()
                .items_center()
                .justify_center()
        };
        let examples = if self.story == Story::Button {
            div()
                .id("button-matrix")
                .overflow_x_scroll()
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .child(
                            div().flex().child(cell(88.)).children(
                                SIZES
                                    .into_iter()
                                    .zip(column_widths)
                                    .map(|((label, _), width)| cell(width).child(label)),
                            ),
                        )
                        .children(VARIANTS.map(|(name, variant)| {
                            div()
                                .flex()
                                .h(px(52.))
                                .child(
                                    cell(88.)
                                        .justify_start()
                                        .child(Text::new(name).size(TextSize::Sm)),
                                )
                                .children(SIZES.into_iter().zip(column_widths).map(
                                    |((size_label, size), width)| {
                                        cell(width).child(
                                            div()
                                                .flex()
                                                .debug_selector(|| {
                                                    format!("sample-{name}-{size_label}")
                                                })
                                                .child(
                                                    Button::new((
                                                        ElementId::from(name),
                                                        size_label,
                                                    ))
                                                    .variant(variant)
                                                    .size(size)
                                                    .density(self.density)
                                                    .label("Save")
                                                    .icon_name(IconName::Plus)
                                                    .disabled(state == State::Disabled)
                                                    .loading(state == State::Loading)
                                                    .on_click(cx.listener(move |this, _, _, cx| {
                                                        this.last_activation = Some(format!(
                                                            "Activated {name} / {size_label}"
                                                        ));
                                                        cx.notify();
                                                    })),
                                                ),
                                        )
                                    },
                                ))
                        })),
                )
                .into_any_element()
        } else {
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap(px(12.))
                .children(SIZES.map(|(size_label, size)| {
                    IconButton::named(
                        (ElementId::from("add"), size_label),
                        IconName::Plus,
                        "Add item",
                    )
                    .variant(ButtonVariant::Outline)
                    .size(size)
                    .density(self.density)
                    .disabled(state == State::Disabled)
                    .loading(state == State::Loading)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.last_activation = Some(format!("Activated Add item / {size_label}"));
                        cx.notify();
                    }))
                }))
                .into_any_element()
        };
        div()
            .flex()
            .flex_col()
            .gap(px(12.))
            .child(Text::new(
                "Hover, press, or use Tab and Enter or Space to activate a button.",
            ))
            .child(
                div().flex().flex_wrap().gap(px(8.)).children(
                    [
                        ("Interactive", State::Interactive),
                        ("Disabled", State::Disabled),
                        ("Loading", State::Loading),
                    ]
                    .map(|(label, target)| {
                        div().debug_selector(|| label.to_owned()).child(
                            Button::new(label)
                                .variant(if state == target {
                                    ButtonVariant::Primary
                                } else {
                                    ButtonVariant::Ghost
                                })
                                .label(label)
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.state = target;
                                    this.last_activation = None;
                                    cx.notify();
                                })),
                        )
                    }),
                ),
            )
            .child(examples)
            .child(
                Text::new(
                    self.last_activation
                        .clone()
                        .unwrap_or_else(|| "No activation yet".to_owned()),
                )
                .tone(TextTone::Muted),
            )
    }

    fn density_picker(&self, cx: &Context<Self>) -> Div {
        div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(8.))
            .child(Text::new("Density").tone(TextTone::Muted))
            .children(
                [
                    ("Compact", Density::Compact),
                    ("Default", Density::Default),
                    ("Comfortable", Density::Comfortable),
                ]
                .map(|(label, density)| {
                    div().debug_selector(|| label.to_owned()).child(
                        Button::new((ElementId::from("density"), label))
                            .label(label)
                            .size(Size::Small)
                            .variant(if self.density == density {
                                ButtonVariant::Primary
                            } else {
                                ButtonVariant::Outline
                            })
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.density = density;
                                for input in [&this.project_name, &this.search] {
                                    input.update(cx, |input, cx| input.set_density(density, cx));
                                }
                                cx.notify();
                            })),
                    )
                }),
            )
    }

    fn spinner(&self, cx: &Context<Self>) -> Div {
        div()
            .flex()
            .flex_col()
            .gap(px(12.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .children(self.spinner_running.then(|| {
                        Spinner::new("loading-preview").reduced_motion(self.spinner_reduced_motion)
                    }))
                    .child(Text::new(if self.spinner_running {
                        "Loading preview…"
                    } else {
                        "Idle"
                    })),
            )
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap(px(8.))
                    .child(
                        Button::new("toggle-spinner")
                            .label(if self.spinner_running {
                                "Stop"
                            } else {
                                "Start"
                            })
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.spinner_running = !this.spinner_running;
                                cx.notify();
                            })),
                    )
                    .child(
                        Button::new("spinner-motion")
                            .variant(ButtonVariant::Outline)
                            .label(if self.spinner_reduced_motion {
                                "Reduced motion: on"
                            } else {
                                "Reduced motion: off"
                            })
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.spinner_reduced_motion = !this.spinner_reduced_motion;
                                cx.notify();
                            })),
                    ),
            )
    }
}

impl Render for Playground {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = Theme::get(window, cx);
        let story = self.story;
        div()
            .size_full()
            .flex()
            .child(
                div()
                    .id("sidebar")
                    .w(px(148.))
                    .flex_none()
                    .overflow_y_scroll()
                    .bg(theme.sidebar)
                    .border_r_1()
                    .border_color(theme.sidebar_border)
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(4.))
                            .p(px(12.))
                            .child(
                                div()
                                    .mb(px(8.))
                                    .child(Heading::new("Orbit UI").size(TextSize::Lg)),
                            )
                            .children(Story::ALL.map(|item| {
                                let title = item.title();
                                div().debug_selector(|| title.to_owned()).child(
                                    Button::new((ElementId::from("story"), title))
                                        .label(title)
                                        .full_width(true)
                                        .variant(if item == story {
                                            ButtonVariant::Primary
                                        } else {
                                            ButtonVariant::Ghost
                                        })
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            if this.story != item {
                                                this.story = item;
                                                this.last_activation = None;
                                                cx.notify();
                                            }
                                        })),
                                )
                            })),
                    ),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .min_h_0()
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .gap(px(8.))
                            .p(px(16.))
                            .border_b_1()
                            .border_color(theme.border)
                            .child(Text::new("Theme").tone(TextTone::Muted))
                            .children(
                                [
                                    ("System", None),
                                    ("Neutral light", Some(Theme::light())),
                                    ("Neutral dark", Some(Theme::dark())),
                                    ("Orbit Dark", Some(Theme::orbit_dark())),
                                    ("Custom accent", Some(&*CUSTOM_ACCENT)),
                                ]
                                .map(|(label, theme)| {
                                    div().debug_selector(|| label.to_owned()).child(
                                        Button::new((ElementId::from("theme"), label))
                                            .label(label)
                                            .size(Size::Small)
                                            .variant(
                                                if self.theme_label.unwrap_or("System") == label {
                                                    ButtonVariant::Primary
                                                } else {
                                                    ButtonVariant::Outline
                                                },
                                            )
                                            .on_click(cx.listener(move |this, _, _, cx| {
                                                if let Some(theme) = theme {
                                                    cx.set_global(theme.clone());
                                                } else if cx.has_global::<Theme>() {
                                                    cx.remove_global::<Theme>();
                                                }
                                                this.theme_label = theme.map(|_| label);
                                                cx.notify();
                                            })),
                                    )
                                }),
                            ),
                    )
                    .child(
                        div()
                            .id((ElementId::from("preview"), story.title()))
                            .flex_1()
                            .min_h_0()
                            .overflow_y_scroll()
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap(px(16.))
                                    .p(px(20.))
                                    .debug_selector(|| "story-preview".to_owned())
                                    .child(Heading::new(story.title()).size(TextSize::Xl2))
                                    .children(
                                        matches!(
                                            story,
                                            Story::Button | Story::IconButton | Story::Input
                                        )
                                        .then(|| self.density_picker(cx)),
                                    )
                                    .child(self.preview(cx)),
                            ),
                    ),
            )
    }
}

fn typography_story() -> Div {
    const SPECIMEN: &str = "A wrapping sample with enough words to show how narrow text flows.";
    div()
        .flex()
        .flex_col()
        .gap(px(8.))
        .children(
            [
                ("XS · 11 px", TextSize::Xs),
                ("SM · 12 px", TextSize::Sm),
                ("Base · 13 px", TextSize::Base),
                ("MD · 14 px", TextSize::Md),
                ("LG · 16 px", TextSize::Lg),
                ("XL · 18 px", TextSize::Xl),
                ("2XL · 20 px", TextSize::Xl2),
                ("3XL · 24 px", TextSize::Xl3),
                ("4XL · 30 px", TextSize::Xl4),
            ]
            .map(|(label, size)| {
                div()
                    .flex()
                    .items_center()
                    .gap(px(12.))
                    .child(
                        div()
                            .w(px(92.))
                            .flex_shrink_0()
                            .child(Text::new(label).tone(TextTone::Muted)),
                    )
                    .child(Text::new("Orbit UI").size(size))
            }),
        )
        .child(Text::new("English · العربية · 日本語 · 🌍"))
        .child(
            div()
                .font_family(orbit_ui::MONOSPACE_FONT_FAMILY)
                .child(Text::new("Geist Mono · const size = 13;")),
        )
        .child(div().w_full().max_w(px(200.)).child(Text::new(SPECIMEN)))
        .child(
            div()
                .w_full()
                .max_w(px(200.))
                .child(Text::new(SPECIMEN).truncate(true)),
        )
}

#[cfg(test)]
mod tests;

fn main() {
    orbit_ui::run(|cx| {
        let bounds = Bounds::centered(None, size(px(780.), px(700.)), cx);
        let opening = cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |window, cx| {
                let playground = cx.new(Playground::new);
                cx.new(|cx| Root::new(window, cx, move || playground.clone()))
            },
        );
        cx.spawn(async move |cx| {
            opening.await.expect("failed to open the playground window");
            cx.update(|cx| cx.activate(true));
        })
        .detach();
    });
}
