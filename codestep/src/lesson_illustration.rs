//! Small, native lesson illustrations shared by the checkpoint and Book Notes.
use crate::{CodeStepApp, tutor::NativeIllustration, workspace_chrome as chrome};
use gpui::{Context, Div, FontWeight, Window, div, prelude::*, px, relative, rgb};
use gpui_component::Sizable as _;
use gpui_component::button::{Button, ButtonVariants as _};
use std::time::{Duration, Instant};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Surface {
    Popup,
    BookNotes,
}

pub(crate) struct Replay {
    kind: NativeIllustration,
    surface: Surface,
    start: Instant,
}

const REPLAY_DURATION: Duration = Duration::from_millis(900);
const HANDOFF: f32 = 0.60;
const MUTABLE_START: f32 = 0.69;

fn borrow_phases(progress: f32) -> (f32, f32) {
    (
        (progress / HANDOFF).clamp(0.0, 1.0),
        ((progress - MUTABLE_START) / (1.0 - MUTABLE_START)).clamp(0.0, 1.0),
    )
}

fn lane(
    reference: &'static str,
    description: &'static str,
    start: f32,
    span: f32,
    progress: f32,
    color: u32,
    app_colors: &chrome::AppPalette,
) -> Div {
    div()
        .w_full()
        .min_w_0()
        .flex()
        .flex_col()
        .gap_1()
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_baseline()
                .gap_x_2()
                .text_xs()
                .child(
                    div()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(color))
                        .child(reference),
                )
                .child(div().text_color(rgb(app_colors.text)).child(description)),
        )
        .child(
            div()
                .relative()
                .w_full()
                .h(px(6.0))
                .bg(rgb(app_colors.line))
                .child(
                    div()
                        .absolute()
                        .left(relative(start))
                        .w(relative(span * progress))
                        .h_full()
                        .bg(rgb(color)),
                ),
        )
}

impl CodeStepApp {
    pub(crate) fn render_lesson_illustration(
        &self,
        kind: NativeIllustration,
        surface: Surface,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let app_colors = self.app_palette();
        let reduce_motion = cx.reduce_motion();
        let progress = self
            .illustration_replay
            .as_ref()
            .filter(|replay| !reduce_motion && replay.surface == surface && replay.kind == kind)
            .map_or(1.0, |replay| {
                (replay.start.elapsed().as_secs_f32() / REPLAY_DURATION.as_secs_f32()).min(1.0)
            });
        if progress < 1.0 {
            window.request_animation_frame();
        }
        let (shared, mutable) = match kind {
            NativeIllustration::BorrowTimeline => borrow_phases(progress),
        };
        div()
            .w_full()
            .min_w_0()
            .mt_2()
            .flex()
            .flex_col()
            .gap_2()
            .p_2()
            .bg(rgb(app_colors.panel))
            .border_1()
            .border_color(rgb(app_colors.line))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .justify_between()
                    .gap_1()
                    .child(
                        div()
                            .text_sm()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(app_colors.text))
                            .child("Borrow timeline"),
                    )
                    .when(!reduce_motion, |header| header.child(
                        Button::new(match surface {
                            Surface::Popup => "replay-popup-illustration",
                            Surface::BookNotes => "replay-book-illustration",
                        })
                        .ghost()
                        .xsmall()
                        .label("Replay")
                        .accessibility_label("Replay borrow timeline")
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.illustration_replay = Some(Replay {
                                kind,
                                surface,
                                start: Instant::now(),
                            });
                            cx.notify();
                        })),
                    )),
            )
            .child(lane(
                "r1, r2",
                "Shared · ends at last println!",
                0.0,
                HANDOFF,
                shared,
                app_colors.info,
                app_colors,
            ))
            .child(lane(
                "r3",
                "Mutable · starts at let r3 = &mut s",
                MUTABLE_START,
                1.0 - MUTABLE_START,
                mutable,
                app_colors.accent,
                app_colors,
            ))
            .child(div().text_xs().text_right().text_color(rgb(app_colors.muted)).child("Time →"))
            .child(
                div().text_xs().text_color(rgb(app_colors.text)).child(
                    "The two shared borrows end after their last use. The mutable borrow can start even though all three names are in the same block.",
                ),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mutable_animation_starts_only_after_shared_borrows_end() {
        assert_eq!(borrow_phases(0.0), (0.0, 0.0));
        assert_eq!(borrow_phases(HANDOFF), (1.0, 0.0));
        assert_eq!(borrow_phases(MUTABLE_START), (1.0, 0.0));
        assert!(borrow_phases(0.8).1 > 0.0);
        assert_eq!(borrow_phases(1.0), (1.0, 1.0));
    }
}
