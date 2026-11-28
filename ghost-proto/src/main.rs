mod curriculum;
mod glossary;
mod preview;

use curriculum::*;
use gpui::{
    App, Bounds, Context, Entity, FocusHandle, FontWeight, KeyDownEvent, MouseButton, SharedString,
    Window, WindowBounds, WindowOptions, deferred, div, prelude::*, px, rgb, rgba, size,
};
use gpui_platform::application;
use preview::PreviewView;
use std::collections::{HashMap, HashSet};

#[derive(Clone, Copy, PartialEq, Eq)]
enum TriggerSource {
    Typing,
    Hover,
    Pinned,
}

#[derive(Clone, Copy, PartialEq, Eq)]
struct ActiveDoc {
    source: TriggerSource,
    line_idx: usize,
    span_idx: usize,
    doc: TokenDoc,
}

struct GhostProtoApp {
    focus_handle: FocusHandle,
    focused_once: bool,
    selected_season: usize,
    selected_episode: usize,
    selector_open: bool,
    expanded_season: Option<usize>,
    sidebar_open: bool,
    story_open: bool,
    preview_view: Entity<PreviewView>,
    preview_open: bool,
    run_notice: Option<SharedString>,
    current_lines: Vec<LineSpec>,
    target_chars: Vec<char>,
    skip_mask: Vec<bool>,
    typed: Vec<char>,
    typed_by_ep: HashMap<&'static str, Vec<char>>,
    ep_target_lens: HashMap<&'static str, usize>,
    hovered_doc: Option<(usize, usize, TokenDoc)>,
    pinned_doc: Option<(usize, usize, TokenDoc)>,
    muted_docs: HashSet<&'static str>,
    last_trigger: TriggerSource,
}

impl GhostProtoApp {
    fn build_targets(lines: &[LineSpec]) -> (Vec<char>, Vec<bool>) {
        let mut target_chars = Vec::new();
        let mut skip_mask = Vec::new();
        let last_code_idx = lines.iter().rposition(|l| !l.is_static);
        for (line_idx, line) in lines.iter().enumerate() {
            if line.is_static {
                continue;
            }
            for span in &line.spans {
                for ch in span.text.chars() {
                    target_chars.push(ch);
                    skip_mask.push(span.auto_skip);
                }
            }
            if Some(line_idx) != last_code_idx {
                target_chars.push('\n');
                skip_mask.push(false);
            }
        }
        (target_chars, skip_mask)
    }

    fn new(cx: &mut Context<Self>) -> Self {
        let mut ep_target_lens = HashMap::new();
        for season in SEASONS {
            for ep in season.episodes {
                let parsed = parse_episode_source(ep.source);
                let (chars, _) = Self::build_targets(&parsed);
                ep_target_lens.insert(ep.id, chars.len());
            }
        }

        let current_lines = parse_episode_source(SEASONS[0].episodes[0].source);
        let (target_chars, skip_mask) = Self::build_targets(&current_lines);
        let preview_view = cx.new(|_| PreviewView::new());

        Self {
            focus_handle: cx.focus_handle(),
            focused_once: false,
            selected_season: 0,
            selected_episode: 0,
            selector_open: false,
            expanded_season: Some(0),
            sidebar_open: true,
            story_open: true,
            preview_view,
            preview_open: false,
            run_notice: None,
            current_lines,
            target_chars,
            skip_mask,
            typed: Vec::new(),
            typed_by_ep: HashMap::new(),
            ep_target_lens,
            hovered_doc: None,
            pinned_doc: None,
            muted_docs: HashSet::new(),
            last_trigger: TriggerSource::Typing,
        }
    }

