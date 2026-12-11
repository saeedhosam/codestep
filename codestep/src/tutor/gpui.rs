//! Checkpoint guidance for the bundled GPUI Fundamentals course.

use super::{CheckpointRegion, Guidance, Run, collect_ordered_checkpoints, finish_run_guidance};
use crate::typing::TypingSession;
use std::{collections::BTreeMap, sync::LazyLock};

static RUN_NOTES: LazyLock<BTreeMap<&'static str, &'static str>> = LazyLock::new(|| {
    include_str!("gpui-run-notes.tsv")
        .lines()
        .map(|row| row.split_once('\t').expect("lesson ID and observation"))
        .collect()
});

pub(super) fn run_note(lesson_id: &str) -> Option<&'static str> {
    RUN_NOTES.get(lesson_id).copied()
}

pub(super) fn guidance(
    lesson_id: &str,
    active_file: &str,
    sessions: &BTreeMap<String, TypingSession>,
    code_complete: bool,
    run: Run,
) -> Option<Guidance> {
    let run_note = run_note(lesson_id)?;
    let steps = collect_ordered_checkpoints(lesson_id, active_file, sessions);
    let total = steps.len() + 1;
    if let Some((step, checkpoint)) = steps.iter().enumerate().find(|(_, step)| !step.matched()) {
        return Some(Guidance {
            cue: checkpoint.cue().into(),
            note: checkpoint.note_text(active_file, None),
            illustration: None,
            step: step + 1,
            total,
            complete: false,
            chapter_page: "",
            region: CheckpointRegion::new(
                checkpoint.file,
                checkpoint.session,
                checkpoint.from,
                checkpoint.through,
            ),
        });
    }
    Some(finish_run_guidance(
        total,
        code_complete,
        steps.is_empty(),
        run,
        run_note,
        "",
    ))
}

#[cfg(test)]
mod tests {
    use super::super::collect_file_checkpoints;
    use super::*;
    use codestep::curriculum::DEFAULT_GPUI_COURSE_SLUG;
    use std::collections::HashSet;

    #[test]
    fn every_gpui_lesson_has_valid_checkpoints_and_unique_run_note() {
        let course = codestep::courses::bundled_course(DEFAULT_GPUI_COURSE_SLUG)
            .expect("GPUI Fundamentals must be bundled");
        let mut seen_run_notes = HashSet::new();
        let mut covered = 0;

        for (c, chapter) in course.chapters.iter().enumerate() {
            for (l, lesson) in chapter.lessons.iter().enumerate() {
                let (mut files, _) = crate::build_lesson_sessions(&course, c, l, None, None);
                let guide = |files: &BTreeMap<String, TypingSession>, complete, run| {
                    crate::tutor::guidance(
                        &course.slug,
                        c,
                        &lesson.id,
                        &lesson.active_file,
                        files,
                        complete,
                        run,
                    )
                    .unwrap_or_else(|| panic!("No guide for {}", lesson.id))
                };

                for (path, file) in &files {
                    for line in file.lines.iter().filter(|line| line.is_editable()) {
                        for span in &line.spans {
                            assert!(
                                span.text.is_ascii() || span.auto_skip,
                                "{}: {path} requires typing non-ASCII {:?}",
                                lesson.id,
                                span.text
                            );
                        }
                    }
                    let mut steps = Vec::new();
                    collect_file_checkpoints(5, false, path, file, &mut steps);
                    for step in steps {
                        let typed = (step.from..=step.through)
                            .filter(|&i| {
                                file.lines[i].is_editable()
                                    && !file.target_lines[i].trim().is_empty()
                            })
                            .count();
                        assert!(typed <= 12, "{}: {path} has {typed} typed lines", lesson.id);
                        assert!(
                            !step.cue().to_ascii_lowercase().contains("type through"),
                            "{}: {path}",
                            lesson.id
                        );
                        let rendered = step.note_text(path, None);
                        assert!(
                            rendered.split_whitespace().count() <= 130,
                            "{} note exceeds 130 words",
                            lesson.id
                        );
                    }
                }

                let first = guide(&files, false, Run::Idle);
                assert_eq!(first.step, 1, "{}", lesson.id);
                assert!(!first.complete, "{}", lesson.id);
                assert!(
                    !first.book_note().contains("doc.rust-lang.org"),
                    "{} must not link to Rust Book",
                    lesson.id
                );

                let note = run_note(&lesson.id)
                    .unwrap_or_else(|| panic!("Missing GPUI run note for {}", lesson.id));
                assert!(
                    seen_run_notes.insert(note),
                    "Duplicate GPUI run note on {}",
                    lesson.id
                );
                covered += 1;

                for file in files.values_mut() {
                    file.auto_complete();
                }
                let ready = guide(&files, true, Run::Idle);
                assert_eq!(ready.step, ready.total, "{}", lesson.id);
                assert!(!ready.complete, "{}", lesson.id);
                assert!(ready.region.is_none(), "{}", lesson.id);
                assert!(!guide(&files, true, Run::Running).complete, "{}", lesson.id);
                assert!(guide(&files, true, Run::Passed).complete, "{}", lesson.id);
            }
        }

        assert_eq!(covered, 32);
        assert_eq!(covered, RUN_NOTES.len());
    }
}
