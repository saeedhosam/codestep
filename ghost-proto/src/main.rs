mod curriculum;
mod glossary;
mod preview;
mod sandbox;
mod shortcuts;
mod sidebar;
mod storage;
mod terminal;
mod topbar;

use curriculum::*;
use gpui::{
    App, Bounds, Context, Entity, FocusHandle, FontWeight, KeyDownEvent, MouseButton, ScrollHandle,
    SharedString, Window, WindowBounds, WindowOptions, deferred, div, point, prelude::*, px, rgb,
    rgba, size,
};
use gpui_platform::application;
use preview::PreviewView;
use shortcuts::{render_shortcut, shortcut_hint};
use std::collections::{HashMap, HashSet};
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

pub(crate) struct GhostProtoApp {
    pub(crate) focus_handle: FocusHandle,
    focused_once: bool,
    pub(crate) selected_season: usize,
    pub(crate) selected_episode: usize,
    pub(crate) selector_open: bool,
    pub(crate) expanded_season: Option<usize>,
    pub(crate) sidebar_open: bool,
    pub(crate) lore_open: bool,
    pub(crate) preview_view: Entity<PreviewView>,
    pub(crate) preview_open: bool,
    pub(crate) terminal_open: bool,
    pub(crate) terminal_running: bool,
    pub(crate) terminal_status: SharedString,
    pub(crate) terminal_output: SharedString,
    pub(crate) terminal_scroll: ScrollHandle,
    pub(crate) compiler_error_lines: HashSet<usize>,
    pub(crate) current_lines: Vec<LineSpec>,
    target_lines: Vec<String>,
    line_buffers: Vec<String>,
    cursor_line: usize,
    cursor_col: usize,
    saved_buffers_by_ep: HashMap<&'static str, Vec<String>>,
    ep_target_lens: HashMap<&'static str, usize>,
    hovered_doc: Option<(usize, usize, TokenDoc)>,
    pinned_doc: Option<(usize, usize, TokenDoc)>,
    muted_docs: HashSet<String>,
    pub(crate) collapsed_dirs: HashSet<&'static str>,
    pub(crate) viewing_file: Option<&'static str>,
    code_font_px: f32,
    code_scroll: ScrollHandle,
    pub(crate) pending_scroll_sync: bool,
    last_trigger: TriggerSource,
}

fn char_to_byte_idx(s: &str, char_col: usize) -> usize {
    s.char_indices()
        .nth(char_col)
        .map_or(s.len(), |(byte_idx, _)| byte_idx)
}

fn line_text(line: &LineSpec) -> String {
    let mut out = String::new();
    for span in &line.spans {
        out.push_str(&span.text);
    }
    out
}

fn build_target_lines(lines: &[LineSpec]) -> Vec<String> {
    lines.iter().map(line_text).collect()
}

fn first_editable_line(lines: &[LineSpec]) -> usize {
    lines.iter().position(|l| !l.is_static).unwrap_or(0)
}

fn build_empty_buffers(lines: &[LineSpec], target_lines: &[String]) -> Vec<String> {
    lines
        .iter()
        .enumerate()
        .map(|(i, l)| {
            if l.is_static {
                target_lines[i].clone()
            } else {
                String::new()
            }
        })
        .collect()
}

fn restore_buffers(lines: &[LineSpec], target_lines: &[String], saved: &str) -> Vec<String> {
    let mut bufs = build_empty_buffers(lines, target_lines);
    let saved_lines: Vec<&str> = saved.split('\n').collect();
    let mut saved_iter = saved_lines.into_iter();
    for (i, line) in lines.iter().enumerate() {
        if !line.is_static
            && let Some(s) = saved_iter.next()
        {
            bufs[i] = s.to_string();
        }
    }
    bufs
}

fn serialize_buffers(lines: &[LineSpec], buffers: &[String]) -> String {
    let editable: Vec<&str> = lines
        .iter()
        .enumerate()
        .filter(|(_, l)| !l.is_static)
        .map(|(i, _)| buffers[i].as_str())
        .collect();
    if editable.iter().all(|s| s.is_empty()) {
        String::new()
    } else {
        editable.join("\n")
    }
}

fn count_target_chars(lines: &[LineSpec], target_lines: &[String]) -> usize {
    lines
        .iter()
        .enumerate()
        .filter(|(_, l)| !l.is_static)
        .map(|(i, _)| target_lines[i].chars().count())
        .sum()
}

fn count_matched_chars(lines: &[LineSpec], buffers: &[String], target_lines: &[String]) -> usize {
    let mut matched = 0usize;
    for (i, line) in lines.iter().enumerate() {
        if line.is_static {
            continue;
        }
        for (a, b) in buffers[i].chars().zip(target_lines[i].chars()) {
            if a == b {
                matched += 1;
            }
        }
    }
    matched
}

fn leading_spaces(s: &str) -> String {
    s.chars().take_while(|&c| c == ' ').collect()
}

