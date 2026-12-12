use super::*;
use gpui::{Animation, AnimationExt as _, FontWeight, rgba};
use std::time::Duration;
const VALUES: [u8; 5] = [6, 8, 9, 7, 12];
fn path(n: u8) -> usize {
    if n.is_multiple_of(3) {
        0
    } else if n.is_multiple_of(2) {
        1
    } else {
        2
    }
}
impl CodeStepApp {
    pub(crate) fn branch_model(&self, cx: &mut Context<Self>) -> Div {
        let c = self.app_palette();
        let n = VALUES[self.branch_index];
        let selected = path(n);
        let mut board = div()
            .mt_4()
            .p_3()
            .flex()
            .flex_col()
            .gap_3()
            .rounded_lg()
            .bg(rgb(c.canvas))
            .border_1()
            .border_color(rgb(c.line))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .text_xs()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(c.accent))
                            .child("BRANCH SIMULATOR"),
                    )
                    .child(crate::lesson_illustration::emblem(c.warning, 76.)),
            )
            .child(div().child("Which branch gets the value?"))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap_1()
                    .child(
                        div()
                            .font_family(self.code_font_family)
                            .text_color(rgb(c.info))
                            .child("number = "),
                    )
                    .children(VALUES.into_iter().enumerate().map(|(i, x)| {
                        Button::new(("branch-value", i))
                            .small()
                            .label(x.to_string())
                            .when(i == self.branch_index, |b| b.primary())
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.branch_index = i;
                                cx.notify();
                            }))
                    })),
            );
        let labels = [
            format!("{n} % 3 == 0"),
            format!("{n} % 2 == 0"),
            "else".into(),
        ];
        for (i, label) in labels.into_iter().enumerate() {
            let live = i == selected;
            let color = if live {
                c.success
            } else if i < selected {
                c.warning
            } else {
                c.muted
            };
            let row = div()
                .flex()
                .flex_wrap()
                .gap_1()
                .items_center()
                .justify_between()
                .rounded_md()
                .p_2()
                .border_l_2()
                .border_color(rgb(color))
                .bg(if live {
                    rgba((color << 8) | 24)
                } else {
                    rgba((c.line << 8) | 55)
                })
                .child(
                    div()
                        .font_family(self.code_font_family)
                        .text_sm()
                        .child(label),
                )
                .child(
                    div()
                        .text_xs()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(color))
                        .child(if live {
                            "RUNS"
                        } else if i < selected {
                            "FALSE"
                        } else {
                            "SKIPPED"
                        }),
                );
            board = board.child(if cx.reduce_motion() || i > selected {
                row.into_any_element()
            } else {
                row.with_animation(
                    ("branch-signal", self.branch_index * 3 + i),
                    Animation::new(Duration::from_millis(640)),
                    move |el, t| el.opacity(0.38 + 0.62 * (t * 3. - i as f32).clamp(0., 1.)),
                )
                .into_any_element()
            });
        }
        board.child(
            div()
                .text_color(rgb(c.muted))
                .child(if n.is_multiple_of(6) {
                    "Both tests would pass. The first match stops the search."
                } else {
                    [
                        "The first condition is true. Rust skips the rest.",
                        "The first test fails, so Rust checks the second.",
                        "Neither test passes. The final else runs.",
                    ][selected]
                }),
        )
    }
}
#[test]
fn first_match_wins() {
    assert_eq!(VALUES.map(path), [0, 1, 0, 2, 0]);
}
