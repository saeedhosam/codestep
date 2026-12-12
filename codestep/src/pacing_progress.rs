//! Remap saved typing across Rust Book layout and formatting changes.
use crate::{
    build_lesson_sessions, curriculum::CourseBundle, data_types_progress, storage::CourseProgress,
};
use serde::Deserialize;
use std::{borrow::Cow, collections::BTreeMap, sync::LazyLock};

const LADDER_VERSION: u32 = 15;
const SPLIT_VERSION: u32 = 12;
const FORMATTED_VERSION: u32 = 13;
const NUMERIC_SPLIT_VERSION: u32 = 14;

pub(super) fn backup_version(course: &CourseBundle, progress: &CourseProgress) -> Option<u32> {
    let target = course.version.min(LADDER_VERSION);
    (course.slug == "rust-the-book"
        && target >= FORMATTED_VERSION
        && progress.bundle_version.unwrap_or(0) < target)
        .then_some(target)
}

mod formatted;
mod numeric;

// Exact v12 typing source from 06041f6, with lore and duplicate source omitted.
static SPLIT_COURSE: LazyLock<CourseBundle> = LazyLock::new(|| {
    serde_json::from_str(include_str!("migrations/rust_book_v12.json"))
        .expect("valid v12 Rust Book layout")
});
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
    if course.slug != "rust-the-book" || course.version < SPLIT_VERSION {
        return data_types_progress::migrate(course, progress);
    }
    if progress.bundle_version.is_some_and(|v| v >= course.version) {
        return Cow::Borrowed(progress);
    }
    if course.version >= LADDER_VERSION && progress.bundle_version.unwrap_or(0) < LADDER_VERSION {
        let mut prior = course.clone();
        prior.version = NUMERIC_SPLIT_VERSION;
        if let Some(lesson) = prior
            .chapters
            .iter_mut()
            .flat_map(|ch| &mut ch.lessons)
            .find(|l| l.id == "rb_c3e05_ladder")
        {
            *lesson = serde_json::from_str(include_str!("migrations/rust_book_v14_ladder.json"))
                .expect("v14 ladder");
            let old = migrate(&prior, progress);
            let mut next = old.into_owned();
            const ID: &str = "rb_c3e05_ladder";
            let mut only_ladder = next.clone();
            only_ladder.typed_by_lesson.retain(|k, _| k == ID);
            only_ladder.typed_files_by_lesson.retain(|k, _| k == ID);
            let updated = formatted::migrate(course, &prior, &only_ladder);
            next.typed_by_lesson.remove(ID);
            next.typed_files_by_lesson.remove(ID);
            next.typed_by_lesson.extend(updated.typed_by_lesson);
            next.typed_files_by_lesson
                .extend(updated.typed_files_by_lesson);
            next.bundle_version = Some(course.version);
            return Cow::Owned(next);
        }
    }
    if course.version >= NUMERIC_SPLIT_VERSION
        && progress.bundle_version.unwrap_or(0) < NUMERIC_SPLIT_VERSION
        && let Some((previous, chapter, index)) = numeric::previous_layout(course)
    {
        let formatted = migrate(&previous, progress);
        return Cow::Owned(numeric::migrate(
            course, &previous, chapter, index, &formatted,
        ));
    }
    if course.version < FORMATTED_VERSION {
        return Cow::Owned(migrate_split(course, progress));
    }
    if progress
        .bundle_version
        .is_some_and(|v| v >= FORMATTED_VERSION)
    {
        // Version changes after v13 do not use this migration.
        return Cow::Borrowed(progress);
    }
    if progress.bundle_version == Some(SPLIT_VERSION) {
        return Cow::Owned(formatted::migrate(course, &SPLIT_COURSE, progress));
    }
    let split = migrate_split(&SPLIT_COURSE, progress);
    Cow::Owned(formatted::migrate(course, &SPLIT_COURSE, &split))
}

