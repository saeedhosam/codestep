//! Checkpoints for the rest of the bundled Rust Book. Use existing authored
//! token annotations on editable lines so the Book and hover help stay in sync.
mod illustrations;

use super::{CheckpointRegion, Guidance, Run};
use crate::{curriculum::TokenNote, typing::TypingSession};
use std::{collections::BTreeMap, sync::LazyLock};

static RUN_NOTES: LazyLock<BTreeMap<&'static str, &'static str>> = LazyLock::new(|| {
    include_str!("run-notes.tsv")
        .lines()
        .map(|row| row.split_once('\t').expect("lesson ID and observation"))
        .collect()
});

const CHAPTER_PAGES: &[&str] = &[
    "ch01-00-getting-started.html",
    "ch02-00-guessing-game-tutorial.html",
    "ch03-00-common-programming-concepts.html",
    "ch04-00-understanding-ownership.html",
    "ch05-00-structs.html",
    "ch06-00-enums.html",
    "ch07-00-managing-growing-projects-with-packages-crates-and-modules.html",
    "ch08-00-common-collections.html",
    "ch09-00-error-handling.html",
    "ch10-00-generics.html",
    "ch11-00-testing.html",
    "ch12-00-an-io-project.html",
    "ch13-00-functional-features.html",
    "ch14-00-more-about-cargo.html",
    "ch15-00-smart-pointers.html",
    "ch16-00-concurrency.html",
    "ch17-00-async-await.html",
    "ch18-00-oop.html",
    "ch19-00-patterns.html",
    "ch20-00-advanced-features.html",
    "ch21-00-final-project-a-web-server.html",
];

pub(super) fn chapter_page(chapter: usize) -> Option<&'static str> {
    CHAPTER_PAGES.get(chapter).copied()
}

pub(super) fn run_note(lesson_id: &str) -> Option<&'static str> {
    RUN_NOTES.get(lesson_id).copied()
}

struct Checkpoint<'a> {
    file: &'a str,
    session: &'a TypingSession,
    from: usize,
    through: usize,
    note: Option<&'a TokenNote>,
}

impl Checkpoint<'_> {
    fn matched(&self) -> bool {
        (self.from..=self.through).all(|i| {
            !self.session.lines[i].is_editable()
                || self.session.line_buffers[i] == self.session.target_lines[i]
        })
    }

    fn cue(&self) -> &str {
        match self.note {
            Some(note) => note
                .title
                .as_deref()
                .map(str::trim)
                .filter(|title| !title.is_empty())
                .unwrap_or("See what this code does"),
            None => "Put this part together",
        }
    }

    fn note(&self, lesson_id: &str, active_file: &str) -> String {
        let body = self.note.map_or(
            "Follow the marked code. The prefilled code is already part of the program.",
            |note| note.body.as_str(),
        );
        let mut text = if self.file == active_file {
            body.to_owned()
        } else {
            format!("Work in `{}`.\n\n{body}", self.file)
        };
        if let Some(illustrations::Content::Markdown(markdown)) = self.illustration(lesson_id) {
            text.push_str("\n\n");
            text.push_str(markdown);
        }
        text
    }

    fn illustration(&self, lesson_id: &str) -> Option<&'static illustrations::Content> {
        let title = self.note?.title.as_deref()?.trim();
        illustrations::find(lesson_id, self.file, title).map(|entry| &entry.content)
    }
}

