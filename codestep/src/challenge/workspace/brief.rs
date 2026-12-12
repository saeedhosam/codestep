use super::{header, heading, panel, value_block};
use crate::{
    CodeStepApp,
    challenge::{ChallengeEntry, ChallengeKind, ChallengeSpec},
    chrome::AppPalette,
    sandbox::guessing_game::{has_hidden_cases, public_cases},
};
use gpui::{
    Context, Div, FontWeight, HighlightStyle, StyledText, Window, div, prelude::*, rgb, rgba,
};
use gpui_component::{
    IconName, Sizable as _,
    button::{Button, ButtonVariants as _},
    scroll::ScrollableElement as _,
};

impl ChallengeSpec {
    // Keep the displayed contract in sync with the starter. Exercises that
    // define whole types, modules or macros have no single function signature.
    fn signature(&self) -> Option<&'static str> {
        match self.kind {
            ChallengeKind::DeskSign | ChallengeKind::OneGuess => Some("fn main()"),
            ChallengeKind::TotalMinutes => {
                Some("fn total_minutes(hours: i32, minutes: i32) -> i32")
            }
            ChallengeKind::Function { .. } => {
                let (declaration, _) = self.starter.split_once('{')?;
                let first = declaration
                    .trim_start_matches("pub ")
                    .trim_start_matches("async ");
                first.starts_with("fn ").then_some(declaration.trim_end())
            }
        }
    }
}

// Author inline Rust between backticks. Highlight ranges are UTF-8 byte offsets.
fn prose(source: &str, colors: &AppPalette) -> StyledText {
    let mut text = String::new();
    let mut highlights = Vec::new();
    for (i, part) in source.split('`').enumerate() {
        let start = text.len();
        text.push_str(part);
        if i % 2 == 1 {
            highlights.push((
                start..text.len(),
                HighlightStyle {
                    color: Some(rgb(colors.info).into()),
                    font_weight: Some(FontWeight::SEMIBOLD),
                    ..Default::default()
                },
            ));
        }
    }
    StyledText::new(text).with_highlights(highlights)
}

fn section(label: impl Into<gpui::SharedString>, color: u32) -> Div {
    div()
        .text_xs()
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(rgb(color))
        .child(label.into())
}

fn stack() -> Div {
    div().flex().flex_col().flex_shrink_0().min_w_0().gap_1()
}

