use crate::CodeStepApp;
use crate::layout::LayoutMetrics;
use crate::sandbox::guessing_game::CheckMode;
use crate::shortcuts;
use crate::storage::ChallengeProgress;
use gpui::{
    Context, Entity, Focusable as _, FontWeight, IntoElement, KeyDownEvent, MouseButton,
    ScrollHandle, SharedString, Subscription, Window, deferred, div, prelude::*, px, rgb, rgba,
};
use gpui_component::button::{Button, ButtonVariants as _};
use gpui_component::input::{Input, InputEvent, InputState};
use gpui_component::scroll::{Scrollbar, ScrollbarMode};
use gpui_component::tag::Tag;
use gpui_component::{Disableable as _, Icon, IconName, Sizable as _};

#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum PracticeFilter {
    #[default]
    All,
    InProgress,
    Unpassed,
    Passed,
}

impl PracticeFilter {
    fn matches(self, draft: Option<&ChallengeProgress>) -> bool {
        let passed = draft.is_some_and(|draft| draft.passed);
        match self {
            Self::All => true,
            Self::InProgress => !passed && draft.is_some_and(|draft| !draft.draft.is_empty()),
            Self::Unpassed => !passed,
            Self::Passed => passed,
        }
    }
}

#[derive(Clone, Copy)]
enum BrowserTarget {
    Chapter(usize),
    Lesson(usize, usize),
    Challenge(crate::challenge::ChallengeEntry),
}

fn next_result(selected: Option<usize>, count: usize, down: bool) -> Option<usize> {
    if count == 0 {
        return None;
    }
    Some(match (selected.filter(|index| *index < count), down) {
        (None, true) => 0,
        (None, false) => count - 1,
        (Some(index), true) => (index + 1).min(count - 1),
        (Some(index), false) => index.saturating_sub(1),
    })
}

#[derive(Default)]
pub(crate) struct LessonBrowser {
    search: Option<Entity<InputState>>,
    _subscription: Option<Subscription>,
    filter: PracticeFilter,
    active_result: Option<usize>,
    scroll: ScrollHandle,
}

fn matches_query(query: &str, searchable: &str) -> bool {
    let searchable = searchable.to_lowercase();
    query
        .split_whitespace()
        .all(|term| searchable.contains(term))
}

