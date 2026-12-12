//! A small transfer problem per lesson. These are practice, never a run or grade.
use crate::{CodeStepApp, curriculum::CourseBundle, storage::SavedProgress};
use gpui::{
    Animation, AnimationExt as _, Context, Div, FontWeight, Keystroke, div, prelude::*, rgb,
};
use gpui_component::{
    Sizable as _,
    button::{Button, ButtonVariants as _},
};
use std::{collections::BTreeMap, sync::LazyLock, time::Duration};

struct Question {
    prompt: &'static str,
    options: [&'static str; 2],
    answer: usize,
    reason: &'static str,
}

type Index = BTreeMap<(&'static str, &'static str), Question>;
static QUESTIONS: LazyLock<Index> = LazyLock::new(|| {
    let mut index = Index::new();
    for row in include_str!("recall.tsv").lines() {
        let fields: Vec<_> = row.split('\t').collect();
        let [course, id, prompt, a, b, answer, reason]: [&str; 7] =
            fields.try_into().expect("seven fields per recall question");
        let item = Question {
            prompt,
            options: [a, b],
            answer: answer.parse().expect("option index"),
            reason,
        };
        assert!(
            index.insert((course, id), item).is_none(),
            "duplicate question for {id}"
        );
    }
    index
});

pub(crate) fn discoveries(course: &CourseBundle, saved: &SavedProgress) -> usize {
    course
        .chapters
        .iter()
        .flat_map(|c| &c.lessons)
        .filter(|l| {
            if course.slug == "rust-the-book"
                && crate::lesson_illustration::for_lesson(&l.id).is_some()
            {
                saved.workshop.discoveries.contains(&l.id)
            } else {
                saved
                    .recalled
                    .get(&course.slug)
                    .is_some_and(|ids| ids.contains(&l.id))
            }
        })
        .count()
}

impl CodeStepApp {
    fn question(&self) -> Option<&Question> {
        QUESTIONS.get(&(
            self.active_course().slug.as_str(),
            self.current_lesson().id.as_str(),
        ))
    }

    fn recalled(&self) -> bool {
        self.all_progress
            .recalled
            .get(&self.active_course().slug)
            .is_some_and(|ids| ids.contains(&self.current_lesson().id))
    }
    fn answer_question(&mut self, pick: Option<usize>, cx: &mut Context<Self>) {
        if self.recalled() {
            return;
        }
        let Some(answer) = self.question().map(|q| q.answer) else {
            return;
        };
        self.recall_choice = pick;
        if pick == Some(answer) {
            let slug = self.active_course().slug.clone();
            let lesson = self.current_lesson().id.clone();
            if self
                .all_progress
                .recalled
                .entry(slug)
                .or_default()
                .insert(lesson)
            {
                self.persist_progress();
            }
        }
        cx.notify();
    }

    pub(crate) fn recall_key(&mut self, key: &Keystroke, cx: &mut Context<Self>) -> bool {
        let m = &key.modifiers;
        let (_, _, errors, _, done) = self.stats();
        if self.terminal_open
            || !done
            || errors != 0
            || self.recall_folded
            || self.recalled()
            || !(m.control || m.platform)
            || m.shift
            || m.alt
            || self.question().is_none()
        {
            return false;
        }
        let pick = match key.key.as_str() {
            "1" if self.recall_choice.is_none() => Some(0),
            "2" if self.recall_choice.is_none() => Some(1),
            "3" => None,
            _ => return false,
        };
        self.answer_question(pick, cx);
        true
    }

    pub(crate) fn recall_card(&self, cx: &mut Context<Self>) -> Option<Div> {
        let q = self.question()?;
        let c = self.app_palette();
        let earned = self.recalled();
        let mut card = div()
            .w_full()
            .min_w_0()
            .flex()
            .flex_col()
            .gap_2()
            .p_3()
            .mt_2()
            .font_family(".SystemUIFont")
            .bg(rgb(c.canvas))
            .border_1()
            .border_color(rgb(c.line))
            .rounded_lg()
            .text_sm()
            .text_color(rgb(c.text))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .text_xs()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(if earned { c.success } else { c.info }))
                            .child(if earned {
                                "QUICK CHECK   /   SOLVED"
                            } else {
                                "QUICK CHECK"
                            }),
                    )
                    .child(
                        Button::new("fold-recall")
                            .ghost()
                            .xsmall()
                            .label(if self.recall_folded { "Open" } else { "Fold" })
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.recall_folded = !this.recall_folded;
                                cx.notify()
                            })),
                    ),
            );
        if self.recall_folded {
            return Some(card);
        }
        card = card.child(q.prompt);
        if let Some(pick) = earned.then_some(q.answer).or(self.recall_choice) {
            let correct = pick == q.answer;
            let feedback = div()
                .flex()
                .flex_col()
                .gap_1()
                .child(
                    div()
                        .text_color(rgb(if correct { c.success } else { c.warning }))
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(format!(
                            "{}  ·  {}",
                            if correct { "Correct" } else { "Answer" },
                            q.options[q.answer]
                        )),
                )
                .child(q.reason);
            let feedback = if cx.reduce_motion() {
                feedback.into_any_element()
            } else {
                feedback
                    .with_animation(
                        "recall-answer",
                        Animation::new(Duration::from_millis(190)),
                        |d, t| d.opacity(0.55 + 0.45 * t),
                    )
                    .into_any_element()
            };
            card = card.child(feedback);
            if !correct {
                card = card.child(
                    div().child(
                        Button::new("recall-again")
                            .ghost()
                            .xsmall()
                            .label("Try again")
                            .tooltip("Retry this question (Ctrl+3)")
                            .on_click(cx.listener(|this, _, _, cx| this.answer_question(None, cx))),
                    ),
                );
            }
        } else {
            card = card.child(div().flex().flex_wrap().gap_1().children(
                q.options.iter().enumerate().map(|(i, &option)| {
                    Button::new(("recall", i))
                        .small()
                        .secondary()
                        .label(option)
                        .tooltip(format!("Choose this answer (Ctrl+{})", i + 1))
                        .on_click(
                            cx.listener(move |this, _, _, cx| this.answer_question(Some(i), cx)),
                        )
                }),
            ));
        }
        Some(card)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn one_distinct_question_or_workshop_per_bundled_lesson() {
        let mut seen = std::collections::BTreeSet::new();
        for course in crate::courses::bundled_courses() {
            for lesson in course.chapters.iter().flat_map(|c| &c.lessons) {
                let id = &lesson.id;
                let scene = course.slug == "rust-the-book"
                    && crate::lesson_illustration::for_lesson(id).is_some();
                let question = QUESTIONS.get(&(course.slug.as_str(), id.as_str()));
                assert_ne!(scene, question.is_some(), "{id}");
                if let Some(q) = question {
                    assert!(seen.insert(q.prompt), "{id}");
                    assert!(
                        q.prompt.ends_with('?') && q.answer < 2 && q.options[0] != q.options[1],
                        "{id}"
                    );
                    assert!(
                        q.options.iter().all(|s| !s.trim().is_empty())
                            && !q.reason.trim().is_empty(),
                        "{id}"
                    );
                }
            }
        }
        assert_eq!(seen.len(), QUESTIONS.len(), "orphaned question");
    }
}