impl CodeStepApp {
    pub(super) fn render_challenge_brief(
        &self,
        active: ChallengeEntry,
        wide: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let colors = self.app_palette();
        let spec = active.spec;
        let shown = self.challenge.hints_visible;
        let hints = spec.hints;
        let cases = public_cases(spec.kind);
        let case_count = cases.len();
        let visible_tests_open = window.use_keyed_state(
            gpui::SharedString::from(format!("challenge-visible-tests:{}", spec.id)),
            cx,
            |_, _| false,
        );
        let tests_open = *visible_tests_open.read(cx);
        let program = matches!(spec.kind, ChallengeKind::DeskSign | ChallengeKind::OneGuess);
        let code = |value: &'static str| {
            div()
                .min_w_0()
                .font_family(self.code_font_family)
                .text_sm()
                .whitespace_normal()
                .child(value)
        };
        let (input, expected) = spec.example;
        let signature = spec.signature();
        let kind = match (program, signature) {
            (true, _) => "Program",
            (_, Some(s)) if s.trim_start_matches("pub ").starts_with("async fn") => {
                "Async function"
            }
            (_, Some(_)) => "Function",
            _ => "Implementation",
        };
        panel(colors)
            .child(
                header(colors)
                    .child(heading(colors, IconName::BookOpen, "Challenge brief"))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .flex_shrink_0()
                            .gap_1()
                            .when(case_count > 0, |actions| {
                                actions.child(
                                    Button::new("challenge-visible-tests")
                                        .ghost()
                                        .xsmall()
                                        .label(if tests_open {
                                            "Hide tests".to_owned()
                                        } else {
                                            format!("Visible tests ({case_count})")
                                        })
                                        .tooltip("These are the cases the Test button runs")
                                        .on_click(cx.listener(move |_, _, _, cx| {
                                            visible_tests_open.update(cx, |open, cx| {
                                                *open = !*open;
                                                cx.notify();
                                            });
                                            cx.notify();
                                        })),
                                )
                            })
                            .when(!hints.is_empty(), |el| {
                                el.child(
                                    Button::new("challenge-hint")
                                        .ghost()
                                        .xsmall()
                                        .label(if shown >= hints.len() {
                                            "Hide hints"
                                        } else if shown > 0 {
                                            "Next hint"
                                        } else {
                                            "Show hint"
                                        })
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            this.challenge.hints_visible =
                                                if shown >= hints.len() { 0 } else { shown + 1 };
                                            cx.notify();
                                        })),
                                )
                            }),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_h_0()
                    .min_w_0()
                    .when(wide, |d| d.p_4().pr_5().gap_4())
                    .when(!wide, |d| d.py_2().px_3().gap_2())
                    .text_sm()
                    .font_family(".SystemUIFont")
                    .whitespace_normal()
                    .overflow_y_scrollbar()
                    // Changing hint level brings the newly revealed hint into view.
                    .id((spec.id, shown * 2 + usize::from(tests_open)))
                    .when(wide && spec.id.starts_with("rb_c4"), |brief| {
                        let earned = self.all_progress.workshop.mastered.contains(spec.id);
                        brief.child(
                            div()
                                .flex()
                                .items_center()
                                .gap_2()
                                .child(crate::lesson_illustration::emblem(
                                    if earned {
                                        colors.success
                                    } else {
                                        colors.warning
                                    },
                                    64.,
                                ))
                                .child(section(
                                    if earned {
                                        "Workshop • previously solved"
                                    } else if spec.id == "rb_c4_boss_dispatch" {
                                        "Workshop • optional boss"
                                    } else {
                                        "Workshop • build"
                                    },
                                    colors.muted,
                                )),
                        )
                    })
                    .when(wide, |brief| {
                        brief.child(
                            div()
                                .rounded_lg()
                                .p_3()
                                .flex()
                                .items_center()
                                .gap_2()
                                .justify_between()
                                .bg(rgba((colors.accent << 8) | 17))
                                .child(
                                    stack()
                                        .flex_1()
                                        .min_w_0()
                                        .gap_1()
                                        .child(section(
                                            format!("RUST   /   {}", kind.to_uppercase()),
                                            colors.accent,
                                        ))
                                        .child(
                                            div()
                                                .text_lg()
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .child(spec.title),
                                        ),
                                )
                                .child(
                                    gpui::svg()
                                        .data(include_bytes!("board.svg"))
                                        .w(gpui::px(104.))
                                        .h(gpui::px(50.))
                                        .text_color(rgb(colors.accent))
                                        .flex_shrink_0(),
                                ),
                        )
                    })
                    .when(tests_open, |el| {
                        el.child(
                            stack()
                                .gap_2()
                                .child(section("Actual visible test cases", colors.accent))
                                .child(prose(
                                    if has_hidden_cases(spec.kind) {
                                        "Test runs these cases. Submit also checks unseen cases."
                                    } else {
                                        "Test runs these cases. Submit records your result."
                                    },
                                    colors,
                                ))
                                .children(cases.into_iter().enumerate().map(|(index, case)| {
                                    let input_label = if case.expected.is_some() {
                                        "Input"
                                    } else {
                                        "Example behavior"
                                    };
                                    stack()
                                        .id(("challenge-public-case", index))
                                        .child(section(case.label, colors.muted))
                                        .child(
                                            value_block(colors, input_label, case.input)
                                                .font_family(self.code_font_family),
                                        )
                                        .when_some(case.expected, |el, expected| {
                                            el.child(
                                                value_block(colors, "Expected", expected)
                                                    .font_family(self.code_font_family),
                                            )
                                        })
                                })),
                        )
                    })
                    .children(hints.iter().take(shown).enumerate().rev().map(|(i, hint)| {
                        stack()
                            .p_3()
                            .rounded_md()
                            .bg(rgba(colors.accent_soft))
                            .child(
                                div()
                                    .text_xs()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(colors.accent))
                                    .child(format!("Hint {} of {}", i + 1, hints.len())),
                            )
                            .child(prose(hint, colors))
                    }))
                    .child(
                        stack()
                            .gap_2()
                            .child(if wide {
                                section("Your task", colors.muted)
                            } else {
                                section(spec.title, colors.accent)
                            })
                            .child(
                                if let Some(text) =
                                    crate::reader::annotated(spec.prompt, colors.info)
                                {
                                    text.into_any_element()
                                } else {
                                    prose(spec.prompt, colors).into_any_element()
                                },
                            ),
                    )
                    .children(self.worked_example(spec.id, cx))
                    .when(!spec.rules.is_empty(), |el| {
                        el.child(
                            stack()
                                .gap_2()
                                .child(section("Requirements", colors.muted))
                                .children(spec.rules.iter().map(|rule| {
                                    div()
                                        .flex()
                                        .items_start()
                                        .gap_2()
                                        .child(
                                            div()
                                                .text_color(rgb(colors.accent))
                                                .flex_shrink_0()
                                                .child("•"),
                                        )
                                        .child(div().flex_1().min_w_0().child(prose(rule, colors)))
                                })),
                        )
                    })
                    .when_some(signature, |el, signature| {
                        el.child(
                            stack()
                                .gap_2()
                                .child(section(
                                    if program {
                                        "Entry point"
                                    } else {
                                        "Function signature"
                                    },
                                    colors.muted,
                                ))
                                .child(
                                    div()
                                        .bg(rgb(colors.canvas))
                                        .border_l_2()
                                        .border_color(rgb(colors.accent))
                                        .p_3()
                                        .text_color(rgb(colors.info))
                                        .child(code(signature)),
                                ),
                        )
                    })
                    .child(
                        stack()
                            .gap_2()
                            .child(section("Example", colors.muted))
                            .child(
                                stack()
                                    .gap_0()
                                    .rounded_lg()
                                    .border_1()
                                    .border_color(rgb(colors.line))
                                    .bg(rgb(colors.canvas))
                                    .child(
                                        stack()
                                            .p_3()
                                            .child(section(
                                                if program { "Standard input" } else { "Input" },
                                                colors.info,
                                            ))
                                            .child(code(input)),
                                    )
                                    .child(
                                        stack()
                                            .p_3()
                                            .border_t_1()
                                            .border_color(rgb(colors.line))
                                            .child(section(
                                                if program {
                                                    "Standard output"
                                                } else {
                                                    "Expected result"
                                                },
                                                colors.success,
                                            ))
                                            .child(code(expected)),
                                    ),
                            ),
                    ),
            )
    }
}

#[cfg(test)]
mod tests {
    use crate::challenge::challenge_specs;

    #[test]
    fn every_brief_has_a_task_and_a_public_example() {
        for spec in challenge_specs() {
            let (input, expected) = spec.example;
            for text in [spec.title, spec.prompt, input, expected] {
                assert!(!text.trim().is_empty(), "{}", spec.id);
                assert!(!text.contains("todo!("), "{}", spec.id);
            }
            for text in std::iter::once(&spec.prompt)
                .chain(spec.rules)
                .chain(spec.hints)
            {
                assert_eq!(text.matches('`').count() % 2, 0, "{}", spec.id);
            }
            if let Some(signature) = spec.signature() {
                assert!(
                    signature.contains("fn ") && !signature.contains('{'),
                    "{}",
                    spec.id
                );
            }
        }
    }
}