fn migrate_split(course: &CourseBundle, progress: &CourseProgress) -> CourseProgress {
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
    migrated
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
    fn completing_the_v11_course_keeps_each_current_lesson_complete() {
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

    #[test]
    fn completing_the_v12_course_keeps_every_previously_editable_file_complete() {
        let current = codestep::courses::bundled_courses().remove(0);
        assert!(current.version >= FORMATTED_VERSION);
        let mut progress = CourseProgress {
            bundle_version: Some(SPLIT_VERSION),
            ..Default::default()
        };
        let mut files = Vec::new();
        for (ch, chapter) in SPLIT_COURSE.chapters.iter().enumerate() {
            for (idx, lesson) in chapter.lessons.iter().enumerate() {
                let (mut sessions, _) = build_lesson_sessions(&SPLIT_COURSE, ch, idx, None, None);
                for (path, session) in &mut sessions {
                    if session.stats().target_chars == 0 {
                        continue;
                    }
                    session.auto_complete();
                    let buffer = session.serialize_progress();
                    assert!(!buffer.is_empty());
                    files.push((ch, idx, path.clone()));
                    progress
                        .typed_files_by_lesson
                        .entry(lesson.id.clone())
                        .or_default()
                        .insert(path.clone(), buffer);
                }
            }
        }

        let migrated = migrate(&current, &progress);
        assert_eq!(migrated.bundle_version, Some(current.version));
        assert!(!files.is_empty());
        for (ch, old_idx, path) in files {
            let id = &SPLIT_COURSE.chapters[ch].lessons[old_idx].id;
            let idx = current.chapters[ch]
                .lessons
                .iter()
                .position(|lesson| &lesson.id == id)
                .expect("existing lessons retain their stable IDs");
            let lesson = &current.chapters[ch].lessons[idx];
            let (sessions, _) = build_lesson_sessions(
                &current,
                ch,
                idx,
                migrated.typed_files_by_lesson.get(&lesson.id),
                None,
            );
            let stats = sessions[&path].stats();
            assert!(
                stats.target_chars == 0 || stats.is_complete,
                "{} {path}",
                lesson.id
            );
        }
    }

    #[test]
    fn partial_v12_match_arm_moves_to_the_wrapped_line_and_keeps_the_typo() {
        use crate::storage::ChallengeProgress;

        let current = codestep::courses::bundled_courses().remove(0);
        let chapter = 5;
        let idx = SPLIT_COURSE.chapters[chapter]
            .lessons
            .iter()
            .position(|lesson| lesson.id == "rb_c6e01_messages")
            .unwrap();
        let (mut sessions, path) = build_lesson_sessions(&SPLIT_COURSE, chapter, idx, None, None);
        let old = sessions.get_mut(&path).unwrap();
        let row = old
            .target_lines
            .iter()
            .position(|line| line.contains("Message::ChangeColor(r, g, b) => format!"))
            .unwrap();
        old.auto_complete();
        for (i, line) in old.lines.iter().enumerate().skip(row + 1) {
            if line.is_editable() {
                old.line_buffers[i].clear();
            }
        }
        let challenge_id = "rb_c6e01_messages_challenge_sensor_events".to_owned();
        let challenge = ChallengeProgress {
            draft: "fn private_draft() {}".into(),
            passed: true,
        };
        let lesson = "rb_c6e01_messages";
        let mut progress = CourseProgress {
            bundle_version: Some(SPLIT_VERSION),
            selected_chapter: chapter,
            selected_lesson: idx,
            selected_challenge: Some(challenge_id.clone()),
            challenge_drafts: BTreeMap::from([(challenge_id.clone(), challenge)]),
            ..Default::default()
        };
        for (input, opener, expression) in [
            (
                "Message::ChangeColor(r, g, b) => formta",
                "complete",
                "formta",
            ),
            ("Message::ChangeColor(r, g, b) => X", "complete", "X"),
            ("X", "X", ""),
        ] {
            old.restore_legacy_line(row, &format!("            {input}"));
            progress
                .typed_by_lesson
                .insert(lesson.into(), old.serialize_progress());
            let migrated = migrate(&current, &progress);
            assert_eq!(
                (migrated.selected_chapter, migrated.selected_lesson),
                (chapter, idx)
            );
            assert_eq!(migrated.selected_challenge.as_ref(), Some(&challenge_id));
            assert_eq!(
                migrated.challenge_drafts[&challenge_id].draft,
                "fn private_draft() {}"
            );
            assert!(migrated.challenge_drafts[&challenge_id].passed);
            let (sessions, _) = build_lesson_sessions(
                &current,
                chapter,
                idx,
                migrated.typed_files_by_lesson.get(lesson),
                migrated.typed_by_lesson.get(lesson).map(String::as_str),
            );
            let new = &sessions[&path];
            let wrapped = new
                .target_lines
                .iter()
                .position(|line| line.contains("Message::ChangeColor(r, g, b) => {"))
                .unwrap();
            if opener == "complete" {
                assert_eq!(new.line_buffers[wrapped], new.target_lines[wrapped]);
            } else {
                assert_eq!(new.line_buffers[wrapped].trim_start(), opener);
            }
            assert_eq!(new.line_buffers[wrapped + 1].trim_start(), expression);
            assert!(!new.stats().is_complete);
            assert!(matches!(migrate(&current, &migrated), Cow::Borrowed(_)));
        }
    }
}

#[test]
fn ladder_upgrade_preserves_partial_and_completed_typing() {
    let course = codestep::courses::bundled_courses().remove(0);
    let mut prior = course.clone();
    prior.version = 14;
    let lesson = &mut prior.chapters[2].lessons[16];
    assert_eq!(lesson.id, "rb_c3e05_ladder");
    *lesson = serde_json::from_str(include_str!("migrations/rust_book_v14_ladder.json")).unwrap();
    let id = lesson.id.clone();
    for complete in [false, true] {
        let (mut files, path) = build_lesson_sessions(&prior, 2, 16, None, None);
        let old = files.get_mut(&path).unwrap();
        if complete {
            old.auto_complete();
        } else {
            let row = old
                .target_lines
                .iter()
                .position(|l| l.contains("let number"))
                .unwrap();
            old.restore_legacy_line(row, "    let num");
        }
        let progress = CourseProgress {
            selected_chapter: 2,
            selected_lesson: 16,
            bundle_version: Some(14),
            typed_by_lesson: [(id.clone(), old.serialize_progress())].into(),
            ..Default::default()
        };
        let next = migrate(&course, &progress);
        let (files, _) =
            build_lesson_sessions(&course, 2, 16, next.typed_files_by_lesson.get(&id), None);
        assert_eq!(files[&path].stats().is_complete, complete);
        if !complete {
            assert!(files[&path].line_buffers.iter().any(|l| l == "    let num"));
        }
    }
}