fn split_long_step<'a>(
    file: &'a str,
    session: &'a TypingSession,
    mut from: usize,
    through: usize,
    steps: &mut Vec<Checkpoint<'a>>,
) -> usize {
    const MAX_TYPED_LINES: usize = 12;
    loop {
        let mut editable = (from..=through)
            .filter(|&i| {
                session.lines[i].is_editable() && !session.target_lines[i].trim().is_empty()
            })
            .peekable();
        let chunk: Vec<_> = editable.by_ref().take(MAX_TYPED_LINES).collect();
        if editable.peek().is_none() {
            return from;
        }
        // Prefer a statement or block boundary toward the end of the chunk.
        // This is pacing, not Rust parsing: a long expression can still span
        // checkpoints, and only the final Run step checks the whole program.
        let cut = chunk
            .iter()
            .rposition(|&i| session.target_lines[i].trim_end().ends_with([';', '}']))
            .filter(|i| *i >= MAX_TYPED_LINES / 2)
            .unwrap_or(MAX_TYPED_LINES - 1);
        let end = chunk[cut];
        steps.push(Checkpoint {
            file,
            session,
            from,
            through: end,
            note: None,
        });
        from = end + 1;
    }
}

fn walk_file<'a>(
    lesson: &str,
    file: &'a str,
    session: &'a TypingSession,
    steps: &mut Vec<Checkpoint<'a>>,
) {
    // Control Flow deliberately marks seven complete runnable examples.
    let max_notes = if lesson == "rb_c3e05" { 7 } else { 5 };
    let Some(last) = session.lines.iter().rposition(|line| line.is_editable()) else {
        return;
    };

    let notes = session
        .lines
        .iter()
        .enumerate()
        .filter_map(|(i, line)| {
            line.is_editable()
                .then(|| {
                    line.spans
                        .iter()
                        .find_map(|span| span.note.as_ref().filter(|n| !n.body.trim().is_empty()))
                })
                .flatten()
                .map(|note| (i, note))
        })
        .collect::<Vec<_>>();

    // Spread the notes across longer files. Non-selected annotations stay
    // available on hover, along with the original full lesson notes.
    let count = notes.len().min(max_notes);
    let mut from = 0;
    for idx in 0..count {
        let note_idx = if count == 1 {
            0
        } else {
            idx * (notes.len() - 1) / (count - 1)
        };
        let (mut line, note) = notes[note_idx];
        if lesson == "rb_c3e05"
            && idx + 1 == count
            && session.target_lines[line + 1..=last]
                .iter()
                .all(|text| matches!(text.trim(), "" | "}" | "};"))
        {
            line = last;
        }
        from = split_long_step(file, session, from, line, steps);
        steps.push(Checkpoint {
            file,
            session,
            from,
            through: line,
            note: Some(note),
        });
        from = line + 1;
    }
    if from <= last {
        from = split_long_step(file, session, from, last, steps);
        steps.push(Checkpoint {
            file,
            session,
            from,
            through: last,
            note: None,
        });
    }
}