impl GhostProtoApp {
    fn new(cx: &mut Context<Self>) -> Self {
        let saved = load_progress();
        let mut ep_target_lens = HashMap::new();
        let mut saved_buffers_by_ep: HashMap<&'static str, Vec<String>> = HashMap::new();

        for season in SEASONS {
            for ep in season.episodes {
                let parsed = parse_episode_source(ep.source);
                let targets = build_target_lines(&parsed);
                let max_len = count_target_chars(&parsed, &targets);
                ep_target_lens.insert(ep.id, max_len);
                if let Some(saved_str) = saved.typed_by_ep.get(ep.id)
                    && !saved_str.is_empty()
                {
                    saved_buffers_by_ep.insert(ep.id, restore_buffers(&parsed, &targets, saved_str));
                }
            }
        }

        let selected_season = saved.selected_season.min(SEASONS.len().saturating_sub(1));
        let selected_episode = saved
            .selected_episode
            .min(SEASONS[selected_season].episodes.len().saturating_sub(1));
        let active_ep = &SEASONS[selected_season].episodes[selected_episode];
        let current_lines = parse_episode_source(active_ep.source);
        let target_lines = build_target_lines(&current_lines);
        let line_buffers = saved_buffers_by_ep
            .get(active_ep.id)
            .cloned()
            .unwrap_or_else(|| build_empty_buffers(&current_lines, &target_lines));

        let (cursor_line, cursor_col) = Self::initial_cursor(&current_lines, &line_buffers);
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
            terminal_output: "Press ⌃ ↵ (Run) to compile your code with cargo.".into(),
            terminal_scroll: ScrollHandle::new(),
            compiler_error_lines: HashSet::new(),
            current_lines,
            target_lines,
            line_buffers,
            cursor_line,
            cursor_col,
            saved_buffers_by_ep,
            ep_target_lens,
            hovered_doc: None,
            pinned_doc: None,
            muted_docs,
            collapsed_dirs: HashSet::new(),
            viewing_file: None,
            code_font_px,
            code_scroll: ScrollHandle::new(),
            pending_scroll_sync: true,
            last_trigger: TriggerSource::Typing,
        }
    }

    fn initial_cursor(lines: &[LineSpec], buffers: &[String]) -> (usize, usize) {
        let mut last_non_empty = None;
        for (i, line) in lines.iter().enumerate() {
            if !line.is_static && !buffers[i].is_empty() {
                last_non_empty = Some(i);
            }
        }
        let ln = last_non_empty.unwrap_or_else(|| first_editable_line(lines));
        let col = buffers.get(ln).map_or(0, |s| s.chars().count());
        (ln, col)
    }

    fn persist_progress(&self) {
        let mut typed_map: HashMap<String, String> = HashMap::new();
        for season in SEASONS {
            for ep in season.episodes {
                if ep.id == self.current_episode().id {
                    let s = serialize_buffers(&self.current_lines, &self.line_buffers);
                    if !s.is_empty() {
                        typed_map.insert(ep.id.to_string(), s);
                    }
                } else if let Some(bufs) = self.saved_buffers_by_ep.get(ep.id) {
                    let parsed = parse_episode_source(ep.source);
                    let s = serialize_buffers(&parsed, bufs);
                    if !s.is_empty() {
                        typed_map.insert(ep.id.to_string(), s);
                    }
                }
            }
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

    /// Neovim-style `scrolloff = 5` (vertical) and `6` chars (horizontal):
    /// always keep the active cursor in view with breathing room on all sides.
    /// Returns `true` if the scroll offset changed.
    fn sync_scrolloff(&self) -> bool {
        if self.viewing_file.is_some() {
            return false;
        }
        const SCROLLOFF_LINES: f32 = 5.0;
        const SCROLLOFF_COLS: f32 = 6.0;
        let line_idx = self.cursor_line;
        let viewport = self.code_scroll.bounds();
        let viewport_h = f32::from(viewport.size.height);
        let viewport_w = f32::from(viewport.size.width);
        if viewport_h <= 0.0 || viewport_w <= 0.0 {
            return false;
        }

        let line_h = (self.code_font_px * 1.85).max(20.0);
        let cur_offset = self.code_scroll.offset();
        let cur_scroll_y = -f32::from(cur_offset.y);
        let cur_scroll_x = -f32::from(cur_offset.x);
        let max_offset = self.code_scroll.max_offset();
        let max_scroll_y = f32::from(max_offset.y).max(0.0);
        let max_scroll_x = f32::from(max_offset.x).max(0.0);

        let (line_top, line_bottom) = if let Some(b) = self.code_scroll.bounds_for_item(line_idx) {
            let top = f32::from(b.origin.y - viewport.origin.y) + cur_scroll_y;
            let bottom = top + f32::from(b.size.height);
            (top, bottom)
        } else {
            let top = line_idx as f32 * line_h;
            (top, top + line_h)
        };

        let margin_y = (SCROLLOFF_LINES * line_h).min(viewport_h * 0.45);
        let mut next_scroll_y = cur_scroll_y;
        if line_bottom > cur_scroll_y + viewport_h - margin_y {
            next_scroll_y = line_bottom - (viewport_h - margin_y);
        } else if line_top < cur_scroll_y + margin_y {
            next_scroll_y = line_top - margin_y;
        }
        next_scroll_y = next_scroll_y.clamp(0.0, max_scroll_y);

        // Horizontal scroll follow so zooming or long lines never hide the cursor.
        let char_w = self.code_font_px * 0.6;
        let gutter_w = 64.0;
        let cursor_x = gutter_w + self.cursor_col as f32 * char_w;
        let margin_x = (SCROLLOFF_COLS * char_w).min(viewport_w * 0.35);
        let mut next_scroll_x = cur_scroll_x;
        if cursor_x + char_w > cur_scroll_x + viewport_w - margin_x {
            next_scroll_x = cursor_x + char_w - (viewport_w - margin_x);
        } else if cursor_x < cur_scroll_x + margin_x {
            next_scroll_x = cursor_x - margin_x;
        }
        next_scroll_x = next_scroll_x.clamp(0.0, max_scroll_x);

        if (next_scroll_y - cur_scroll_y).abs() > 0.5 || (next_scroll_x - cur_scroll_x).abs() > 0.5
        {
            self.code_scroll
                .set_offset(point(px(-next_scroll_x), px(-next_scroll_y)));
            true
        } else {
            false
        }
    }

    pub(crate) fn open_project_file(
        &mut self,
        path: &'static str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if path == self.current_episode().active_file {
            self.viewing_file = None;
            self.pending_scroll_sync = true;
        } else {
            self.viewing_file = Some(path);
            self.code_scroll.set_offset(point(px(0.0), px(0.0)));
        }
        self.hovered_doc = None;
        self.pinned_doc = None;
        window.focus(&self.focus_handle, cx);
        cx.notify();
    }

    fn readonly_file_lines(&self, path: &'static str) -> Vec<LineSpec> {
        let raw_source: String = if path == "Cargo.toml" {
            r#"[package]
name = "helio-os"
version = "0.1.0"
edition = "2024"

[dependencies]
gpui = { git = "https://github.com/zed-industries/zed" }
gpui_platform = { git = "https://github.com/zed-industries/zed" }
"#
            .to_string()
        } else if path == "src/theme.rs" {
            r#"use gpui::Global;

pub struct AlertTheme {
    pub badge_bg: u32,
    pub accent: u32,
}

impl Global for AlertTheme {}
"#
            .to_string()
        } else {
            // Find the latest episode up to current that authored `path`.
            let mut found: Option<&'static EpisodeSpec> = None;
            'outer: for (s_idx, season) in SEASONS.iter().enumerate() {
                for (e_idx, ep) in season.episodes.iter().enumerate() {
                    if ep.active_file == path {
                        found = Some(ep);
                    }
                    if s_idx == self.selected_season && e_idx == self.selected_episode {
                        break 'outer;
                    }
                }
            }
            if let Some(ep) = found {
                if let Some(saved_bufs) = self.saved_buffers_by_ep.get(ep.id) {
                    let has_any_typed = saved_bufs.iter().any(|l| !l.trim().is_empty());
                    if has_any_typed {
                        saved_bufs.join("\n")
                    } else {
                        ep.source.to_string()
                    }
                } else {
                    ep.source.to_string()
                }
            } else {
                format!("// {path}\n// Part of the helio-os workspace.\n")
            }
        };

        let mut parsed = parse_episode_source(&raw_source);
        for line in &mut parsed {
            line.is_static = true;
        }
        parsed
    }

    fn request_scroll_sync(&mut self) {
        self.pending_scroll_sync = true;
        self.sync_scrolloff();
    }

    fn zoom_in(&mut self, cx: &mut Context<Self>) {
        self.code_font_px = (self.code_font_px + 2.0).min(32.0);
        self.request_scroll_sync();
        self.persist_progress();
        cx.notify();
    }

    fn zoom_out(&mut self, cx: &mut Context<Self>) {
        self.code_font_px = (self.code_font_px - 2.0).max(10.0);
        self.request_scroll_sync();
        self.persist_progress();
        cx.notify();
    }

    fn zoom_reset(&mut self, cx: &mut Context<Self>) {
        self.code_font_px = 14.0;
        self.request_scroll_sync();
        self.persist_progress();
        cx.notify();
    }

    pub(crate) fn current_season(&self) -> &'static SeasonSpec {
        &SEASONS[self.selected_season]
    }

    pub(crate) fn current_episode(&self) -> &'static EpisodeSpec {
        &self.current_season().episodes[self.selected_episode]
    }

    pub(crate) fn next_episode_target(&self) -> Option<(usize, usize, &'static str)> {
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

    pub(crate) fn ep_completion_pct(&self, ep: &EpisodeSpec) -> usize {
        let total = self.ep_target_lens.get(ep.id).copied().unwrap_or(0);
        if total == 0 {
            return 0;
        }
        let matched = if ep.id == self.current_episode().id {
            count_matched_chars(&self.current_lines, &self.line_buffers, &self.target_lines)
        } else if let Some(bufs) = self.saved_buffers_by_ep.get(ep.id) {
            let parsed = parse_episode_source(ep.source);
            let targets = build_target_lines(&parsed);
            count_matched_chars(&parsed, bufs, &targets)
        } else {
            0
        };
        ((matched.min(total) * 100) / total).min(100)
    }

    pub(crate) fn select_episode(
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
        let prev_bufs = std::mem::take(&mut self.line_buffers);
        self.saved_buffers_by_ep.insert(prev_id, prev_bufs);

        self.selected_season = season_idx;
        self.selected_episode = ep_idx;
        self.expanded_season = Some(season_idx);
        self.selector_open = false;

        self.current_lines = parse_episode_source(ep.source);
        self.target_lines = build_target_lines(&self.current_lines);
        self.line_buffers = self
            .saved_buffers_by_ep
            .get(ep.id)
            .cloned()
            .unwrap_or_else(|| build_empty_buffers(&self.current_lines, &self.target_lines));
        let (ln, col) = Self::initial_cursor(&self.current_lines, &self.line_buffers);
        self.cursor_line = ln;
        self.cursor_col = col;
        self.compiler_error_lines.clear();

        self.hovered_doc = None;
        self.pinned_doc = None;
        self.viewing_file = None;
        self.preview_open = false;
        self.code_scroll.set_offset(point(px(0.0), px(0.0)));
        self.pending_scroll_sync = true;
        self.last_trigger = TriggerSource::Typing;
        self.persist_progress();
        window.focus(&self.focus_handle, cx);
        cx.notify();
    }

    fn assemble_learner_source(&self) -> String {
        self.line_buffers.join("\n")
    }

    pub(crate) fn trigger_run(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.terminal_running {
            self.terminal_open = true;
            cx.notify();
            return;
        }

        let ep = self.current_episode();
        let season_idx = self.selected_season;
        let ep_idx = self.selected_episode;
        let ep_id = ep.id;
        let ep_title = ep.title;
        let ep_subtitle = ep.subtitle;
        let is_bin = ep.source.contains("fn main()");
        let learner_source = self.assemble_learner_source();

        self.terminal_open = true;
        self.terminal_running = true;
        self.terminal_status = "RUNNING".into();
        self.selector_open = false;
        self.preview_open = false;
        self.compiler_error_lines.clear();

        let cmd_label = if is_bin {
            "cargo run --bin helio-os"
        } else {
            "cargo check --lib"
        };
        self.terminal_output = format!("$ {cmd_label}\n   Checking helio-os v0.1.0...").into();
        self.pending_scroll_sync = true;
        self.scroll_terminal_to_bottom();
        window.focus(&self.focus_handle, cx);
        cx.notify();

        cx.spawn(async move |this, cx| {
            let result = cx
                .background_spawn(async move {
                    sandbox::run_real_cargo_check(&learner_source, is_bin, ep_title)
                })
                .await;

            let _ = this.update(cx, |view, cx| {
                view.terminal_running = false;
                view.compiler_error_lines = result
                    .error_lines
                    .iter()
                    .map(|&ln| ln.saturating_sub(1))
                    .collect();

                let (_, _, errors, _, done) = view.stats();
                if result.ok && done && errors == 0 {
                    view.terminal_status = "EXIT 0".into();
                    view.terminal_output = result.output.into();
                    view.preview_view.update(cx, |v, cx| {
                        v.set_episode(season_idx, ep_idx, ep_id, ep_title, ep_subtitle, cx)
                    });
                    view.preview_open = true;
                } else if result.ok {
                    view.terminal_status = "EXIT 0".into();
                    view.terminal_output = format!(
                        "{}note: cargo check passed — finish the remaining episode lines to launch the preview.\n",
                        result.output
                    )
                    .into();
                } else {
                    view.terminal_status = "FAILED".into();
                    view.terminal_output = result.output.into();
                }
                view.scroll_terminal_to_bottom();
                cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn move_cursor(&mut self, line_idx: usize, col: usize) {
        if line_idx >= self.current_lines.len() || self.current_lines[line_idx].is_static {
            return;
        }
        let max_col = self.line_buffers[line_idx].chars().count();
        self.cursor_line = line_idx;
        self.cursor_col = col.min(max_col);
        self.pinned_doc = None;
        self.last_trigger = TriggerSource::Typing;
        self.request_scroll_sync();
    }

    pub(crate) fn jump_to_line_col(&mut self, line_1based: usize, col_1based: usize) {
        let target_line = line_1based.saturating_sub(1);
        if target_line < self.current_lines.len() && !self.current_lines[target_line].is_static {
            self.move_cursor(target_line, col_1based.saturating_sub(1));
        }
    }

    fn prev_editable_line(&self, from: usize) -> Option<usize> {
        (0..from).rev().find(|&i| !self.current_lines[i].is_static)
    }

    fn next_editable_line(&self, from: usize) -> Option<usize> {
        ((from + 1)..self.current_lines.len()).find(|&i| !self.current_lines[i].is_static)
    }

    fn insert_char(&mut self, ch: char) {
        let line_idx = self.cursor_line;
        if self.current_lines[line_idx].is_static {
            return;
        }
        self.compiler_error_lines.remove(&line_idx);

        let byte_idx = char_to_byte_idx(&self.line_buffers[line_idx], self.cursor_col);
        self.line_buffers[line_idx].insert(byte_idx, ch);
        self.cursor_col += 1;
    }

    fn handle_backspace(&mut self) {
        let line_idx = self.cursor_line;
        if self.current_lines[line_idx].is_static {
            return;
        }
        self.compiler_error_lines.remove(&line_idx);

        if self.cursor_col > 0 {
            let start_b = char_to_byte_idx(&self.line_buffers[line_idx], self.cursor_col - 1);
            let end_b = char_to_byte_idx(&self.line_buffers[line_idx], self.cursor_col);
            self.line_buffers[line_idx].replace_range(start_b..end_b, "");
            self.cursor_col -= 1;
        } else if let Some(prev) = self.prev_editable_line(line_idx) {
            self.cursor_line = prev;
            self.cursor_col = self.line_buffers[prev].chars().count();
        }
    }

    fn handle_delete(&mut self) {
        let line_idx = self.cursor_line;
        let len = self.line_buffers[line_idx].chars().count();
        if self.cursor_col < len {
            self.compiler_error_lines.remove(&line_idx);
            let start_b = char_to_byte_idx(&self.line_buffers[line_idx], self.cursor_col);
            let end_b = char_to_byte_idx(&self.line_buffers[line_idx], self.cursor_col + 1);
            self.line_buffers[line_idx].replace_range(start_b..end_b, "");
        }
    }

    fn handle_ctrl_w(&mut self) {
        let line_idx = self.cursor_line;
        self.compiler_error_lines.remove(&line_idx);

        if self.cursor_col == 0 {
            if let Some(prev) = self.prev_editable_line(line_idx) {
                self.cursor_line = prev;
                self.cursor_col = self.line_buffers[prev].chars().count();
            }
            return;
        }

        let chars: Vec<char> = self.line_buffers[line_idx].chars().collect();
        let all_ws_before = chars[..self.cursor_col].iter().all(|c| c.is_whitespace());
        if all_ws_before {
            let end_b = char_to_byte_idx(&self.line_buffers[line_idx], self.cursor_col);
            self.line_buffers[line_idx].replace_range(0..end_b, "");
            if let Some(prev) = self.prev_editable_line(line_idx) {
                self.cursor_line = prev;
                self.cursor_col = self.line_buffers[prev].chars().count();
            } else {
                self.cursor_col = 0;
            }
            return;
        }

        let mut new_col = self.cursor_col;
        while new_col > 0 && chars[new_col - 1].is_whitespace() {
            new_col -= 1;
        }
        while new_col > 0 && !chars[new_col - 1].is_whitespace() {
            new_col -= 1;
        }
        let start_b = char_to_byte_idx(&self.line_buffers[line_idx], new_col);
        let end_b = char_to_byte_idx(&self.line_buffers[line_idx], self.cursor_col);
        self.line_buffers[line_idx].replace_range(start_b..end_b, "");
        self.cursor_col = new_col;
    }

    fn handle_tab(&mut self) {
        let line_idx = self.cursor_line;
        let line = &self.current_lines[line_idx];
        if line.is_static {
            return;
        }
        self.compiler_error_lines.remove(&line_idx);

        // If cursor is inside/at the start of an auto_skip literal (string or hex color),
        // insert the remaining characters of that literal directly into the real buffer.
        let mut span_start = 0usize;
        for span in &line.spans {
            let span_len = span.text.chars().count();
            let span_end = span_start + span_len;
            if span.auto_skip && self.cursor_col >= span_start && self.cursor_col < span_end {
                let target_slice: String = span.text.chars().skip(self.cursor_col - span_start).collect();
                // Avoid duplicating an auto-closed trailing quote if already present.
                let cur_chars: Vec<char> = self.line_buffers[line_idx].chars().collect();
                let mut to_insert = target_slice;
                if to_insert.ends_with('"') && cur_chars.get(self.cursor_col) == Some(&'"') {
                    to_insert.pop();
                    let byte_idx = char_to_byte_idx(&self.line_buffers[line_idx], self.cursor_col);
                    self.line_buffers[line_idx].insert_str(byte_idx, &to_insert);
                    self.cursor_col += to_insert.chars().count() + 1;
                } else {
                    let byte_idx = char_to_byte_idx(&self.line_buffers[line_idx], self.cursor_col);
                    self.line_buffers[line_idx].insert_str(byte_idx, &to_insert);
                    self.cursor_col += to_insert.chars().count();
                }
                return;
            }
            span_start = span_end;
        }

        // Otherwise insert 4 spaces (standard Rust indentation).
        let byte_idx = char_to_byte_idx(&self.line_buffers[line_idx], self.cursor_col);
        self.line_buffers[line_idx].insert_str(byte_idx, "    ");
        self.cursor_col += 4;
    }

    fn handle_enter(&mut self) {
        let mut next = self.next_editable_line(self.cursor_line);
        while let Some(next_ln) = next {
            // Auto-indent an untouched line to match its target indentation.
            if self.line_buffers[next_ln].is_empty() {
                let indent = leading_spaces(&self.target_lines[next_ln]);
                self.cursor_line = next_ln;
                self.cursor_col = indent.chars().count();
                self.line_buffers[next_ln] = indent;
                return;
            }
            // If this line was already pre-filled and matches its target (e.g., closing `}`),
            // skip smoothly past it so you don't have to re-type already-filled braces!
            if self.line_buffers[next_ln] == self.target_lines[next_ln] {
                if let Some(after) = self.next_editable_line(next_ln) {
                    next = Some(after);
                    continue;
                }
                self.cursor_line = next_ln;
                self.cursor_col = self.line_buffers[next_ln].chars().count();
                return;
            }
            self.cursor_line = next_ln;
            self.cursor_col = self.line_buffers[next_ln].chars().count();
            return;
        }
    }

    fn reset(&mut self, cx: &mut Context<Self>) {
        self.line_buffers = build_empty_buffers(&self.current_lines, &self.target_lines);
        self.saved_buffers_by_ep.remove(self.current_episode().id);
        let (ln, col) = Self::initial_cursor(&self.current_lines, &self.line_buffers);
        self.cursor_line = ln;
        self.cursor_col = col;
        self.compiler_error_lines.clear();
        self.pinned_doc = None;
        self.code_scroll.set_offset(point(px(0.0), px(0.0)));
        self.persist_progress();
        cx.notify();
    }

    fn cursor_doc(&self) -> Option<(usize, usize, TokenDoc)> {
        let line = self.current_lines.get(self.cursor_line)?;
        if line.is_static {
            return None;
        }
        let mut offset = 0usize;
        for (span_idx, span) in line.spans.iter().enumerate() {
            let len = span.text.chars().count();
            if self.cursor_col >= offset && self.cursor_col < offset + len {
                return span.doc.map(|doc| (self.cursor_line, span_idx, doc));
            }
            offset += len;
        }
        None
    }

    fn typing_doc(&self) -> Option<ActiveDoc> {
        let (line_idx, span_idx, doc) = self.cursor_doc()?;
        if self.muted_docs.contains(doc.title) {
            return None;
        }
        Some(ActiveDoc {
            source: TriggerSource::Typing,
            line_idx,
            span_idx,
            doc,
        })
    }

    fn inspect_doc(&self) -> Option<ActiveDoc> {
        if let Some((line_idx, span_idx, doc)) = self.pinned_doc {
            return Some(ActiveDoc {
                source: TriggerSource::Pinned,
                line_idx,
                span_idx,
                doc,
            });
        }
        if let Some((line_idx, span_idx, doc)) = self.hovered_doc
            && !self.muted_docs.contains(doc.title)
        {
            return Some(ActiveDoc {
                source: TriggerSource::Hover,
                line_idx,
                span_idx,
                doc,
            });
        }
        None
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
                    self.pending_scroll_sync = true;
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
            if self.viewing_file.is_some() {
                return;
            }
            self.handle_ctrl_w();
            self.pinned_doc = None;
            self.last_trigger = TriggerSource::Typing;
            self.request_scroll_sync();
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
            } else if self.viewing_file.is_some() {
                self.viewing_file = None;
                self.pending_scroll_sync = true;
                cx.notify();
            } else {
                self.reset(cx);
            }
            return;
        }

        if self.preview_open || self.viewing_file.is_some() {
            return;
        }

        match event.keystroke.key.as_str() {
            "left" => {
                if self.cursor_col > 0 {
                    self.cursor_col -= 1;
                } else if let Some(prev) = self.prev_editable_line(self.cursor_line) {
                    self.cursor_line = prev;
                    self.cursor_col = self.line_buffers[prev].chars().count();
                }
                self.request_scroll_sync();
                cx.notify();
                return;
            }
            "right" => {
                let len = self.line_buffers[self.cursor_line].chars().count();
                if self.cursor_col < len {
                    self.cursor_col += 1;
                } else if let Some(next) = self.next_editable_line(self.cursor_line) {
                    self.cursor_line = next;
                    self.cursor_col = 0;
                }
                self.request_scroll_sync();
                cx.notify();
                return;
            }
            "up" => {
                if let Some(prev) = self.prev_editable_line(self.cursor_line) {
                    let max_col = self.line_buffers[prev].chars().count();
                    self.cursor_line = prev;
                    self.cursor_col = self.cursor_col.min(max_col);
                }
                self.request_scroll_sync();
                cx.notify();
                return;
            }
            "down" => {
                if let Some(next) = self.next_editable_line(self.cursor_line) {
                    let max_col = self.line_buffers[next].chars().count();
                    self.cursor_line = next;
                    self.cursor_col = self.cursor_col.min(max_col);
                }
                self.request_scroll_sync();
                cx.notify();
                return;
            }
            "home" => {
                let indent_len = leading_spaces(&self.line_buffers[self.cursor_line])
                    .chars()
                    .count();
                self.cursor_col = if self.cursor_col == indent_len {
                    0
                } else {
                    indent_len
                };
                self.request_scroll_sync();
                cx.notify();
                return;
            }
            "end" => {
                self.cursor_col = self.line_buffers[self.cursor_line].chars().count();
                self.request_scroll_sync();
                cx.notify();
                return;
            }
            "backspace" => {
                self.handle_backspace();
                self.pinned_doc = None;
                self.last_trigger = TriggerSource::Typing;
                self.request_scroll_sync();
                self.persist_progress();
                cx.notify();
                return;
            }
            "delete" => {
                self.handle_delete();
                self.pinned_doc = None;
                self.last_trigger = TriggerSource::Typing;
                self.request_scroll_sync();
                self.persist_progress();
                cx.notify();
                return;
            }
            "tab" => {
                self.handle_tab();
                self.pinned_doc = None;
                self.last_trigger = TriggerSource::Typing;
                self.request_scroll_sync();
                self.persist_progress();
                cx.notify();
                return;
            }
            "enter" => {
                self.handle_enter();
                self.pinned_doc = None;
                self.last_trigger = TriggerSource::Typing;
                self.request_scroll_sync();
                self.persist_progress();
                cx.notify();
                return;
            }
            _ => {}
        }

        if let Some(ch_str) = event.keystroke.key_char.as_deref() {
            for ch in ch_str.chars() {
                if !ch.is_control() {
                    self.insert_char(ch);
                }
            }
            self.pinned_doc = None;
            self.last_trigger = TriggerSource::Typing;
            self.request_scroll_sync();
            self.persist_progress();
            cx.notify();
        } else if event.keystroke.key.as_str() == "space" {
            self.insert_char(' ');
            self.pinned_doc = None;
            self.last_trigger = TriggerSource::Typing;
            self.request_scroll_sync();
            self.persist_progress();
            cx.notify();
        }
    }

    pub(crate) fn stats(&self) -> (usize, usize, usize, usize, bool) {
        let mut total = 0usize;
        let mut typed_total = 0usize;
        let mut errors = 0usize;
        let mut all_match = true;

        for (i, line) in self.current_lines.iter().enumerate() {
            if line.is_static {
                continue;
            }
            let target_chars: Vec<char> = self.target_lines[i].chars().collect();
            let actual_chars: Vec<char> = self.line_buffers[i].chars().collect();
            total += target_chars.len();
            typed_total += actual_chars.len();

            if actual_chars != target_chars {
                all_match = false;
            }
            for (idx, &a) in actual_chars.iter().enumerate() {
                if target_chars.get(idx) != Some(&a) {
                    errors += 1;
                }
            }
        }

        let accuracy = (typed_total.saturating_sub(errors) * 100)
            .checked_div(typed_total)
            .unwrap_or(100);
        let done = total > 0 && all_match;
        (typed_total.min(total), total, errors, accuracy, done)
    }

    fn line_has_typing_error(&self, line_idx: usize) -> bool {
        if self.current_lines[line_idx].is_static {
            return false;
        }
        let target_chars: Vec<char> = self.target_lines[line_idx].chars().collect();
        let actual_chars: Vec<char> = self.line_buffers[line_idx].chars().collect();
        actual_chars
            .iter()
            .enumerate()
            .any(|(i, &a)| target_chars.get(i) != Some(&a))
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
                .p_6()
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
                        .id("preview-modal-card")
                        .occlude()
                        .w(px(920.0))
                        .h(px(620.0))
                        .p_4()
                        .rounded_xl()
                        .bg(rgb(palette::BG_WINDOW))
                        .border_1()
                        .border_color(rgb(palette::ACCENT_CYAN))
                        .shadow_lg()
                        .flex()
                        .flex_col()
                        .gap_3()
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(|_, _, _, cx| {
                                cx.stop_propagation();
                            }),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .items_center()
                                .justify_between()
                                .pb_2()
                                .border_b_1()
                                .border_color(rgb(palette::BORDER_SUBTLE))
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
                                                .bg(rgba(palette::ACCENT_EMERALD_SOFT))
                                                .text_xs()
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .text_color(rgb(palette::ACCENT_EMERALD))
                                                .child("RUNNING"),
                                        )
                                        .child(
                                            div()
                                                .text_sm()
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .text_color(rgb(palette::TEXT_TYPED))
                                                .child(format!(
                                                    "HELIO-OS · {} ({})",
                                                    ep.title, ep.active_file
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
        is_readonly_view: bool,
        typing_doc: Option<ActiveDoc>,
        hover_doc: Option<ActiveDoc>,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let is_active_line = !line.is_static && !is_readonly_view && line_idx == self.cursor_line;
        let actual_chars: Vec<char> = if line.is_static || is_readonly_view {
            Vec::new()
        } else {
            self.line_buffers
                .get(line_idx)
                .map_or_else(Vec::new, |s| s.chars().collect())
        };
        let target_chars: Vec<char> = if line.is_static || is_readonly_view {
            Vec::new()
        } else {
            self.target_lines
                .get(line_idx)
                .map_or_else(Vec::new, |s| s.chars().collect())
        };
        let has_typing_err = !is_readonly_view && self.line_has_typing_error(line_idx);
        let has_compiler_err = !is_readonly_view && self.compiler_error_lines.contains(&line_idx);
        let line_has_error = has_typing_err || has_compiler_err;

        let mut span_elements = Vec::new();
        let mut col = 0usize;

        for (span_idx, span) in line.spans.iter().enumerate() {
            let mut char_elements = Vec::new();
            let span_start = col;

            for target_ch in span.text.chars() {
                if line.is_static {
                    let ch_el = div()
                        .border_b_2()
                        .border_color(rgba(0x00000000))
                        .text_color(rgb(span.accent.unwrap_or(palette::TEXT_TYPED)))
                        .child(target_ch.to_string());
                    char_elements.push(ch_el);
                    continue;
                }

                let c = col;
                col += 1;

                let is_cursor = is_active_line && c == self.cursor_col;
                let (display_ch, text_color, is_err) = if let Some(&actual_ch) = actual_chars.get(c)
                {
                    if actual_ch == target_ch {
                        (actual_ch, span.accent.unwrap_or(palette::TEXT_TYPED), false)
                    } else {
                        // Show what the learner ACTUALLY typed; render wrong spaces as `·` so they are never invisible.
                        let visible = if actual_ch == ' ' { '·' } else { actual_ch };
                        (visible, palette::TEXT_ERROR, true)
                    }
                } else {
                    (target_ch, palette::TEXT_GHOST, false)
                };

                let mut ch_el = div()
                    .border_b_2()
                    .border_color(if is_err {
                        rgb(palette::TEXT_ERROR)
                    } else {
                        rgba(0x00000000)
                    })
                    .when(is_err, |el| el.bg(rgba(0xf43f5e33)))
                    .cursor_text()
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, _, window, cx| {
                            cx.stop_propagation();
                            this.move_cursor(line_idx, c);
                            window.focus(&this.focus_handle, cx);
                            cx.notify();
                        }),
                    )
                    .text_color(rgb(text_color))
                    .child(display_ch.to_string());

                if is_cursor {
                    ch_el = ch_el
                        .bg(rgba(palette::ACCENT_CYAN_SOFT))
                        .border_color(rgb(palette::ACCENT_CYAN));
                }

                char_elements.push(ch_el);
            }

            if !line.is_static
                && span.auto_skip
                && is_active_line
                && self.cursor_col >= span_start
                && self.cursor_col < col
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

        // Render any extra characters typed past the end of the target line in visible red!
        if !line.is_static && actual_chars.len() > target_chars.len() {
            for (extra_offset, &extra_ch) in actual_chars[target_chars.len()..].iter().enumerate() {
                let c = target_chars.len() + extra_offset;
                let is_cursor = is_active_line && c == self.cursor_col;
                let visible = if extra_ch == ' ' { '·' } else { extra_ch };
                let mut el = div()
                    .border_b_2()
                    .border_color(rgb(palette::TEXT_ERROR))
                    .bg(rgba(0xf43f5e33))
                    .text_color(rgb(palette::TEXT_ERROR))
                    .cursor_text()
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, _, window, cx| {
                            cx.stop_propagation();
                            this.move_cursor(line_idx, c);
                            window.focus(&this.focus_handle, cx);
                            cx.notify();
                        }),
                    )
                    .child(visible.to_string());
                if is_cursor {
                    el = el
                        .bg(rgba(palette::ACCENT_CYAN_SOFT))
                        .border_color(rgb(palette::ACCENT_CYAN));
                }
                span_elements.push(el.into_any_element());
            }
        }

        // Render end-of-line caret when cursor sits at the end of the line.
        if is_active_line && self.cursor_col >= target_chars.len().max(actual_chars.len()) {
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

        let line_num_label = if line.is_static && !is_readonly_view {
            "··".to_string()
        } else {
            format!("{:02}", line_idx + 1)
        };
        let line_num_color = if line_has_error {
            palette::TEXT_ERROR
        } else if is_active_line {
            palette::ACCENT_CYAN
        } else if line.is_static && !is_readonly_view {
            palette::TEXT_GHOST
        } else {
            palette::TEXT_LINE_NUM
        };

        let line_height = (self.code_font_px * 1.85).max(20.0);
        let line_num_px = (self.code_font_px - 2.0).max(10.0);
        let line_id: SharedString = format!("code-line-{line_idx}").into();

        div()
            .id(line_id)
            .flex()
            .flex_row()
            .items_start()
            .min_h(px(line_height))
            .px_1p5()
            .rounded_sm()
            .border_l_2()
            .border_color(if line_has_error {
                rgb(palette::TEXT_ERROR)
            } else if is_active_line {
                rgb(palette::ACCENT_CYAN)
            } else {
                rgba(0x00000000)
            })
            .when(line_has_error, |el| el.bg(rgba(0xf43f5e14)))
            .when(is_active_line && !line_has_error, |el| el.bg(rgb(0x131823)))
            .when(!line.is_static, |el| {
                el.cursor_pointer().on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, _, window, cx| {
                        let end_col = this.line_buffers[line_idx].chars().count();
                        this.move_cursor(line_idx, end_col);
                        window.focus(&this.focus_handle, cx);
                        cx.notify();
                    }),
                )
            })
            .gap_2()
            .child(
                div()
                    .w(px(14.0))
                    .flex_shrink_0()
                    .pt_0p5()
                    .text_size(px(line_num_px))
                    .font_weight(FontWeight::BOLD)
                    .text_color(rgb(palette::TEXT_ERROR))
                    .child(if line_has_error { "✕" } else { "" }),
            )
            .child(
                div()
                    .w(px(26.0))
                    .flex_shrink_0()
                    .pt_0p5()
                    .text_size(px(line_num_px))
                    .text_color(rgb(line_num_color))
                    .child(line_num_label),
            )
            .child(
                div()
                    .flex()
                    .flex_row()
                    .whitespace_nowrap()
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
            TriggerSource::Pinned => ("[PINNED]", palette::ACCENT_EMERALD),
        };
        let is_typing = active.source == TriggerSource::Typing;
        let is_muted = self.muted_docs.contains(active.doc.title);
        let title_key = active.doc.title;
        let priority = match active.source {
            TriggerSource::Typing => 1,
            TriggerSource::Hover => 3,
            TriggerSource::Pinned => 5,
        };
        let card_id: SharedString = format!(
            "tip-{}-{}-{}",
            active.line_idx, active.span_idx, priority
        )
        .into();
        let btn_id: SharedString = format!(
            "mute-{}-{}-{}",
            active.line_idx, active.span_idx, priority
        )
        .into();

        div()
            .absolute()
            .left_0()
            .when(is_typing, |el| el.top_full().mt_1p5())
            .when(!is_typing, |el| el.bottom_full().mb_1p5())
            .child(
                deferred(
                    div()
                        .id(card_id)
                        .occlude()
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(|_, _, _, cx| {
                                cx.stop_propagation();
                            }),
                        )
                        .w(px(330.0))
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
                                        .gap_1p5()
                                        .child(
                                            div()
                                                .px_1p5()
                                                .py_0p5()
                                                .rounded_sm()
                                                .bg(rgb(palette::BG_BUTTON))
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
        if self.pending_scroll_sync {
            self.pending_scroll_sync = false;
            cx.on_next_frame(window, |this, _window, cx| {
                if this.sync_scrolloff() {
                    cx.notify();
                }
            });
        }

        let ep = self.current_episode();
        let (_typed_len, _total, errors, _accuracy, done) = self.stats();
        let is_readonly = self.viewing_file.is_some();
        let displayed_file = self.viewing_file.unwrap_or(ep.active_file);
        let typing_doc = if is_readonly { None } else { self.typing_doc() };
        let inspect_doc = self.inspect_doc();

        let readonly_lines = self.viewing_file.map(|p| self.readonly_file_lines(p));
        let rendered_lines: &[LineSpec] = readonly_lines
            .as_deref()
            .unwrap_or(self.current_lines.as_slice());

        let mut line_elements = Vec::new();
        for (line_idx, line) in rendered_lines.iter().enumerate() {
            line_elements.push(self.render_line(
                line_idx,
                line,
                is_readonly,
                typing_doc,
                inspect_doc,
                cx,
            ));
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
            .child(self.render_topbar(cx))
            .child(
                div()
                    .flex()
                    .flex_row()
                    .flex_1()
                    .min_h_0()
                    .gap_3()
                    .child(
                        div()
                            .id("left-dock-rail")
                            .h_full()
                            .flex()
                            .flex_col()
                            .items_center()
                            .pt_1()
                            .child(
                                div()
                                    .id("sidebar-dock-tab")
                                    .w(px(30.0))
                                    .py_3()
                                    .rounded_lg()
                                    .bg(rgb(if self.sidebar_open {
                                        palette::BG_CARD
                                    } else {
                                        palette::BG_BUTTON
                                    }))
                                    .border_1()
                                    .border_color(rgb(if self.sidebar_open {
                                        palette::ACCENT_CYAN
                                    } else {
                                        palette::BORDER_SUBTLE
                                    }))
                                    .cursor_pointer()
                                    .flex()
                                    .flex_col()
                                    .items_center()
                                    .gap_1p5()
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.sidebar_open = !this.sidebar_open;
                                        this.pending_scroll_sync = true;
                                        window.focus(&this.focus_handle, cx);
                                        cx.notify();
                                    }))
                                    .child(
                                        div()
                                            .font_family("JetBrainsMono Nerd Font")
                                            .text_sm()
                                            .whitespace_nowrap()
                                            .flex_shrink_0()
                                            .text_color(rgb(if self.sidebar_open {
                                                palette::ACCENT_CYAN
                                            } else {
                                                palette::TEXT_MUTED
                                            }))
                                            .child(if self.sidebar_open {
                                                "\u{f07c}"
                                            } else {
                                                "\u{f07b}"
                                            }),
                                    )
                                    .child(
                                        div()
                                            .w(px(4.0))
                                            .h(px(14.0))
                                            .rounded_full()
                                            .bg(rgb(if self.sidebar_open {
                                                palette::ACCENT_CYAN
                                            } else {
                                                palette::BORDER_BUTTON
                                            })),
                                    ),
                            ),
                    )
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
                                            .flex()
                                            .flex_row()
                                            .items_center()
                                            .gap_2()
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .font_weight(FontWeight::SEMIBOLD)
                                                    .text_color(rgb(if is_readonly {
                                                        palette::ACCENT_AMBER
                                                    } else {
                                                        palette::ACCENT_CYAN
                                                    }))
                                                    .child(format!("helio-os/{displayed_file}")),
                                            )
                                            .when(is_readonly, |row| {
                                                let active = ep.active_file;
                                                row.child(
                                                    div()
                                                        .id("back-to-active-file-btn")
                                                        .px_2()
                                                        .py_0p5()
                                                        .rounded_sm()
                                                        .bg(rgba(palette::ACCENT_CYAN_SOFT))
                                                        .border_1()
                                                        .border_color(rgb(palette::ACCENT_CYAN))
                                                        .text_xs()
                                                        .text_color(rgb(palette::ACCENT_CYAN))
                                                        .cursor_pointer()
                                                        .on_click(cx.listener(
                                                            move |this, _, window, cx| {
                                                                this.open_project_file(
                                                                    active, window, cx,
                                                                );
                                                            },
                                                        ))
                                                        .child(format!("← Back to {active}")),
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
                                                    .font_weight(FontWeight::SEMIBOLD)
                                                    .text_color(rgb(if is_readonly {
                                                        palette::ACCENT_AMBER
                                                    } else {
                                                        palette::TEXT_DIM
                                                    }))
                                                    .child(if is_readonly {
                                                        "READ-ONLY"
                                                    } else {
                                                        "EDITING"
                                                    }),
                                            ),
                                    ),
                            )
                            .child(
                                div()
                                    .id("code-lines")
                                    .flex_1()
                                    .min_h_0()
                                    .overflow_scroll()
                                    .track_scroll(&self.code_scroll)
                                    .flex()
                                    .flex_col()
                                    .pb(px((self.code_font_px * 1.85) * 5.0))
                                    .children(line_elements),
                            )
                            .when(done && errors == 0, |card| {
                                card.child(
                                    div()
                                        .mt_3()
                                        .pt_2p5()
                                        .border_t_1()
                                        .border_color(rgb(palette::BORDER_SUBTLE))
                                        .flex()
                                        .flex_row()
                                        .items_center()
                                        .justify_between()
                                        .child(
                                            div()
                                                .text_xs()
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .text_color(rgb(palette::ACCENT_EMERALD))
                                                .child(format!(
                                                    "Episode {} complete · 100% accuracy",
                                                    ep.number
                                                )),
                                        )
                                        .child(
                                            div()
                                                .flex()
                                                .flex_row()
                                                .items_center()
                                                .gap_2()
                                                .child(
                                                    div()
                                                        .id("inline-run-btn")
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
                                                        .on_click(cx.listener(|this, _, w, cx| {
                                                            this.trigger_run(w, cx);
                                                        }))
                                                        .child("Run")
                                                        .child(render_shortcut(
                                                            &["⌃", "↵"],
                                                            palette::ACCENT_EMERALD,
                                                        )),
                                                )
                                                .when_some(
                                                    self.next_episode_target(),
                                                    |row, (ns, ne, label)| {
                                                        row.child(
                                                            div()
                                                                .id("inline-next-btn")
                                                                .px_2p5()
                                                                .py_1()
                                                                .rounded_md()
                                                                .bg(rgba(palette::ACCENT_CYAN_SOFT))
                                                                .border_1()
                                                                .border_color(rgb(
                                                                    palette::ACCENT_CYAN,
                                                                ))
                                                                .text_xs()
                                                                .font_weight(FontWeight::SEMIBOLD)
                                                                .text_color(rgb(
                                                                    palette::ACCENT_CYAN,
                                                                ))
                                                                .cursor_pointer()
                                                                .flex()
                                                                .flex_row()
                                                                .items_center()
                                                                .gap_1p5()
                                                                .on_click(cx.listener(
                                                                    move |this, _, w, cx| {
                                                                        this.select_episode(
                                                                            ns, ne, w, cx,
                                                                        );
                                                                    },
                                                                ))
                                                                .child(label)
                                                                .child(render_shortcut(
                                                                    &["⌃", "."],
                                                                    palette::ACCENT_CYAN,
                                                                )),
                                                        )
                                                    },
                                                ),
                                        ),
                                )
                            }),
                    )
                    .when(self.lore_open, |el| {
                        el.child(self.render_lore_sidebar(ep))
                    })
                    .child(
                        div()
                            .id("right-dock-rail")
                            .h_full()
                            .flex()
                            .flex_col()
                            .items_center()
                            .pt_1()
                            .child(
                                div()
                                    .id("lore-dock-tab")
                                    .w(px(30.0))
                                    .py_3()
                                    .rounded_lg()
                                    .bg(rgb(if self.lore_open {
                                        palette::BG_CARD
                                    } else {
                                        palette::BG_BUTTON
                                    }))
                                    .border_1()
                                    .border_color(rgb(if self.lore_open {
                                        palette::ACCENT_PURPLE
                                    } else {
                                        palette::BORDER_SUBTLE
                                    }))
                                    .cursor_pointer()
                                    .flex()
                                    .flex_col()
                                    .items_center()
                                    .gap_1p5()
                                    .on_click(cx.listener(|this, _, window, cx| {
                                        this.lore_open = !this.lore_open;
                                        this.pending_scroll_sync = true;
                                        window.focus(&this.focus_handle, cx);
                                        cx.notify();
                                    }))
                                    .child(
                                        div()
                                            .font_family("JetBrainsMono Nerd Font")
                                            .text_sm()
                                            .whitespace_nowrap()
                                            .flex_shrink_0()
                                            .text_color(rgb(if self.lore_open {
                                                palette::ACCENT_PURPLE
                                            } else {
                                                palette::TEXT_MUTED
                                            }))
                                            .child("\u{f02d}"),
                                    )
                                    .child(
                                        div()
                                            .w(px(4.0))
                                            .h(px(14.0))
                                            .rounded_full()
                                            .bg(rgb(if self.lore_open {
                                                palette::ACCENT_PURPLE
                                            } else {
                                                palette::BORDER_BUTTON
                                            })),
                                    ),
                            ),
                    ),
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