    fn current_season(&self) -> &'static SeasonSpec {
        &SEASONS[self.selected_season]
    }

    fn current_episode(&self) -> &'static EpisodeSpec {
        &self.current_season().episodes[self.selected_episode]
    }

    fn ep_completion_pct(&self, ep: &EpisodeSpec) -> usize {
        let total = self.ep_target_lens.get(ep.id).copied().unwrap_or(0);
        if total == 0 {
            return 0;
        }
        let typed_len = if ep.id == self.current_episode().id {
            self.typed.len()
        } else {
            self.typed_by_ep.get(ep.id).map_or(0, Vec::len)
        };
        ((typed_len.min(total) * 100) / total).min(100)
    }

    fn select_episode(
        &mut self,
        season_idx: usize,
        ep_idx: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(season) = SEASONS.get(season_idx) else {
            return;
        };
        let Some(ep) = season.episodes.get(ep_idx) else {
            return;
        };

        let prev_id = self.current_episode().id;
        let prev_typed = std::mem::take(&mut self.typed);
        self.typed_by_ep.insert(prev_id, prev_typed);

        self.selected_season = season_idx;
        self.selected_episode = ep_idx;
        self.expanded_season = Some(season_idx);
        self.selector_open = false;

        self.current_lines = parse_episode_source(ep.source);
        let (target_chars, skip_mask) = Self::build_targets(&self.current_lines);
        self.target_chars = target_chars;
        self.skip_mask = skip_mask;
        self.typed = self.typed_by_ep.get(ep.id).cloned().unwrap_or_default();

        self.hovered_doc = None;
        self.pinned_doc = None;
        self.run_notice = None;
        self.preview_open = false;
        self.last_trigger = TriggerSource::Typing;
        window.focus(&self.focus_handle, cx);
        cx.notify();
    }

    fn trigger_run(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let (_, _, errors, _, done) = self.stats();
        if (done && errors == 0) || self.run_notice.is_some() {
            self.run_notice = None;
            let ep_idx = if self.selected_season == 0 {
                self.selected_episode.min(7)
            } else {
                7
            };
            self.preview_view.update(cx, |v, cx| v.set_episode(ep_idx, cx));
            self.preview_open = true;
            self.selector_open = false;
        } else {
            self.run_notice =
                Some("Finish typing with 0 errors — or click Run again to preview".into());
        }
        window.focus(&self.focus_handle, cx);
        cx.notify();
    }

    fn advance_auto_tokens(&mut self) {
        while self.typed.len() < self.target_chars.len() && self.skip_mask[self.typed.len()] {
            self.typed.push(self.target_chars[self.typed.len()]);
        }
    }

    fn reset(&mut self, cx: &mut Context<Self>) {
        self.typed.clear();
        self.typed_by_ep.remove(self.current_episode().id);
        self.pinned_doc = None;
        self.run_notice = None;
        cx.notify();
    }

    fn cursor_doc(&self) -> Option<(usize, usize, TokenDoc)> {
        let lines = &self.current_lines;
        let last_code_idx = lines.iter().rposition(|l| !l.is_static);
        let cursor_pos = self.typed.len();
        let mut offset = 0usize;

        for (line_idx, line) in lines.iter().enumerate() {
            if line.is_static {
                continue;
            }
            for (span_idx, span) in line.spans.iter().enumerate() {
                let len = span.text.chars().count();
                if cursor_pos >= offset && cursor_pos < offset + len {
                    return span.doc.map(|doc| (line_idx, span_idx, doc));
                }
                offset += len;
            }
            if Some(line_idx) != last_code_idx {
                if cursor_pos == offset {
                    return None;
                }
                offset += 1;
            }
        }
        None
    }

    fn typing_doc(&self) -> Option<ActiveDoc> {
        self.cursor_doc().and_then(|(line_idx, span_idx, doc)| {
            if self.muted_docs.contains(doc.title) {
                None
            } else {
                Some(ActiveDoc {
                    source: TriggerSource::Typing,
                    line_idx,
                    span_idx,
                    doc,
                })
            }
        })
    }

    fn inspect_doc(&self) -> Option<ActiveDoc> {
        if let Some((line_idx, span_idx, doc)) = self.pinned_doc {
            Some(ActiveDoc {
                source: TriggerSource::Pinned,
                line_idx,
                span_idx,
                doc,
            })
        } else {
            self.hovered_doc.and_then(|(line_idx, span_idx, doc)| {
                if self.muted_docs.contains(doc.title) {
                    None
                } else {
                    Some(ActiveDoc {
                        source: TriggerSource::Hover,
                        line_idx,
                        span_idx,
                        doc,
                    })
                }
            })
        }
    }

    fn handle_key_down(
        &mut self,
        event: &KeyDownEvent,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let mods = &event.keystroke.modifiers;
        if mods.control && !mods.alt && !mods.platform && event.keystroke.key.as_str() == "w" {
            while self.typed.last().is_some_and(|ch| ch.is_whitespace()) {
                self.typed.pop();
            }
            while self.typed.last().is_some_and(|ch| !ch.is_whitespace()) {
                self.typed.pop();
            }
            self.pinned_doc = None;
            self.run_notice = None;
            self.last_trigger = TriggerSource::Typing;
            cx.notify();
            return;
        }
        if mods.control || mods.platform || mods.alt {
            return;
        }

        if event.keystroke.key.as_str() == "escape" {
            if self.preview_open {
                self.preview_open = false;
                cx.notify();
            } else if self.selector_open {
                self.selector_open = false;
                cx.notify();
            } else {
                self.reset(cx);
            }
            return;
        }

        if self.preview_open {
            return;
        }

        match event.keystroke.key.as_str() {
            "backspace" => {
                self.typed.pop();
                self.pinned_doc = None;
                self.run_notice = None;
                self.last_trigger = TriggerSource::Typing;
                cx.notify();
                return;
            }
            "tab" => {
                self.advance_auto_tokens();
                self.pinned_doc = None;
                self.run_notice = None;
                self.last_trigger = TriggerSource::Typing;
                cx.notify();
                return;
            }
            "enter" => {
                let pos = self.typed.len();
                if pos < self.target_chars.len() && self.target_chars[pos] == '\n' {
                    self.typed.push('\n');
                    // Auto-skip leading spaces on the next line for smooth flow-through typing.
                    let mut next = self.typed.len();
                    while next < self.target_chars.len() && self.target_chars[next] == ' ' {
                        self.typed.push(' ');
                        next += 1;
                    }
                    self.pinned_doc = None;
                    self.run_notice = None;
                    self.last_trigger = TriggerSource::Typing;
                    cx.notify();
                } else if pos < self.target_chars.len() {
                    self.typed.push('\n');
                    self.pinned_doc = None;
                    self.run_notice = None;
                    self.last_trigger = TriggerSource::Typing;
                    cx.notify();
                }
                return;
            }
            _ => {}
        }

        if let Some(ch_str) = event.keystroke.key_char.as_deref() {
            for ch in ch_str.chars() {
                if self.typed.len() < self.target_chars.len() && !ch.is_control() {
                    self.typed.push(ch);
                }
            }
            self.pinned_doc = None;
            self.run_notice = None;
            self.last_trigger = TriggerSource::Typing;
            cx.notify();
        } else if event.keystroke.key.as_str() == "space"
            && self.typed.len() < self.target_chars.len()
        {
            self.typed.push(' ');
            self.pinned_doc = None;
            self.run_notice = None;
            self.last_trigger = TriggerSource::Typing;
            cx.notify();
        }
    }

    fn stats(&self) -> (usize, usize, usize, usize, bool) {
        let total = self.target_chars.len();
        let typed_len = self.typed.len();
        let errors = self
            .typed
            .iter()
            .zip(self.target_chars.iter())
            .filter(|(a, b)| a != b)
            .count();
        let accuracy = (typed_len.saturating_sub(errors) * 100)
            .checked_div(typed_len)
            .unwrap_or(100);
        let done = total > 0 && typed_len >= total;
        (typed_len, total, errors, accuracy, done)
    }

    fn render_sidebar(&self) -> impl IntoElement {
        let ep = self.current_episode();
        let mut tree_rows = Vec::new();
        tree_rows.push(
            div()
                .px_1()
                .text_xs()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgb(palette::TEXT_MUTED))
                .child("wild-atlas/")
                .into_any_element(),
        );
        if ep.project_files.contains(&"Cargo.toml") {
            let is_active = ep.active_file == "Cargo.toml";
            tree_rows.push(Self::render_tree_file_row("Cargo.toml", is_active, false));
        }
        tree_rows.push(
            div()
                .pl_3()
                .text_xs()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgb(palette::TEXT_DIM))
                .child("src/")
                .into_any_element(),
        );
        for &file in ep.project_files {
            if let Some(name) = file.strip_prefix("src/") {
                let is_active = ep.active_file == file;
                tree_rows.push(Self::render_tree_file_row(name, is_active, true));
            }
        }

        div()
            .id("project-sidebar")
            .w(px(240.0))
            .h_full()
            .p_3()
            .rounded_xl()
            .bg(rgb(palette::BG_CARD))
            .border_1()
            .border_color(rgb(palette::BORDER_SUBTLE))
            .flex()
            .flex_col()
            .gap_1p5()
            .overflow_y_scroll()
            .child(
                div()
                    .px_1()
                    .pb_1()
                    .text_xs()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgb(palette::TEXT_DIM))
                    .child("PROJECT // wild-atlas"),
            )
            .children(tree_rows)
    }

    fn render_tree_file_row(
        label: &'static str,
        is_active: bool,
        indented: bool,
    ) -> gpui::AnyElement {
        div()
            .px_2()
            .py_1()
            .when(indented, |el| el.ml_3())
            .when(!indented, |el| el.ml_1p5())
            .rounded_md()
            .border_1()
            .border_color(if is_active {
                rgb(palette::ACCENT_CYAN)
            } else {
                rgba(0x00000000)
            })
            .bg(if is_active {
                rgba(palette::ACCENT_CYAN_SOFT)
            } else {
                rgba(0x00000000)
            })
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .gap_2()
            .child(
                div()
                    .text_xs()
                    .font_weight(if is_active {
                        FontWeight::SEMIBOLD
                    } else {
                        FontWeight::NORMAL
                    })
                    .text_color(rgb(if is_active {
                        palette::TEXT_TYPED
                    } else {
                        palette::TEXT_MUTED
                    }))
                    .child(label),
            )
            .when(is_active, |el| {
                el.child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap_1()
                        .child(
                            div()
                                .w(px(6.0))
                                .h(px(6.0))
                                .rounded_full()
                                .bg(rgb(palette::ACCENT_CYAN)),
                        )
                        .child(
                            div()
                                .text_xs()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(rgb(palette::ACCENT_CYAN))
                                .child("EDITING"),
                        ),
                )
            })
            .into_any_element()
    }

    fn render_selector_dropdown(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let mut season_blocks = Vec::new();

        for (season_idx, season) in SEASONS.iter().enumerate() {
            let is_expanded = self.expanded_season == Some(season_idx);
            let is_current_season = self.selected_season == season_idx;
            let season_id: SharedString = format!("season-hdr-{}", season.number).into();

            let mut ep_rows = Vec::new();
            if is_expanded {
                for (ep_idx, ep) in season.episodes.iter().enumerate() {
                    let is_selected =
                        season_idx == self.selected_season && ep_idx == self.selected_episode;
                    let pct = self.ep_completion_pct(ep);
                    let row_id: SharedString = format!("dd-{}", ep.id).into();

                    let pct_color = if pct == 100 {
                        palette::ACCENT_EMERALD
                    } else if is_selected || pct > 0 {
                        palette::ACCENT_CYAN
                    } else {
                        palette::TEXT_DIM
                    };

                    ep_rows.push(
                        div()
                            .id(row_id)
                            .ml_2()
                            .px_2p5()
                            .py_1p5()
                            .rounded_md()
                            .border_1()
                            .border_color(if is_selected {
                                rgb(palette::ACCENT_CYAN)
                            } else {
                                rgba(0x00000000)
                            })
                            .bg(if is_selected {
                                rgba(palette::ACCENT_CYAN_HOVER)
                            } else {
                                rgba(0x00000000)
                            })
                            .cursor_pointer()
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.select_episode(season_idx, ep_idx, window, cx);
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
                                                palette::ACCENT_CYAN
                                            } else {
                                                palette::TEXT_DIM
                                            }))
                                            .child(ep.number),
                                    )
                                    .child(
                                        div()
                                            .text_xs()
                                            .truncate()
                                            .text_color(rgb(if is_selected {
                                                palette::TEXT_TYPED
                                            } else {
                                                palette::TEXT_MUTED
                                            }))
                                            .child(ep.title),
                                    ),
                            )
                            .child(
                                div()
                                    .px_1p5()
                                    .py_0p5()
                                    .rounded_sm()
                                    .bg(rgba(if pct == 100 {
                                        palette::ACCENT_EMERALD_SOFT
                                    } else {
                                        palette::ACCENT_CYAN_HOVER
                                    }))
                                    .text_xs()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(pct_color))
                                    .child(format!("{pct}%")),
                            ),
                    );
                }
            }

            season_blocks.push(
                div()
                    .flex()
                    .flex_col()
                    .gap_1()
                    .child(
                        div()
                            .id(season_id)
                            .px_2()
                            .py_1p5()
                            .rounded_md()
                            .bg(rgb(if is_expanded {
                                palette::BG_BUTTON
                            } else {
                                palette::BG_CARD
                            }))
                            .cursor_pointer()
                            .on_click(cx.listener(move |this, _, _, cx| {
                                if this.expanded_season == Some(season_idx) {
                                    this.expanded_season = None;
                                } else {
                                    this.expanded_season = Some(season_idx);
                                }
                                cx.notify();
                            }))
                            .flex()
                            .flex_row()
                            .items_center()
                            .justify_between()
                            .child(
                                div()
                                    .text_xs()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(if is_current_season {
                                        palette::ACCENT_CYAN
                                    } else {
                                        palette::TEXT_MUTED
                                    }))
                                    .child(format!(
                                        "SEASON {} · {}",
                                        season.number,
                                        season.title.to_uppercase()
                                    )),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(rgb(palette::TEXT_DIM))
                                    .child(if is_expanded { "▾" } else { "▸" }),
                            ),
                    )
                    .children(ep_rows),
            );
        }

        div()
            .absolute()
            .top_full()
            .left_0()
            .mt_2()
            .child(
                deferred(
                    div()
                        .id("episode-selector-dropdown")
                        .occlude()
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(|_, _, _, cx| {
                                cx.stop_propagation();
                            }),
                        )
                        .w(px(380.0))
                        .max_h(px(460.0))
                        .p_3()
                        .rounded_xl()
                        .bg(rgba(palette::BG_POPUP))
                        .border_1()
                        .border_color(rgb(palette::ACCENT_CYAN))
                        .shadow_lg()
                        .flex()
                        .flex_col()
                        .gap_2()
                        .overflow_y_scroll()
                        .children(season_blocks),
                )
                .with_priority(8),
            )
    }

    fn render_story_sidebar(&self, ep: &'static EpisodeSpec) -> impl IntoElement {
        div()
            .id("story-sidebar")
            .w(px(280.0))
            .h_full()
            .p_4()
            .rounded_xl()
            .bg(rgb(palette::BG_CARD))
            .border_1()
            .border_color(rgb(palette::BORDER_SUBTLE))
            .flex()
            .flex_col()
            .gap_4()
            .overflow_y_scroll()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_1p5()
                    .child(
                        div()
                            .text_xs()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(palette::ACCENT_CYAN))
                            .child("THE STORY"),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(palette::TEXT_MUTED))
                            .child(ep.story),
                    ),
            )
            .child(
                div()
                    .pt_3()
                    .border_t_1()
                    .border_color(rgb(palette::BORDER_SUBTLE))
                    .flex()
                    .flex_col()
                    .gap_1p5()
                    .child(
                        div()
                            .text_xs()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(palette::ACCENT_EMERALD))
                            .child("OUR PURPOSE"),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(palette::TEXT_MUTED))
                            .child(ep.purpose),
                    ),
            )
            .child(
                div()
                    .pt_3()
                    .border_t_1()
                    .border_color(rgb(palette::BORDER_SUBTLE))
                    .flex()
                    .flex_col()
                    .gap_1p5()
                    .child(
                        div()
                            .text_xs()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(palette::ACCENT_PURPLE))
                            .child("NEXT EPISODE"),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(palette::TEXT_DIM))
                            .child(ep.next_hook),
                    ),
            )
    }

    fn render_preview_overlay(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let ep = self.current_episode();

        deferred(
            div()
                .id("preview-backdrop")
                .occlude()
                .absolute()
                .inset_0()
                .bg(rgba(0x05070bcc))
                .flex()
                .items_center()
                .justify_center()
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|this, _, window, cx| {
                        this.preview_open = false;
                        window.focus(&this.focus_handle, cx);
                        cx.notify();
                    }),
                )
                .child(
                    div()
                        .id("preview-modal")
                        .occlude()
                        .w(px(900.0))
                        .h(px(580.0))
                        .rounded_2xl()
                        .bg(rgb(palette::BG_CARD))
                        .border_1()
                        .border_color(rgb(palette::ACCENT_EMERALD))
                        .shadow_lg()
                        .flex()
                        .flex_col()
                        .overflow_hidden()
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(|_, _, _, cx| {
                                cx.stop_propagation();
                            }),
                        )
                        .child(
                            div()
                                .px_4()
                                .py_2p5()
                                .bg(rgb(palette::BG_WINDOW))
                                .border_b_1()
                                .border_color(rgb(palette::BORDER_SUBTLE))
                                .flex()
                                .flex_row()
                                .items_center()
                                .justify_between()
                                .child(
                                    div()
                                        .flex()
                                        .flex_row()
                                        .items_center()
                                        .gap_2p5()
                                        .child(
                                            div()
                                                .px_2()
                                                .py_0p5()
                                                .rounded_sm()
                                                .bg(rgba(palette::ACCENT_EMERALD_SOFT))
                                                .text_xs()
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .text_color(rgb(palette::ACCENT_EMERALD))
                                                .child("LIVE PREVIEW"),
                                        )
                                        .child(
                                            div()
                                                .text_xs()
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .text_color(rgb(palette::TEXT_TYPED))
                                                .child(format!(
                                                    "WildAtlas · Ep {} — {}",
                                                    ep.number, ep.title
                                                )),
                                        ),
                                )
                                .child(
                                    div()
                                        .id("preview-close-btn")
                                        .px_3()
                                        .py_1()
                                        .rounded_md()
                                        .bg(rgb(palette::BG_BUTTON))
                                        .border_1()
                                        .border_color(rgb(palette::BORDER_BUTTON))
                                        .text_xs()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(rgb(palette::TEXT_TYPED))
                                        .cursor_pointer()
                                        .on_click(cx.listener(|this, _, window, cx| {
                                            this.preview_open = false;
                                            window.focus(&this.focus_handle, cx);
                                            cx.notify();
                                        }))
                                        .child("Close (Esc)"),
                                ),
                        )
                        .child(div().flex_1().min_h_0().child(self.preview_view.clone())),
                ),
        )
        .with_priority(10)
    }

    fn render_line(
        &self,
        line_idx: usize,
        line: &LineSpec,
        line_start_offset: usize,
        typing_doc: Option<ActiveDoc>,
        hover_doc: Option<ActiveDoc>,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let last_code_idx = self.current_lines.iter().rposition(|l| !l.is_static);
        let cursor_pos = self.typed.len();
        let mut offset = line_start_offset;

        let mut span_elements = Vec::new();
        for (span_idx, span) in line.spans.iter().enumerate() {
            let mut char_elements = Vec::new();
            let span_start = offset;

            for ch in span.text.chars() {
                if line.is_static {
                    let ch_el = div()
                        .border_b_2()
                        .border_color(rgba(0x00000000))
                        .text_color(rgb(span.accent.unwrap_or(palette::TEXT_TYPED)))
                        .child(ch.to_string());
                    char_elements.push(ch_el);
                    continue;
                }

                let idx = offset;
                offset += 1;

                let is_cursor = idx == cursor_pos;
                let (display_ch, text_color) = if idx < self.typed.len() {
                    let typed_ch = self.typed[idx];
                    if typed_ch == ch {
                        (ch, span.accent.unwrap_or(palette::TEXT_TYPED))
                    } else {
                        (ch, palette::TEXT_ERROR)
                    }
                } else {
                    (ch, palette::TEXT_GHOST)
                };

                let mut ch_el = div()
                    .border_b_2()
                    .border_color(rgba(0x00000000))
                    .text_color(rgb(text_color))
                    .child(display_ch.to_string());

                if is_cursor {
                    ch_el = ch_el
                        .bg(rgba(palette::ACCENT_CYAN_SOFT))
                        .border_color(rgb(palette::ACCENT_CYAN));
                }

                char_elements.push(ch_el);
            }

            if !line.is_static && span.auto_skip && cursor_pos >= span_start && cursor_pos < offset
            {
                char_elements.push(
                    div()
                        .ml_1()
                        .px_1()
                        .rounded_sm()
                        .bg(rgba(palette::ACCENT_CYAN_SOFT))
                        .border_b_2()
                        .border_color(rgb(palette::ACCENT_AMBER))
                        .text_color(rgb(palette::ACCENT_AMBER))
                        .text_xs()
                        .child("⇥"),
                );
            }

            if let Some(doc) = span.doc {
                let span_id: SharedString = format!("tok-{line_idx}-{span_idx}").into();
                let is_hovered = self.hovered_doc.is_some_and(|(h_line, h_span, _)| {
                    h_line == line_idx && h_span == span_idx
                });
                let hover_for_span =
                    hover_doc.filter(|a| a.line_idx == line_idx && a.span_idx == span_idx);
                let typing_for_span = typing_doc.filter(|a| {
                    a.line_idx == line_idx
                        && a.span_idx == span_idx
                        && hover_for_span.is_none()
                });

                let token_el = div()
                    .id(span_id)
                    .relative()
                    .flex()
                    .flex_row()
                    .rounded_sm()
                    .cursor_pointer()
                    .when(is_hovered, |el| el.bg(rgba(palette::ACCENT_CYAN_HOVER)))
                    .on_hover(cx.listener(move |this, hovered: &bool, _window, cx| {
                        if *hovered {
                            if !this.muted_docs.contains(doc.title) {
                                this.hovered_doc = Some((line_idx, span_idx, doc));
                                this.last_trigger = TriggerSource::Hover;
                            }
                        } else if this
                            .hovered_doc
                            .is_some_and(|(h_line, h_span, _)| h_line == line_idx && h_span == span_idx)
                        {
                            this.hovered_doc = None;
                        }
                        cx.notify();
                    }))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, _, _, cx| {
                            cx.stop_propagation();
                            this.pinned_doc = Some((line_idx, span_idx, doc));
                            this.last_trigger = TriggerSource::Pinned;
                            cx.notify();
                        }),
                    )
                    .children(char_elements)
                    .when_some(typing_for_span, |el, active| {
                        el.child(self.render_tooltip(active, cx))
                    })
                    .when_some(hover_for_span, |el, active| {
                        el.child(self.render_tooltip(active, cx))
                    });

                span_elements.push(token_el.into_any_element());
            } else {
                let plain_el = div().flex().flex_row().children(char_elements);
                span_elements.push(plain_el.into_any_element());
            }
        }

        // Render trailing newline marker when cursor sits at the end of this line.
        if !line.is_static && Some(line_idx) != last_code_idx && cursor_pos == offset {
            span_elements.push(
                div()
                    .px_1()
                    .rounded_sm()
                    .bg(rgba(palette::ACCENT_CYAN_SOFT))
                    .border_b_2()
                    .border_color(rgb(palette::ACCENT_CYAN))
                    .text_color(rgb(palette::ACCENT_CYAN))
                    .text_xs()
                    .child("↵")
                    .into_any_element(),
            );
        }

        let line_num_label = if line.is_static {
            "··".to_string()
        } else {
            format!("{:02}", line_idx + 1)
        };
        let line_num_color = if line.is_static {
            palette::TEXT_GHOST
        } else {
            palette::TEXT_LINE_NUM
        };

        div()
            .flex()
            .flex_row()
            .items_start()
            .min_h(px(26.0))
            .gap_3()
            .child(
                div()
                    .w(px(28.0))
                    .pt_0p5()
                    .text_xs()
                    .text_color(rgb(line_num_color))
                    .child(line_num_label),
            )
            .child(
                div()
                    .flex()
                    .flex_row()
                    .flex_wrap()
                    .items_center()
                    .flex_1()
                    .min_w_0()
                    .text_sm()
                    .children(span_elements),
            )
    }

    fn render_tooltip(&self, active: ActiveDoc, cx: &mut Context<Self>) -> impl IntoElement {
        let (trigger_label, trigger_color) = match active.source {
            TriggerSource::Typing => ("[TYPING]", palette::ACCENT_CYAN),
            TriggerSource::Hover => ("[HOVER]", palette::ACCENT_PURPLE),
            TriggerSource::Pinned => ("[PINNED]", palette::ACCENT_PURPLE),
        };
        let priority = if self.last_trigger == active.source { 2 } else { 1 };
        let is_muted = self.muted_docs.contains(active.doc.title);
        let title_key = active.doc.title;
        let (popup_id, btn_id): (SharedString, SharedString) = match active.source {
            TriggerSource::Typing => ("popup-typing".into(), "mute-typing".into()),
            TriggerSource::Hover => ("popup-hover".into(), "mute-hover".into()),
            TriggerSource::Pinned => ("popup-pinned".into(), "mute-pinned".into()),
        };

        div()
            .absolute()
            .top_full()
            .left_0()
            .mt_2()
            .child(
                deferred(
                    div()
                        .id(popup_id)
                        .occlude()
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(|_, _, _, cx| {
                                cx.stop_propagation();
                            }),
                        )
                        .w(px(320.0))
                        .p_3()
                        .rounded_lg()
                        .bg(rgba(palette::BG_POPUP))
                        .border_1()
                        .border_color(rgb(active.doc.accent))
                        .shadow_lg()
                        .flex()
                        .flex_col()
                        .gap_1p5()
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .items_center()
                                .justify_between()
                                .child(
                                    div()
                                        .flex()
                                        .flex_row()
                                        .items_center()
                                        .gap_2()
                                        .child(
                                            div()
                                                .px_2()
                                                .py_0p5()
                                                .rounded_sm()
                                                .bg(rgba(palette::ACCENT_CYAN_HOVER))
                                                .text_xs()
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .text_color(rgb(active.doc.accent))
                                                .child(active.doc.badge),
                                        )
                                        .child(
                                            div()
                                                .text_xs()
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .text_color(rgb(trigger_color))
                                                .child(trigger_label),
                                        ),
                                )
                                .child(
                                    div()
                                        .id(btn_id)
                                        .px_2()
                                        .py_0p5()
                                        .rounded_sm()
                                        .bg(rgb(palette::BG_BUTTON))
                                        .border_1()
                                        .border_color(rgb(palette::BORDER_BUTTON))
                                        .text_xs()
                                        .text_color(rgb(if is_muted {
                                            palette::ACCENT_CYAN
                                        } else {
                                            palette::TEXT_MUTED
                                        }))
                                        .cursor_pointer()
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            if !this.muted_docs.remove(title_key) {
                                                this.muted_docs.insert(title_key);
                                            }
                                            cx.notify();
                                        }))
                                        .child(if is_muted { "Show on type" } else { "Got it" }),
                                ),
                        )
                        .child(
                            div()
                                .text_sm()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(rgb(palette::TEXT_TYPED))
                                .child(active.doc.title),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(rgb(palette::TEXT_MUTED))
                                .child(active.doc.summary),
                        ),
                )
                .with_priority(priority),
            )
    }
}

