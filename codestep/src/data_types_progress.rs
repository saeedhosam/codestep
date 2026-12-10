//! Map saved progress for the old single Data Types lesson onto its six parts.
use crate::{
    build_lesson_sessions, curriculum::CourseBundle, diff::parse_lesson_file_with_diff,
    storage::CourseProgress, typing::TypingSession,
};
use std::{borrow::Cow, collections::BTreeMap};

const CHAPTER: usize = 2;
const FIRST: usize = 1;
const VERSION: u32 = 11;
const PATH: &str = "src/main.rs";
const PARTS: &[&str] = &[
    "rb_c3e02",
    "rb_c3e02_floats",
    "rb_c3e02_operations",
    "rb_c3e02_booleans_chars",
    "rb_c3e02_tuples",
    "rb_c3e02_arrays",
];

pub(super) fn migrate<'a>(
    course: &CourseBundle,
    progress: &'a CourseProgress,
) -> Cow<'a, CourseProgress> {
    if course.slug != "rust-the-book"
        || course.version < VERSION
        || progress.bundle_version.is_some_and(|v| v >= VERSION)
    {
        return Cow::Borrowed(progress);
    }
    let Some(parts) = course
        .chapters
        .get(CHAPTER)
        .and_then(|chapter| chapter.lessons.get(FIRST..FIRST + PARTS.len()))
    else {
        return Cow::Borrowed(progress);
    };
    if !parts
        .iter()
        .map(|lesson| lesson.id.as_str())
        .eq(PARTS.iter().copied())
    {
        return Cow::Borrowed(progress);
    }

    let mut migrated = progress.clone();
    migrated.bundle_version = Some(course.version);
    if migrated.selected_chapter == CHAPTER && migrated.selected_lesson > FIRST {
        migrated.selected_lesson += PARTS.len() - 1;
    }

    let Some(saved) = progress
        .typed_files_by_lesson
        .get(PARTS[0])
        .and_then(|files| files.get(PATH))
        .or_else(|| progress.typed_by_lesson.get(PARTS[0]))
        .filter(|saved| !saved.is_empty())
    else {
        return Cow::Owned(migrated);
    };

    let Some(mut legacy) = legacy_session(course) else {
        return Cow::Borrowed(progress);
    };
    legacy.restore(saved);
    let mut first_unfinished = None;
    // These lessons build on one another. The final part has the full original
    // program, so actual row positions (not the old editable-only offsets)
    // let us migrate partial input, including typos, to the matching part.
    for (offset, id) in PARTS.iter().enumerate() {
        let (mut files, _) = build_lesson_sessions(course, CHAPTER, FIRST + offset, None, None);
        let Some(session) = files.get_mut(PATH) else {
            return Cow::Borrowed(progress);
        };
        for row in 0..session.lines.len() {
            if session.lines[row].is_editable() {
                if legacy.target_lines.get(row).map(String::as_str)
                    != session.target_source_line(row).as_deref()
                {
                    return Cow::Borrowed(progress);
                }
                session.restore_legacy_line(row, &legacy.line_buffers[row]);
            }
        }
        if !session.stats().is_complete && first_unfinished.is_none() {
            first_unfinished = Some(FIRST + offset);
        }
        let serialized = session.serialize_progress();
        if !serialized.is_empty() {
            migrated
                .typed_by_lesson
                .insert((*id).to_owned(), serialized.clone());
            migrated.typed_files_by_lesson.insert(
                (*id).to_owned(),
                BTreeMap::from([(PATH.to_owned(), serialized)]),
            );
        } else {
            migrated.typed_by_lesson.remove(*id);
            migrated.typed_files_by_lesson.remove(*id);
        }
    }
    if progress.selected_chapter == CHAPTER && progress.selected_lesson == FIRST {
        migrated.selected_lesson = first_unfinished.unwrap_or(FIRST + PARTS.len() - 1);
    }
    Cow::Owned(migrated)
}

fn legacy_session(course: &CourseBundle) -> Option<TypingSession> {
    let full = course.chapters[CHAPTER].lessons[FIRST + PARTS.len() - 1].resolved_files();
    // These two Unicode declarations were editable before the split. Keep
    // their old positions when decoding previously serialized buffers.
    let old_source = full.get(PATH)?.replace("/// @static ", "");
    let prev = course.previous_lesson_files(CHAPTER, FIRST);
    let lines = parse_lesson_file_with_diff(prev.get(PATH).map(String::as_str), &old_source)
        .into_iter()
        .filter(|line| !line.is_removed())
        .collect();
    Some(TypingSession::new(lines))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn partial_input_resumes_in_the_matching_new_lesson() {
        let course: CourseBundle =
            serde_json::from_str(include_str!("migrations/rust_book_v11.json")).unwrap();
        let mut old = legacy_session(&course).unwrap();
        let row = old
            .target_lines
            .iter()
            .position(|line| line.contains("let y: f32"))
            .unwrap();
        for i in 0..row {
            if old.lines[i].is_editable() {
                old.line_buffers[i].clone_from(&old.target_lines[i]);
            }
        }
        old.line_buffers[row] = "    let y: f3".into();
        let mut cp = CourseProgress {
            selected_chapter: CHAPTER,
            selected_lesson: FIRST,
            ..Default::default()
        };
        cp.typed_by_lesson
            .insert(PARTS[0].into(), old.serialize_progress());
        let result = migrate(&course, &cp);
        assert_eq!(result.selected_lesson, FIRST + 1);
        assert!(result.typed_files_by_lesson[PARTS[0]][PATH].contains("The value of guess is:"));
        assert!(result.typed_files_by_lesson[PARTS[1]][PATH].contains("    let y: f3"));
        assert!(!result.typed_files_by_lesson.contains_key(PARTS[2]));
        assert!(matches!(migrate(&course, &result), Cow::Borrowed(_)));
    }

    #[test]
    fn completed_input_and_the_old_functions_selection_are_preserved() {
        let course: CourseBundle =
            serde_json::from_str(include_str!("migrations/rust_book_v11.json")).unwrap();
        let mut old = legacy_session(&course).unwrap();
        old.auto_complete();
        let cp = CourseProgress {
            selected_chapter: CHAPTER,
            selected_lesson: FIRST + 1,
            typed_files_by_lesson: [(
                PARTS[0].into(),
                BTreeMap::from([(PATH.into(), old.serialize_progress())]),
            )]
            .into(),
            ..Default::default()
        };
        let migrated = migrate(&course, &cp);
        assert_eq!(
            course.chapters[CHAPTER].lessons[migrated.selected_lesson].id,
            "rb_c3e03"
        );
        for (offset, id) in PARTS.iter().enumerate() {
            let files = migrated.typed_files_by_lesson.get(*id).unwrap();
            let (sessions, _) =
                build_lesson_sessions(&course, CHAPTER, FIRST + offset, Some(files), None);
            assert!(sessions[PATH].stats().is_complete, "{id}");
        }
    }
}
