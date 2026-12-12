use crate::{
    CodeStepApp,
    curriculum::{CourseBundle, DEFAULT_GPUI_COURSE_SLUG, DEFAULT_WGPU_COURSE_SLUG},
    sandbox::guessing_game::{self, ChallengeKind, CheckMode},
    storage::ChallengeProgress,
    vim_edit::{ChangeSession, Mode},
};
use codestep::rust_tools::RustTools;
use gpui::{AppContext, Context, Entity, Focusable as _, Subscription, Window};
use gpui_component::{
    WindowExt as _,
    input::{EditorState, InputEvent},
    notification::Notification,
};
use std::{
    collections::BTreeMap,
    sync::{Arc, atomic::AtomicBool},
};

macro_rules! practice {
    ($id:literal, $after:literal, $title:literal, $prompt:literal,
     $(rules[$($rule:literal),+ $(,)?],)?
     example($input:literal, $expected:literal), $hint:literal, $(next($detail:literal),)?
     $starter:literal, $support:literal, $solution:literal, [$($case:literal),+ $(,)?] $(,)?) => {
        ChallengeSpec {
            id: $id,
            after_lesson: $after,
            kind: ChallengeKind::Function {
                support: $support,
                cases: &[$($case),+],
            },
            title: $title,
            starter: $starter,
            prompt: $prompt,
            rules: &[$($($rule),+)?],
            example: ($input, $expected),
            hints: &[$hint $(, $detail)?],
            #[cfg(test)]
            reference_solution: Some($solution),
        }
    };
}

mod core_practice;
mod early_practice;
mod editor_tools;
mod gpui_practice;
mod intelligence;
mod late_practice;
mod middle_practice;
mod wgpu_practice;
mod workspace;

pub(crate) struct ChallengeSpec {
    pub id: &'static str,
    pub after_lesson: &'static str,
    pub kind: ChallengeKind,
    title: &'static str,
    starter: &'static str,
    prompt: &'static str,
    rules: &'static [&'static str],
    example: (&'static str, &'static str),
    hints: &'static [&'static str],
    #[cfg(test)]
    reference_solution: Option<&'static str>,
}

static CHALLENGES: &[ChallengeSpec] = &[
    ChallengeSpec {
        id: "rb_c1_challenge_desk_sign",
        after_lesson: "rb_c1e02",
        kind: ChallengeKind::DeskSign,
        starter: "",
        #[cfg(test)]
        reference_solution: None,
        title: "Open the desk",
        prompt: "Print a two-line sign for the departures desk.",
        rules: &[
            "Match the spelling and capitalization exactly. End each line with a newline.",
            "Include no extra text.",
        ],
        example: ("No input", "Departures desk\nOpen for check-in"),
        hints: &[
            "Start with `fn main() { … }`, the entry point Rust calls when your program runs.",
            "Try one `println!` per line. The macro adds the newline for you, including after the last line.",
        ],
    },
    ChallengeSpec {
        id: "rb_c2_challenge_one_guess",
        after_lesson: guessing_game::AFTER_LESSON_ID,
        kind: ChallengeKind::OneGuess,
        starter: "",
        #[cfg(test)]
        reference_solution: None,
        title: "One guess",
        prompt: "Read one integer from standard input and compare it with the secret number, `50`.",
        rules: &[
            "Print `Too low` below 50, `Too high` above 50 or `Correct` for a match.",
            "Read just one guess. The checker supplies a valid signed `i32`, possibly negative; no retry loop or prompt is needed.",
        ],
        example: ("25", "Too low"),
        hints: &[
            "Start by reading one line into a mutable `String` with `std::io::stdin().read_line(...)`. Trim its newline before parsing.",
            "Once the guess is an `i32`, choose one of three labels. An `if` chain or a `match` on the comparison both work.",
        ],
    },
    ChallengeSpec {
        id: "rb_c3_challenge_total_minutes",
        after_lesson: "rb_c3e03_returns",
        kind: ChallengeKind::TotalMinutes,
        starter: "",
        #[cfg(test)]
        reference_solution: None,
        title: "Turnaround timer",
        prompt: "A scheduler compares turnarounds in minutes. Implement `fn total_minutes(hours: i32, minutes: i32) -> i32` so it can use that number in its own calculation.",
        rules: &[
            "Hours are nonnegative; minutes range from 0 to 59. The total fits in `i32`.",
            "Return the total rather than printing it. The checker calls the function, so do not add a `main` just to call it.",
        ],
        example: ("total_minutes(1, 15)", "75"),
        hints: &[
            "Put both inputs in the same unit first. For example, how many minutes is one hour before adding anything else?",
            "The last expression can hand the total to the caller. A trailing semicolon turns that expression into a statement and loses its value.",
        ],
    },
];