impl Render for GhostProtoApp {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if !self.focused_once {
            self.focused_once = true;
            window.focus(&self.focus_handle, cx);
        }

        let season = self.current_season();
        let ep = self.current_episode();
        let (typed_len, total, _errors, accuracy, done) = self.stats();
        let typing_doc = self.typing_doc();
        let inspect_doc = self.inspect_doc();

        let last_code_idx = self.current_lines.iter().rposition(|l| !l.is_static);
        let mut line_elements = Vec::new();
        let mut offset = 0usize;
        for (line_idx, line) in self.current_lines.iter().enumerate() {
            line_elements.push(self.render_line(
                line_idx,
                line,
                offset,
                typing_doc,
                inspect_doc,
                cx,
            ));
            if !line.is_static {
                let line_len: usize = line.spans.iter().map(|s| s.text.chars().count()).sum();
                offset += line_len + usize::from(Some(line_idx) != last_code_idx);
            }
        }

        div()
            .id("ghost-proto-root")
            .relative()
            .track_focus(&self.focus_handle)
            .on_key_down(cx.listener(Self::handle_key_down))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    let mut changed = false;
                    if this.pinned_doc.take().is_some() {
                        changed = true;
                    }
                    if this.selector_open {
                        this.selector_open = false;
                        changed = true;
                    }
                    if changed {
                        cx.notify();
                    }
                }),
            )
            .flex()
            .flex_col()
            .size_full()
            .p_6()
            .gap_4()
            .bg(rgb(palette::BG_WINDOW))
            .text_color(rgb(palette::TEXT_TYPED))
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .pb_3()
                    .border_b_1()
                    .border_color(rgb(palette::BORDER_SUBTLE))
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap_3()
                            .child(
                                div()
                                    .id("sidebar-toggle-btn")
                                    .px_2p5()
                                    .py_1()
                                    .rounded_md()
                                    .bg(rgb(palette::BG_BUTTON))
                                    .border_1()
                                    .border_color(rgb(if self.sidebar_open {
                                        palette::ACCENT_CYAN
                                    } else {
                                        palette::BORDER_BUTTON
                                    }))
                                    .text_xs()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(if self.sidebar_open {
                                        palette::ACCENT_CYAN
                                    } else {
                                        palette::TEXT_MUTED
                                    }))
                                    .cursor_pointer()
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.sidebar_open = !this.sidebar_open;
                                        window.focus(&this.focus_handle, cx);
                                        cx.notify();
                                    }))
                                    .child("Files"),
                            )
                            .child(
                                div()
                                    .relative()
                                    .child(
                                        div()
                                            .id("episode-selector-pill")
                                            .px_3()
                                            .py_1()
                                            .rounded_md()
                                            .bg(rgb(palette::BG_BUTTON))
                                            .border_1()
                                            .border_color(rgb(if self.selector_open {
                                                palette::ACCENT_CYAN
                                            } else {
                                                palette::BORDER_BUTTON
                                            }))
                                            .text_xs()
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(rgb(palette::ACCENT_CYAN))
                                            .cursor_pointer()
                                            .on_mouse_down(
                                                MouseButton::Left,
                                                cx.listener(|_, _, _, cx| {
                                                    cx.stop_propagation();
                                                }),
                                            )
                                            .on_click(cx.listener(|this, _, window, cx| {
                                                this.selector_open = !this.selector_open;
                                                if this.selector_open {
                                                    this.expanded_season =
                                                        Some(this.selected_season);
                                                }
                                                window.focus(&this.focus_handle, cx);
                                                cx.notify();
                                            }))
                                            .child(format!(
                                                "S{} · E{} — {} ▾",
                                                season.number, ep.number, ep.title
                                            )),
                                    )
                                    .when(self.selector_open, |el| {
                                        el.child(self.render_selector_dropdown(cx))
                                    }),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(rgb(palette::TEXT_MUTED))
                                    .child(ep.subtitle),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(rgb(palette::TEXT_DIM))
                                    .child(format!("{typed_len}/{total} chars · {accuracy}% acc")),
                            )
                            .when(done, |el| {
                                el.child(
                                    div()
                                        .px_2()
                                        .py_0p5()
                                        .rounded_sm()
                                        .bg(rgba(palette::ACCENT_EMERALD_SOFT))
                                        .text_xs()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(rgb(palette::ACCENT_EMERALD))
                                        .child("COMPLETE"),
                                )
                            }),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap_2()
                            .child(
                                div()
                                    .id("story-toggle-btn")
                                    .px_2p5()
                                    .py_1()
                                    .rounded_md()
                                    .bg(rgb(palette::BG_BUTTON))
                                    .border_1()
                                    .border_color(rgb(if self.story_open {
                                        palette::ACCENT_PURPLE
                                    } else {
                                        palette::BORDER_BUTTON
                                    }))
                                    .text_xs()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(if self.story_open {
                                        palette::ACCENT_PURPLE
                                    } else {
                                        palette::TEXT_MUTED
                                    }))
                                    .cursor_pointer()
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.story_open = !this.story_open;
                                        window.focus(&this.focus_handle, cx);
                                        cx.notify();
                                    }))
                                    .child("Story"),
                            )
                            .child(
                                div()
                                    .id("run-btn")
                                    .px_3()
                                    .py_1()
                                    .rounded_md()
                                    .bg(rgba(palette::ACCENT_EMERALD_SOFT))
                                    .border_1()
                                    .border_color(rgb(palette::ACCENT_EMERALD))
                                    .text_xs()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(palette::ACCENT_EMERALD))
                                    .cursor_pointer()
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.trigger_run(window, cx);
                                    }))
                                    .child("Run"),
                            )
                            .child(
                                div()
                                    .id("reset-btn")
                                    .px_3()
                                    .py_1()
                                    .rounded_md()
                                    .bg(rgb(palette::BG_BUTTON))
                                    .border_1()
                                    .border_color(rgb(palette::BORDER_BUTTON))
                                    .text_xs()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(palette::TEXT_TYPED))
                                    .cursor_pointer()
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.reset(cx);
                                        window.focus(&this.focus_handle, cx);
                                    }))
                                    .child("Reset (Esc)"),
                            ),
                    ),
            )
            .when_some(self.run_notice.clone(), |el, notice| {
                el.child(
                    div()
                        .px_3()
                        .py_2()
                        .rounded_lg()
                        .bg(rgba(palette::ACCENT_CYAN_HOVER))
                        .border_1()
                        .border_color(rgb(palette::ACCENT_AMBER))
                        .text_xs()
                        .text_color(rgb(palette::ACCENT_AMBER))
                        .child(notice),
                )
            })
            .child(
                div()
                    .flex()
                    .flex_row()
                    .flex_1()
                    .min_h_0()
                    .gap_4()
                    .when(self.sidebar_open, |el| el.child(self.render_sidebar()))
                    .child(
                        div()
                            .id("code-card")
                            .flex_1()
                            .h_full()
                            .min_h_0()
                            .p_5()
                            .rounded_xl()
                            .bg(rgb(palette::BG_CARD))
                            .border_1()
                            .border_color(rgb(palette::BORDER_SUBTLE))
                            .font_family("JetBrainsMono Nerd Font")
                            .flex()
                            .flex_col()
                            .overflow_y_scroll()
                            .child(
                                div()
                                    .pb_2p5()
                                    .mb_2p5()
                                    .border_b_1()
                                    .border_color(rgb(palette::BORDER_SUBTLE))
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .justify_between()
                                    .child(
                                        div()
                                            .text_xs()
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(rgb(palette::ACCENT_CYAN))
                                            .child(format!("wild-atlas/{}", ep.active_file)),
                                    )
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(rgb(palette::TEXT_DIM))
                                            .child("EDITING"),
                                    ),
                            )
                            .children(line_elements),
                    )
                    .when(self.story_open, |el| {
                        el.child(self.render_story_sidebar(ep))
                    }),
            )
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .text_xs()
                    .text_color(rgb(palette::TEXT_FOOTER))
                    .child("Type to flow · Enter skips indent · Tab skips literals · Hover tokens for docs")
                    .child("Backspace: undo · Ctrl+W: word · Esc: reset"),
            )
            .when(self.preview_open, |el| {
                el.child(self.render_preview_overlay(cx))
            })
    }
}

fn main() {
    application().run(|cx: &mut App| {
        let bounds = Bounds::centered(None, size(px(1360.0), px(720.0)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |_, cx| cx.new(GhostProtoApp::new),
        )
        .unwrap();
        cx.activate(true);
    });
}
