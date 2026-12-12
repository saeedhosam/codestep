use crate::{CodeStepApp, challenge, sandbox::guessing_game::CheckMode, storage};
use gpui::{App, AppContext, WindowOptions};
use gpui_component::Root;
use std::time::{Duration, Instant};

const COURSE: &str = "rust-the-book";
const LESSON: &str = "rb_c1e02";
const CHALLENGE: &str = "rb_c1_challenge_desk_sign";
const DRAFT: &str = "fn main() { println!(\"Departures desk\\nOpen for check-in\"); }";

pub fn run(resume: bool) {
    assert!(
        storage::desktop_smoke_data_dir().is_some(),
        "Set CODESTEP_SMOKE_DATA_DIR to a disposable, existing absolute directory"
    );
    let app = if cfg!(target_os = "linux") {
        gpui_platform::headless()
    } else {
        gpui_platform::application()
    };
    app.with_assets(gpui_kit_assets::Assets)
        .run(move |cx: &mut App| {
            codestep::editor_kit::init_editor_kit(cx);
            let view = cx.new(CodeStepApp::new);
            let window = cx
                .open_window(WindowOptions::default(), |window, cx| {
                    cx.new(|cx| Root::new(view.clone(), window, cx))
                })
                .expect("open desktop smoke window");

            cx.spawn(async move |cx| {
                if !resume {
                    window
                        .update(cx, |_, window, cx| {
                            view.update(cx, |this, cx| {
                                this.open_course(COURSE, window, cx);
                                this.smoke_workshop(window, cx);
                            });
                        })
                        .expect("open ownership workshop");
                    cx.background_executor()
                        .timer(Duration::from_millis(120))
                        .await;
                }
                window
                    .update(cx, |_, window, cx| {
                        view.update(cx, |this, cx| {
                            this.open_course(COURSE, window, cx);
                            if resume {
                                assert!(this.all_progress.recalled[COURSE].contains(LESSON));
                                assert!(
                                    this.all_progress
                                        .workshop
                                        .discoveries
                                        .contains("rb_c4e02_last_use")
                                );
                                assert!(
                                    this.saved_files_by_lesson.contains_key(LESSON),
                                    "lesson input did not survive restart"
                                );
                                assert_eq!(
                                    this.challenge.active.map(|entry| entry.spec.id),
                                    Some(CHALLENGE)
                                );
                                let draft = &this.challenge.drafts[CHALLENGE];
                                assert!(draft.passed, "challenge pass did not survive restart");
                                assert_eq!(draft.draft, DRAFT);
                            } else {
                                // The first chapter uses only the standard library.
                                this.active_course
                                    .as_mut()
                                    .unwrap()
                                    .runner_config
                                    .cargo_toml = None;
                                let entry = challenge::entries(this.active_course())
                                    .find(|entry| entry.spec.id == CHALLENGE)
                                    .unwrap();
                                this.select_lesson(entry.chapter, entry.lesson, window, cx);
                                assert_eq!(this.current_lesson().id, LESSON);
                                this.lore_open = true;
                                for session in this.file_sessions.values_mut() {
                                    session.auto_complete();
                                }
                                let source = this.assemble_lesson_files();
                                for key in ["ctrl-1", "ctrl-3", "ctrl-2"] {
                                    assert!(
                                        this.recall_key(&gpui::Keystroke::parse(key).unwrap(), cx)
                                    );
                                }
                                assert_eq!(this.assemble_lesson_files(), source);
                                assert!(this.all_progress.recalled[COURSE].contains(LESSON));
                                assert!(
                                    !this
                                        .recall_key(&gpui::Keystroke::parse("ctrl-3").unwrap(), cx)
                                );
                                this.persist_progress();
                                this.trigger_run(window, cx);
                            }
                        });
                    })
                    .expect("open bundled course");
                if !resume {
                    let deadline = Instant::now() + Duration::from_secs(45);
                    let mut challenge_mode = None;
                    let mut challenge_opened = false;
                    let mut undo_case = 0;
                    let mut awaiting_undo = false;
                    let changes = [
                        ("escape", &["shift-s"][..], "replacement".to_owned()),
                        ("ctrl-[", &["shift-s"][..], "replacement".to_owned()),
                        ("ctrl-c", &["shift-s"][..], "replacement".to_owned()),
                        (
                            "escape",
                            &["0", "c", "i", "w"][..],
                            DRAFT.replacen("fn", "replacement", 1),
                        ),
                    ];
                    loop {
                        // Vim routing reads the root to check for open dialogs.
                        let complete = gpui::AnyWindowHandle::from(window)
                            .update(cx, |_, window, cx| {
                                // The headless platform does not automatically
                                // paint on refresh. Materialize the editor's
                                // action handlers before dispatching Vim Undo.
                                if challenge_opened && challenge_mode.is_none() {
                                    window.draw(cx).clear(cx);
                                }
                                view.update(cx, |this, cx| {
                                    if this.terminal_running {
                                        return false;
                                    }
                                    if challenge_mode == Some(CheckMode::Test) {
                                        assert!(
                                            !this.challenge.drafts[CHALLENGE].passed,
                                            "visible practice must not submit a challenge"
                                        );
                                        assert_eq!(
                                            this.challenge_feedback_mode,
                                            Some(CheckMode::Test),
                                        );
                                        this.start_challenge_check(CheckMode::Submit, window, cx);
                                        challenge_mode = Some(CheckMode::Submit);
                                        return false;
                                    }
                                    if challenge_mode == Some(CheckMode::Submit) {
                                        assert!(
                                            this.challenge.drafts[CHALLENGE].passed,
                                            "challenge submission did not pass"
                                        );
                                        return true;
                                    }
                                    if challenge_opened {
                                        if awaiting_undo {
                                            assert_eq!(
                                                this.read_smoke_challenge_draft(cx),
                                                DRAFT,
                                                "one undo must restore the original line after {}",
                                                changes[undo_case].0,
                                            );
                                            awaiting_undo = false;
                                            undo_case += 1;
                                        }
                                        if let Some((exit, keys, edited)) = changes.get(undo_case) {
                                            for key in *keys {
                                                let change = gpui::Keystroke::parse(key).unwrap();
                                                assert!(
                                                    this.route_challenge_vim(&change, window, cx)
                                                );
                                            }
                                            assert_eq!(
                                                this.challenge.vim_mode,
                                                crate::vim_edit::Mode::Insert,
                                            );
                                            this.write_smoke_challenge_draft(
                                                "replacement",
                                                false,
                                                window,
                                                cx,
                                            );
                                            assert_eq!(
                                                this.read_smoke_challenge_draft(cx),
                                                *edited
                                            );
                                            for key in [*exit, "u"] {
                                                let stroke = gpui::Keystroke::parse(key).unwrap();
                                                assert!(
                                                    this.route_challenge_vim(&stroke, window, cx),
                                                    "{key}"
                                                );
                                            }
                                            // The native Undo action dispatches on the next event tick.
                                            awaiting_undo = true;
                                            return false;
                                        }
                                        smoke_vim_words(this, window, cx);
                                        this.start_challenge_check(CheckMode::Test, window, cx);
                                        challenge_mode = Some(CheckMode::Test);
                                        return false;
                                    }
                                    assert_eq!(
                                        this.terminal_status.as_ref(),
                                        "EXIT 0",
                                        "{}",
                                        this.terminal_output
                                    );
                                    let entry = this
                                        .challenge_after(
                                            this.selected_chapter,
                                            this.selected_lesson,
                                        )
                                        .unwrap();
                                    this.open_challenge_entry(entry, window, cx);
                                    this.all_progress.typing_style =
                                        Some(storage::TypingStyle::Vim);
                                    this.write_smoke_challenge_draft(DRAFT, true, window, cx);
                                    challenge_opened = true;
                                    false
                                })
                            })
                            .expect("run desktop smoke flow");
                        if complete {
                            break;
                        }
                        assert!(Instant::now() < deadline, "desktop smoke timed out");
                        cx.background_executor()
                            .timer(Duration::from_millis(50))
                            .await;
                    }
                }
                println!(
                    "CodeStep desktop smoke {} passed",
                    if resume { "resume" } else { "run" }
                );
                cx.update(|cx| cx.quit());
            })
            .detach();
        });
}

