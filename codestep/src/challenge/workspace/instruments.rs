//! Public worked examples only. These controls never execute the draft.
use crate::{CodeStepApp, chrome::AppPalette};
use gpui::{
    Animation, AnimationExt as _, Context, Div, FontWeight, div, prelude::*, px, rgb, rgba,
};
use gpui_component::{
    Sizable as _,
    button::{Button, ButtonVariants as _},
};
use std::time::Duration;

const SIZES: [u32; 8] = [0, 1, 3, 8, 9, 16, 17, 31];
const TIMES: [i32; 6] = [-5, -1, 0, 5, 10, 15];

fn capacity(n: u32) -> u32 {
    n.max(1).next_power_of_two()
}

impl CodeStepApp {
    pub(super) fn worked_example(&self, id: &str, cx: &mut Context<Self>) -> Option<Div> {
        let buffer = match id {
            "rb_c3e05_loop_value_challenge_smallest_power" => true,
            "rb_c3e05_ladder_challenge_priority" => false,
            _ => return None,
        };
        let c = self.app_palette();
        let count = if buffer { SIZES.len() } else { TIMES.len() };
        let i = self.challenge.example_index.min(count - 1);
        let (caption, figure, why) = if buffer {
            let n = SIZES[i];
            let cap = capacity(n);
            let reason = if n == 0 {
                "Even an empty buffer reserves one slot.".into()
            } else if n == cap {
                "An exact fit. There’s no need to grow.".into()
            } else {
                format!(
                    "{} slots would be too few. Unused slots remaining · {}",
                    cap / 2,
                    cap - n
                )
            };
            (
                format!(
                    "{n} item{}   →   {cap} slot{}",
                    if n == 1 { "" } else { "s" },
                    if cap == 1 { "" } else { "s" }
                ),
                slots(n, cap, c),
                reason,
            )
        } else {
            let t = TIMES[i];
            let k = if t < 0 {
                0
            } else if t <= 10 {
                1
            } else {
                2
            };
            let label = ["late", "now", "later"][k];
            (
                format!("{t} minutes   →   “{label}”"),
                div().flex().gap_1().children(
                    ["< 0", "0 … 10", "> 10"]
                        .into_iter()
                        .enumerate()
                        .map(|(j, v)| {
                            div()
                                .flex_1()
                                .py_2()
                                .rounded_md()
                                .text_center()
                                .bg(rgb(if j == k { c.accent } else { c.panel }))
                                .text_color(rgb(if j == k { c.canvas } else { c.text }))
                                .child(v)
                        }),
                ),
                [
                    "The departure time has passed.",
                    "Both endpoints belong to the boarding window.",
                    "Boarding hasn’t started yet.",
                ][k]
                    .into(),
            )
        };
        let figure = if cx.reduce_motion() {
            figure.into_any_element()
        } else {
            figure
                .with_animation(
                    ("example-transition", i),
                    Animation::new(Duration::from_millis(280)),
                    |e, t| e.opacity(0.45 + 0.55 * t),
                )
                .into_any_element()
        };
        Some(
            div()
                .flex()
                .flex_col()
                .gap_2()
                .bg(rgb(c.canvas))
                .border_1()
                .border_color(rgb(c.line))
                .rounded_lg()
                .p_3()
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
                                .child("EXPLORE  /  EXAMPLES"),
                        )
                        .child(format!("{} / {count}", i + 1)),
                )
                .child(div().font_weight(FontWeight::SEMIBOLD).child(caption))
                .child(figure)
                .child(div().text_color(rgb(c.muted)).child(why))
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .gap_1()
                        .children((0..count).map(|j| {
                            let label = if buffer {
                                SIZES[j].to_string()
                            } else {
                                TIMES[j].to_string()
                            };
                            Button::new(("sample-target", j))
                                .small()
                                .label(label)
                                .when(j == i, |b| b.primary())
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.challenge.example_index = j;
                                    cx.notify();
                                }))
                        })),
                ),
        )
    }
}
fn slots(n: u32, cap: u32, c: &AppPalette) -> Div {
    div()
        .flex()
        .flex_col()
        .gap_1()
        .children((0..cap.div_ceil(8)).map(|row| {
            div().flex().gap_1().children((0..8).map(|col| {
                let j = row * 8 + col;
                div().flex_1().h(px(15.)).rounded_sm().when(j < cap, |d| {
                    d.border_1().border_color(rgb(c.accent)).bg(if j < n {
                        rgba((c.accent << 8) | 220)
                    } else {
                        rgba(c.accent << 8)
                    })
                })
            }))
        }))
}
#[test]
fn sizes_fit() {
    for n in SIZES {
        let c = capacity(n);
        assert!(c >= n && c.is_power_of_two() && (n == 0 || c / 2 < n));
    }
}
