use crate::{CodeStepApp, challenge, storage};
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
                window
                    .update(cx, |_, window, cx| {
                        view.update(cx, |this, cx| {
                            this.open_course(COURSE, window, cx);
                            if resume {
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
                                for session in this.file_sessions.values_mut() {
                                    session.auto_complete();
                                }
                                this.persist_progress();
                                this.trigger_run(window, cx);
                            }
                        });
                    })
                    .expect("open bundled course");
                if !resume {
                    let deadline = Instant::now() + Duration::from_secs(45);
                    let mut checking_challenge = false;
                    loop {
                        // Vim routing reads the root to check for open dialogs.
                        let complete = gpui::AnyWindowHandle::from(window)
                            .update(cx, |_, window, cx| {
                                view.update(cx, |this, cx| {
                                    if this.terminal_running {
                                        return false;
                                    }
                                    if checking_challenge {
                                        assert!(
                                            this.challenge.drafts[CHALLENGE].passed,
                                            "challenge did not pass"
                                        );
                                        return true;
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
                                    for exit in ["escape", "ctrl-[", "ctrl-c"] {
                                        for (key, expected) in [
                                            ("i", crate::vim_edit::Mode::Insert),
                                            (exit, crate::vim_edit::Mode::Normal),
                                        ] {
                                            let stroke = gpui::Keystroke::parse(key).unwrap();
                                            assert!(
                                                this.route_challenge_vim(&stroke, window, cx),
                                                "{key}"
                                            );
                                            assert_eq!(this.challenge.vim_mode, expected);
                                        }
                                    }
                                    this.write_smoke_challenge_draft(DRAFT, window, cx);
                                    this.check_challenge(cx);
                                    checking_challenge = true;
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