fn smoke_vim_words(
    app: &mut CodeStepApp,
    window: &mut gpui::Window,
    cx: &mut gpui::Context<CodeStepApp>,
) {
    use crate::vim_edit::Mode;

    let press = |app: &mut CodeStepApp,
                 window: &mut gpui::Window,
                 cx: &mut gpui::Context<CodeStepApp>,
                 keys: &'static str| {
        for key in keys.split_whitespace() {
            let stroke = gpui::Keystroke::parse(key).expect("valid Vim binding");
            assert!(app.route_challenge_vim(&stroke, window, cx), "{key}");
        }
    };
    for (keys, expected) in [
        ("d i w", "::item next"),
        ("d a w", "::item next"),
        ("d i shift-w", " next"),
        ("d a shift-w", "next"),
        ("y i w shift-p", "élanélan::item next"),
        ("y a w shift-p", "élanélan::item next"),
        ("y i shift-w shift-p", "élan::itemélan::item next"),
        ("y a shift-w shift-p", "élan::item élan::item next"),
        ("c i w", "::item next"),
        ("c a w", "::item next"),
        ("c i shift-w", " next"),
        ("c a shift-w", "next"),
    ] {
        app.write_smoke_challenge_draft("élan::item next", true, window, cx);
        press(app, window, cx, "0 l");
        press(app, window, cx, keys);
        assert_eq!(app.read_smoke_challenge_draft(cx), expected, "{keys}");
        if keys.starts_with("c ") {
            assert_eq!(app.challenge.vim_mode, Mode::Insert, "{keys}");
            press(app, window, cx, "ctrl-] ctrl-[");
        }
        assert_eq!(app.challenge.vim_mode, Mode::Normal, "{keys}");
    }
    app.write_smoke_challenge_draft("    él an", true, window, cx);
    press(app, window, cx, "ctrl-[ ctrl-] i ctrl-]");
    assert_eq!(app.challenge.vim_mode, Mode::Insert);
    press(app, window, cx, "ctrl-[");
    assert_eq!(app.challenge.vim_mode, Mode::Normal);
    assert_eq!(app.read_smoke_challenge_draft(cx), "    él an");

    for (text, keys, want) in [
        ("one\ntwo\nthree", "g g d d", "two\nthree"),
        ("one\ntwo\nthree", "g g 2 d d", "three"),
        ("one\ntwo\nthree", "g g d d .", "three"),
        ("one\ntwo\nthree", "g g q a d d q shift-2 a", "three"),
        ("one\ntwo\nthree", "g g shift-v j d", "three"),
        ("abc def", "0 shift-a ctrl-w ctrl-[", "abc "),
        ("(a[b])!", "0 d shift-5", "!"),
        ("one\ntwo", "g g y y p", "one\none\ntwo"),
    ] {
        app.write_smoke_challenge_draft(text, true, window, cx);
        press(app, window, cx, keys);
        assert_eq!(app.read_smoke_challenge_draft(cx), want, "{keys}");
    }
    app.all_progress.typing_style = Some(storage::TypingStyle::Normal);
    for key in ["ctrl-[", "ctrl-]"] {
        let stroke = gpui::Keystroke::parse(key).unwrap();
        assert!(!app.route_challenge_vim(&stroke, window, cx));
    }
    app.all_progress.typing_style = Some(storage::TypingStyle::Vim);
    app.write_smoke_challenge_draft(DRAFT, true, window, cx);
}
