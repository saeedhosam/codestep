//! Restore v12 buffers against their original rows before translating the v13 formatting.
use crate::{
    build_lesson_sessions, curriculum::CourseBundle, storage::CourseProgress, typing::TypingSession,
};
use similar::{Algorithm, DiffOp, TextDiff, capture_diff_slices};
use std::collections::BTreeMap;

pub(super) fn migrate(
    course: &CourseBundle,
    old_course: &CourseBundle,
    progress: &CourseProgress,
) -> CourseProgress {
    let old_positions: BTreeMap<_, _> = old_course
        .chapters
        .iter()
        .enumerate()
        .flat_map(|(ch, chapter)| {
            chapter
                .lessons
                .iter()
                .enumerate()
                .map(move |(row, lesson)| (lesson.id.as_str(), (ch, row)))
        })
        .collect();
    let mut migrated = progress.clone();
    for (chapter_idx, chapter) in course.chapters.iter().enumerate() {
        for (lesson_idx, lesson) in chapter.lessons.iter().enumerate() {
            let Some(&(old_chapter, old_lesson)) = old_positions.get(lesson.id.as_str()) else {
                continue;
            };
            if (old_chapter, old_lesson) == (progress.selected_chapter, progress.selected_lesson) {
                migrated.selected_chapter = chapter_idx;
                migrated.selected_lesson = lesson_idx;
            }
            let old_files = progress.typed_files_by_lesson.get(&lesson.id);
            let old_active = progress.typed_by_lesson.get(&lesson.id).map(String::as_str);
            if old_files.is_none() && old_active.is_none() {
                continue;
            }

            let (old_sessions, _) =
                build_lesson_sessions(old_course, old_chapter, old_lesson, old_files, old_active);
            let (mut sessions, active) =
                build_lesson_sessions(course, chapter_idx, lesson_idx, None, None);
            let mut saved = BTreeMap::new();
            for (path, new) in &mut sessions {
                let Some(old) = old_sessions.get(path) else {
                    continue;
                };
                let stats = old.stats();
                if stats.target_chars > 0 && stats.is_complete {
                    new.auto_complete();
                } else {
                    restore_partial(old, new);
                }
                let buffer = new.serialize_progress();
                if !buffer.is_empty() {
                    saved.insert(path.clone(), buffer);
                }
            }
            migrated.typed_by_lesson.remove(&lesson.id);
            migrated.typed_files_by_lesson.remove(&lesson.id);
            if let Some(buffer) = saved.get(&active) {
                migrated
                    .typed_by_lesson
                    .insert(lesson.id.clone(), buffer.clone());
            }
            if !saved.is_empty() {
                migrated
                    .typed_files_by_lesson
                    .insert(lesson.id.clone(), saved);
            }
        }
    }
    migrated.bundle_version = Some(course.version);
    migrated
}

fn restore_partial(old: &TypingSession, new: &mut TypingSession) {
    let before: Vec<_> = old.target_lines.iter().map(|s| s.trim_start()).collect();
    let new_targets = new.target_lines.clone();
    let after: Vec<_> = new_targets.iter().map(|s| s.trim_start()).collect();
    let diff = TextDiff::from_slices(&before, &after);
    let mut start = (0, 0);

    for op in diff.ops() {
        let DiffOp::Equal {
            old_index,
            new_index,
            len,
        } = *op
        else {
            continue;
        };
        restore_reformatted(old, new, start, (old_index, new_index));
        for (a, b) in (old_index..old_index + len).zip(new_index..new_index + len) {
            if !old.lines[a].is_editable() || !new.lines[b].is_editable() {
                continue;
            }
            let old_indent = &old.target_lines[a][..old.target_lines[a].len() - before[a].len()];
            let new_indent = &new_targets[b][..new_targets[b].len() - after[b].len()];
            let input = &old.line_buffers[a];
            if input.is_empty() {
                continue;
            }
            if let Some(rest) = input.strip_prefix(old_indent) {
                new.restore_legacy_line(b, &format!("{new_indent}{rest}"));
            } else {
                new.restore_legacy_line(b, input);
            }
        }
        start = (old_index + len, new_index + len);
    }
    restore_reformatted(old, new, start, (before.len(), after.len()));
}