pub(super) fn guidance(
    chapter: usize,
    lesson_id: &str,
    active_file: &str,
    sessions: &BTreeMap<String, TypingSession>,
    code_complete: bool,
    run: Run,
) -> Option<Guidance> {
    let run_note = run_note(lesson_id)?;
    let chapter_page = chapter_page(chapter)?;
    let mut steps = Vec::new();
    if let Some((file, session)) = sessions.get_key_value(active_file) {
        walk_file(lesson_id, file, session, &mut steps);
    }
    for (file, session) in sessions {
        if file != active_file {
            walk_file(lesson_id, file, session, &mut steps);
        }
    }
    let total = steps.len() + 1;
    if let Some((step, checkpoint)) = steps.iter().enumerate().find(|(_, step)| !step.matched()) {
        return Some(Guidance {
            cue: checkpoint.cue().into(),
            note: checkpoint.note(lesson_id, active_file),
            illustration: match checkpoint.illustration(lesson_id) {
                Some(illustrations::Content::Native(kind)) => Some(*kind),
                _ => None,
            },
            step: step + 1,
            total,
            complete: false,
            chapter_page,
            region: CheckpointRegion::new(
                checkpoint.file,
                checkpoint.session,
                checkpoint.from,
                checkpoint.through,
            ),
        });
    }
    let complete = (code_complete || steps.is_empty()) && run == Run::Passed;
    let cue = if complete {
        "Checkpoint complete."
    } else if run == Run::Running {
        "Check the result in the terminal."
    } else {
        "Run and check the result."
    };
    Some(Guidance {
        cue: cue.into(),
        note: run_note.into(),
        illustration: None,
        step: total,
        total,
        complete,
        chapter_page,
        region: None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_bundled_lesson_has_a_short_checkpoint_and_its_own_chapter_link() {
        let course = codestep::courses::bundled_courses()
            .into_iter()
            .find(|course| course.slug == "rust-the-book")
            .unwrap();
        let mut covered = 0;
        let mut seen_illustrations = BTreeMap::new();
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
                                "{}: {path} requires typing {:?}",
                                lesson.id,
                                span.text
                            );
                        }
                    }
                    let mut steps = Vec::new();
                    walk_file(&lesson.id, path, file, &mut steps);
                    for step in steps {
                        let typed = (step.from..=step.through)
                            .filter(|&i| {
                                file.lines[i].is_editable()
                                    && !file.target_lines[i].trim().is_empty()
                            })
                            .count();
                        assert!(typed <= 12, "{}: {path}", lesson.id);
                        assert!(
                            !step.cue().to_ascii_lowercase().contains("type through"),
                            "{}: {path}",
                            lesson.id
                        );
                        let rendered = step.note(&lesson.id, path);
                        if let Some(note) = step.note {
                            assert!(rendered.starts_with(&note.body));
                        }
                        if let Some(content) = step.illustration(&lesson.id) {
                            assert_eq!(
                                rendered.contains("```text\n"),
                                matches!(content, illustrations::Content::Markdown(_)),
                                "native visual must replace, not duplicate, the text diagram"
                            );
                            *seen_illustrations
                                .entry((lesson.id.clone(), path.clone(), step.cue().to_owned()))
                                .or_insert(0) += 1;
                        }
                        assert!(rendered.split_whitespace().count() <= 130, "{}", lesson.id);
                    }
                }
                let first = guide(&files, false, Run::Idle);
                assert_eq!(first.step, 1, "{}", lesson.id);
                assert_eq!(
                    first.chapter_page,
                    chapter_page(c).unwrap(),
                    "{}",
                    lesson.id
                );
                assert!(
                    first.note.split_whitespace().count() <= 130,
                    "{}",
                    lesson.id
                );
                assert!(!first.complete, "{}", lesson.id);
                if c != 1 {
                    assert!(run_note(&lesson.id).is_some(), "{}", lesson.id);
                    covered += 1;
                }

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
        let expected: BTreeMap<_, _> = illustrations::ALL
            .iter()
            .map(|entry| {
                (
                    (
                        entry.lesson.to_owned(),
                        entry.file.to_owned(),
                        entry.title.to_owned(),
                    ),
                    1,
                )
            })
            .collect();
        assert_eq!(
            seen_illustrations, expected,
            "illustration checkpoint anchors"
        );
        assert_eq!(
            covered,
            RUN_NOTES.len(),
            "Run notes include unused lesson IDs"
        );
    }

    #[test]
    fn control_flow_runs_each_example_in_its_own_lesson() {
        let course = codestep::courses::bundled_courses().remove(0);
        let chapter = 2;
        let path = "src/main.rs";
        let examples: Vec<_> = course.chapters[chapter]
            .lessons
            .iter()
            .enumerate()
            .filter(|(_, lesson)| lesson.id.starts_with("rb_c3e05"))
            .collect();
        assert_eq!(examples.len(), 7);
        for ((index, lesson), expected) in examples.into_iter().zip([
            "condition was true",
            "else if number % 3",
            "let number = if",
            "break counter * 2",
            "while number != 0",
            "for element in a",
            "for number in (1..4).rev()",
        ]) {
            assert!(lesson.blank_slate);
            let (mut files, _) = crate::build_lesson_sessions(&course, chapter, index, None, None);
            let s = files.get_mut(path).unwrap();
            s.auto_complete();
            let source = s.assemble_source();
            assert!(source.contains(expected), "{}", lesson.id);
            assert_eq!(source.matches("fn main()").count(), 1);
            assert!(!(source.contains("for number") && source.contains("while number")));
        }
    }

    #[test]
    fn data_types_parts_keep_the_parse_and_print_pair_and_prefill_unicode() {
        let course = codestep::courses::bundled_courses().remove(0);
        let chapter = 2;
        let path = "src/main.rs";
        let index = |id: &str| {
            course.chapters[chapter]
                .lessons
                .iter()
                .position(|l| l.id == id)
                .unwrap()
        };
        let (mut files, _) =
            crate::build_lesson_sessions(&course, chapter, index("rb_c3e02"), None, None);
        let guide = |files: &BTreeMap<String, TypingSession>| {
            guidance(chapter, "rb_c3e02", path, files, false, Run::Idle).unwrap()
        };
        let first = guide(&files);
        assert_eq!(first.total, 2);
        assert_eq!(first.region.unwrap().lines_in(path), Some(&(1..=2)));
        let session = files.get_mut(path).unwrap();
        session.line_buffers[1] = session.target_lines[1].clone();
        assert_eq!(guide(&files).step, 1, "parsing alone should not advance");
        files.get_mut(path).unwrap().auto_complete();
        assert_eq!(guide(&files).step, 2);

        let (files, _) = crate::build_lesson_sessions(
            &course,
            chapter,
            index("rb_c3e02_booleans_chars"),
            None,
            None,
        );
        let session = &files[path];
        for literal in ["'ℤ'", "'😻'"] {
            let row = session
                .target_lines
                .iter()
                .position(|line| line.contains(literal))
                .unwrap();
            assert!(!session.lines[row].is_editable());
            assert!(session.assemble_source().contains(literal));
        }
    }

    #[test]
    fn an_earlier_typo_and_a_missing_second_file_both_block_progress() {
        let parse = |source| TypingSession::new(crate::syntax::parse_lesson_source(source));
        let main = "src/main.rs";
        let module = "src/garden.rs";
        let mut files = BTreeMap::from([
            (main.to_string(), parse("mod garden;\nfn main() {}")),
            (
                module.to_string(),
                parse(
                    "/*@note[Public function]: Expose it to the parent.*/pub fn grow() {}/*@endnote*/",
                ),
            ),
        ]);
        let guide = |files: &BTreeMap<String, TypingSession>| {
            guidance(6, "rb_c7e02", main, files, false, Run::Idle).unwrap()
        };
        let first = guide(&files);
        assert_eq!(first.cue, "Put this part together");
        assert!(!first.note.contains(main));
        let first_region = first.region.as_ref().unwrap();
        assert_eq!(first_region.lines_in(main), Some(&(0..=1)));
        assert!(first_region.lines_in(module).is_none());
        let session = files.get_mut(main).unwrap();
        session.line_buffers[1] = session.target_lines[1].clone();
        assert_eq!(
            guide(&files).step,
            first.step,
            "a later line must not skip the first one"
        );
        files.get_mut(main).unwrap().auto_complete();
        let second = guide(&files);
        assert_eq!(second.step, 2);
        assert_eq!(second.cue, "Public function");
        assert_eq!(
            second.note,
            "Work in `src/garden.rs`.\n\nExpose it to the parent."
        );
        let second_region = second.region.as_ref().unwrap();
        assert!(second_region.lines_in(main).is_none());
        assert_eq!(second_region.lines_in(module), Some(&(0..=0)));
        files.get_mut(module).unwrap().auto_complete();
        assert_eq!(guide(&files).cue, "Run and check the result.");
        files.get_mut(main).unwrap().reset();
        assert_eq!(guide(&files).step, 1);
    }
}
