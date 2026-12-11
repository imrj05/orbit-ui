use std::{cell::Cell, rc::Rc};

use gpui::{Focusable, Modifiers, TestAppContext, VisualTestContext, canvas};

use super::*;

fn open_playground(cx: &mut TestAppContext) -> (Entity<Playground>, &mut VisualTestContext) {
    let mut view = None;
    let (_, cx) = cx.add_window_view(|window, cx| {
        orbit_ui::init(cx);
        let playground = cx.new(Playground::new);
        view = Some(playground.clone());
        Root::new(window, cx, move || playground.clone())
    });
    (view.expect("playground mounted"), cx)
}

fn click(cx: &mut VisualTestContext, selector: &'static str) {
    let target = cx
        .debug_bounds(selector)
        .expect("control rendered")
        .center();
    cx.simulate_mouse_move(target, None, Modifiers::none());
    cx.simulate_click(target, Modifiers::none());
}

fn press_enter(cx: &mut VisualTestContext) {
    let keystroke = gpui::Keystroke::parse("enter").expect("valid Enter key");
    cx.simulate_event(gpui::KeyDownEvent {
        keystroke: keystroke.clone(),
        is_held: false,
        prefer_character_input: false,
    });
    cx.simulate_event(gpui::KeyUpEvent { keystroke });
}

#[gpui::test]
fn all_alpha_stories_open_directly_from_the_sidebar(cx: &mut TestAppContext) {
    let (view, cx) = open_playground(cx);
    cx.simulate_keystrokes("tab");
    press_enter(cx);
    view.read_with(cx, |this, _| assert_eq!(this.story, Story::Badge));

    for story in Story::ALL {
        click(cx, story.title());
        view.read_with(cx, |this, _| assert_eq!(this.story, story));
        let preview = cx.debug_bounds("story-preview").expect("story mounted");
        assert!(preview.size.width > px(0.));
        assert!(preview.size.height > px(0.));
    }
}

#[gpui::test]
fn tab_returns_from_the_first_input_to_the_preceding_button(cx: &mut TestAppContext) {
    let (view, cx) = open_playground(cx);
    let project = view.read_with(cx, |this, _| this.project_name.clone());
    click(cx, "project-input");
    cx.simulate_keystrokes("shift-tab");
    press_enter(cx);
    let comfortable = view.read_with(cx, |this, _| this.density == Density::Comfortable);
    assert!(
        comfortable,
        "Shift-Tab reached the Comfortable density button"
    );
    cx.simulate_keystrokes("tab");
    assert!(cx.update(|window, app| project.read(app).focus_handle(app).is_focused(window)));
    cx.simulate_input("Orbit");
    project.read_with(cx, |input, _| assert_eq!(input.text(), "Orbit"));
}

#[gpui::test]
fn density_picker_resizes_inputs_and_every_button_size_without_overlap(cx: &mut TestAppContext) {
    let (view, cx) = open_playground(cx);
    click(cx, "project-input");
    cx.simulate_input("Orbit");
    let fields = ["project-input", "search-input"];
    for (label, height) in [("Compact", 26.), ("Default", 30.), ("Comfortable", 34.)] {
        click(cx, label);
        let [project, search] = fields.map(|id| cx.debug_bounds(id).expect("input mounted"));
        assert_eq!(project.size.height, px(height));
        assert_eq!(search.size.height, px(height));
        assert!(project.bottom() <= search.top());
    }
    let project = view.read_with(cx, |this, _| this.project_name.clone());
    project.read_with(cx, |input, _| assert_eq!(input.text(), "Orbit"));

    click(cx, "Button");
    let sizes = [
        "sample-Primary-XS",
        "sample-Primary-SM",
        "sample-Primary-MD",
        "sample-Primary-LG",
        "sample-Primary-XL",
    ];
    let base_heights = [24., 28., 32., 36., 40.];
    let xl = |cx: &mut VisualTestContext| cx.debug_bounds(sizes[4]).expect("XL button mounted");
    assert_eq!(
        xl(cx).size.height,
        px(44.),
        "picker selection survives story changes"
    );
    for (label, delta) in [("Compact", -4.), ("Default", 0.), ("Comfortable", 4.)] {
        click(cx, label);
        let buttons = sizes.map(|id| cx.debug_bounds(id).expect("button mounted"));
        for (bounds, base) in buttons.iter().zip(base_heights) {
            assert_eq!(bounds.size.height, px(base + delta));
        }
        assert!(
            buttons
                .windows(2)
                .all(|pair| pair[0].right() <= pair[1].left()),
            "{label} button bounds overlap: {buttons:?}"
        );
        let secondary = cx
            .debug_bounds("sample-Secondary-XL")
            .expect("secondary button mounted");
        assert!(buttons[4].bottom() <= secondary.top());
    }
    let before_loading = xl(cx).size;
    click(cx, "Loading");
    assert_eq!(xl(cx).size, before_loading);
}

#[gpui::test]
fn root_repaints_inherited_colors_when_the_theme_changes(cx: &mut TestAppContext) {
    let observed = Rc::new(Cell::new(None));
    let (_, cx) = cx.add_window_view(|window, cx| {
        orbit_ui::init(cx);
        let observed = observed.clone();
        Root::new(window, cx, move || {
            let observed = observed.clone();
            canvas(
                |_, _, _| {},
                move |_, (), window, _| {
                    let style = window.text_style();
                    assert_eq!(style.font_family.as_ref(), "Inter");
                    assert_eq!(style.font_weight, gpui::FontWeight::NORMAL);
                    assert_eq!(style.font_size.to_pixels(window.rem_size()), px(14.));
                    observed.set(Some(style.color));
                },
            )
            .size(px(16.))
        })
    });
    assert_eq!(observed.get(), Some(Theme::light().foreground.into()));
    cx.update(|_, app| app.set_global(Theme::dark().clone()));
    cx.run_until_parked();
    assert_eq!(observed.get(), Some(Theme::dark().foreground.into()));
    cx.update(|_, app| {
        app.remove_global::<Theme>();
    });
    cx.run_until_parked();
    assert_eq!(observed.get(), Some(Theme::light().foreground.into()));
}

#[gpui::test]
fn theme_picker_switches_presets_and_returns_to_system(cx: &mut TestAppContext) {
    let (view, cx) = open_playground(cx);
    click(cx, "System");
    view.read_with(cx, |_, app| assert!(!app.has_global::<Theme>()));
    for (label, expected) in [
        ("Neutral light", Theme::light()),
        ("Neutral dark", Theme::dark()),
        ("Orbit Dark", Theme::orbit_dark()),
    ] {
        click(cx, label);
        click(cx, "Button");
        view.read_with(cx, |this, app| {
            assert_eq!(this.theme_label, Some(label));
            assert_eq!(app.global::<Theme>().surface, expected.surface);
        });
    }
    click(cx, "Custom accent");
    click(cx, "Input");
    view.read_with(cx, |this, app| {
        assert_eq!(this.story, Story::Input);
        assert_eq!(this.theme_label, Some("Custom accent"));
        assert_eq!(
            app.global::<Theme>().accent.background,
            CUSTOM_ACCENT.accent.background
        );
    });
    click(cx, "System");
    view.read_with(cx, |this, app| {
        assert_eq!(this.story, Story::Input);
        assert_eq!(this.theme_label, None);
        assert!(!app.has_global::<Theme>());
    });
}