#[derive(Clone, Copy)]
struct Position {
    row: usize,
    end: usize,
}

fn code_positions(lines: &[String], first_row: usize) -> (Vec<char>, Vec<Position>) {
    let mut chars = Vec::new();
    let mut positions = Vec::new();
    for (row, line) in lines.iter().enumerate() {
        for (byte, ch) in line.char_indices().filter(|(_, ch)| !ch.is_whitespace()) {
            chars.push(ch);
            positions.push(Position {
                row: first_row + row,
                end: byte + ch.len_utf8(),
            });
        }
    }
    (chars, positions)
}

/// Only use character alignment within a changed hunk, anchored by equal source rows.
/// Never put old complete text into a new, unrelated target. Copy matching prefixes
/// into the reflowed rows and preserve the first remaining typed suffix, including typos.
fn restore_reformatted(
    old: &TypingSession,
    new: &mut TypingSession,
    start: (usize, usize),
    end: (usize, usize),
) {
    if start.0 == end.0 || start.1 == end.1 {
        return;
    }
    let (a, a_pos) = code_positions(&old.target_lines[start.0..end.0], start.0);
    let (b, b_pos) = code_positions(&new.target_lines[start.1..end.1], start.1);
    // No giant, ambiguous slides of code from a rewritten region.
    if a.len().saturating_mul(b.len()) > 1_000_000 {
        return;
    }
    let mut map = vec![None; a.len()];
    for op in capture_diff_slices(Algorithm::Myers, &a, &b) {
        if let DiffOp::Equal {
            old_index,
            new_index,
            len,
        } = op
        {
            for (slot, position) in map[old_index..old_index + len]
                .iter_mut()
                .zip(&b_pos[new_index..new_index + len])
            {
                *slot = Some(*position);
            }
        }
    }

    let mut begins = 0;
    let mut edits = BTreeMap::<usize, (usize, String)>::new();
    for row in start.0..end.0 {
        let ends = begins + a_pos[begins..].partition_point(|pos| pos.row == row);
        let positions = &a_pos[begins..ends];
        let chars = &a[begins..ends];
        let alignment = &map[begins..ends];
        begins = ends;
        if !old.lines[row].is_editable()
            || positions.is_empty()
            || alignment.iter().flatten().count() * 4 < positions.len() * 3
        {
            continue;
        }
        let text = &old.line_buffers[row];
        let target = &old.target_lines[row];
        let correct = text
            .chars()
            .zip(target.chars())
            .take_while(|(actual, expected)| actual == expected)
            .map(|(ch, _)| ch.len_utf8())
            .sum();
        let entered = positions.partition_point(|pos| pos.end <= correct);
        let mut last: Option<Position> = None;
        for pos in alignment[..entered].iter().flatten() {
            if let Some(previous) = last
                && previous.row < pos.row
            {
                // If typing reached the next reflowed row, finish the prior
                // row's formatter-added trailing punctuation first.
                edits.insert(
                    previous.row,
                    (new.target_lines[previous.row].len(), String::new()),
                );
            }
            let existing = edits.entry(pos.row).or_default();
            if pos.end > existing.0 {
                *existing = (pos.end, String::new());
            }
            last = Some(*pos);
        }
        if correct < text.len() {
            let upcoming = alignment
                .get(entered)
                .copied()
                .flatten()
                .map(|pos| Position {
                    row: pos.row,
                    end: pos.end - chars[entered].len_utf8(),
                });
            if let Some(pos) = upcoming.or(last) {
                if let Some(previous) = last
                    && previous.row < pos.row
                {
                    edits.insert(
                        previous.row,
                        (new.target_lines[previous.row].len(), String::new()),
                    );
                }
                let existing = edits.entry(pos.row).or_default();
                if pos.end >= existing.0 {
                    *existing = (pos.end, text[correct..].to_owned());
                }
            }
        }
    }
    for (row, (end, suffix)) in edits {
        if new.lines[row].is_editable() {
            let text = format!("{}{suffix}", &new.target_lines[row][..end]);
            new.restore_legacy_line(row, &text);
        }
    }
}