#[derive(Clone, Copy)]
pub(crate) struct ChallengeEntry {
    pub chapter: usize,
    pub lesson: usize,
    pub number: usize,
    pub spec: &'static ChallengeSpec,
}

impl ChallengeEntry {
    pub fn label(self) -> String {
        if self.spec.id == early_practice::BOSS.id {
            return "Optional boss".into();
        }
        format!("Challenge #{}", self.number)
    }

    pub fn title(self) -> &'static str {
        self.spec.title
    }
}

fn rust_book_specs() -> impl Iterator<Item = &'static ChallengeSpec> {
    CHALLENGES
        .iter()
        .chain(early_practice::EARLY_PRACTICE)
        .chain(core_practice::CORE_PRACTICE)
        .chain(middle_practice::MIDDLE_PRACTICE)
        .chain(late_practice::LATE_PRACTICE)
}

fn specs_for_course(slug: &str) -> Vec<&'static ChallengeSpec> {
    if slug == guessing_game::COURSE_SLUG {
        rust_book_specs().collect()
    } else if slug == DEFAULT_GPUI_COURSE_SLUG {
        gpui_practice::GPUI_PRACTICE.iter().collect()
    } else if slug == DEFAULT_WGPU_COURSE_SLUG {
        wgpu_practice::WGPU_PRACTICE.iter().collect()
    } else {
        Vec::new()
    }
}

#[cfg(test)]
fn challenge_specs() -> impl Iterator<Item = &'static ChallengeSpec> {
    rust_book_specs()
        .chain([&early_practice::BOSS])
        .chain(gpui_practice::GPUI_PRACTICE)
        .chain(wgpu_practice::WGPU_PRACTICE)
}

pub(crate) fn workshop_boss(course: &CourseBundle) -> Option<ChallengeEntry> {
    let spec = &early_practice::BOSS;
    entries(course)
        .find(|e| e.spec.after_lesson == spec.after_lesson)
        .map(|anchor| ChallengeEntry {
            spec,
            number: 0,
            ..anchor
        })
}

pub(crate) fn entries(course: &CourseBundle) -> impl Iterator<Item = ChallengeEntry> + '_ {
    let specs = specs_for_course(&course.slug);
    course
        .chapters
        .iter()
        .enumerate()
        .flat_map(move |(chapter, ch)| {
            let specs = specs.clone();
            ch.lessons
                .iter()
                .enumerate()
                .filter_map(move |(lesson, l)| {
                    specs
                        .iter()
                        .copied()
                        .find(|s| s.after_lesson == l.id)
                        .map(|spec| (chapter, lesson, spec))
                })
        })
        .enumerate()
        .map(|(index, (chapter, lesson, spec))| ChallengeEntry {
            chapter,
            lesson,
            number: index + 1,
            spec,
        })
}

#[derive(Default)]
pub(crate) struct ChallengeView {
    pub active: Option<ChallengeEntry>,
    pub drafts: BTreeMap<String, ChallengeProgress>,
    pub(crate) keys: crate::vim_edit::Keys,
    pub(crate) vim_mode: Mode,
    pub(crate) vim_change: Option<ChangeSession>,
    pub(crate) vim_word_register: String,
    editor: Option<Entity<EditorState>>,
    edit_subscription: Option<Subscription>,
    hints_visible: usize,
    analyzer: Option<codestep::rust_tools::Analyzer>,
    analysis: String,
    analysis_job: Option<gpui::Task<()>>,
    help_job: Option<gpui::Task<()>>,
    cursor_subscription: Option<Subscription>,
    example_index: usize,
    brief_hidden: bool,
    editor_job: Option<editor_tools::EditorJob>,
    result: Option<guessing_game::CheckResult>,
}

