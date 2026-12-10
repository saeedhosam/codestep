use crate::{syntax::LineKind, typing::TypingSession};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Cell(pub usize, pub usize);

/// An inspection selection, separate from the exercise's typing cursor.
#[derive(Default)]
pub(crate) struct CodeSelection {
    anchor: Option<Cell>,
    head: Option<Cell>,
    dragging: bool,
}

impl CodeSelection {
    pub fn begin(&mut self, cell: Cell) {
        self.anchor = Some(cell);
        self.head = None;
        self.dragging = true;
    }

    pub fn update(&mut self, cell: Cell) -> bool {
        if !self.dragging || self.anchor.is_none() {
            return false;
        }
        let next = (Some(cell) != self.anchor).then_some(cell);
        if self.head == next {
            return false;
        }
        self.head = next;
        true
    }

    pub fn dragging(&self) -> bool {
        self.dragging
    }

    pub fn end(&mut self) {
        self.dragging = false;
    }

    pub fn clear(&mut self) -> bool {
        let had_selection = self.head.is_some() || self.dragging;
        *self = Self::default();
        had_selection
    }

    fn bounds(&self) -> Option<(Cell, Cell)> {
        let anchor = self.anchor?;
        let head = self.head?;
        Some((anchor.min(head), anchor.max(head)))
    }

    pub fn includes(&self, cell: Cell) -> bool {
        self.bounds()
            .is_some_and(|(start, end)| (start..=end).contains(&cell))
    }

    pub fn text(&self, session: &TypingSession) -> Option<String> {
        let (Cell(first_row, first_col), Cell(last_row, last_col)) = self.bounds()?;
        // Copy the current source, not the ghost solution or removed diff rows.
        let mut lines = Vec::new();
        for row in first_row..=last_row {
            let line = session.lines.get(row)?;
            if line.kind == LineKind::Removed {
                continue;
            }
            let source = session.line_buffers.get(row)?;
            let start = if row == first_row { first_col } else { 0 };
            let end = if row == last_row {
                last_col.saturating_add(1)
            } else {
                usize::MAX
            };
            lines.push(
                source
                    .chars()
                    .skip(start)
                    .take(end.saturating_sub(start))
                    .collect::<String>(),
            );
        }
        let text = lines.join("\n");
        (!text.is_empty()).then_some(text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{diff::parse_lesson_file_with_diff, syntax::parse_lesson_source};

    #[test]
    fn drags_across_lines_copy_prefilled_and_typed_text_not_the_ghost() {
        let mut session = TypingSession::new(parse_lesson_source(
            "/// @static fn main() {\n    println!(\"ghost!\");\n/// @static }",
        ));
        session.line_buffers[1] = "    λ".into();
        let mut selection = CodeSelection::default();
        selection.begin(Cell(1, 16));
        assert!(selection.update(Cell(0, 3)));
        selection.end();
        assert!(selection.includes(Cell(0, 3)));
        assert!(!selection.includes(Cell(0, 2)));
        assert_eq!(selection.text(&session).as_deref(), Some("main() {\n    λ"));
        assert!(!selection.update(Cell(2, 0)));
        assert!(selection.clear());
        assert!(selection.text(&session).is_none());
    }

    #[test]
    fn drag_copy_omits_removed_line() {
        let old = "fn main() {\n    old();\n}";
        let new = "fn main() {\n    new();\n}";
        let mut session = TypingSession::new(parse_lesson_file_with_diff(Some(old), new));
        session.auto_complete();
        let mut selection = CodeSelection::default();
        selection.begin(Cell(0, 0));
        selection.update(Cell(3, 0));
        assert_eq!(selection.text(&session).as_deref(), Some(new));
    }

    #[test]
    fn click_or_drag_back_to_anchor_does_not_copy() {
        let session = TypingSession::new(parse_lesson_source("/// @static 123"));
        let mut selection = CodeSelection::default();
        selection.begin(Cell(0, 1));
        assert!(selection.text(&session).is_none());
        assert!(selection.update(Cell(0, 2)));
        assert!(selection.update(Cell(0, 1)));
        assert!(selection.text(&session).is_none());
    }
}
