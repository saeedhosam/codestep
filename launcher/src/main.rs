mod episodes;
mod mentor;

use episodes::{EpisodeMeta, SEASON_1};
use gpui::{
    App, Bounds, Context, FontWeight, SharedString, Window, WindowBounds, WindowOptions, div,
    prelude::*, px, rgb, size,
};
use gpui_platform::application;
use mentor::{MentorAction, MentorContext, ask_operator};
use std::process::Command;

struct StudioLauncher {
    selected: usize,
    hint_tier: usize,
    mentor_open: bool,
    mentor_busy: bool,
    mentor_reply: SharedString,
    console_output: SharedString,
    consecutive_errors: usize,
    running_action: bool,
}

impl StudioLauncher {
    fn new() -> Self {
        Self {
            selected: 0,
            hint_tier: 0,
            mentor_open: false,
            mentor_busy: false,
            mentor_reply: "OPERATOR // STANDBY. Summon Diagnose, Hint, or Overdrive when you hit a wall — or when it feels too easy.".into(),
            console_output: "Ready. Pick an episode and click Run Lab, Run Drift, or Check Build.".into(),
            consecutive_errors: 0,
            running_action: false,
        }
    }

    fn current_ep(&self) -> &'static EpisodeMeta {
        &SEASON_1[self.selected]
    }

    fn run_cargo(&mut self, args: Vec<&'static str>, cx: &mut Context<Self>) {
        if self.running_action {
            return;
        }
        self.running_action = true;
        self.console_output = format!("$ cargo {}\nRunning...", args.join(" ")).into();
        cx.notify();

        cx.spawn(async move |this, cx| {
            let output = cx
                .background_spawn(async move {
                    let out = Command::new("cargo").args(&args).output();
                    match out {
                        Ok(res) => {
                            let stdout = String::from_utf8_lossy(&res.stdout);
                            let stderr = String::from_utf8_lossy(&res.stderr);
                            let combined = format!(
                                "exit: {}\n{}{}",
                                res.status.code().unwrap_or(-1),
                                stdout,
                                stderr
                            );
                            (res.status.success(), combined)
                        }
                        Err(err) => (false, format!("Failed to spawn cargo: {err}")),
                    }
                })
                .await;

            let _ = this.update(cx, |view, cx| {
                view.running_action = false;
                if output.0 {
                    view.consecutive_errors = 0;
                } else {
                    view.consecutive_errors += 1;
                }
                view.console_output = output.1.into();
                cx.notify();
            });
        })
        .detach();
    }

    fn summon_mentor(&mut self, action: MentorAction, cx: &mut Context<Self>) {
        if self.mentor_busy {
            return;
        }
        self.mentor_open = true;
        self.mentor_busy = true;
        self.mentor_reply = "OPERATOR // Inspecting your diff and telemetry...".into();
        cx.notify();

        let ep = self.current_ep();
        let ctx_snapshot = MentorContext {
            episode_num: ep.number,
            episode_title: ep.title,
            episode_path: ep.path,
            rust_unlock: ep.rust_unlock,
            last_output: self.console_output.to_string(),
            consecutive_errors: self.consecutive_errors,
            offline_hints: ep.hints,
            overdrive_prompt: ep.overdrive,
        };

        cx.spawn(async move |this, cx| {
            let reply = cx
                .background_spawn(async move { ask_operator(action, &ctx_snapshot) })
                .await;
            let _ = this.update(cx, |view, cx| {
                view.mentor_busy = false;
                view.mentor_reply = reply.into();
                cx.notify();
            });
        })
        .detach();
    }
}

impl Render for StudioLauncher {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let ep = self.current_ep();
        let signal_led = if self.consecutive_errors >= 2 {
            0xf43f5e
        } else if self.mentor_open {
            0x22d3ee
        } else {
            0x34d399
        };
        let mentor_pill_label = if self.consecutive_errors >= 2 {
            format!("SIGNAL // {} ERRORS", self.consecutive_errors)
        } else if self.mentor_open {
            "OPERATOR // ACTIVE".to_string()
        } else {
            "MENTOR // STANDBY".to_string()
        };

