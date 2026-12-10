//! Remap line buffers and the selected lesson when independent examples become lessons.
use crate::{
    build_lesson_sessions, curriculum::CourseBundle, data_types_progress, storage::CourseProgress,
};
use serde::Deserialize;
use std::{borrow::Cow, collections::BTreeMap, sync::LazyLock};

const VERSION: u32 = 12;
static LEGACY: LazyLock<CourseBundle> = LazyLock::new(|| {
    serde_json::from_str(include_str!("migrations/rust_book_v11.json"))
        .expect("valid v11 Rust Book layout")
});
static LAYOUTS: LazyLock<BTreeMap<String, Layout>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("migrations/rust_book_v12_layouts.json"))
        .expect("valid v12 Rust Book row maps")
});

#[derive(Deserialize)]
struct Layout {
    old_id: String,
    /// One-based source rows; zero denotes new scaffolding.
    rows: BTreeMap<String, Vec<usize>>,
}

pub(super) fn migrate<'a>(
    course: &CourseBundle,
    progress: &'a CourseProgress,
) -> Cow<'a, CourseProgress> {
    if course.slug != "rust-the-book" || course.version < VERSION {
        return data_types_progress::migrate(course, progress);
    }
    if progress.bundle_version.is_some_and(|v| v >= VERSION) {
        return Cow::Borrowed(progress);
    }
    let old = data_types_progress::migrate(&LEGACY, progress);
    let mut migrated = old.as_ref().clone();
    let old_selection = LEGACY
        .chapters
        .get(old.selected_chapter)
        .and_then(|c| c.lessons.get(old.selected_lesson))
        .map(|l| l.id.as_str());
    let mut first_selected = None;
    let mut first_unfinished = None;
    let mut last_selected = None;

    for (ch_idx, chapter) in course.chapters.iter().enumerate() {
        let Some(old_chapter) = LEGACY.chapters.get(ch_idx) else {
            continue;
        };
        for (l_idx, lesson) in chapter.lessons.iter().enumerate() {
            let layout = LAYOUTS.get(&lesson.id);
            let old_id = layout.map_or(lesson.id.as_str(), |m| m.old_id.as_str());
            let Some(old_idx) = old_chapter.lessons.iter().position(|l| l.id == old_id) else {
                continue;
            };
            let selected = Some(old_id) == old_selection && ch_idx == old.selected_chapter;
            if selected {
                first_selected.get_or_insert(l_idx);
                last_selected = Some(l_idx);
            }

            let old_files = old.typed_files_by_lesson.get(old_id);
            let old_text = old.typed_by_lesson.get(old_id).map(String::as_str);
            if old_files.is_none() && old_text.is_none() {
                if selected {
                    first_unfinished.get_or_insert(l_idx);
                }
                continue;
            }
            let (old_sessions, _) =
                build_lesson_sessions(&LEGACY, ch_idx, old_idx, old_files, old_text);
            let (mut new_sessions, _) = build_lesson_sessions(course, ch_idx, l_idx, None, None);
            let mut saved = BTreeMap::new();
            let mut complete = true;
            for (path, new_session) in &mut new_sessions {
                if let Some(old_session) = old_sessions.get(path) {
                    let old_stats = old_session.stats();
                    if old_stats.target_chars > 0 && old_stats.is_complete {
                        new_session.auto_complete();
                    } else {
                        let row_map = layout.and_then(|m| m.rows.get(path));
                        for row in 0..new_session.lines.len() {
                            if !new_session.lines[row].is_editable() {
                                continue;
                            }
                            let old_row = match row_map {
                                Some(map) => map.get(row).and_then(|r| r.checked_sub(1)),
                                None => Some(row),
                            };
                            let Some(old_row) = old_row else {
                                // Newly introduced scaffolding is not learner work.
                                continue;
                            };
                            if new_session.target_source_line(row)
                                == old_session.target_source_line(old_row)
                                && let Some(buffer) = old_session.line_buffers.get(old_row)
                            {
                                new_session.restore_legacy_line(row, buffer);
                            }
                        }
                    }
                }
                let stats = new_session.stats();
                complete &= stats.target_chars == 0 || stats.is_complete;
                let buffer = new_session.serialize_progress();
                if !buffer.is_empty() {
                    saved.insert(path.clone(), buffer);
                }
            }
            if selected && !complete {
                first_unfinished.get_or_insert(l_idx);
            }
            if let Some(active) = saved.get(&lesson.active_file) {
                migrated
                    .typed_by_lesson
                    .insert(lesson.id.clone(), active.clone());
            } else {
                migrated.typed_by_lesson.remove(&lesson.id);
            }
            if saved.is_empty() {
                migrated.typed_files_by_lesson.remove(&lesson.id);
            } else {
                migrated
                    .typed_files_by_lesson
                    .insert(lesson.id.clone(), saved);
            }
        }
    }
    if first_selected.is_some() {
        migrated.selected_lesson = first_unfinished
            .or(last_selected)
            .unwrap_or(old.selected_lesson);
    }
    migrated.bundle_version = Some(course.version);
    Cow::Owned(migrated)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn partial_ownership_input_follows_the_split_and_keeps_its_typo() {
        let current = codestep::courses::bundled_courses().remove(0);
        let (mut sessions, active) = build_lesson_sessions(&LEGACY, 3, 0, None, None);
        let old = sessions.get_mut(&active).unwrap();
        let row = old
            .target_lines
            .iter()
            .position(|s| s.contains("let s2 = s1.clone()"))
            .unwrap();
        old.auto_complete();
        for (i, buffer) in old.line_buffers.iter_mut().enumerate() {
            if i > row && old.lines[i].is_editable() {
                buffer.clear();
            }
        }
        old.restore_legacy_line(row, "    let s2 = s1.clo");
        let mut progress = CourseProgress {
            selected_chapter: 3,
            selected_lesson: 0,
            bundle_version: Some(11),
            ..Default::default()
        };
        progress
            .typed_by_lesson
            .insert("rb_c4e01".into(), old.serialize_progress());
        let result = migrate(&current, &progress);
        assert_eq!(
            current.chapters[3].lessons[result.selected_lesson].id,
            "rb_c4e01_clone"
        );
        assert!(result.typed_by_lesson["rb_c4e01_clone"].contains("    let s2 = s1.clo"));
        assert!(matches!(migrate(&current, &result), Cow::Borrowed(_)));
    }

    #[test]
    fn completing_the_v11_course_keeps_each_v12_lesson_complete() {
        let current = codestep::courses::bundled_courses().remove(0);
        let mut progress = CourseProgress {
            bundle_version: Some(11),
            ..Default::default()
        };
        for (ch, chapter) in LEGACY.chapters.iter().enumerate() {
            for (i, lesson) in chapter.lessons.iter().enumerate() {
                let (mut sessions, _) = build_lesson_sessions(&LEGACY, ch, i, None, None);
                let mut saved = BTreeMap::new();
                for (path, session) in &mut sessions {
                    session.auto_complete();
                    saved.insert(path.clone(), session.serialize_progress());
                }
                progress
                    .typed_files_by_lesson
                    .insert(lesson.id.clone(), saved);
            }
        }
        let result = migrate(&current, &progress);
        let mut failures = Vec::new();
        for (ch, chapter) in current.chapters.iter().enumerate() {
            for (i, lesson) in chapter.lessons.iter().enumerate() {
                let (sessions, _) = build_lesson_sessions(
                    &current,
                    ch,
                    i,
                    result.typed_files_by_lesson.get(&lesson.id),
                    None,
                );
                for (path, s) in sessions {
                    if s.stats().target_chars > 0 && !s.stats().is_complete {
                        let missing: Vec<_> = s
                            .lines
                            .iter()
                            .enumerate()
                            .filter(|(j, line)| {
                                line.is_editable() && s.target_lines[*j] != s.line_buffers[*j]
                            })
                            .map(|(j, _)| s.target_lines[j].as_str())
                            .collect();
                        failures.push(format!("{} {path} {missing:?}", lesson.id));
                    }
                }
            }
        }
        assert!(failures.is_empty(), "{}", failures.join("\n"));
    }

    #[test]
    fn saved_partial_input_in_an_unchanged_lesson_follows_its_id() {
        let current = codestep::courses::bundled_courses().remove(0);
        let progress = CourseProgress {
            selected_chapter: 2,
            selected_lesson: 6,
            bundle_version: Some(11),
            ..Default::default()
        };
        let result = migrate(&current, &progress);
        assert_eq!(
            current.chapters[2].lessons[result.selected_lesson].id,
            "rb_c3e02_arrays"
        );
    }
}
