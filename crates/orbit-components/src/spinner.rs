use std::{f32::consts::TAU, time::Duration};

use gpui::{
    Animation, AnimationExt, App, Canvas, ElementId, IntoElement, PathBuilder, Pixels, Point,
    RenderOnce, Rgba, Styled, Window, canvas, point, px,
};
use orbit_theme::Theme;

const SIDE: Pixels = px(16.);
const RADIUS: Pixels = px(6.);
const ROTATION_PERIOD: Duration = Duration::from_secs(1);

/// A 16-logical-pixel indicator for work of unknown duration.
///
/// Render it only while work is pending and pair it with visible status text.
/// It does not expose a native accessibility status role. Pass the app's
/// reduced-motion preference to [`Spinner::reduced_motion`]; this component
/// does not read the OS setting automatically.
#[derive(IntoElement)]
pub struct Spinner {
    id: ElementId,
    reduced_motion: bool,
}

impl Spinner {
    /// Creates an animated spinner. Use an ID stable across renders and unique
    /// among its siblings.
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            reduced_motion: false,
        }
    }

    /// Uses a static indicator without scheduling animation frames.
    pub fn reduced_motion(mut self, reduced_motion: bool) -> Self {
        self.reduced_motion = reduced_motion;
        self
    }
}

impl RenderOnce for Spinner {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let color = Theme::get(window, cx).foreground;
        let indicator = frame(color, 0.);
        if self.reduced_motion {
            indicator.into_any_element()
        } else {
            indicator
                .with_animation(
                    self.id,
                    Animation::new(ROTATION_PERIOD).repeat(),
                    move |_, phase| frame(color, phase),
                )
                .into_any_element()
        }
    }
}

fn frame(color: Rgba, phase: f32) -> Canvas<()> {
    canvas(
        |_, _, _| {},
        move |bounds, (), window, _| {
            let [start, end] = arc_endpoints(bounds.center(), phase);
            let mut arc = PathBuilder::stroke(px(2.));
            arc.move_to(start);
            arc.arc_to(point(RADIUS, RADIUS), px(0.), true, true, end);
            if let Ok(path) = arc.build() {
                window.paint_path(path, color);
            }
        },
    )
    .size(SIDE)
    .flex_shrink_0()
}

fn arc_endpoints(center: Point<Pixels>, phase: f32) -> [Point<Pixels>; 2] {
    let (dy, dx) = ((phase - 0.25) * TAU).sin_cos();
    [
        center + point(RADIUS * dx, RADIUS * dy),
        center + point(RADIUS * dy, RADIUS * -dx),
    ]
}

#[cfg(test)]
mod tests {
    use std::{cell::RefCell, rc::Rc};

    use gpui::{Bounds, Context, ParentElement, Render, TestAppContext, div, size};

    use super::*;

    #[test]
    fn arc_rotates_clockwise_and_wraps_after_one_turn() {
        let center = point(px(8.), px(8.));
        for (phase, expected) in [
            (0., [point(px(8.), px(2.)), point(px(2.), px(8.))]),
            (0.25, [point(px(14.), px(8.)), point(px(8.), px(2.))]),
            (1., [point(px(8.), px(2.)), point(px(2.), px(8.))]),
        ] {
            for (actual, expected) in arc_endpoints(center, phase).into_iter().zip(expected) {
                let difference = actual - expected;
                assert!(f32::from(difference.x).abs() < 0.001);
                assert!(f32::from(difference.y).abs() < 0.001);
            }
        }
    }

    struct SpinnerRow(Rc<RefCell<Vec<Bounds<Pixels>>>>);

    impl Render for SpinnerRow {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            let observed = Rc::clone(&self.0);
            div()
                .w(px(20.))
                .flex()
                .children([
                    Spinner::new("animated"),
                    Spinner::new("static").reduced_motion(true),
                ])
                .on_children_prepainted(move |children, _, _| *observed.borrow_mut() = children)
        }
    }

    #[gpui::test]
    fn animated_and_static_spinners_have_the_same_fixed_bounds(cx: &mut TestAppContext) {
        let measured = Rc::new(RefCell::new(Vec::new()));
        let (_, cx) = cx.add_window_view(|_, _| SpinnerRow(Rc::clone(&measured)));
        cx.run_until_parked();
        let measured = measured.borrow();
        assert_eq!(measured.len(), 2);
        for bounds in measured.iter() {
            assert_eq!(bounds.size, size(px(16.), px(16.)));
        }
    }
}
