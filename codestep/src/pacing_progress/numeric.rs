//! Restore the one combined arithmetic lesson before moving its rows into independent lessons.
use super::FORMATTED_VERSION;
use crate::{
    build_lesson_sessions,
    curriculum::{CourseBundle, LessonData},
    storage::CourseProgress,
};
use std::{collections::BTreeMap, sync::LazyLock};

const PARTS: [(&str, &[&str]); 3] = [
    (
        "rb_c3e02_operations",
        &["let sum ", "let difference ", "let product "],
    ),
    (
        "rb_c3e02_operations_division",
        &["let quotient ", "let truncated "],
    ),
    ("rb_c3e02_operations_remainder", &["let remainder "]),
];
const CHALLENGE: &str = "rb_c3e02_operations_challenge_leftover";

// Exact old lesson from the v13 bundle at 9a5b5be. All other v13 typing sources are
// identical to v14. Only the surrounding sequence numbers shifted.
static ORIGINAL: LazyLock<LessonData> = LazyLock::new(|| {
    serde_json::from_str(include_str!(
        "../migrations/rust_book_v13_numeric_operations.json"
    ))
    .expect("valid v13 Numeric Operations layout")
});

pub(super) fn previous_layout(course: &CourseBundle) -> Option<(CourseBundle, usize, usize)> {
    let (chapter, index) = course
        .chapters
        .iter()
        .enumerate()
        .find_map(|(chapter, ch)| {
            ch.lessons
                .windows(PARTS.len())
                .position(|ls| {
                    ls.iter()
                        .zip(PARTS)
                        .all(|(lesson, (id, _))| lesson.id == id)
                })
                .map(|index| (chapter, index))
        })?;
    let mut old = course.clone();
    old.version = FORMATTED_VERSION;
    old.chapters[chapter]
        .lessons
        .splice(index..index + PARTS.len(), [ORIGINAL.clone()]);
    Some((old, chapter, index))
}