impl CodeStepApp {
    fn open_lesson_browser(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let input = codestep::editor_kit::new_single_line_input(
            "Search lessons and challenges",
            window,
            cx,
        );
        let subscription = cx.subscribe(&input, |this, _, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Change) {
                this.reset_browser_results();
                cx.notify();
            }
        });
        window.focus(&input.read(cx).focus_handle(cx), cx);
        self.lesson_browser = LessonBrowser {
            search: Some(input),
            _subscription: Some(subscription),
            ..LessonBrowser::default()
        };
        self.expanded_chapter = Some(self.selected_chapter);
        self.selector_open = true;
    }

    fn reset_browser_results(&mut self) {
        self.lesson_browser.active_result = None;
        self.lesson_browser.scroll.scroll_to_top_of_item(0);
    }

    fn activate_browser_target(
        &mut self,
        target: BrowserTarget,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match target {
            BrowserTarget::Chapter(chapter) => {
                self.expanded_chapter = (self.expanded_chapter != Some(chapter)).then_some(chapter);
                self.lesson_browser.active_result = None;
                cx.notify();
            }
            BrowserTarget::Lesson(chapter, lesson) => {
                self.select_lesson(chapter, lesson, window, cx)
            }
            BrowserTarget::Challenge(entry) => self.open_challenge_entry(entry, window, cx),
        }
    }

    pub(crate) fn render_topbar(
        &self,
        metrics: &LayoutMetrics,
        done: bool,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let app_colors = self.app_palette();
        let chapter = self.current_chapter();
        let lesson = self.current_lesson();
        let challenge = self.challenge.active;
        let entry_title = challenge.map_or_else(|| lesson.title.clone(), |entry| entry.label());
        let entry_number = if challenge.is_some() {
            chapter.number.clone()
        } else {
            format!("{}/{}", chapter.number, lesson.number)
        };
        div()
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .gap_3()
            .pb_2p5()
            .flex_shrink_0()
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap_2p5()
                    .min_w_0()
                    .flex_1()
                    .child(
                        Button::new("back-to-home-btn")
                            .rounded(px(0.0))
                            .ghost()
                            .small()
                            .icon(IconName::ArrowLeft)
                            .label("Courses")
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.return_to_home(window, cx);
                            })),
                    )
                    .child(
                        div()
                            .relative()
                            .min_w_0()
                            .flex_shrink(1.0)
                            .child(
                                div()
                                    .id("lesson-selector-pill")
                                    .px_2()
                                    .py_1()
                                    .when(self.selector_open, |el| el.bg(rgb(app_colors.hover)))
                                    .hover(|style| style.bg(rgb(app_colors.hover)))
                                    .text_xs()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(app_colors.accent))
                                    .whitespace_nowrap()
                                    .cursor_pointer()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .gap_1p5()
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(|_, _, _, cx| {
                                            cx.stop_propagation();
                                        }),
                                    )
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        if this.selector_open {
                                            this.selector_open = false;
                                            if !this.restore_challenge_editor_focus(window, cx) {
                                                window.focus(&this.focus_handle, cx);
                                            }
                                        } else {
                                            this.open_lesson_browser(window, cx);
                                        }
                                        cx.notify();
                                    }))
                                    .child(
                                        div()
                                            .flex_shrink_0()
                                            .text_color(rgb(app_colors.muted))
                                            .child(entry_number),
                                    )
                                    .child(
                                        div()
                                            .min_w_0()
                                            .truncate()
                                            .text_color(rgb(app_colors.text))
                                            .child(entry_title),
                                    )
                                    .child(
                                        Icon::new(IconName::ChevronDown)
                                            .xsmall()
                                            .text_color(rgb(app_colors.accent)),
                                    ),
                            )
                            .when(self.selector_open, |el| {
                                el.child(self.render_selector_dropdown(metrics, cx))
                            }),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .flex_shrink_0()
                    .gap_2()
                    .child(self.render_settings_icon_button(cx))
                    .when(done, |el| {
                        el.when_some(self.next_practice_label(), |el, label| {
                            el.child(
                                Button::new("next-lesson-btn")
                                    .rounded(px(0.0))
                                    .ghost()
                                    .small()
                                    .label(label)
                                    .tooltip(shortcuts::NEXT_HINT)
                                    .on_click(cx.listener(move |this, _, window, cx| {
                                        this.navigate_practice(true, window, cx);
                                    })),
                            )
                        })
                    })
                    .when(self.is_export_lesson(), |actions| {
                        actions.child(self.render_export_button(cx))
                    })
                    .when(challenge.is_some(), |el| {
                        el.child(
                            Button::new("challenge-test")
                                .rounded(px(0.0))
                                .ghost()
                                .small()
                                .disabled(self.terminal_running)
                                .label(if self.challenge_running_mode == Some(CheckMode::Test) {
                                    "Testing…"
                                } else {
                                    "Test"
                                })
                                .tooltip(shortcuts::CHALLENGE_TEST_HINT)
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.start_challenge_check(CheckMode::Test, window, cx);
                                })),
                        )
                        .child(
                            Button::new("challenge-submit")
                                .rounded(px(0.0))
                                .primary()
                                .small()
                                .disabled(self.terminal_running)
                                .label(if self.challenge_running_mode == Some(CheckMode::Submit) {
                                    "Submitting…"
                                } else {
                                    "Submit"
                                })
                                .tooltip(shortcuts::CHALLENGE_SUBMIT_HINT)
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.start_challenge_check(CheckMode::Submit, window, cx);
                                })),
                        )
                    })
                    .when(challenge.is_none(), |el| {
                        el.child(
                            Button::new("run-btn")
                                .rounded(px(0.0))
                                .ghost()
                                .small()
                                .border_1()
                                .border_color(rgba((app_colors.accent << 8) | 0x90))
                                .icon(Icon::new(IconName::Play).text_color(rgb(app_colors.accent)))
                                .accessibility_label("Run lesson")
                                .tooltip(shortcuts::RUN_HINT)
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.trigger_run(window, cx);
                                })),
                        )
                    }),
            )
    }

    pub(crate) fn render_selector_dropdown(
        &self,
        metrics: &LayoutMetrics,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let app_colors = self.app_palette();
        // Flat children let the scrollbar reveal the exact active row, rather
        // than jumping to the start of a long chapter.
        let mut chapter_blocks = Vec::new();
        let mut targets = Vec::new();
        let active_result = self.lesson_browser.active_result;
        let chapters = &self.active_course().chapters;
        let challenges: std::collections::BTreeMap<_, _> =
            crate::challenge::entries(self.active_course())
                .map(|entry| ((entry.chapter, entry.lesson), entry))
                .collect();
        let filter = self.lesson_browser.filter;
        let query = self
            .lesson_browser
            .search
            .as_ref()
            .map_or_else(String::new, |input| {
                input.read(cx).value().trim().to_lowercase()
            });
        let filtering = filter != PracticeFilter::All || !query.is_empty();

        for (chapter_idx, chapter) in chapters.iter().enumerate() {
            let is_expanded = filtering || self.expanded_chapter == Some(chapter_idx);
            let is_current_chapter = self.selected_chapter == chapter_idx;
            let chapter_id: SharedString = format!("chapter-hdr-{}", chapter.number).into();

            let mut lesson_rows = Vec::new();
            let has_keyboard_header = !filtering;
            let header_row = chapter_blocks.len();
            let header_keyboard = has_keyboard_header && active_result == Some(targets.len());
            if has_keyboard_header {
                targets.push((header_row, BrowserTarget::Chapter(chapter_idx)));
            }
            if is_expanded {
                for (lesson_idx, lesson) in chapter.lessons.iter().enumerate() {
                    let is_selected = chapter_idx == self.selected_chapter
                        && lesson_idx == self.selected_lesson
                        && !self.challenge_is_open();
                    let pct = self.lesson_completion_pct(lesson);
                    let row_id: SharedString = format!("dd-{}", lesson.id).into();

                    let context = format!(
                        "Chapter {} {} {} {}",
                        chapter.number, chapter.title, lesson.number, lesson.title
                    );
                    if filter == PracticeFilter::All && matches_query(&query, &context) {
                        let target = BrowserTarget::Lesson(chapter_idx, lesson_idx);
                        let keyboard = active_result == Some(targets.len());
                        targets.push((header_row + 1 + lesson_rows.len(), target));
                        lesson_rows.push(
                            div()
                                .id(row_id)
                                .ml_2()
                                .px_2p5()
                                .py_1p5()
                                .border_1()
                                .border_color(if is_selected || keyboard {
                                    rgb(app_colors.accent)
                                } else {
                                    rgba(0x00000000)
                                })
                                .bg(if is_selected || keyboard {
                                    rgba(app_colors.accent_soft)
                                } else {
                                    rgba(0x00000000)
                                })
                                .cursor_pointer()
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    this.activate_browser_target(target, window, cx);
                                }))
                                .flex()
                                .flex_row()
                                .items_center()
                                .justify_between()
                                .gap_2()
                                .child(
                                    div()
                                        .flex()
                                        .flex_row()
                                        .items_center()
                                        .gap_2()
                                        .min_w_0()
                                        .flex_1()
                                        .child(
                                            div()
                                                .text_xs()
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .text_color(rgb(if is_selected {
                                                    app_colors.accent
                                                } else {
                                                    app_colors.muted
                                                }))
                                                .child(lesson.number.clone()),
                                        )
                                        .child(
                                            div()
                                                .text_xs()
                                                .truncate()
                                                .text_color(rgb(if is_selected {
                                                    app_colors.text
                                                } else {
                                                    app_colors.muted
                                                }))
                                                .child(lesson.title.clone()),
                                        ),
                                )
                                .child(if pct == 100 {
                                    Tag::success().outline().small().child("100%")
                                } else if is_selected || pct > 0 {
                                    Tag::secondary().outline().small().child(format!("{pct}%"))
                                } else {
                                    Tag::secondary().small().child("0%")
                                })
                                .into_any_element(),
                        );
                    }

                    if let Some(&entry) = challenges.get(&(chapter_idx, lesson_idx))
                        && filter.matches(self.challenge.drafts.get(entry.spec.id))
                        && matches_query(
                            &query,
                            &format!(
                                "{context} {} Challenge {} {}",
                                entry.label(),
                                entry.number,
                                entry.title()
                            ),
                        )
                    {
                        let target = BrowserTarget::Challenge(entry);
                        let keyboard = active_result == Some(targets.len());
                        targets.push((header_row + 1 + lesson_rows.len(), target));
                        let selected = self
                            .challenge
                            .active
                            .is_some_and(|e| e.spec.id == entry.spec.id);
                        let passed = self
                            .challenge
                            .drafts
                            .get(entry.spec.id)
                            .is_some_and(|draft| draft.passed);
                        lesson_rows.push(
                            div()
                                .id(SharedString::from(format!("dd-{}", entry.spec.id)))
                                .ml_2()
                                .px_2p5()
                                .py_1p5()
                                .border_1()
                                .border_color(if selected || keyboard {
                                    rgb(app_colors.accent)
                                } else {
                                    rgba(0x00000000)
                                })
                                .bg(if selected || keyboard {
                                    rgba(app_colors.accent_soft)
                                } else {
                                    rgba(0x00000000)
                                })
                                .cursor_pointer()
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    this.activate_browser_target(target, window, cx);
                                }))
                                .flex()
                                .flex_row()
                                .items_center()
                                .justify_between()
                                .gap_2()
                                .child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap_2()
                                        .min_w_0()
                                        .text_xs()
                                        .text_color(rgb(if selected {
                                            app_colors.text
                                        } else {
                                            app_colors.muted
                                        }))
                                        .child(
                                            Icon::new(IconName::SquareTerminal)
                                                .xsmall()
                                                .text_color(rgb(app_colors.accent)),
                                        )
                                        .child(div().truncate().child(format!(
                                            "{} · {}",
                                            entry.label(),
                                            entry.title()
                                        ))),
                                )
                                .child(if passed {
                                    Tag::success().outline().small().child("Passed")
                                } else {
                                    Tag::secondary().small().child("Practice")
                                })
                                .into_any_element(),
                        );
                    }
                }
            }

            if filtering && lesson_rows.is_empty() {
                continue;
            }
            chapter_blocks.push(
                div()
                    .id(chapter_id)
                    .when(header_row > 0, |header| header.mt_1())
                    .border_1()
                    .border_color(if header_keyboard {
                        rgb(app_colors.accent)
                    } else {
                        rgba(0x00000000)
                    })
                    .px_2()
                    .py_1p5()
                    .bg(rgb(if is_expanded {
                        app_colors.hover
                    } else {
                        app_colors.panel
                    }))
                    .when(!filtering, |header| {
                        header
                            .cursor_pointer()
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.activate_browser_target(
                                    BrowserTarget::Chapter(chapter_idx),
                                    window,
                                    cx,
                                );
                            }))
                    })
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .child(
                        div()
                            .text_xs()
                            .font_weight(FontWeight::SEMIBOLD)
                            .min_w_0()
                            .truncate()
                            .text_color(rgb(if is_current_chapter {
                                app_colors.accent
                            } else {
                                app_colors.muted
                            }))
                            .child(format!(
                                "CHAPTER {} · {}",
                                chapter.number,
                                chapter.title.to_uppercase()
                            )),
                    )
                    .when(!filtering, |header| {
                        header.child(
                            Icon::new(if is_expanded {
                                IconName::ChevronDown
                            } else {
                                IconName::ChevronRight
                            })
                            .xsmall()
                            .flex_shrink_0()
                            .text_color(rgb(app_colors.muted)),
                        )
                    })
                    .into_any_element(),
            );
            chapter_blocks.extend(lesson_rows);
        }

        // The border belongs to the fixed viewport, outside the scroll content.
        // Subtract both edges so the frame still fits the dropdown's height budget.
        let frame_border = px(1.0);
        let scroll_max_h = px(metrics.selector_max_h) - frame_border * 2.0 - px(85.);
        let filters = [
            (PracticeFilter::All, "All"),
            (PracticeFilter::InProgress, "In progress"),
            (PracticeFilter::Unpassed, "Unpassed"),
            (PracticeFilter::Passed, "Passed"),
        ];

        let search = self.lesson_browser.search.clone();
        let scroll = self.lesson_browser.scroll.clone();
        div().absolute().top_full().left_0().mt_2().child(
            deferred(
                // Keep the blocking hitbox outside the scrollable. Putting it
                // on the wrapped content blocks its own scroll area's hitbox.
                div()
                    .id("lesson-selector-dropdown")
                    .w(px(metrics.selector_w))
                    .bg(rgb(app_colors.panel))
                    .border(frame_border)
                    .border_color(rgb(app_colors.accent))
                    .shadow_lg()
                    .occlude()
                    .capture_key_down(cx.listener(move |this, event: &KeyDownEvent, window, cx| {
                        let key = &event.keystroke;
                        if key.key == "escape" {
                            this.selector_open = false;
                            if !this.restore_challenge_editor_focus(window, cx) {
                                window.focus(&this.focus_handle, cx);
                            }
                        } else if key.modifiers.control
                            || key.modifiers.platform
                            || key.modifiers.alt
                            || key.modifiers.shift
                            || !search.as_ref().is_some_and(|input| {
                                input.read(cx).focus_handle(cx).is_focused(window)
                            })
                        {
                            return;
                        } else {
                            match key.key.as_str() {
                                "up" | "down" => {
                                    let next = next_result(
                                        this.lesson_browser.active_result,
                                        targets.len(),
                                        key.key == "down",
                                    );
                                    this.lesson_browser.active_result = next;
                                    if let Some(index) = next {
                                        this.lesson_browser.scroll.scroll_to_item(targets[index].0);
                                    }
                                }
                                "enter" => {
                                    if let Some(&(_, target)) = this
                                        .lesson_browser
                                        .active_result
                                        .and_then(|index| targets.get(index))
                                        .or_else(|| {
                                            targets.iter().find(|(_, target)| {
                                                !matches!(target, BrowserTarget::Chapter(_))
                                            })
                                        })
                                    {
                                        this.activate_browser_target(target, window, cx);
                                    }
                                }
                                _ => return,
                            }
                        }
                        cx.stop_propagation();
                        cx.notify();
                    }))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(|_, _, _, cx| {
                            cx.stop_propagation();
                        }),
                    )
                    .child(
                        div()
                            .p_2()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .children(
                                self.lesson_browser
                                    .search
                                    .as_ref()
                                    .map(|input| Input::new(input).small()),
                            )
                            .child(
                                div().flex().flex_wrap().gap_1().children(
                                    filters.into_iter().enumerate().map(
                                        |(index, (option, label))| {
                                            Button::new(("lesson-filter", index))
                                                .xsmall()
                                                .outline()
                                                .label(label)
                                                .when(filter == option, |button| button.primary())
                                                .on_click(cx.listener(
                                                    move |this, _, window, cx| {
                                                        this.lesson_browser.filter = option;
                                                        this.reset_browser_results();
                                                        if let Some(input) =
                                                            &this.lesson_browser.search
                                                        {
                                                            window.focus(
                                                                &input.read(cx).focus_handle(cx),
                                                                cx,
                                                            );
                                                        }
                                                        cx.notify();
                                                    },
                                                ))
                                        },
                                    ),
                                ),
                            ),
                    )
                    .child(
                        // Keep the scrollbar fixed above the scrolling rows, not inside
                        // the tracked content where its offset and clip can move it away.
                        div()
                            .relative()
                            .child(
                                div()
                                    .id("lesson-selector-scroll")
                                    .w_full()
                                    .max_h(scroll_max_h)
                                    .p_3()
                                    .pr_4()
                                    .flex()
                                    .flex_col()
                                    .gap_1()
                                    .overflow_y_scroll()
                                    .track_scroll(&scroll)
                                    .when(chapter_blocks.is_empty(), |content| {
                                        content.child("No lessons or challenges match.")
                                    })
                                    .children(chapter_blocks),
                            )
                            .child(
                                div().absolute().inset_0().child(
                                    Scrollbar::vertical(&scroll)
                                        .id("lesson-selector-scrollbar")
                                        .viewport_from_layout()
                                        .mode(ScrollbarMode::Always)
                                        .styles(|styles| {
                                            styles
                                                .track(|track| {
                                                    track
                                                        .width(px(12.))
                                                        .bg(rgb(app_colors.panel).into())
                                                })
                                                .thumb(|thumb| {
                                                    thumb.width(px(8.)).bg(rgb(app_colors.muted))
                                                })
                                                .thumb_hover(|thumb| {
                                                    thumb.bg(rgb(app_colors.accent))
                                                })
                                                .thumb_active(|thumb| {
                                                    thumb.bg(rgb(app_colors.accent))
                                                })
                                        }),
                                ),
                            ),
                    ),
            )
            .with_priority(8),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keyboard_results_clamp_and_handle_empty_or_changed_results() {
        assert_eq!(next_result(None, 0, true), None);
        assert_eq!(next_result(None, 3, true), Some(0));
        assert_eq!(next_result(None, 3, false), Some(2));
        assert_eq!(next_result(Some(0), 3, false), Some(0));
        assert_eq!(next_result(Some(0), 3, true), Some(1));
        assert_eq!(next_result(Some(2), 3, true), Some(2));
        assert_eq!(next_result(Some(2), 1, false), Some(0));
    }

    #[test]
    fn lesson_browser_search_and_practice_filters_use_saved_state() {
        assert!(matches_query("borrow owne", "Ownership and Borrowing"));
        assert!(!matches_query("borrow cargo", "Ownership and Borrowing"));
        let mut draft = ChallengeProgress {
            draft: "fn main() {}".into(),
            passed: false,
        };
        assert!(!PracticeFilter::InProgress.matches(None));
        assert!(PracticeFilter::Unpassed.matches(None));
        assert!(PracticeFilter::InProgress.matches(Some(&draft)));
        draft.passed = true;
        assert!(!PracticeFilter::InProgress.matches(Some(&draft)));
        assert!(!PracticeFilter::Unpassed.matches(Some(&draft)));
        assert!(PracticeFilter::Passed.matches(Some(&draft)));
    }
}
