use std::ops::Range;

use gpui::{
    App, Bounds, ContentMask, Element, ElementId, ElementInputHandler, Entity, GlobalElementId,
    InspectorElementId, LayoutId, Pixels, Point, ShapedLine, SharedString, Style, TextAlign,
    TextRun, UnderlineStyle, Window, fill, point, px, relative, size,
};
use orbit_theme::Theme;

use super::Input;

pub(super) struct LineGeometry {
    line: ShapedLine,
    viewport: Bounds<Pixels>,
    scroll: Pixels,
    shows_placeholder: bool,
}

impl LineGeometry {
    fn origin(&self) -> Point<Pixels> {
        self.viewport.origin - point(self.scroll, px(0.))
    }

    fn x_for_index(&self, index: usize) -> Pixels {
        if self.shows_placeholder {
            self.viewport.left()
        } else {
            self.origin().x + self.line.x_for_index(index)
        }
    }

    fn range_bounds(&self, range: Range<usize>) -> Bounds<Pixels> {
        let a = self.x_for_index(range.start);
        let b = self.x_for_index(range.end);
        Bounds::from_corners(
            point(a.min(b), self.viewport.top()),
            point(a.max(b), self.viewport.bottom()),
        )
    }

    pub(super) fn clipped_range_bounds(&self, range: Range<usize>) -> Bounds<Pixels> {
        let bounds = self.range_bounds(range);
        let left = self.viewport.left();
        let right = self.viewport.right();
        Bounds::from_corners(
            point(bounds.left().clamp(left, right), bounds.top()),
            point(bounds.right().clamp(left, right), bounds.bottom()),
        )
    }

    pub(super) fn index_at_point(&self, position: Point<Pixels>) -> Option<usize> {
        let local = self.viewport.localize(&position)?;
        if self.shows_placeholder {
            Some(0)
        } else {
            self.line.index_for_x(local.x + self.scroll)
        }
    }
}

impl Input {
    pub(super) fn current_geometry(&self) -> Option<&LineGeometry> {
        self.geometry.as_ref().filter(|layout| {
            if layout.shows_placeholder {
                self.text.is_empty()
            } else {
                layout.line.text.as_str() == self.text
            }
        })
    }

    pub(super) fn index_at_x(&self, x: Pixels) -> usize {
        if self.text.is_empty() {
            return 0;
        }
        let Some(geometry) = self.current_geometry() else {
            return self.caret;
        };
        let local_x = x - geometry.origin().x;
        let index = geometry.line.closest_index_for_x(local_x);
        // Shaping can return a character position inside a user-perceived grapheme.
        let start = self.boundary_at_or_before(index);
        if start == index {
            return index;
        }
        let end = self.next_boundary(index);
        if (geometry.line.x_for_index(start) - local_x).abs()
            <= (geometry.line.x_for_index(end) - local_x).abs()
        {
            start
        } else {
            end
        }
    }
}

pub(super) struct InputLine(pub(super) Entity<Input>);

impl Element for InputLine {
    type RequestLayoutState = ();
    type PrepaintState = Option<LineGeometry>;

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        let mut style = Style::default();
        style.size.width = relative(1.).into();
        style.size.height = window.line_height().into();
        (window.request_layout(style, [], cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        viewport: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        let input = self.0.read(cx);
        let theme = Theme::get(window, cx);
        let style = window.text_style();
        let shows_placeholder = input.text.is_empty();
        let (text, color) = if shows_placeholder {
            (input.placeholder.clone(), theme.muted_foreground.into())
        } else {
            (SharedString::new(input.text.as_str()), style.color)
        };
        let run = TextRun {
            len: text.len(),
            font: style.font(),
            color,
            background_color: None,
            underline: None,
            strikethrough: None,
        };
        let selection = if input.focus.is_focused(window) {
            input.selection()
        } else {
            0..0
        };
        let marked = input.marked.clone().unwrap_or(0..0);
        let decorated;
        let runs = if selection.is_empty() && marked.is_empty() {
            std::slice::from_ref(&run)
        } else {
            let (_, selected_text) = theme.input_selection();
            let mut edges = [
                0,
                text.len(),
                selection.start,
                selection.end,
                marked.start,
                marked.end,
            ];
            edges.sort_unstable();
            decorated = edges
                .windows(2)
                .filter_map(|edge| {
                    let [start, end] = [edge[0], edge[1]];
                    if start == end {
                        return None;
                    }
                    let color = if selection.contains(&start) {
                        selected_text.into()
                    } else {
                        color
                    };
                    Some(TextRun {
                        len: end - start,
                        color,
                        underline: marked.contains(&start).then_some(UnderlineStyle {
                            color: Some(color),
                            thickness: px(1.),
                            wavy: false,
                        }),
                        ..run.clone()
                    })
                })
                .collect::<Vec<_>>();
            decorated.as_slice()
        };
        let line = window.text_system().shape_line(
            text,
            style.font_size.to_pixels(window.rem_size()),
            runs,
            None,
        );
        let scroll = if shows_placeholder {
            px(0.)
        } else {
            let available = (viewport.size.width - px(1.)).max(px(0.));
            let caret = line.x_for_index(input.caret);
            let previous = input
                .geometry
                .as_ref()
                .map_or(px(0.), |layout| layout.scroll);
            // Preserve the current scroll until the active endpoint leaves the viewport.
            previous
                .clamp(caret - available, caret)
                .clamp(px(0.), (line.width - available).max(px(0.)))
        };
        Some(LineGeometry {
            line,
            viewport,
            scroll,
            shows_placeholder,
        })
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _: &mut (),
        prepaint: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        let Some(geometry) = prepaint.take() else {
            return;
        };
        let input = self.0.read(cx);
        let focus = input.focus.clone();
        let selection = input.selection();
        let caret = input.caret;
        let focused = focus.is_focused(window);
        let theme = Theme::get(window, cx);
        let (selection_color, _) = theme.input_selection();
        let caret_color = theme.foreground;
        if focused {
            window.handle_input(&focus, ElementInputHandler::new(bounds, self.0.clone()), cx);
        }
        window.with_content_mask(Some(ContentMask { bounds }), |window| {
            if focused && !selection.is_empty() {
                window.paint_quad(fill(
                    geometry.range_bounds(selection.clone()),
                    selection_color,
                ));
            }
            if let Err(error) = geometry.line.paint(
                geometry.origin(),
                bounds.size.height,
                TextAlign::Left,
                None,
                window,
                cx,
            ) {
                eprintln!("Orbit Input could not paint text: {error}");
            }
            if focused && selection.is_empty() {
                window.paint_quad(fill(
                    Bounds::new(
                        point(geometry.x_for_index(caret), bounds.top()),
                        size(px(1.), bounds.size.height),
                    ),
                    caret_color,
                ));
            }
        });
        self.0
            .update(cx, |input, _| input.geometry = Some(geometry));
    }
}
