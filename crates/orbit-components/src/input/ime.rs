use std::{borrow::Cow, ops::Range};

use gpui::{Bounds, Context, EntityInputHandler, Pixels, Point, UTF16Selection, Window};

use super::Input;

const LINE_BREAKS: [char; 7] = [
    '\r', '\n', '\u{b}', '\u{c}', '\u{85}', '\u{2028}', '\u{2029}',
];

pub(super) fn single_line(text: &str) -> Cow<'_, str> {
    if text.contains(LINE_BREAKS) {
        Cow::Owned(text.replace("\r\n", " ").replace(LINE_BREAKS, " "))
    } else {
        Cow::Borrowed(text)
    }
}

fn range_from_utf16(text: &str, range: Range<usize>) -> Range<usize> {
    // Round positions inside a surrogate pair up to the next scalar boundary.
    let offset = |target| {
        let mut units = 0;
        for (byte, ch) in text.char_indices() {
            if units >= target {
                return byte;
            }
            units += ch.len_utf16();
        }
        text.len()
    };
    offset(range.start)..offset(range.end.max(range.start))
}

impl Input {
    fn range_to_utf16(&self, range: Range<usize>) -> Range<usize> {
        self.text[..range.start].encode_utf16().count()
            ..self.text[..range.end].encode_utf16().count()
    }

    pub(super) fn replacement_range(&self, range_utf16: Option<Range<usize>>) -> Range<usize> {
        range_utf16
            .map(|range| range_from_utf16(&self.text, range))
            .or_else(|| self.marked.clone())
            .unwrap_or_else(|| self.selection())
    }
}

impl EntityInputHandler for Input {
    fn text_for_range(
        &mut self,
        range_utf16: Range<usize>,
        actual_range: &mut Option<Range<usize>>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<String> {
        let range = range_from_utf16(&self.text, range_utf16);
        *actual_range = Some(self.range_to_utf16(range.clone()));
        Some(self.text[range].to_owned())
    }

    fn selected_text_range(
        &mut self,
        _: bool,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<UTF16Selection> {
        Some(UTF16Selection {
            range: self.range_to_utf16(self.selection()),
            reversed: self.caret < self.anchor,
        })
    }

    fn marked_text_range(&self, _: &mut Window, _: &mut Context<Self>) -> Option<Range<usize>> {
        self.marked.clone().map(|range| self.range_to_utf16(range))
    }

    fn unmark_text(&mut self, _: &mut Window, cx: &mut Context<Self>) {
        if self.marked.take().is_some() {
            cx.notify();
        }
    }

    fn replace_text_in_range(
        &mut self,
        range_utf16: Option<Range<usize>>,
        new_text: &str,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.replace(
            self.replacement_range(range_utf16),
            &single_line(new_text),
            cx,
        );
    }

    fn replace_and_mark_text_in_range(
        &mut self,
        range_utf16: Option<Range<usize>>,
        new_text: &str,
        new_selected_range_utf16: Option<Range<usize>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let range = self.replacement_range(range_utf16);
        let start = range.start;
        // Preserve the IME's offsets even if it sends CRLF: substitute each scalar independently.
        let text = if new_text.contains(LINE_BREAKS) {
            Cow::Owned(new_text.replace(LINE_BREAKS, " "))
        } else {
            Cow::Borrowed(new_text)
        };
        let selection = new_selected_range_utf16.map_or(text.len()..text.len(), |range| {
            range_from_utf16(&text, range)
        });
        self.text.replace_range(range, &text);
        self.marked = (!text.is_empty()).then_some(start..start + text.len());
        self.anchor = start + selection.start;
        self.caret = start + selection.end;
        cx.notify();
        window.invalidate_character_coordinates();
    }

    fn bounds_for_range(
        &mut self,
        range_utf16: Range<usize>,
        _: Bounds<Pixels>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<Bounds<Pixels>> {
        let geometry = self.current_geometry()?;
        Some(geometry.clipped_range_bounds(range_from_utf16(&self.text, range_utf16)))
    }

    fn character_index_for_point(
        &mut self,
        position: Point<Pixels>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<usize> {
        let index = self.current_geometry()?.index_at_point(position)?;
        Some(self.text.get(..index)?.encode_utf16().count())
    }
}
