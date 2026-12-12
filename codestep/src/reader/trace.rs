//! Concept walk-throughs for chapter openers. These never read the learner's output.
use super::*;
use gpui::{Animation, AnimationExt as _, FontWeight, rgba};
use std::{collections::BTreeMap, time::Duration};

type Trace = [&'static str; 7];
static TRACES: LazyLock<BTreeMap<&str, Trace>> = LazyLock::new(|| {
    include_str!("traces.tsv")
        .lines()
        .map(|line| {
            let (id, body) = line.split_once('\t').unwrap();
            (
                id,
                body.split('\t')
                    .collect::<Vec<_>>()
                    .try_into()
                    .expect("question and three labeled steps"),
            )
        })
        .collect()
});

impl CodeStepApp {
    pub(crate) fn chapter_trace(&self, cx: &mut Context<Self>) -> Option<Div> {
        let parts = TRACES.get(self.current_lesson().id.as_str())?;
        let c = self.app_palette();
        let i = self.trace_step;
        let art: &'static [u8] = match self.active_course().slug.as_str() {
            "rust-the-book" => include_bytes!("../lesson_illustration/workshop.svg"),
            "gpui-fundamentals" => include_bytes!("../home/dashboard.svg"),
            "wgpu-graphics" => include_bytes!("../home/observatory.svg"),
            "line-ledger" => include_bytes!("../home/expedition.svg"),
            _ => return None,
        };
        let insight = div()
            .text_sm()
            .text_color(rgb(c.text))
            .child(parts[2 + i * 2]);
        let insight = if cx.reduce_motion() {
            insight.into_any_element()
        } else {
            insight
                .with_animation(
                    ("chapter-explainer", i),
                    Animation::new(Duration::from_millis(300)),
                    |d, t| d.opacity(0.4 + 0.6 * t),
                )
                .into_any_element()
        };
        let steps = (0..3).map(|j| {
            Button::new(("chapter-trace", j))
                .small()
                .label(parts[1 + j * 2])
                .when(i == j, |b| b.primary())
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.trace_step = j;
                    cx.notify();
                }))
        });
        let rail = div().h(px(3.)).rounded_full().bg(rgb(c.line)).child(
            div()
                .h_full()
                .rounded_full()
                .bg(rgb(c.accent))
                .w(gpui::relative((i + 1) as f32 / 3.)),
        );
        Some(
            div()
                .mt_4()
                .rounded_lg()
                .p_3()
                .border_1()
                .border_color(rgb(c.line))
                .bg(rgba((c.accent << 8) | 10))
                .flex()
                .flex_col()
                .gap_2()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(
                            div()
                                .text_xs()
                                .text_color(rgb(c.accent))
                                .font_weight(FontWeight::SEMIBOLD)
                                .child("CHAPTER MODEL"),
                        )
                        .child(
                            gpui::svg()
                                .data(art)
                                .w(px(82.))
                                .h(px(41.))
                                .text_color(rgb(c.accent)),
                        ),
                )
                .child(div().font_weight(FontWeight::SEMIBOLD).child(parts[0]))
                .child(div().flex().flex_wrap().gap_1().children(steps))
                .child(rail)
                .child(insight),
        )
    }
}

#[test]
fn every_chapter_opens_with_a_model() {
    let mut count = 0;
    for course in crate::courses::bundled_courses() {
        for ch in course.chapters {
            let id = &ch.lessons[0].id;
            if crate::lesson_illustration::for_lesson(id).is_none() {
                let trace = TRACES.get(id.as_str()).unwrap_or_else(|| panic!("{id}"));
                assert!(trace.iter().all(|v| !v.trim().is_empty()));
                count += 1;
            }
        }
    }
    assert_eq!(count, TRACES.len());
}