pub(super) fn migrate(
    course: &CourseBundle,
    previous: &CourseBundle,
    chapter: usize,
    index: usize,
    progress: &CourseProgress,
) -> CourseProgress {
    let mut migrated = progress.clone();
    migrated.bundle_version = Some(course.version);
    let id = ORIGINAL.id.as_str();
    let old_files = progress.typed_files_by_lesson.get(id);
    let old_text = progress.typed_by_lesson.get(id).map(String::as_str);

    let mut resumed_part = 0;
    if old_files.is_some() || old_text.is_some() {
        let (old_files, active) =
            build_lesson_sessions(previous, chapter, index, old_files, old_text);
        if let Some(old) = old_files.get(&active) {
            let completed = old.stats().is_complete;
            if completed {
                resumed_part = PARTS.len() - 1;
            }
            migrated.typed_by_lesson.remove(id);
            migrated.typed_files_by_lesson.remove(id);
            for (offset, (new_id, bindings)) in PARTS.iter().enumerate() {
                let (mut new_files, path) =
                    build_lesson_sessions(course, chapter, index + offset, None, None);
                let Some(new) = new_files.get_mut(&path) else {
                    continue;
                };
                if completed {
                    new.auto_complete();
                } else {
                    for new_row in 0..new.lines.len() {
                        if !new.lines[new_row].is_editable() {
                            continue;
                        }
                        let target = &new.target_lines[new_row];
                        if !bindings
                            .iter()
                            .any(|name| target.trim_start().starts_with(name))
                        {
                            continue;
                        }
                        if let Some(old_row) = old.target_lines.iter().position(|row| row == target)
                        {
                            let buffer = &old.line_buffers[old_row];
                            if !buffer.trim().is_empty() {
                                resumed_part = resumed_part.max(offset);
                            }
                            new.restore_legacy_line(new_row, buffer);
                        }
                    }
                }
                let buffer = new.serialize_progress();
                if !buffer.is_empty() {
                    migrated
                        .typed_by_lesson
                        .insert((*new_id).to_owned(), buffer.clone());
                    migrated
                        .typed_files_by_lesson
                        .insert((*new_id).to_owned(), BTreeMap::from([(path, buffer)]));
                }
            }
        }
    }

    if progress.selected_challenge.as_deref() == Some(CHALLENGE) {
        migrated.selected_chapter = chapter;
        migrated.selected_lesson = index + PARTS.len() - 1;
    } else if progress.selected_chapter == chapter {
        if progress.selected_lesson == index {
            migrated.selected_lesson = index + resumed_part;
        } else if let Some(old_lesson) = previous.chapters[chapter]
            .lessons
            .get(progress.selected_lesson)
            && let Some(new_index) = course.chapters[chapter]
                .lessons
                .iter()
                .position(|l| l.id == old_lesson.id)
        {
            migrated.selected_lesson = new_index;
        }
    }
    migrated
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage::ChallengeProgress;

    #[test]
    fn completing_the_old_numeric_lesson_keeps_all_three_new_lessons_complete() {
        let current = codestep::courses::bundled_courses().remove(0);
        let (previous, chapter, index) = previous_layout(&current).unwrap();
        let (mut files, path) = build_lesson_sessions(&previous, chapter, index, None, None);
        let old = files.get_mut(&path).unwrap();
        old.auto_complete();
        let saved = old.serialize_progress();
        let progress = CourseProgress {
            selected_chapter: chapter,
            selected_lesson: index,
            bundle_version: Some(FORMATTED_VERSION),
            selected_challenge: Some(CHALLENGE.to_owned()),
            challenge_drafts: BTreeMap::from([(
                CHALLENGE.to_owned(),
                ChallengeProgress {
                    draft: "the existing draft".into(),
                    passed: true,
                },
            )]),
            typed_files_by_lesson: [(ORIGINAL.id.clone(), BTreeMap::from([(path.clone(), saved)]))]
                .into(),
            ..Default::default()
        };
        assert_eq!(
            crate::pacing_progress::backup_version(&current, &progress),
            Some(current.version)
        );
        let migrated = crate::pacing_progress::migrate(&current, &progress);
        assert_eq!(migrated.bundle_version, Some(current.version));
        assert_eq!(
            (migrated.selected_chapter, migrated.selected_lesson),
            (chapter, index + 2)
        );
        assert_eq!(migrated.selected_challenge.as_deref(), Some(CHALLENGE));
        assert_eq!(
            migrated.challenge_drafts[CHALLENGE].draft,
            "the existing draft"
        );
        assert!(migrated.challenge_drafts[CHALLENGE].passed);
        for (offset, (id, _)) in PARTS.iter().enumerate() {
            let (restored, _) = build_lesson_sessions(
                &current,
                chapter,
                index + offset,
                migrated.typed_files_by_lesson.get(*id),
                None,
            );
            assert!(restored[&path].stats().is_complete, "{id}");
        }
        assert_eq!(
            crate::pacing_progress::backup_version(&current, &migrated),
            None
        );
        assert!(matches!(
            crate::pacing_progress::migrate(&current, &migrated),
            std::borrow::Cow::Borrowed(_)
        ));
    }

    #[test]
    fn partial_numeric_typing_keeps_the_exact_typo_and_resumes_at_division() {
        let current = codestep::courses::bundled_courses().remove(0);
        let (previous, chapter, index) = previous_layout(&current).unwrap();
        let (mut files, path) = build_lesson_sessions(&previous, chapter, index, None, None);
        let old = files.get_mut(&path).unwrap();
        let position = old
            .target_lines
            .iter()
            .position(|line| line.contains("let quotient"))
            .unwrap();
        old.auto_complete();
        for row in position + 1..old.lines.len() {
            if old.lines[row].is_editable() {
                old.line_buffers[row].clear();
            }
        }
        let typo = "    let quotlent = 56.";
        old.restore_legacy_line(position, typo);
        let progress = CourseProgress {
            selected_chapter: chapter,
            selected_lesson: index,
            bundle_version: Some(FORMATTED_VERSION),
            typed_by_lesson: [(ORIGINAL.id.clone(), old.serialize_progress())].into(),
            ..Default::default()
        };
        let migrated = crate::pacing_progress::migrate(&current, &progress);
        assert_eq!(migrated.selected_lesson, index + 1);
        assert!(migrated.typed_by_lesson[PARTS[0].0].contains("let product = 4 * 30;"));
        assert!(migrated.typed_by_lesson[PARTS[1].0].contains(typo));
        assert!(!migrated.typed_by_lesson.contains_key(PARTS[2].0));
        let (restored, _) = build_lesson_sessions(
            &current,
            chapter,
            index + 1,
            migrated.typed_files_by_lesson.get(PARTS[1].0),
            None,
        );
        assert!(restored[&path].line_buffers.iter().any(|line| line == typo));
        assert!(!restored[&path].stats().is_complete);
    }

    #[test]
    fn selected_later_lesson_follows_its_id_without_touching_its_saved_input() {
        let current = codestep::courses::bundled_courses().remove(0);
        let (previous, chapter, index) = previous_layout(&current).unwrap();
        let id = &previous.chapters[chapter].lessons[index + 1].id;
        let progress = CourseProgress {
            selected_chapter: chapter,
            selected_lesson: index + 1,
            bundle_version: Some(FORMATTED_VERSION),
            typed_by_lesson: [(id.clone(), "a separate lesson draft".into())].into(),
            ..Default::default()
        };
        let migrated = crate::pacing_progress::migrate(&current, &progress);
        assert_eq!(
            &current.chapters[chapter].lessons[migrated.selected_lesson].id,
            id
        );
        assert_eq!(migrated.typed_by_lesson[id], "a separate lesson draft");
    }
}