impl ChallengeView {
    pub fn close(&mut self) {
        self.active = None;
        self.analyzer = None;
        self.analysis_job = None;
        self.help_job = None;
        self.cursor_subscription = None;
        self.analysis.clear();
        self.keys = Default::default();
        self.vim_mode = Mode::default();
        self.vim_change = None;
        self.edit_subscription = None;
        self.editor = None;
        self.hints_visible = 0;
        self.example_index = 0;
        self.brief_hidden = false;
        self.editor_job = None;
        self.result = None;
    }
}

impl CodeStepApp {
    #[cfg(feature = "desktop-smoke")]
    pub(crate) fn write_smoke_challenge_draft(
        &self,
        source: &str,
        replace_all: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.challenge
            .editor
            .as_ref()
            .expect("challenge editor")
            .update(cx, |state, cx| {
                let range = replace_all.then(|| 0..state.value().encode_utf16().count());
                gpui::EntityInputHandler::replace_text_in_range(state, range, source, window, cx);
            });
    }

    #[cfg(feature = "desktop-smoke")]
    pub(crate) fn read_smoke_challenge_draft(&self, cx: &Context<Self>) -> String {
        self.challenge
            .editor
            .as_ref()
            .expect("challenge editor")
            .read(cx)
            .value()
            .to_string()
    }

    pub(crate) fn challenge_is_open(&self) -> bool {
        self.challenge.active.is_some()
    }

    pub(crate) fn restore_challenge_editor_focus(
        &self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if let Some(editor) = &self.challenge.editor {
            window.focus(&editor.read(cx).focus_handle(cx), cx);
            true
        } else {
            false
        }
    }

    pub(crate) fn route_challenge_vim(
        &mut self,
        key: &gpui::Keystroke,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if self.screen != crate::AppScreen::Workspace || self.settings_open {
            return false;
        }
        self.challenge
            .editor
            .clone()
            .is_some_and(|editor| self.route_free_vim(key, editor, window, cx))
    }

    pub(crate) fn challenge_after(&self, chapter: usize, lesson: usize) -> Option<ChallengeEntry> {
        entries(self.active_course()).find(|e| e.chapter == chapter && e.lesson == lesson)
    }

