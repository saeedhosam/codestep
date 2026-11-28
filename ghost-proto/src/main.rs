mod curriculum;
mod glossary;
mod preview;
mod storage;

use curriculum::*;
use gpui::{
    App, Bounds, Context, Entity, FocusHandle, FontWeight, KeyDownEvent, MouseButton, ScrollHandle,
    SharedString, Window, WindowBounds, WindowOptions, deferred, div, point, prelude::*, px, rgb,
    rgba, size,
};
use gpui_platform::application;
use preview::PreviewView;
use std::collections::{HashMap, HashSet};
use std::process::Command;
use storage::{SavedProgress, load_progress, save_progress};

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
    lore_open: bool,
    preview_view: Entity<PreviewView>,
    preview_open: bool,
    terminal_open: bool,
    terminal_running: bool,
    terminal_status: SharedString,
    terminal_output: SharedString,
    run_notice: Option<SharedString>,
    current_lines: Vec<LineSpec>,
    target_chars: Vec<char>,
    skip_mask: Vec<bool>,
    typed: Vec<char>,
    typed_by_ep: HashMap<&'static str, Vec<char>>,
    ep_target_lens: HashMap<&'static str, usize>,
    hovered_doc: Option<(usize, usize, TokenDoc)>,
    pinned_doc: Option<(usize, usize, TokenDoc)>,
    muted_docs: HashSet<String>,
    collapsed_dirs: HashSet<&'static str>,
    code_font_px: f32,
    code_scroll: ScrollHandle,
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
        let saved = load_progress();
        let mut ep_target_lens = HashMap::new();
        let mut typed_by_ep: HashMap<&'static str, Vec<char>> = HashMap::new();
        for season in SEASONS {
            for ep in season.episodes {
                let parsed = parse_episode_source(ep.source);
                let (chars, _) = Self::build_targets(&parsed);
                let max_len = chars.len();
                ep_target_lens.insert(ep.id, max_len);
                if let Some(saved_str) = saved.typed_by_ep.get(ep.id) {
                    let restored: Vec<char> = saved_str.chars().take(max_len).collect();
                    if !restored.is_empty() {
                        typed_by_ep.insert(ep.id, restored);
                    }
                }
            }
        }

        let selected_season = saved.selected_season.min(SEASONS.len().saturating_sub(1));
        let selected_episode = saved
            .selected_episode
            .min(SEASONS[selected_season].episodes.len().saturating_sub(1));
        let active_ep = &SEASONS[selected_season].episodes[selected_episode];
        let current_lines = parse_episode_source(active_ep.source);
        let (target_chars, skip_mask) = Self::build_targets(&current_lines);
        let typed = typed_by_ep.get(active_ep.id).cloned().unwrap_or_default();
        let code_font_px = if saved.code_font_px >= 10.0 && saved.code_font_px <= 32.0 {
            saved.code_font_px
        } else {
            14.0
        };
        let muted_docs: HashSet<String> = saved.muted_docs.into_iter().collect();
        let preview_view = cx.new(|_| PreviewView::new());

        Self {
            focus_handle: cx.focus_handle(),
            focused_once: false,
            selected_season,
            selected_episode,
            selector_open: false,
            expanded_season: Some(selected_season),
            sidebar_open: true,
            lore_open: true,
            preview_view,
            preview_open: false,
            terminal_open: false,
            terminal_running: false,
            terminal_status: "IDLE".into(),
            terminal_output: "Press ⌃ ↵ (Run) to execute cargo and launch WildAtlas.".into(),
            run_notice: None,
            current_lines,
            target_chars,
            skip_mask,
            typed,
            typed_by_ep,
            ep_target_lens,
            hovered_doc: None,
            pinned_doc: None,
            muted_docs,
            collapsed_dirs: HashSet::new(),
            code_font_px,
            code_scroll: ScrollHandle::new(),
            last_trigger: TriggerSource::Typing,
        }
    }

    fn persist_progress(&self) {
        let mut typed_map: HashMap<String, String> = self
            .typed_by_ep
            .iter()
            .filter(|(_, chars)| !chars.is_empty())
            .map(|(&id, chars)| (id.to_string(), chars.iter().collect()))
            .collect();
        let active_id = self.current_episode().id;
        if self.typed.is_empty() {
            typed_map.remove(active_id);
        } else {
            typed_map.insert(active_id.to_string(), self.typed.iter().collect());
        }

        let mut muted: Vec<String> = self.muted_docs.iter().cloned().collect();
        muted.sort();

        save_progress(&SavedProgress {
            selected_season: self.selected_season,
            selected_episode: self.selected_episode,
            code_font_px: self.code_font_px,
            typed_by_ep: typed_map,
            muted_docs: muted,
        });
    }

    fn cursor_line_idx(&self) -> Option<usize> {
        let cursor_pos = self.typed.len();
        let last_code_idx = self.current_lines.iter().rposition(|l| !l.is_static);
        let mut offset = 0usize;

        for (line_idx, line) in self.current_lines.iter().enumerate() {
            if line.is_static {
                continue;
            }
            let line_len: usize = line.spans.iter().map(|s| s.text.chars().count()).sum();
            let line_end = offset + line_len;
            if cursor_pos <= line_end {
                return Some(line_idx);
            }
            offset = line_end + usize::from(Some(line_idx) != last_code_idx);
        }
        last_code_idx
    }

    /// Neovim-style `scrolloff = 5`: keep at least 5 lines of breathing room
    /// above and below the active typing line inside the scrollable code viewport.
    fn sync_scrolloff(&self) {
        const SCROLLOFF_LINES: f32 = 5.0;
        let Some(line_idx) = self.cursor_line_idx() else {
            return;
        };
        let viewport = self.code_scroll.bounds();
        let view_h = f32::from(viewport.size.height);
        if view_h <= 1.0 {
            return;
        }
        let Some(line_bounds) = self.code_scroll.bounds_for_item(line_idx) else {
            return;
        };

        let line_h = f32::from(line_bounds.size.height).max(self.code_font_px * 1.85);
        let margin = (line_h * SCROLLOFF_LINES).min((view_h - line_h).max(0.0) * 0.5);
        let cur_y = f32::from(self.code_scroll.offset().y);
        let vp_top = f32::from(viewport.top());
        let vis_top = f32::from(line_bounds.top()) + cur_y - vp_top;
        let vis_bottom = f32::from(line_bounds.bottom()) + cur_y - vp_top;

        let new_y = if vis_bottom > view_h - margin {
            let delta = vis_bottom - (view_h - margin);
            Some((cur_y - delta).min(0.0))
        } else if vis_top < margin {
            let delta = margin - vis_top;
            Some((cur_y + delta).min(0.0))
        } else {
            None
        };

        if let Some(y) = new_y {
            self.code_scroll.set_offset(point(px(0.0), px(y)));
        }
    }

    fn zoom_in(&mut self, cx: &mut Context<Self>) {
        self.code_font_px = (self.code_font_px + 2.0).min(32.0);
        self.persist_progress();
        cx.notify();
    }

    fn zoom_out(&mut self, cx: &mut Context<Self>) {
        self.code_font_px = (self.code_font_px - 2.0).max(10.0);
        self.persist_progress();
        cx.notify();
    }

    fn zoom_reset(&mut self, cx: &mut Context<Self>) {
        self.code_font_px = 14.0;
        self.persist_progress();
        cx.notify();
    }

    fn current_season(&self) -> &'static SeasonSpec {
        &SEASONS[self.selected_season]
    }

    fn current_episode(&self) -> &'static EpisodeSpec {
        &self.current_season().episodes[self.selected_episode]
    }

    fn next_episode_target(&self) -> Option<(usize, usize, &'static str)> {
        let cur_season = self.current_season();
        if self.selected_episode + 1 < cur_season.episodes.len() {
            Some((self.selected_season, self.selected_episode + 1, "Next Episode"))
        } else if self.selected_season + 1 < SEASONS.len() {
            Some((self.selected_season + 1, 0, "Next Season"))
        } else {
            None
        }
    }

    fn prev_episode_target(&self) -> Option<(usize, usize)> {
        if self.selected_episode > 0 {
            Some((self.selected_season, self.selected_episode - 1))
        } else if self.selected_season > 0 {
            let prev_season = self.selected_season - 1;
            let last_ep = SEASONS[prev_season].episodes.len().saturating_sub(1);
            Some((prev_season, last_ep))
        } else {
            None
        }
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
        self.code_scroll.set_offset(point(px(0.0), px(0.0)));
        self.last_trigger = TriggerSource::Typing;
        self.persist_progress();
        window.focus(&self.focus_handle, cx);
        cx.notify();
    }

    fn trigger_run(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.terminal_running {
            self.terminal_open = true;
            cx.notify();
            return;
        }

        let ep = self.current_episode();
        let (_, _, errors, _, done) = self.stats();
        let season_idx = self.selected_season;
        let ep_idx = self.selected_episode;
        let ep_id = ep.id;
        let ep_title = ep.title;
        let ep_subtitle = ep.subtitle;

        self.terminal_open = true;
        self.terminal_running = true;
        self.terminal_status = "RUNNING".into();
        self.selector_open = false;
        self.run_notice = None;

        let status_note = if done && errors == 0 {
            format!("$ cargo run --bin {}  # wild-atlas/{}\n", ep.id, ep.active_file)
        } else {
            format!(
                "$ cargo run --bin {}  # wild-atlas/{} (preview mode: {} typo(s))\n",
                ep.id, ep.active_file, errors
            )
        };
        self.terminal_output = format!("{status_note}   Compiling wild-atlas...").into();
        window.focus(&self.focus_handle, cx);
        cx.notify();

        cx.spawn(async move |this, cx| {
            let result = cx
                .background_spawn(async move {
                    match Command::new("cargo")
                        .args(["check", "-p", "ghost-proto"])
                        .output()
                    {
                        Ok(out) => {
                            let stdout = String::from_utf8_lossy(&out.stdout);
                            let stderr = String::from_utf8_lossy(&out.stderr);
                            let ok = out.status.success();
                            let code = out.status.code().unwrap_or(-1);
                            let mut log = format!("{status_note}{stdout}{stderr}");
                            if ok {
                                log.push_str(&format!(
                                    "     Running `target/debug/wild-atlas` ({ep_title})\n"
                                ));
                            } else {
                                log.push_str(&format!("cargo exited with code {code}\n"));
                            }
                            (ok, log)
                        }
                        Err(err) => (false, format!("{status_note}failed to spawn cargo: {err}\n")),
                    }
                })
                .await;

            let _ = this.update(cx, |view, cx| {
                view.terminal_running = false;
                view.terminal_output = result.1.into();
                if result.0 {
                    view.terminal_status = "EXIT 0".into();
                    view.preview_view.update(cx, |v, cx| {
                        v.set_episode(season_idx, ep_idx, ep_id, ep_title, ep_subtitle, cx)
                    });
                    view.preview_open = true;
                } else {
                    view.terminal_status = "FAILED".into();
                }
                cx.notify();
            });
        })
        .detach();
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
        self.code_scroll.set_offset(point(px(0.0), px(0.0)));
        self.persist_progress();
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
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let mods = &event.keystroke.modifiers;
        if (mods.control || mods.platform) && !mods.alt {
            match event.keystroke.key.as_str() {
                "enter" => {
                    self.trigger_run(window, cx);
                    return;
                }
                "`" | "~" => {
                    self.terminal_open = !self.terminal_open;
                    cx.notify();
                    return;
                }
                "," => {
                    if let Some((s, e)) = self.prev_episode_target() {
                        self.select_episode(s, e, window, cx);
                    }
                    return;
                }
                "." => {
                    if let Some((s, e, _)) = self.next_episode_target() {
                        self.select_episode(s, e, window, cx);
                    }
                    return;
                }
                "+" | "=" => {
                    self.zoom_in(cx);
                    return;
                }
                "-" | "_" => {
                    self.zoom_out(cx);
                    return;
                }
                "0" => {
                    self.zoom_reset(cx);
                    return;
                }
                _ => {}
            }
        }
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
            self.sync_scrolloff();
            self.persist_progress();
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
                self.sync_scrolloff();
                self.persist_progress();
                cx.notify();
                return;
            }
            "tab" => {
                self.advance_auto_tokens();
                self.pinned_doc = None;
                self.run_notice = None;
                self.last_trigger = TriggerSource::Typing;
                self.sync_scrolloff();
                self.persist_progress();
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
                    self.sync_scrolloff();
                    self.persist_progress();
                    cx.notify();
                } else if pos < self.target_chars.len() {
                    self.typed.push('\n');
                    self.pinned_doc = None;
                    self.run_notice = None;
                    self.last_trigger = TriggerSource::Typing;
                    self.sync_scrolloff();
                    self.persist_progress();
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
            self.sync_scrolloff();
            self.persist_progress();
            cx.notify();
        } else if event.keystroke.key.as_str() == "space"
            && self.typed.len() < self.target_chars.len()
        {
            self.typed.push(' ');
            self.pinned_doc = None;
            self.run_notice = None;
            self.last_trigger = TriggerSource::Typing;
            self.sync_scrolloff();
            self.persist_progress();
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

    fn render_sidebar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let ep = self.current_episode();
        let root_open = !self.collapsed_dirs.contains("wild-atlas");
        let src_open = !self.collapsed_dirs.contains("src");
        let tests_open = !self.collapsed_dirs.contains("tests");

        let src_files: Vec<&'static str> = ep
            .project_files
            .iter()
            .copied()
            .filter(|f| f.starts_with("src/"))
            .collect();
        let test_files: Vec<&'static str> = ep
            .project_files
            .iter()
            .copied()
            .filter(|f| f.starts_with("tests/"))
            .collect();
        let root_files: Vec<&'static str> = ep
            .project_files
            .iter()
            .copied()
            .filter(|f| !f.contains('/'))
            .collect();

        let file_count = ep.project_files.len();

        div()
            .id("project-sidebar")
            .w(px(244.0))
            .h_full()
            .p_3()
            .rounded_xl()
            .bg(rgb(palette::BG_CARD))
            .border_1()
            .border_color(rgb(palette::BORDER_SUBTLE))
            .flex()
            .flex_col()
            .gap_2()
            .overflow_y_scroll()
            // Zed-style panel header
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .px_1()
                    .pb_2()
                    .border_b_1()
                    .border_color(rgb(palette::BORDER_SUBTLE))
                    .child(
                        div()
                            .text_xs()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(palette::TEXT_MUTED))
                            .child("PROJECT"),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(rgb(palette::TEXT_DIM))
                            .child(format!("{file_count} files")),
                    ),
            )
            // Tree root: wild-atlas
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_0p5()
                    .child(self.render_tree_dir_row("wild-atlas", "wild-atlas", root_open, true, cx))
                    .when(root_open, |el| {
                        el.child(
                            div()
                                .ml_2p5()
                                .pl_2()
                                .border_l_1()
                                .border_color(rgb(palette::BORDER_SUBTLE))
                                .flex()
                                .flex_col()
                                .gap_0p5()
                                // src/ directory
                                .when(!src_files.is_empty(), |el| {
                                    el.child(self.render_tree_dir_row("src", "src", src_open, false, cx))
                                        .when(src_open, |el| {
                                            el.child(
                                                div()
                                                    .ml_2p5()
                                                    .pl_2()
                                                    .border_l_1()
                                                    .border_color(rgb(palette::BORDER_SUBTLE))
                                                    .flex()
                                                    .flex_col()
                                                    .gap_0p5()
                                                    .children(src_files.iter().map(|&file| {
                                                        let name =
                                                            file.strip_prefix("src/").unwrap_or(file);
                                                        Self::render_tree_file_row(
                                                            file,
                                                            name,
                                                            ep.active_file == file,
                                                        )
                                                    })),
                                            )
                                        })
                                })
                                // tests/ directory (when present)
                                .when(!test_files.is_empty(), |el| {
                                    el.child(self.render_tree_dir_row(
                                        "tests",
                                        "tests",
                                        tests_open,
                                        false,
                                        cx,
                                    ))
                                    .when(tests_open, |el| {
                                        el.child(
                                            div()
                                                .ml_2p5()
                                                .pl_2()
                                                .border_l_1()
                                                .border_color(rgb(palette::BORDER_SUBTLE))
                                                .flex()
                                                .flex_col()
                                                .gap_0p5()
                                                .children(test_files.iter().map(|&file| {
                                                    let name =
                                                        file.strip_prefix("tests/").unwrap_or(file);
                                                    Self::render_tree_file_row(
                                                        file,
                                                        name,
                                                        ep.active_file == file,
                                                    )
                                                })),
                                        )
                                    })
                                })
                                // Root-level files (e.g. Cargo.toml)
                                .children(root_files.iter().map(|&file| {
                                    Self::render_tree_file_row(file, file, ep.active_file == file)
                                })),
                        )
                    }),
            )
    }

    fn render_tree_dir_row(
        &self,
        dir_key: &'static str,
        label: &'static str,
        is_open: bool,
        is_root: bool,
        cx: &mut Context<Self>,
    ) -> gpui::AnyElement {
        let id: SharedString = format!("tree-dir-{dir_key}").into();
        let chevron = if is_open { "▾" } else { "▸" };
        let folder_icon = if is_open { "\u{f07c}" } else { "\u{f07b}" };

        div()
            .id(id)
            .h(px(24.0))
            .px_1p5()
            .rounded_md()
            .cursor_pointer()
            .hover(|s| s.bg(rgba(0xffffff0a)))
            .on_click(cx.listener(move |this, _, window, cx| {
                if !this.collapsed_dirs.remove(dir_key) {
                    this.collapsed_dirs.insert(dir_key);
                }
                window.focus(&this.focus_handle, cx);
                cx.notify();
            }))
            .flex()
            .flex_row()
            .items_center()
            .gap_1p5()
            .child(
                div()
                    .w(px(12.0))
                    .flex_shrink_0()
                    .text_xs()
                    .text_color(rgb(palette::TEXT_DIM))
                    .child(chevron),
            )
            .child(
                div()
                    .w(px(16.0))
                    .flex_shrink_0()
                    .font_family("JetBrainsMono Nerd Font")
                    .text_xs()
                    .text_color(rgb(if is_root {
                        palette::ACCENT_CYAN
                    } else {
                        palette::ACCENT_SKY
                    }))
                    .child(folder_icon),
            )
            .child(
                div()
                    .text_xs()
                    .font_weight(if is_root {
                        FontWeight::SEMIBOLD
                    } else {
                        FontWeight::MEDIUM
                    })
                    .text_color(rgb(if is_root {
                        palette::TEXT_TYPED
                    } else {
                        palette::TEXT_MUTED
                    }))
                    .child(label),
            )
            .into_any_element()
    }

    fn render_tree_file_row(
        full_path: &'static str,
        label: &'static str,
        is_active: bool,
    ) -> gpui::AnyElement {
        let row_id: SharedString = format!("tree-file-{full_path}").into();
        let (icon_glyph, icon_color) = if label.ends_with(".rs") {
            ("\u{e7a8}", 0xf97316u32)
        } else if label.ends_with(".toml") {
            ("\u{e615}", palette::ACCENT_AMBER)
        } else {
            ("\u{f15b}", palette::TEXT_DIM)
        };

        div()
            .id(row_id)
            .h(px(26.0))
            .px_2()
            .rounded_md()
            .border_l_2()
            .border_color(if is_active {
                rgb(palette::ACCENT_CYAN)
            } else {
                rgba(0x00000000)
            })
            .bg(if is_active {
                rgba(palette::ACCENT_CYAN_HOVER)
            } else {
                rgba(0x00000000)
            })
            .hover(|s| {
                if is_active {
                    s
                } else {
                    s.bg(rgba(0xffffff08))
                }
            })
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
                    .child(
                        div()
                            .w(px(16.0))
                            .flex_shrink_0()
                            .whitespace_nowrap()
                            .font_family("JetBrainsMono Nerd Font")
                            .text_sm()
                            .text_color(rgb(icon_color))
                            .child(icon_glyph),
                    )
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
                    ),
            )
            .when(is_active, |el| {
                el.child(
                    div()
                        .w(px(6.0))
                        .h(px(6.0))
                        .rounded_full()
                        .bg(rgb(palette::ACCENT_CYAN)),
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

    fn render_terminal_drawer(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let status_color = match self.terminal_status.as_ref() {
            "RUNNING" => palette::ACCENT_AMBER,
            "EXIT 0" => palette::ACCENT_EMERALD,
            "FAILED" => palette::TEXT_ERROR,
            _ => palette::TEXT_DIM,
        };

        div()
            .id("terminal-drawer")
            .h(px(176.0))
            .w_full()
            .rounded_xl()
            .bg(rgb(0x090b0f))
            .border_1()
            .border_color(rgb(palette::BORDER_SUBTLE))
            .flex()
            .flex_col()
            .child(
                div()
                    .px_3()
                    .py_1p5()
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
                            .gap_2()
                            .child(
                                div()
                                    .text_xs()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(palette::TEXT_MUTED))
                                    .child("TERMINAL // cargo run"),
                            )
                            .child(
                                div()
                                    .px_1p5()
                                    .py_0p5()
                                    .rounded_sm()
                                    .bg(rgb(palette::BG_BUTTON))
                                    .text_size(px(10.0))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(status_color))
                                    .child(self.terminal_status.clone()),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap_2()
                            .child(
                                div()
                                    .id("term-preview-btn")
                                    .px_2()
                                    .py_0p5()
                                    .rounded_sm()
                                    .bg(rgb(palette::BG_BUTTON))
                                    .border_1()
                                    .border_color(rgb(palette::BORDER_BUTTON))
                                    .text_xs()
                                    .text_color(rgb(palette::ACCENT_CYAN))
                                    .cursor_pointer()
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        let ep = this.current_episode();
                                        let season_idx = this.selected_season;
                                        let ep_idx = this.selected_episode;
                                        this.preview_view.update(cx, |v, cx| {
                                            v.set_episode(
                                                season_idx,
                                                ep_idx,
                                                ep.id,
                                                ep.title,
                                                ep.subtitle,
                                                cx,
                                            )
                                        });
                                        this.preview_open = true;
                                        window.focus(&this.focus_handle, cx);
                                        cx.notify();
                                    }))
                                    .child("Show App"),
                            )
                            .child(
                                div()
                                    .id("term-clear-btn")
                                    .px_2()
                                    .py_0p5()
                                    .rounded_sm()
                                    .bg(rgb(palette::BG_BUTTON))
                                    .border_1()
                                    .border_color(rgb(palette::BORDER_BUTTON))
                                    .text_xs()
                                    .text_color(rgb(palette::TEXT_MUTED))
                                    .cursor_pointer()
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.terminal_output = "".into();
                                        this.terminal_status = "IDLE".into();
                                        window.focus(&this.focus_handle, cx);
                                        cx.notify();
                                    }))
                                    .child("Clear"),
                            )
                            .child(
                                div()
                                    .id("term-close-btn")
                                    .px_1p5()
                                    .py_0p5()
                                    .rounded_sm()
                                    .bg(rgb(palette::BG_BUTTON))
                                    .border_1()
                                    .border_color(rgb(palette::BORDER_BUTTON))
                                    .text_xs()
                                    .text_color(rgb(palette::TEXT_MUTED))
                                    .cursor_pointer()
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.terminal_open = false;
                                        window.focus(&this.focus_handle, cx);
                                        cx.notify();
                                    }))
                                    .child("×"),
                            ),
                    ),
            )
            .child(
                div()
                    .id("terminal-scroll")
                    .flex_1()
                    .min_h_0()
                    .p_3()
                    .overflow_y_scroll()
                    .font_family("JetBrainsMono Nerd Font")
                    .text_xs()
                    .text_color(rgb(palette::TEXT_MUTED))
                    .child(self.terminal_output.clone()),
            )
    }

    fn render_lore_sidebar(&self, ep: &'static EpisodeSpec) -> impl IntoElement {
        div()
            .id("lore-sidebar")
            .w(px(280.0))
            .h_full()
            .p_4()
            .rounded_xl()
            .bg(rgb(palette::BG_CARD))
            .border_1()
            .border_color(rgb(palette::BORDER_SUBTLE))
            .flex()
            .flex_col()
            .gap_3()
            .overflow_y_scroll()
            .child(
                div()
                    .text_xs()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(rgb(palette::ACCENT_CYAN))
                    .child("LORE"),
            )
            .child(
                div()
                    .text_xs()
                    .text_color(rgb(palette::TEXT_MUTED))
                    .child(ep.lore),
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

        let line_height = (self.code_font_px * 1.85).max(20.0);
        let line_num_px = (self.code_font_px - 2.0).max(10.0);

        div()
            .flex()
            .flex_row()
            .items_start()
            .min_h(px(line_height))
            .gap_3()
            .child(
                div()
                    .w(px(28.0))
                    .pt_0p5()
                    .text_size(px(line_num_px))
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
                    .text_size(px(self.code_font_px))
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
                                                this.muted_docs.insert(title_key.to_string());
                                            }
                                            this.persist_progress();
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
                                    .id("lore-toggle-btn")
                                    .px_2p5()
                                    .py_1()
                                    .rounded_md()
                                    .bg(rgb(palette::BG_BUTTON))
                                    .border_1()
                                    .border_color(rgb(if self.lore_open {
                                        palette::ACCENT_PURPLE
                                    } else {
                                        palette::BORDER_BUTTON
                                    }))
                                    .text_xs()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(if self.lore_open {
                                        palette::ACCENT_PURPLE
                                    } else {
                                        palette::TEXT_MUTED
                                    }))
                                    .cursor_pointer()
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.lore_open = !this.lore_open;
                                        window.focus(&this.focus_handle, cx);
                                        cx.notify();
                                    }))
                                    .child("Lore"),
                            )
                            .when(done, |el| {
                                el.when_some(self.next_episode_target(), |el, (ns, ne, label)| {
                                    el.child(
                                        div()
                                            .id("next-ep-btn")
                                            .px_2p5()
                                            .py_1()
                                            .rounded_md()
                                            .bg(rgba(palette::ACCENT_CYAN_SOFT))
                                            .border_1()
                                            .border_color(rgb(palette::ACCENT_CYAN))
                                            .text_xs()
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(rgb(palette::ACCENT_CYAN))
                                            .cursor_pointer()
                                            .flex()
                                            .flex_row()
                                            .items_center()
                                            .gap_1p5()
                                            .on_click(cx.listener(move |this, _, window, cx| {
                                                this.select_episode(ns, ne, window, cx);
                                            }))
                                            .child(label)
                                            .child(render_shortcut(
                                                &["⌃", "."],
                                                palette::ACCENT_CYAN,
                                            )),
                                    )
                                })
                            })
                            .child(
                                div()
                                    .id("run-btn")
                                    .px_2p5()
                                    .py_1()
                                    .rounded_md()
                                    .bg(rgba(palette::ACCENT_EMERALD_SOFT))
                                    .border_1()
                                    .border_color(rgb(palette::ACCENT_EMERALD))
                                    .text_xs()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(palette::ACCENT_EMERALD))
                                    .cursor_pointer()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .gap_1p5()
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.trigger_run(window, cx);
                                    }))
                                    .child("Run")
                                    .child(render_shortcut(
                                        &["⌃", "↵"],
                                        palette::ACCENT_EMERALD,
                                    )),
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
                    .when(self.sidebar_open, |el| el.child(self.render_sidebar(cx)))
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
                                            .flex()
                                            .flex_row()
                                            .items_center()
                                            .gap_2()
                                            .child(
                                                div()
                                                    .flex()
                                                    .flex_row()
                                                    .items_center()
                                                    .gap_1()
                                                    .px_1p5()
                                                    .py_0p5()
                                                    .rounded_md()
                                                    .bg(rgb(palette::BG_BUTTON))
                                                    .border_1()
                                                    .border_color(rgb(palette::BORDER_SUBTLE))
                                                    .child(
                                                        div()
                                                            .id("zoom-out-btn")
                                                            .px_1()
                                                            .text_xs()
                                                            .text_color(rgb(palette::TEXT_MUTED))
                                                            .cursor_pointer()
                                                            .hover(|s| {
                                                                s.text_color(rgb(
                                                                    palette::TEXT_TYPED,
                                                                ))
                                                            })
                                                            .on_click(cx.listener(
                                                                |this, _, window, cx| {
                                                                    this.zoom_out(cx);
                                                                    window.focus(
                                                                        &this.focus_handle,
                                                                        cx,
                                                                    );
                                                                },
                                                            ))
                                                            .child("-"),
                                                    )
                                                    .child(
                                                        div()
                                                            .id("zoom-reset-btn")
                                                            .px_1()
                                                            .text_xs()
                                                            .text_color(rgb(palette::TEXT_DIM))
                                                            .cursor_pointer()
                                                            .on_click(cx.listener(
                                                                |this, _, window, cx| {
                                                                    this.zoom_reset(cx);
                                                                    window.focus(
                                                                        &this.focus_handle,
                                                                        cx,
                                                                    );
                                                                },
                                                            ))
                                                            .child(format!(
                                                                "{}px",
                                                                self.code_font_px as u32
                                                            )),
                                                    )
                                                    .child(
                                                        div()
                                                            .id("zoom-in-btn")
                                                            .px_1()
                                                            .text_xs()
                                                            .text_color(rgb(palette::TEXT_MUTED))
                                                            .cursor_pointer()
                                                            .hover(|s| {
                                                                s.text_color(rgb(
                                                                    palette::TEXT_TYPED,
                                                                ))
                                                            })
                                                            .on_click(cx.listener(
                                                                |this, _, window, cx| {
                                                                    this.zoom_in(cx);
                                                                    window.focus(
                                                                        &this.focus_handle,
                                                                        cx,
                                                                    );
                                                                },
                                                            ))
                                                            .child("+"),
                                                    ),
                                            )
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .text_color(rgb(palette::TEXT_DIM))
                                                    .child("EDITING"),
                                            ),
                                    ),
                            )
                            .child(
                                div()
                                    .id("code-lines")
                                    .flex_1()
                                    .min_h_0()
                                    .overflow_y_scroll()
                                    .track_scroll(&self.code_scroll)
                                    .flex()
                                    .flex_col()
                                    .pb(px((self.code_font_px * 1.85) * 5.0))
                                    .children(line_elements),
                            ),
                    )
                    .when(self.lore_open, |el| {
                        el.child(self.render_lore_sidebar(ep))
                    }),
            )
            .when(self.terminal_open, |el| {
                el.child(self.render_terminal_drawer(cx))
            })
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .text_xs()
                    .text_color(rgb(palette::TEXT_FOOTER))
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap_3()
                            .child(shortcut_hint(&["⌃", ","], "Prev"))
                            .child(shortcut_hint(&["⌃", "."], "Next"))
                            .child(shortcut_hint(&["⌃", "↵"], "Run"))
                            .child(shortcut_hint(&["⌃", "~"], "Terminal"))
                            .child(shortcut_hint(&["⇥"], "Skip literal")),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap_3()
                            .child(shortcut_hint(&["⌃", "W"], "Word"))
                            .child(shortcut_hint(&["⌃", "+/-"], "Zoom"))
                            .child(shortcut_hint(&["⎋"], "Reset")),
                    ),
            )
            .when(self.preview_open, |el| {
                el.child(self.render_preview_overlay(cx))
            })
    }
}

fn render_shortcut(keys: &[&'static str], accent: u32) -> impl IntoElement {
    div()
        .flex()
        .flex_row()
        .items_center()
        .gap_0p5()
        .children(keys.iter().map(|&key| {
            div()
                .px_1p5()
                .py_0p5()
                .rounded_sm()
                .bg(rgba(0x0b0e14cc))
                .border_1()
                .border_b_2()
                .border_color(rgb(palette::BORDER_BUTTON))
                .font_family("JetBrainsMono Nerd Font")
                .text_size(px(10.0))
                .font_weight(FontWeight::MEDIUM)
                .text_color(rgb(accent))
                .whitespace_nowrap()
                .child(key)
        }))
}

fn shortcut_hint(keys: &[&'static str], label: &'static str) -> impl IntoElement {
    div()
        .flex()
        .flex_row()
        .items_center()
        .gap_1p5()
        .child(render_shortcut(keys, palette::TEXT_MUTED))
        .child(div().text_xs().text_color(rgb(palette::TEXT_FOOTER)).child(label))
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
