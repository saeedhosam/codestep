//! Checkpoint guidance for bundled courses.
mod book;
mod gpui;
pub(crate) mod recall;
mod wgpu;

use crate::curriculum::{DEFAULT_GPUI_COURSE_SLUG, DEFAULT_WGPU_COURSE_SLUG, TokenNote};
use crate::typing::TypingSession;
use std::collections::BTreeMap;

struct Step {
    /// Exact authored lines that end this checkpoint, ignoring indentation.
    through: &'static str,
    cue: &'static str,
    note: &'static str,
}

struct Lesson {
    steps: &'static [Step],
    run: &'static str,
    run_note: &'static str,
    done_note: &'static str,
    output_prefix: &'static str,
}

const GUESSING_GAME_PAGE: &str = "ch02-00-guessing-game-tutorial.html";

fn lesson(id: &str) -> Option<Lesson> {
    Some(match id {
        "rb_s2g00" => Lesson {
            steps: &[Step {
                through: r#"println!("Guessing game ready!");"#,
                cue: "Change the starter greeting.",
                note: "CodeStep has already created a Cargo project. Edit the greeting in `src/main.rs`, the entry point for the game. Outside CodeStep, `cargo new guessing_game` creates the project and its `Cargo.toml` manifest.",
            }],
            run: "Run the game and check the greeting.",
            run_note: "Run builds and starts the program, like `cargo run` in your own project. Look for **Guessing game ready!** in the terminal.",
            done_note: "Your project builds and runs. Next, let the player type a guess.",
            output_prefix: "Guessing game ready!",
        },
        "rb_s2g01" => Lesson {
            steps: &[
                Step {
                    through: r#"println!("Please input your guess.");"#,
                    cue: "Ask the player for a guess.",
                    note: "`println!` writes a line to the terminal. The `!` means it’s a macro. CodeStep has already imported `std::io`, the standard input/output module.",
                },
                Step {
                    through: "let mut guess = String::new();",
                    cue: "Create a mutable string for the guess.",
                    note: "`let` creates a binding. Rust bindings are immutable by default, so add `mut` to let input change `guess`. `String::new()` makes an empty, growable string.",
                },
                Step {
                    through: r#".expect("Failed to read line");"#,
                    cue: "Read one line into the string.",
                    note: "`io::stdin().read_line(&mut guess)` borrows the string mutably and appends the input, including Enter’s newline. It returns `Result`: `Ok` holds the byte count; `Err` holds the I/O error. `expect` stops the program with a message on `Err`.",
                },
                Step {
                    through: r#"println!("You guessed: {guess}");"#,
                    cue: "Print the guess back to the player.",
                    note: r#"`{guess}` inserts the variable into the output. For expressions, use a separate argument, e.g. `println!("{}", 2 + 3)`."#,
                },
            ],
            run: "Run, enter 42, and check the echo.",
            run_note: "Enter **42** in the terminal. The game should show **You guessed: 42**. It still treats the guess as text.",
            done_note: "The game reads and echoes input. Next, give it a secret number.",
            output_prefix: "You guessed:",
        },
        "rb_s2g02" => Lesson {
            steps: &[
                Step {
                    through: "let secret_number = rand::rng().random_range(1..=100);",
                    cue: "Generate a secret from 1 to 100.",
                    note: "CodeStep already added the `rand` library crate and imported its prelude, which makes the `RngExt` methods available. No manifest edit is needed. `rand::rng()` gives you a thread-local generator; `1..=100` includes both endpoints.",
                },
                Step {
                    through: r#"println!("The secret number is: {secret_number}");"#,
                    cue: "Print the secret for debugging.",
                    note: "Print the secret temporarily to check the game. You’ll remove it when you add repeated guesses. Each run samples independently, so getting the same number twice is fine.",
                },
            ],
            run: "Run, enter a guess, and check the secret.",
            run_note: "Look for a secret between **1** and **100**, then enter a guess to finish the run. In your own project, `Cargo.toml` declares dependency requirements; `Cargo.lock` pins the resolved versions for repeatable builds. `cargo update` refreshes them within the manifest’s requirements.",
            done_note: "The game generates a secret and reads a guess. Next, compare them.",
            output_prefix: "The secret number is:",
        },
        "rb_s2g03" => Lesson {
            steps: &[
                Step {
                    through: r#"let guess: u32 = guess.trim().parse().expect("Please type a number!");"#,
                    cue: "Turn the input text into a number.",
                    note: "`trim()` removes whitespace, including the newline. Rust can’t compare input text with a number directly. The `u32` annotation tells `parse()` to expect an unsigned 32-bit integer. The new `guess` shadows the string binding; Rust infers the secret’s type from the comparison. `expect` still stops the game on invalid input; you’ll fix that next.",
                },
                Step {
                    through: concat!(r#"Ordering::Equal => println!("You win!"),"#, "\n}"),
                    cue: "Compare the guess and handle all three outcomes.",
                    note: "`guess.cmp(&secret_number)` returns `Ordering::Less`, `Greater`, or `Equal`. `match` checks the arms and runs the matching one. Rust requires every possible outcome to be covered.",
                },
            ],
            run: "Run and try guessing the printed secret.",
            run_note: "Enter the printed secret to see **You win!**. Try another run with a smaller or larger guess to check the other arms.",
            done_note: "The game can compare a guess. Next, keep it running until the player wins.",
            output_prefix: "You win!",
        },
        "rb_s2g04" => Lesson {
            steps: &[
                Step {
                    through: r#"let mut guess = String::new();"#,
                    cue: "Start the loop and ask for a fresh guess.",
                    note: "`loop` repeats until you leave it with `break`. Create a fresh string inside the loop so each line starts empty. The secret stays outside the loop, so it doesn’t change on each guess.",
                },
                Step {
                    through: "if bytes_read == 0 {\nbreak;\n}",
                    cue: "Read a line and check for end of input.",
                    note: r#"`read_line` appends to the string. `Ok(n)` counts only the **new bytes** from this call.

```text
Input    Bytes added     Result
42↵      [4][2][\n]      Ok(3)
↵        [\n]            Ok(1)
EOF      (no bytes)      Ok(0)
```

Each box is one byte. These examples use LF (`\n`). With CRLF (`\r\n`), Enter adds two bytes instead of one.

`Ok(0)` means **end of input**. Zero is a count, not a special byte; the string may still hold earlier text. Break so the loop stops asking for input that won’t arrive."#,
                },
                Step {
                    through: "Err(_) => continue,\n};",
                    cue: "Skip invalid input and ask again.",
                    note: r#"Replace `expect` on `.parse()` with `match` so a bad guess doesn’t end the game.

```text
.parse()
  ├─ Ok(num) → use num
  └─ Err(_)  → continue ↺
                ask again
```

`_` ignores the error value. `continue` skips everything below it in this round and goes back to the top of the loop."#,
                },
                Step {
                    through: concat!(r#"println!("You win!");"#, "\nbreak;\n}"),
                    cue: "Keep comparing until a guess wins.",
                    note: "Small and large guesses stay in the loop. In the equal arm, print the win message and `break`. The debug print of the secret is gone, so the player has to find it.",
                },
            ],
            run: "Run and try text, then narrow down the secret.",
            run_note: "Try **abc** to check that bad input doesn’t stop the game. Then start at **50** and halve the remaining range after each hint. A correct guess should end the loop.",
            done_note: "You built a guessing game with input, randomness, comparisons, and retries.",
            output_prefix: "You win!",
        },
        _ => return None,
    })
}

pub(crate) fn saw_expected_output(lesson_id: &str, output: &str) -> bool {
    // For general lessons the caller already requires a successful run of
    // complete learner code. The Guessing Game also requires its milestone.
    if let Some(lesson) = lesson(lesson_id) {
        output
            .lines()
            .any(|line| line.starts_with(lesson.output_prefix))
    } else {
        book::run_note(lesson_id).is_some()
            || gpui::run_note(lesson_id).is_some()
            || wgpu::run_note(lesson_id).is_some()
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Run {
    Idle,
    Running,
    Passed,
}

pub(crate) struct CheckpointRegion {
    file: String,
    lines: std::ops::RangeInclusive<usize>,
}

impl CheckpointRegion {
    fn new(file: &str, session: &TypingSession, from: usize, through: usize) -> Option<Self> {
        let mut editable = (from..=through).filter(|&i| {
            session.lines.get(i).is_some_and(|line| line.is_editable())
                && !session.target_lines[i].trim().is_empty()
        });
        let first = editable.next()?;
        let last = editable.next_back().unwrap_or(first);
        Some(Self {
            file: file.into(),
            lines: first..=last,
        })
    }

    pub fn lines_in(&self, file: &str) -> Option<&std::ops::RangeInclusive<usize>> {
        (self.file == file).then_some(&self.lines)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum NativeIllustration {
    Workshop(&'static str),
}

pub(crate) struct Guidance {
    pub cue: String,
    pub note: String,
    pub illustration: Option<NativeIllustration>,
    chapter_page: &'static str,
    pub step: usize,
    pub total: usize,
    pub complete: bool,
    pub region: Option<CheckpointRegion>,
}

/// A short visual cue for forward progress, independent of render frequency.
#[derive(Default)]
pub(crate) struct CheckpointFeedback {
    last: Option<(usize, bool)>,
    pulse: Option<usize>,
    sequence: usize,
}

impl CheckpointFeedback {
    pub fn reset(&mut self) {
        self.last = None;
        self.pulse = None;
    }

    pub fn observe(&mut self, guidance: Option<&Guidance>) -> Option<usize> {
        let next = guidance.map(|guide| (guide.step, guide.complete));
        if self.last != next {
            self.pulse = match (self.last, next) {
                (Some((previous, was_complete)), Some((step, complete)))
                    if step > previous || (step == previous && complete && !was_complete) =>
                {
                    self.sequence = self.sequence.wrapping_add(1);
                    Some(self.sequence)
                }
                _ => None,
            };
            self.last = next;
        }
        self.pulse
    }
}

/// Show a centered reading pause on the first visit to each unfinished step.
#[derive(Default)]
pub(crate) struct CheckpointPause {
    furthest_step: usize,
    furthest_popup_step: usize,
    active: Option<usize>,
    sequence: usize,
}

impl CheckpointPause {
    pub fn reset(&mut self) {
        self.furthest_step = 0;
        self.furthest_popup_step = 0;
        self.active = None;
    }

    pub fn observe(&mut self, step: usize, complete: bool, popups_enabled: bool) -> bool {
        if complete || step <= self.furthest_step {
            return false;
        }
        self.furthest_step = step;
        // Remember steps reached with popups off so turning them back on
        // never interrupts the current checkpoint.
        if !popups_enabled {
            return false;
        }
        self.furthest_popup_step = step;
        self.sequence = self.sequence.wrapping_add(1);
        self.active = Some(self.sequence);
        true
    }

    pub fn active(&self) -> Option<usize> {
        self.active
    }

    pub fn dismiss(&mut self) -> bool {
        self.active.take().is_some()
    }

    pub fn panel_pulse(&self, step: usize, complete: bool, pulse: Option<usize>) -> Option<usize> {
        // The reading pause already announced this step. Do not replay that
        // pulse on the underlying tutor or Book note when the popup closes.
        if self.active.is_some() || (!complete && step <= self.furthest_popup_step) {
            None
        } else {
            pulse
        }
    }
}

impl Guidance {
    pub fn book_note(&self) -> String {
        if self.chapter_page.is_empty() {
            self.note.clone()
        } else {
            format!(
                "{}\n\n[Read the full Rust Book chapter](https://doc.rust-lang.org/book/{})",
                self.note, self.chapter_page
            )
        }
    }
}

pub(super) struct Checkpoint<'a> {
    pub file: &'a str,
    pub session: &'a TypingSession,
    pub from: usize,
    pub through: usize,
    pub note: Option<&'a TokenNote>,
}

impl Checkpoint<'_> {
    pub(super) fn matched(&self) -> bool {
        (self.from..=self.through).all(|i| {
            !self.session.lines[i].is_editable()
                || self.session.line_buffers[i] == self.session.target_lines[i]
        })
    }

    pub(super) fn cue(&self) -> &str {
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

    pub(super) fn note_text(&self, active_file: &str, extra_markdown: Option<&str>) -> String {
        let body = self.note.map_or(
            "Follow the marked code. The prefilled code is already part of the program.",
            |note| note.body.as_str(),
        );
        let mut text = if self.file == active_file {
            body.to_owned()
        } else {
            format!("Work in `{}`.\n\n{body}", self.file)
        };
        if let Some(markdown) = extra_markdown {
            text.push_str("\n\n");
            text.push_str(markdown);
        }
        text
    }
}

pub(super) fn split_long_step<'a>(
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

pub(super) fn collect_file_checkpoints<'a>(
    max_notes: usize,
    snap_trailing_braces: bool,
    file: &'a str,
    session: &'a TypingSession,
    steps: &mut Vec<Checkpoint<'a>>,
) {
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

    let count = notes.len().min(max_notes);
    let mut from = 0;
    for idx in 0..count {
        let note_idx = if count == 1 {
            0
        } else {
            idx * (notes.len() - 1) / (count - 1)
        };
        let (mut line, note) = notes[note_idx];
        if snap_trailing_braces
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

pub(super) fn collect_ordered_checkpoints<'a>(
    lesson: &str,
    active_file: &'a str,
    sessions: &'a BTreeMap<String, TypingSession>,
) -> Vec<Checkpoint<'a>> {
    let max_notes = if lesson == "rb_c3e05" { 7 } else { 5 };
    let snap = lesson == "rb_c3e05";
    let mut steps = Vec::new();
    if let Some((file, session)) = sessions.get_key_value(active_file) {
        collect_file_checkpoints(max_notes, snap, file, session, &mut steps);
    }
    for (file, session) in sessions {
        if file != active_file {
            collect_file_checkpoints(max_notes, snap, file, session, &mut steps);
        }
    }
    steps
}

pub(super) fn finish_run_guidance(
    total: usize,
    code_complete: bool,
    empty_steps: bool,
    run: Run,
    run_note: &str,
    chapter_page: &'static str,
) -> Guidance {
    let complete = (code_complete || empty_steps) && run == Run::Passed;
    let cue = if complete {
        "Checkpoint complete."
    } else if run == Run::Running {
        "Check the result in the terminal."
    } else {
        "Run and check the result."
    };
    Guidance {
        cue: cue.into(),
        note: run_note.into(),
        illustration: None,
        step: total,
        total,
        complete,
        chapter_page,
        region: None,
    }
}

// Fail closed if an older or modified course doesn't have these authored lines.
fn boundary(session: &TypingSession, through: &str) -> Option<usize> {
    let line_count = through.lines().count();
    let mut matches = session
        .target_lines
        .windows(line_count)
        .enumerate()
        .filter(|(_, lines)| lines.iter().map(|line| line.trim()).eq(through.lines()));
    let (start, _) = matches.next()?;
    if matches.next().is_some() {
        return None;
    }
    (start..start + line_count)
        .rev()
        .find(|&index| session.lines[index].is_editable())
}

pub(crate) fn guidance(
    course_slug: &str,
    chapter: usize,
    lesson_id: &str,
    active_file: &str,
    sessions: &BTreeMap<String, TypingSession>,
    code_complete: bool,
    run: Run,
) -> Option<Guidance> {
    if course_slug == DEFAULT_GPUI_COURSE_SLUG {
        return gpui::guidance(lesson_id, active_file, sessions, code_complete, run);
    }
    if course_slug == DEFAULT_WGPU_COURSE_SLUG {
        return wgpu::guidance(lesson_id, active_file, sessions, code_complete, run);
    }
    if course_slug != "rust-the-book" {
        return None;
    }
    if lesson(lesson_id).is_some() {
        guessing_game(
            lesson_id,
            active_file,
            sessions.get(active_file)?,
            code_complete,
            run,
        )
    } else {
        book::guidance(
            chapter,
            lesson_id,
            active_file,
            sessions,
            code_complete,
            run,
        )
    }
}

fn guessing_game(
    lesson_id: &str,
    file: &str,
    session: &TypingSession,
    code_complete: bool,
    run: Run,
) -> Option<Guidance> {
    let plan = lesson(lesson_id)?;
    let total = plan.steps.len() + 1;
    let mut next = None;
    let mut previous_end = None;
    for (step, task) in plan.steps.iter().enumerate() {
        let end = boundary(session, task.through)?;
        if previous_end.is_some_and(|prev| prev >= end) {
            return None;
        }
        // Check only editable rows. Inherited context cannot earn a checkpoint.
        let begin = previous_end.map_or(0, |prev| prev + 1);
        if next.is_none()
            && (begin..=end).any(|i| {
                session.lines[i].is_editable() && session.line_buffers[i] != session.target_lines[i]
            })
        {
            next = Some(Guidance {
                cue: task.cue.into(),
                note: task.note.into(),
                chapter_page: GUESSING_GAME_PAGE,
                illustration: None,
                step: step + 1,
                total,
                complete: false,
                region: CheckpointRegion::new(file, session, begin, end),
            });
        }
        previous_end = Some(end);
    }
    if next.is_some() {
        return next;
    }
    let complete = code_complete && run == Run::Passed;
    let (cue, note) = if !code_complete {
        (
            "Finish the remaining lines.",
            "Complete the editable lines and closing braces before running the game.",
        )
    } else if complete {
        ("Checkpoint complete.", plan.done_note)
    } else if run == Run::Running {
        ("Check the game in the terminal.", plan.run_note)
    } else {
        (plan.run, plan.run_note)
    };
    Some(Guidance {
        cue: cue.into(),
        note: note.into(),
        chapter_page: GUESSING_GAME_PAGE,
        illustration: None,
        step: total,
        total,
        complete,
        region: if code_complete {
            None
        } else {
            session.lines.len().checked_sub(1).and_then(|end| {
                let start = previous_end.map_or(0, |prev| prev + 1);
                CheckpointRegion::new(file, session, start, end)
            })
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checkpoint_markers_leave_blank_margins_unmarked() {
        let src = "   \nlet parsed = 42;\n\n\nlet next = 2.0;\n   \n";
        let session = TypingSession::new(crate::syntax::parse_lesson_source(src));
        let file = "src/main.rs";
        let first = CheckpointRegion::new(file, &session, 0, 2).unwrap();
        let next = CheckpointRegion::new(file, &session, 3, 5).unwrap();
        assert_eq!(first.lines_in(file), Some(&(1..=1)));
        assert_eq!(next.lines_in(file), Some(&(4..=4)));
        assert!(CheckpointRegion::new(file, &session, 2, 3).is_none());
    }

    #[test]
    fn book_note_preserves_the_explanation_without_a_progress_heading() {
        let guidance = Guidance {
            cue: "Practice the concept".into(),
            note: "Read the explanation.\n\n```text\ninput -> output\n```".into(),
            chapter_page: GUESSING_GAME_PAGE,
            illustration: None,
            step: 2,
            total: 5,
            complete: false,
            region: None,
        };

        let rendered = guidance.book_note();
        assert!(rendered.starts_with(&guidance.note));
        assert!(!rendered.contains("Checkpoint"));
        assert!(
            rendered
                .ends_with("https://doc.rust-lang.org/book/ch02-00-guessing-game-tutorial.html)")
        );
    }

    #[test]
    fn reading_pause_shows_the_first_and_each_new_checkpoint_once() {
        let mut pause = CheckpointPause::default();
        assert!(pause.observe(1, false, true));
        assert_eq!(pause.active(), Some(1));
        assert!(!pause.observe(1, false, true));
        assert!(pause.dismiss());
        assert_eq!(pause.active(), None);
        assert_eq!(pause.panel_pulse(1, false, Some(1)), None);

        assert!(pause.observe(2, false, true));
        assert_eq!(pause.active(), Some(2));
        assert_eq!(pause.panel_pulse(2, false, Some(2)), None);
        assert!(pause.dismiss());
        assert_eq!(pause.panel_pulse(2, false, Some(2)), None);
        assert_eq!(pause.panel_pulse(2, true, Some(3)), Some(3));
        assert!(!pause.observe(1, false, true));
        assert!(!pause.observe(2, false, true));
        assert!(pause.observe(3, false, true));
        assert!(pause.dismiss());
        assert!(!pause.observe(3, true, true));
        assert!(!pause.observe(4, true, true));
        assert_eq!(pause.active(), None);
    }

    #[test]
    fn reading_pause_on_resume_shows_the_current_unfinished_checkpoint() {
        let mut pause = CheckpointPause::default();
        assert!(pause.observe(3, false, true));
        assert!(pause.dismiss());
        assert!(!pause.observe(2, false, true));
        assert!(!pause.observe(3, false, true));

        pause.reset();
        assert_eq!(pause.panel_pulse(3, false, Some(1)), Some(1));
        assert!(!pause.observe(4, true, true));
        assert!(pause.observe(1, false, true));
        assert_eq!(pause.active(), Some(2));
    }

    #[test]
    fn disabled_reading_pauses_leave_inline_notes_and_resume_at_the_next_checkpoint() {
        let mut pause = CheckpointPause::default();
        assert!(!pause.observe(1, false, false));
        assert!(!pause.observe(2, false, false));
        assert_eq!(pause.active(), None);
        assert_eq!(pause.panel_pulse(2, false, Some(1)), Some(1));

        // Enabling does not open a popup until a fresh checkpoint is reached.
        assert!(!pause.observe(2, false, true));
        assert!(!pause.observe(1, false, true));
        assert!(pause.observe(3, false, true));
        assert!(pause.dismiss());
        assert_eq!(pause.active(), None);
        assert!(!pause.observe(3, false, false));
        assert!(!pause.observe(3, false, true));
        assert_eq!(pause.panel_pulse(3, false, Some(2)), None);

        pause.reset();
        assert!(!pause.observe(1, false, false));
        assert_eq!(pause.active(), None);
    }

    #[test]
    fn checkpoint_feedback_only_pulses_on_forward_progress() {
        let mut feedback = CheckpointFeedback::default();
        let mut guide = Guidance {
            cue: "Write a line.".into(),
            note: String::new(),
            chapter_page: GUESSING_GAME_PAGE,
            illustration: None,
            step: 1,
            total: 2,
            complete: false,
            region: None,
        };
        assert_eq!(feedback.observe(Some(&guide)), None);
        guide.cue = "Keep typing.".into();
        assert_eq!(feedback.observe(Some(&guide)), None);
        guide.step = 2;
        let first = feedback.observe(Some(&guide)).unwrap();
        assert_eq!(feedback.observe(Some(&guide)), Some(first));
        guide.step = 1;
        assert_eq!(feedback.observe(Some(&guide)), None);
        guide.step = 2;
        let retry = feedback.observe(Some(&guide)).unwrap();
        assert_ne!(first, retry);
        guide.complete = true;
        let finish = feedback.observe(Some(&guide)).unwrap();
        assert_ne!(retry, finish);
        feedback.reset();
        assert_eq!(feedback.observe(Some(&guide)), None);
    }

    #[test]
    fn chapter_two_guides_each_real_checkpoint_without_skipping_missing_code() {
        let course = codestep::courses::bundled_courses()
            .into_iter()
            .find(|c| c.slug == "rust-the-book")
            .unwrap();
        let chapter = &course.chapters[1];
        assert_eq!(chapter.lessons.len(), 5);
        for (i, data) in chapter.lessons.iter().enumerate() {
            let plan = lesson(&data.id).unwrap();
            let (files, _) = crate::build_lesson_sessions(&course, 1, i, None, None);
            let mut session = files[&data.active_file].clone();
            for (step, task) in plan.steps.iter().enumerate() {
                let guide = guessing_game(&data.id, &data.active_file, &session, false, Run::Idle)
                    .unwrap_or_else(|| panic!("missing checkpoint for {}", data.id));
                assert_eq!(guide.step, step + 1, "{}", data.id);
                assert_eq!(guide.cue, task.cue);
                let end = boundary(&session, task.through).unwrap();
                let region = guide.region.as_ref().expect("typing checkpoint region");
                assert_eq!(*region.lines_in(&data.active_file).unwrap().end(), end);
                assert!(region.lines_in("Cargo.toml").is_none());
                // A partial or wrong final line should not advance the tutor.
                session.line_buffers[end] = session.target_lines[end]
                    .strip_suffix(session.target_lines[end].chars().last().unwrap())
                    .unwrap()
                    .to_string();
                assert_eq!(
                    guessing_game(&data.id, &data.active_file, &session, false, Run::Idle)
                        .unwrap()
                        .cue,
                    task.cue
                );
                session.line_buffers[..=end].clone_from_slice(&session.target_lines[..=end]);
            }

            session.auto_complete();
            assert!(session.stats().is_complete);
            let restored = session.serialize_progress();
            let mut fresh = files[&data.active_file].clone();
            fresh.restore(&restored);
            let guide = |s, run| guessing_game(&data.id, &data.active_file, s, true, run).unwrap();
            assert_eq!(guide(&fresh, Run::Idle).cue, plan.run);
            assert!(guide(&fresh, Run::Idle).region.is_none());
            assert!(!guide(&fresh, Run::Running).complete);
            assert!(guide(&fresh, Run::Passed).complete);

            fresh.reset();
            assert_eq!(
                guessing_game(&data.id, &data.active_file, &fresh, false, Run::Idle)
                    .unwrap()
                    .step,
                1
            );
        }
    }

    #[test]
    fn tutor_is_absent_for_unrelated_courses_or_mismatched_lessons() {
        let session = TypingSession::new(crate::syntax::parse_lesson_source("fn main() {}"));
        let file = "src/main.rs";
        let sessions = BTreeMap::from([(file.into(), session)]);
        assert!(guidance("other", 0, "rb_c1e01", file, &sessions, false, Run::Idle).is_none());
        assert!(
            guidance(
                "rust-the-book",
                1,
                "rb_s2g00",
                file,
                &sessions,
                false,
                Run::Idle
            )
            .is_none()
        );
        assert!(
            guidance(
                "rust-the-book",
                1,
                "missing",
                file,
                &sessions,
                false,
                Run::Idle
            )
            .is_none()
        );
    }

    #[test]
    fn ending_a_run_without_the_expected_result_does_not_pass() {
        assert!(!saw_expected_output(
            "rb_s2g04",
            "You guessed: 50\nToo big!\n"
        ));
        assert!(saw_expected_output(
            "rb_s2g04",
            "You guessed: 42\r\nYou win!\r\n"
        ));
        assert!(saw_expected_output("rb_s2g01", "You guessed: 42\n"));
    }
}