        div()
            .flex()
            .flex_col()
            .size_full()
            .bg(rgb(0x0d0f14))
            .text_color(rgb(0xe6edf3))
            // Top Studio Bar
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .px_5()
                    .py_3()
                    .border_b_1()
                    .border_color(rgb(0x1f2430))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_3()
                            .child(div().size_2p5().rounded_full().bg(rgb(0x22d3ee)))
                            .child(
                                div()
                                    .text_base()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child("LEARN-GPUI // STUDIO LAUNCHER"),
                            ),
                    )
                    .child(
                        div()
                            .id("mentor-toggle")
                            .flex()
                            .items_center()
                            .gap_2()
                            .px_3()
                            .py_1()
                            .rounded_md()
                            .bg(rgb(0x131720))
                            .border_1()
                            .border_color(rgb(if self.mentor_open { 0x22d3ee } else { 0x262c3a }))
                            .cursor_pointer()
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.mentor_open = !this.mentor_open;
                                cx.notify();
                            }))
                            .child(div().size_2().rounded_full().bg(rgb(signal_led)))
                            .child(div().text_xs().child(mentor_pill_label)),
                    ),
            )
            // Main Body: Episode Rail | Center Stage | Optional Operator Drawer
            .child(
                div()
                    .flex()
                    .flex_1()
                    .min_h_0()
                    // Left Episode Rail
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .w(px(240.0))
                            .p_3()
                            .gap_2()
                            .border_r_1()
                            .border_color(rgb(0x1f2430))
                            .children(SEASON_1.iter().enumerate().map(|(idx, item)| {
                                let selected = idx == self.selected;
                                div()
                                    .id(("ep-card", idx))
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .px_3()
                                    .py_2()
                                    .rounded_lg()
                                    .bg(rgb(if selected { 0x182232 } else { 0x131720 }))
                                    .border_1()
                                    .border_color(rgb(if selected {
                                        0x22d3ee
                                    } else {
                                        0x1f2430
                                    }))
                                    .cursor_pointer()
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.selected = idx;
                                        this.hint_tier = 0;
                                        cx.notify();
                                    }))
                                    .child(
                                        div()
                                            .flex()
                                            .items_center()
                                            .gap_2()
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .text_color(rgb(0x22d3ee))
                                                    .child(item.number),
                                            )
                                            .child(
                                                div()
                                                    .text_sm()
                                                    .text_color(rgb(if item.available {
                                                        0xe6edf3
                                                    } else {
                                                        0x6e7681
                                                    }))
                                                    .child(item.title),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(rgb(if item.available {
                                                0x34d399
                                            } else {
                                                0x484f58
                                            }))
                                            .child(if item.available { "READY" } else { "SOON" }),
                                    )
                            })),
                    )
                    // Center Stage
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .p_5()
                            .gap_4()
                            // Episode Hero
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap_2()
                                    .p_4()
                                    .rounded_xl()
                                    .bg(rgb(0x131720))
                                    .border_1()
                                    .border_color(rgb(0x1f2430))
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(rgb(0x22d3ee))
                                            .child(format!("SEASON 1 // EPISODE {}", ep.number)),
                                    )
                                    .child(
                                        div()
                                            .text_xl()
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .child(ep.title),
                                    )
                                    .child(div().text_sm().text_color(rgb(0x9da7b3)).child(ep.hook))
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(rgb(0x6e7681))
                                            .child(format!("GPUI: {}", ep.superpowers)),
                                    )
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(rgb(0xa78bfa))
                                            .child(format!("Rust Unlock: {}", ep.rust_unlock)),
                                    ),
                            )
                            // Action Buttons
                            .child(
                                div()
                                    .flex()
                                    .gap_3()
                                    .child(action_button(
                                        "btn-lab",
                                        "Run Lab",
                                        0x22d3ee,
                                        ep.available && !self.running_action,
                                        cx.listener(|this, _, _, cx| {
                                            let pkg = this.current_ep().lab_pkg;
                                            this.run_cargo(vec!["run", "-p", pkg], cx);
                                        }),
                                    ))
                                    .child(action_button(
                                        "btn-drift",
                                        "Run Drift",
                                        0x34d399,
                                        ep.available && !self.running_action,
                                        cx.listener(|this, _, _, cx| {
                                            let pkg = this.current_ep().drift_pkg;
                                            this.run_cargo(vec!["run", "-p", pkg], cx);
                                        }),
                                    ))
                                    .child(action_button(
                                        "btn-check",
                                        "Check Build",
                                        0xa78bfa,
                                        ep.available && !self.running_action,
                                        cx.listener(|this, _, _, cx| {
                                            let pkg = this.current_ep().drift_pkg;
                                            this.run_cargo(
                                                vec!["check", "-p", pkg, "--message-format=short"],
                                                cx,
                                            );
                                        }),
                                    )),
                            )
                            // Progressive Hint Strip
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap_2()
                                    .p_3()
                                    .rounded_lg()
                                    .bg(rgb(0x131720))
                                    .border_1()
                                    .border_color(rgb(0x1f2430))
                                    .child(
                                        div()
                                            .flex()
                                            .items_center()
                                            .justify_between()
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .text_color(rgb(0x8b949e))
                                                    .child(format!(
                                                        "PROGRESSIVE HINT ({}/3)",
                                                        self.hint_tier
                                                    )),
                                            )
                                            .child(
                                                div()
                                                    .id("next-hint")
                                                    .px_2()
                                                    .py_0p5()
                                                    .rounded_sm()
                                                    .bg(rgb(0x161b26))
                                                    .border_1()
                                                    .border_color(rgb(0x262c3a))
                                                    .text_xs()
                                                    .cursor_pointer()
                                                    .on_click(cx.listener(|this, _, _, cx| {
                                                        this.hint_tier = (this.hint_tier + 1).min(3);
                                                        cx.notify();
                                                    }))
                                                    .child("Reveal Next"),
                                            ),
                                    )
                                    .child(div().text_xs().text_color(rgb(0xc9d1d9)).child(
                                        if self.hint_tier == 0 {
                                            "Try the Lab or Drift first before revealing hints."
                                        } else {
                                            ep.hints[self.hint_tier - 1]
                                        },
                                    )),
                            )
                            // Console Output Drawer
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .flex_1()
                                    .p_3()
                                    .rounded_lg()
                                    .bg(rgb(0x090b0f))
                                    .border_1()
                                    .border_color(rgb(0x1f2430))
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(rgb(0x6e7681))
                                            .pb_1()
                                            .child("CONSOLE // STDOUT & STDERR"),
                                    )
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(rgb(0x9da7b3))
                                            .child(self.console_output.clone()),
                                    ),
                            ),
                    )
                    // Right Sidecar: The Operator (when toggled open)
                    .when(self.mentor_open, |root| {
                        root.child(
                            div()
                                .flex()
                                .flex_col()
                                .w(px(300.0))
                                .p_4()
                                .gap_3()
                                .border_l_1()
                                .border_color(rgb(0x1f2430))
                                .bg(rgb(0x10131a))
                                .child(
                                    div()
                                        .text_xs()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(rgb(0x22d3ee))
                                        .child("THE OPERATOR // ADAPTIVE MENTOR"),
                                )
                                .child(
                                    div()
                                        .flex()
                                        .gap_2()
                                        .child(action_button(
                                            "op-diag",
                                            "Diagnose",
                                            0x22d3ee,
                                            !self.mentor_busy,
                                            cx.listener(|this, _, _, cx| {
                                                this.summon_mentor(MentorAction::Diagnose, cx);
                                            }),
                                        ))
                                        .child(action_button(
                                            "op-hint",
                                            "Hint",
                                            0xa78bfa,
                                            !self.mentor_busy,
                                            cx.listener(|this, _, _, cx| {
                                                let tier = (this.hint_tier + 1).min(3);
                                                this.hint_tier = tier;
                                                this.summon_mentor(MentorAction::Hint(tier), cx);
                                            }),
                                        ))
                                        .child(action_button(
                                            "op-over",
                                            "Overdrive",
                                            0xfbbf24,
                                            !self.mentor_busy,
                                            cx.listener(|this, _, _, cx| {
                                                this.summon_mentor(MentorAction::Overdrive, cx);
                                            }),
                                        )),
                                )
                                .child(
                                    div()
                                        .flex_1()
                                        .p_3()
                                        .rounded_lg()
                                        .bg(rgb(0x0d0f14))
                                        .border_1()
                                        .border_color(rgb(0x1f2430))
                                        .text_xs()
                                        .text_color(rgb(0xe6edf3))
                                        .child(self.mentor_reply.clone()),
                                ),
                        )
                    }),
            )
    }
}

fn action_button(
    id: &'static str,
    label: &'static str,
    accent: u32,
    enabled: bool,
    on_click: impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    div()
        .id(id)
        .px_3()
        .py_1p5()
        .rounded_md()
        .bg(rgb(0x161b26))
        .border_1()
        .border_color(rgb(if enabled { accent } else { 0x262c3a }))
        .text_xs()
        .text_color(rgb(if enabled { 0xffffff } else { 0x484f58 }))
        .when(enabled, |el| el.cursor_pointer().on_click(on_click))
        .child(label)
}

fn main() {
    application().run(|cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(1120.0), px(680.0)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |_, cx| cx.new(|_| StudioLauncher::new()),
        )
        .unwrap();
        cx.activate(true);
    });
}