    pub(crate) fn open_challenge_entry(
        &mut self,
        entry: ChallengeEntry,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if (self.selected_chapter, self.selected_lesson) != (entry.chapter, entry.lesson) {
            self.select_lesson(entry.chapter, entry.lesson, window, cx);
        }
        self.cancel_active_run();
        self.challenge.close();
        self.challenge.active = Some(entry);
        if entry.spec.id == "rb_c3e05_loop_value_challenge_smallest_power" {
            self.challenge.example_index = 6;
        }
        self.challenge_feedback_mode = None;
        self.selector_open = false;
        self.preview_open = false;
        let draft = self.challenge.drafts.get(entry.spec.id).map_or_else(
            || entry.spec.starter.to_owned(),
            |saved| saved.draft.clone(),
        );
        let editor = codestep::editor_kit::new_code_editor("rust", "", window, cx);
        if !draft.is_empty() {
            editor.update(cx, |state, cx| state.set_value(draft, window, cx));
        }
        self.challenge.edit_subscription = Some(cx.subscribe(
            &editor,
            move |this, editor, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Change)
                    && this
                        .challenge
                        .active
                        .is_some_and(|e| e.spec.id == entry.spec.id)
                {
                    this.refresh_diagnostics(&editor, cx);
                    let new_text = editor.read(cx).value().to_string();
                    // Avoid huge saves; the runner also caps checked drafts at 64 KiB.
                    if new_text.len() <= guessing_game::MAX_SOURCE_BYTES {
                        let saved = this
                            .challenge
                            .drafts
                            .entry(entry.spec.id.to_owned())
                            .or_default();
                        if saved.draft != new_text {
                            saved.draft = new_text;
                            saved.passed = false;
                            this.challenge.result = None;
                            this.challenge_feedback_mode = None;
                            this.persist_progress();
                            cx.notify();
                        }
                    }
                }
            },
        ));
        window.focus(&editor.read(cx).focus_handle(cx), cx);
        self.challenge.cursor_subscription = Some(cx.observe(&editor, |_, _, cx| cx.notify()));
        self.attach_analyzer(&editor, cx);
        self.challenge.editor = Some(editor);
        self.persist_progress();
        cx.notify();
    }

    pub(crate) fn start_challenge_check(
        &mut self,
        mode: CheckMode,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.terminal_running {
            return;
        }
        let Some((entry, editor)) = self.challenge.active.zip(self.challenge.editor.as_ref())
        else {
            return;
        };
        let source = editor.read(cx).value().to_string();
        let format =
            self.all_progress.format_challenges_before_check() && !source.trim().is_empty();
        self.cancel_active_run();
        self.challenge.editor_job = None;
        let generation = self.run_generation;
        let cancel = Arc::new(AtomicBool::new(false));
        self.run_cancel = Some(cancel.clone());
        self.terminal_running = true;
        self.challenge_running_mode = Some(mode);
        self.challenge_formatting = format;
        self.challenge_feedback_mode = None;
        self.challenge.result = None;
        self.run_task =
            Some(cx.spawn_in(window, async move |this, cx| {
                let source = if format {
                    let input = source.clone();
                    let formatted = cx
                        .background_spawn(async move { RustTools::format(input) })
                        .await;
                    let Ok(Some(ready)) = this.update_in(cx, |view, window, cx| {
                        if view.run_generation != generation {
                            return None;
                        }
                        let Some(editor) =
                            view.challenge.editor.clone().filter(|editor| {
                                editor.read(cx).value().as_ref() == source.as_str()
                            })
                        else {
                            view.cancel_active_run();
                            window.push_notification(
                                Notification::info(
                                    "Draft changed while formatting. Run Test or Submit again.",
                                ),
                                cx,
                            );
                            cx.notify();
                            return None;
                        };

                        view.challenge_formatting = false;
                        match formatted {
                            Ok(formatted) if formatted.len() <= guessing_game::MAX_SOURCE_BYTES => {
                                if formatted != source {
                                    // Do not combine rustfmt with an in-progress Vim change or erase its Undo.
                                    view.finish_vim_change_before_format(&editor, window, cx);
                                    if editor.read(cx).value().as_ref() != source.as_str() {
                                        view.cancel_active_run();
                                        window.push_notification(Notification::info(
                                        "Draft changed while formatting. Run Test or Submit again.",
                                    ), cx);
                                        cx.notify();
                                        return None;
                                    }
                                    editor_tools::apply_formatted_draft(
                                        &editor, &source, &formatted, window, cx,
                                    );
                                }
                            }
                            Ok(_) | Err(_) => {
                                window.push_notification(Notification::warning(
                                "Rustfmt could not format this draft. Checking the original.",
                            ), cx);
                            }
                        }
                        cx.notify();
                        // Grade exactly what the editor now contains. When rustfmt
                        // fails, editor contents and this snapshot are unchanged.
                        Some(editor.read(cx).value().to_string())
                    }) else {
                        return;
                    };
                    ready
                } else {
                    source
                };
                let (source, result) = cx
                    .background_spawn(async move {
                        let result = guessing_game::check_challenge_for_mode(
                            entry.spec.kind,
                            &source,
                            &cancel,
                            mode,
                        );
                        (source, result)
                    })
                    .await;
                let _ = this.update_in(cx, |view, _, cx| {
                    if view.run_generation != generation
                        || !view
                            .challenge
                            .active
                            .is_some_and(|current| current.spec.id == entry.spec.id)
                    {
                        return;
                    }
                    view.terminal_running = false;
                    view.challenge_running_mode = None;
                    view.challenge_formatting = false;
                    view.run_cancel = None;
                    view.run_task = None;
                    // An edit while Cargo was running invalidates both diagnostics and a pass.
                    let checked_current_draft =
                        view.challenge.editor.as_ref().is_some_and(|editor| {
                            editor.read(cx).value().as_ref() == source.as_str()
                        });
                    if !checked_current_draft {
                        cx.notify();
                        return;
                    }
                    if mode == CheckMode::Submit && result.passed {
                        view.challenge
                            .drafts
                            .entry(entry.spec.id.to_owned())
                            .or_default()
                            .passed = true;
                        if entry.spec.id.starts_with("rb_c4") {
                            view.all_progress
                                .workshop
                                .mastered
                                .insert(entry.spec.id.into());
                        }
                        view.persist_progress();
                    }
                    view.challenge_feedback_mode = Some(mode);
                    view.challenge.result = Some(result);
                    cx.notify();
                });
            }));
        cx.notify();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn workshop_boss_is_optional_and_rejects_character_counts() {
        let course = codestep::courses::bundled_courses().remove(0);
        let boss = workshop_boss(&course).unwrap();
        assert!(entries(&course).all(|e| e.spec.id != boss.spec.id));
        let wrong = boss
            .spec
            .reference_solution
            .unwrap()
            .replace("route(&label).len()", "route(&label).chars().count()");
        let check = guessing_game::check_challenge_for_mode(
            boss.spec.kind,
            &wrong,
            &AtomicBool::new(false),
            CheckMode::Submit,
        );
        assert!(!check.passed);
    }

    #[test]
    fn numbering_follows_the_whole_course_without_restarting() {
        let mut course = codestep::courses::bundled_courses().remove(0);
        use std::collections::BTreeSet;

        let records = entries(&course).collect::<Vec<_>>();
        let guided_count: usize = course.chapters.iter().map(|c| c.lessons.len()).sum();
        assert_eq!(guided_count, 215);
        assert_eq!(records.len(), 192);
        assert_eq!(
            records.len(),
            specs_for_course(&course.slug).len(),
            "every challenge must have one unique, existing lesson anchor",
        );
        assert_eq!(records.iter().filter(|entry| entry.chapter < 4).count(), 36);
        assert_eq!(
            records
                .iter()
                .filter(|entry| entry.spec.after_lesson.starts_with("rb_c3e02_operations"))
                .map(|entry| (entry.spec.id, entry.spec.after_lesson))
                .collect::<Vec<_>>(),
            [(
                "rb_c3e02_operations_challenge_leftover",
                "rb_c3e02_operations_remainder"
            )],
            "the three arithmetic lessons share one existing challenge at the end"
        );
        assert_eq!(
            (4..course.chapters.len())
                .map(|c| records.iter().filter(|entry| entry.chapter == c).count())
                .collect::<Vec<_>>(),
            [4, 9, 3, 12, 7, 15, 8, 6, 9, 3, 7, 7, 10, 5, 23, 25, 3],
        );
        assert_eq!(
            records
                .iter()
                .map(|entry| entry.spec.id)
                .collect::<BTreeSet<_>>()
                .len(),
            records.len(),
            "every saved challenge needs its own stable id",
        );
        for (index, entry) in records.iter().enumerate() {
            assert_eq!(entry.number, index + 1);
            assert_eq!(entry.label(), format!("Challenge #{}", index + 1));
            assert_eq!(
                course.chapters[entry.chapter].lessons[entry.lesson].id,
                entry.spec.after_lesson,
            );
        }
        assert_eq!(
            records
                .iter()
                .filter(|entry| entry.spec.reference_solution.is_none())
                .map(|entry| (entry.spec.id, entry.spec.after_lesson))
                .collect::<Vec<_>>(),
            [
                ("rb_c1_challenge_desk_sign", "rb_c1e02"),
                ("rb_c2_challenge_one_guess", "rb_s2g04"),
                ("rb_c3_challenge_total_minutes", "rb_c3e03_returns"),
            ],
        );
        course.slug = "custom".into();
        assert!(entries(&course).next().is_none());
    }

    #[test]
    fn all_challenges_have_visible_examples() {
        let specs: Vec<_> = challenge_specs().collect();
        assert_eq!(specs.len(), 241);
        for spec in specs {
            let public = guessing_game::public_cases(spec.kind);
            assert!(!public.is_empty(), "{}", spec.id);
            assert_eq!(
                guessing_game::has_hidden_cases(spec.kind),
                spec.kind != ChallengeKind::DeskSign,
                "{}",
                spec.id,
            );
            if matches!(spec.kind, ChallengeKind::Function { .. }) {
                assert_eq!(public.len(), 1, "{}", spec.id);
            }
        }
    }

    #[test]
    fn course_examples_and_submissions_accept_reference_solutions() {
        for spec in challenge_specs().filter(|spec| spec.reference_solution.is_some()) {
            let cancel = AtomicBool::new(false);
            let source = spec.reference_solution.expect("a reference solution");
            let practice = guessing_game::check_challenge_for_mode(
                spec.kind,
                source,
                &cancel,
                CheckMode::Test,
            );
            assert!(practice.passed, "{}: {}", spec.id, practice.message);
            assert_eq!(practice.hidden, None, "{}", spec.id);
            let submission = guessing_game::check_challenge_for_mode(
                spec.kind,
                source,
                &cancel,
                CheckMode::Submit,
            );
            assert!(submission.passed, "{}: {}", spec.id, submission.message);
            assert_eq!(
                submission.hidden,
                Some(guessing_game::HiddenStatus::Passed),
                "{}",
                spec.id
            );
            let starter = guessing_game::check_challenge_for_mode(
                spec.kind,
                spec.starter,
                &cancel,
                CheckMode::Test,
            );
            assert!(!starter.passed, "{}: {}", spec.id, starter.message);
        }
    }

    #[test]
    fn gpui_challenges_have_24_unique_entries_anchored_to_lessons() {
        use std::collections::BTreeSet;

        let course = codestep::courses::bundled_course(DEFAULT_GPUI_COURSE_SLUG)
            .expect("GPUI Fundamentals must be bundled");
        let records: Vec<_> = entries(&course).collect();
        assert_eq!(records.len(), 24);
        assert_eq!(records.len(), gpui_practice::GPUI_PRACTICE.len());
        assert_eq!(
            records
                .iter()
                .map(|entry| entry.spec.id)
                .collect::<BTreeSet<_>>()
                .len(),
            24,
            "every GPUI challenge needs a unique id"
        );
        for (index, entry) in records.iter().enumerate() {
            assert_eq!(entry.number, index + 1);
            assert_eq!(entry.label(), format!("Challenge #{}", index + 1));
            assert_eq!(
                course.chapters[entry.chapter].lessons[entry.lesson].id,
                entry.spec.after_lesson,
            );
            assert!(entry.spec.reference_solution.is_some(), "{}", entry.spec.id);
        }
    }

    #[test]
    fn wgpu_challenges_have_24_unique_entries_anchored_to_lessons() {
        use std::collections::BTreeSet;

        let course = codestep::courses::bundled_course(DEFAULT_WGPU_COURSE_SLUG)
            .expect("wgpu-graphics must be bundled");
        let records: Vec<_> = entries(&course).collect();
        assert_eq!(records.len(), 24);
        assert_eq!(records.len(), wgpu_practice::WGPU_PRACTICE.len());
        assert_eq!(
            records
                .iter()
                .map(|entry| entry.spec.id)
                .collect::<BTreeSet<_>>()
                .len(),
            24,
            "every wgpu challenge needs a unique id"
        );
        for (index, entry) in records.iter().enumerate() {
            assert_eq!(entry.number, index + 1);
            assert_eq!(entry.label(), format!("Challenge #{}", index + 1));
            assert_eq!(
                course.chapters[entry.chapter].lessons[entry.lesson].id,
                entry.spec.after_lesson,
            );
            assert!(entry.spec.reference_solution.is_some(), "{}", entry.spec.id);
        }
    }
}
