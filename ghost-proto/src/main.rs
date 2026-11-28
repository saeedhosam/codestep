mod curriculum;
mod glossary;
mod preview;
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
    pub(crate) current_lines: Vec<LineSpec>,
    target_chars: Vec<char>,
    skip_mask: Vec<bool>,
    pub(crate) typed: Vec<char>,
    pub(crate) cursor: usize,
    pre_closed: HashMap<usize, usize>,
    recent_auto_closed: Vec<char>,
    typed_by_ep: HashMap<&'static str, Vec<char>>,
    ep_target_lens: HashMap<&'static str, usize>,
    hovered_doc: Option<(usize, usize, TokenDoc)>,
    pinned_doc: Option<(usize, usize, TokenDoc)>,
    muted_docs: HashSet<String>,
    pub(crate) collapsed_dirs: HashSet<&'static str>,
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
        let cursor = typed.len();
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
            terminal_scroll: ScrollHandle::new(),
            current_lines,
            target_chars,
            skip_mask,
            typed,
            cursor,
            pre_closed: HashMap::new(),
            recent_auto_closed: Vec::new(),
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
        let cursor_pos = self.cursor;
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
        let typed_len = if ep.id == self.current_episode().id {
            self.typed.len() + self.pre_closed.len()
        } else {
            self.typed_by_ep.get(ep.id).map_or(0, Vec::len)
        };
        ((typed_len.min(total) * 100) / total).min(100)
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
        self.cursor = self.typed.len();
        self.pre_closed.clear();
        self.recent_auto_closed.clear();

        self.hovered_doc = None;
        self.pinned_doc = None;
        self.preview_open = false;
        self.code_scroll.set_offset(point(px(0.0), px(0.0)));
        self.last_trigger = TriggerSource::Typing;
        self.persist_progress();
        window.focus(&self.focus_handle, cx);
        cx.notify();
    }

    pub(crate) fn trigger_run(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.terminal_running {
            self.terminal_open = true;
            cx.notify();
            return;
        }

        let ep = self.current_episode();
        let (typed_len, total, errors, _, done) = self.stats();
        let season_idx = self.selected_season;
        let ep_idx = self.selected_episode;
        let ep_id = ep.id;
        let ep_title = ep.title;
        let ep_subtitle = ep.subtitle;

        self.terminal_open = true;
        self.selector_open = false;

        if !done || errors > 0 {
            self.terminal_running = false;
            self.terminal_status = "FAILED".into();
            self.preview_open = false;

            let mut log = format!(
                "$ cargo run --bin {}  # wild-atlas/{}\n   Compiling wild-atlas v0.1.0\n",
                ep.id, ep.active_file
            );
            let mut err_count = 0usize;

            for diag in self.collect_typo_diagnostics() {
                log.push_str(&diag);
                log.push('\n');
                err_count += 1;
            }

            if !done {
                let remaining = total.saturating_sub(typed_len);
                let line_num = self.cursor_line_idx().map_or(1, |i| i + 1);
                log.push_str(&format!(
                    "error: unexpected end of input — `{}` is incomplete ({remaining} char(s) remaining) --> wild-atlas/{}:{line_num}:1\n",
                    ep.active_file, ep.active_file
                ));
                err_count += 1;

                let typed_src: String = self.typed.iter().collect();
                if ep.active_file == "src/main.rs"
                    && ep.source.contains("fn main()")
                    && !typed_src.contains("fn main()")
                {
                    log.push_str(
                        "error[E0601]: `main` function not found in crate `wild_atlas`\n",
                    );
                    err_count += 1;
                }
            }

            log.push_str(&format!(
                "error: could not compile `wild-atlas` (bin \"{}\") due to {} previous error(s)\ncargo exited with code 101\n",
                ep.id, err_count
            ));
            self.terminal_output = log.into();
            self.scroll_terminal_to_bottom();
            window.focus(&self.focus_handle, cx);
            cx.notify();
            return;
        }

        self.terminal_running = true;
        self.terminal_status = "RUNNING".into();

        let status_note = format!(
            "$ cargo run --bin {}  # wild-atlas/{}\n",
            ep.id, ep.active_file
        );
        self.terminal_output = format!("{status_note}   Compiling wild-atlas...").into();
        self.scroll_terminal_to_bottom();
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
                view.scroll_terminal_to_bottom();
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

    /// Finds the matching closing delimiter index in `chars` for an opener at `open_idx`.
    fn find_matching_closer(chars: &[char], open_idx: usize) -> Option<usize> {
        let opener = *chars.get(open_idx)?;
        match opener {
            '(' | '{' | '[' => {
                let closer = match opener {
                    '(' => ')',
                    '{' => '}',
                    '[' => ']',
                    _ => unreachable!(),
                };
                let mut depth = 1usize;
                for (i, &c) in chars.iter().enumerate().skip(open_idx + 1) {
                    if c == opener {
                        depth += 1;
                    } else if c == closer {
                        depth -= 1;
                        if depth == 0 {
                            return Some(i);
                        }
                    }
                }
                None
            }
            '<' => {
                // Only auto-close generic angle brackets like `Context<Self>`, not `a < b`.
                if chars.get(open_idx + 1).is_some_and(|c| c.is_whitespace()) {
                    return None;
                }
                let mut depth = 1usize;
                for (i, &c) in chars.iter().enumerate().skip(open_idx + 1) {
                    if c == '\n' {
                        return None;
                    }
                    if c == '<' {
                        depth += 1;
                    } else if c == '>' {
                        depth -= 1;
                        if depth == 0 {
                            return Some(i);
                        }
                    }
                }
                None
            }
            '"' => {
                let mut escaped = false;
                for (i, &c) in chars.iter().enumerate().skip(open_idx + 1) {
                    if c == '\n' {
                        return None;
                    }
                    if escaped {
                        escaped = false;
                        continue;
                    }
                    if c == '\\' {
                        escaped = true;
                    } else if c == '"' {
                        return Some(i);
                    }
                }
                None
            }
            _ => None,
        }
    }

    fn sync_pre_closed(&mut self) {
        let len = self.typed.len();
        self.pre_closed
            .retain(|&close_idx, open_idx| *open_idx < len && close_idx >= len);
    }

    /// Automatically advances past any consecutive closing delimiters that were
    /// already pre-filled when their opening delimiter was typed.
    fn advance_pre_closed(&mut self) {
        while self.typed.len() < self.target_chars.len()
            && self.pre_closed.contains_key(&self.typed.len())
        {
            let ch = self.target_chars[self.typed.len()];
            self.typed.push(ch);
            self.recent_auto_closed.push(ch);
        }
        self.cursor = self.typed.len();
        self.sync_pre_closed();
    }

    fn line_ranges(&self) -> Vec<(usize, usize, usize)> {
        let last_code_idx = self.current_lines.iter().rposition(|l| !l.is_static);
        let mut ranges = Vec::new();
        let mut offset = 0usize;
        for (line_idx, line) in self.current_lines.iter().enumerate() {
            if line.is_static {
                continue;
            }
            let len: usize = line.spans.iter().map(|s| s.text.chars().count()).sum();
            ranges.push((line_idx, offset, offset + len));
            offset += len + usize::from(Some(line_idx) != last_code_idx);
        }
        ranges
    }

    pub(crate) fn move_cursor(&mut self, target: usize) {
        self.cursor = target.min(self.typed.len());
        self.recent_auto_closed.clear();
        self.pinned_doc = None;
        self.last_trigger = TriggerSource::Typing;
        self.sync_scrolloff();
    }

    pub(crate) fn jump_to_line_col(&mut self, line_1based: usize, col_1based: usize) {
        let target_line = line_1based.saturating_sub(1);
        for (line_idx, start, end) in self.line_ranges() {
            if line_idx == target_line {
                let offset = (start + col_1based.saturating_sub(1)).min(end);
                self.move_cursor(offset);
                return;
            }
        }
    }

    fn move_cursor_vertical(&mut self, delta: isize) {
        let ranges = self.line_ranges();
        let Some(pos_idx) = ranges
            .iter()
            .position(|&(_, s, e)| self.cursor >= s && self.cursor <= e)
        else {
            return;
        };
        let next_idx = (pos_idx as isize + delta).clamp(0, ranges.len().saturating_sub(1) as isize) as usize;
        let col = self.cursor.saturating_sub(ranges[pos_idx].1);
        let (_, ns, ne) = ranges[next_idx];
        self.move_cursor((ns + col).min(ne));
    }

    fn move_cursor_line_home(&mut self) {
        for (_, start, end) in self.line_ranges() {
            if self.cursor >= start && self.cursor <= end {
                let mut first_non_space = start;
                while first_non_space < end
                    && self.target_chars.get(first_non_space) == Some(&' ')
                {
                    first_non_space += 1;
                }
                self.move_cursor(first_non_space);
                return;
            }
        }
    }

    fn move_cursor_line_end(&mut self) {
        for (_, start, end) in self.line_ranges() {
            if self.cursor >= start && self.cursor <= end {
                self.move_cursor(end);
                return;
            }
        }
    }

    fn first_error_in_range(&self, start: usize, end: usize) -> Option<usize> {
        let limit = end.min(self.typed.len());
        (start..limit).find(|&i| self.typed[i] != self.target_chars[i])
    }

    fn record_auto_pair(&mut self, pushed_idx: usize, ch: char) {
        if self.target_chars.get(pushed_idx) == Some(&ch)
            && matches!(ch, '(' | '{' | '[' | '<' | '"')
            && let Some(close_idx) = Self::find_matching_closer(&self.target_chars, pushed_idx)
        {
            self.pre_closed.insert(close_idx, pushed_idx);
        }
    }

    fn push_typed_char(&mut self, ch: char) {
        // When editing an earlier position to fix a typo, overwrite in place
        // without shifting or erasing lines below.
        if self.cursor < self.typed.len() {
            self.recent_auto_closed.clear();
            self.typed[self.cursor] = ch;
            self.cursor += 1;
            return;
        }

        // Silently absorb a closing delimiter typed out of muscle memory right
        // after Zed-style auto-close already filled and advanced past it.
        if self.recent_auto_closed.first() == Some(&ch)
            && self.target_chars.get(self.typed.len()) != Some(&ch)
        {
            self.recent_auto_closed.remove(0);
            return;
        }
        self.recent_auto_closed.clear();

        if self.typed.len() >= self.target_chars.len() {
            return;
        }

        let pushed_idx = self.typed.len();
        self.typed.push(ch);
        self.cursor = self.typed.len();
        self.record_auto_pair(pushed_idx, ch);
        self.advance_pre_closed();
    }

    fn advance_auto_tokens(&mut self) {
        self.recent_auto_closed.clear();
        if self.cursor < self.typed.len() {
            while self.cursor < self.typed.len() && self.skip_mask[self.cursor] {
                self.typed[self.cursor] = self.target_chars[self.cursor];
                self.cursor += 1;
            }
            return;
        }
        while self.typed.len() < self.target_chars.len() && self.skip_mask[self.typed.len()] {
            self.typed.push(self.target_chars[self.typed.len()]);
        }
        self.cursor = self.typed.len();
        self.advance_pre_closed();
    }

    fn reset(&mut self, cx: &mut Context<Self>) {
        self.typed.clear();
        self.cursor = 0;
        self.pre_closed.clear();
        self.recent_auto_closed.clear();
        self.typed_by_ep.remove(self.current_episode().id);
        self.pinned_doc = None;
        self.code_scroll.set_offset(point(px(0.0), px(0.0)));
        self.persist_progress();
        cx.notify();
    }

    fn cursor_doc(&self) -> Option<(usize, usize, TokenDoc)> {
        let lines = &self.current_lines;
        let last_code_idx = lines.iter().rposition(|l| !l.is_static);
        let cursor_pos = self.cursor;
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
            if self.cursor == self.typed.len() {
                while self.typed.last().is_some_and(|ch| ch.is_whitespace()) {
                    self.typed.pop();
                }
                while self.typed.last().is_some_and(|ch| !ch.is_whitespace()) {
                    self.typed.pop();
                }
                self.cursor = self.typed.len();
            } else {
                while self.cursor > 0 && self.typed[self.cursor - 1].is_whitespace() {
                    self.cursor -= 1;
                }
                while self.cursor > 0 && !self.typed[self.cursor - 1].is_whitespace() {
                    self.cursor -= 1;
                }
            }
            self.recent_auto_closed.clear();
            self.sync_pre_closed();
            self.pinned_doc = None;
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
            "left" => {
                self.move_cursor(self.cursor.saturating_sub(1));
                cx.notify();
                return;
            }
            "right" => {
                self.move_cursor(self.cursor.saturating_add(1));
                cx.notify();
                return;
            }
            "up" => {
                self.move_cursor_vertical(-1);
                cx.notify();
                return;
            }
            "down" => {
                self.move_cursor_vertical(1);
                cx.notify();
                return;
            }
            "home" => {
                self.move_cursor_line_home();
                cx.notify();
                return;
            }
            "end" => {
                self.move_cursor_line_end();
                cx.notify();
                return;
            }
            "backspace" => {
                if self.cursor == self.typed.len() {
                    self.typed.pop();
                    self.cursor = self.typed.len();
                } else if self.cursor > 0 {
                    self.cursor -= 1;
                }
                self.recent_auto_closed.clear();
                self.sync_pre_closed();
                self.pinned_doc = None;
                self.last_trigger = TriggerSource::Typing;
                self.sync_scrolloff();
                self.persist_progress();
                cx.notify();
                return;
            }
            "tab" => {
                self.advance_auto_tokens();
                self.pinned_doc = None;
                self.last_trigger = TriggerSource::Typing;
                self.sync_scrolloff();
                self.persist_progress();
                cx.notify();
                return;
            }
            "enter" => {
                if self.cursor < self.typed.len() {
                    self.move_cursor_vertical(1);
                    cx.notify();
                    return;
                }
                self.recent_auto_closed.clear();
                self.advance_pre_closed();

                let pos = self.typed.len();
                if pos < self.target_chars.len() && self.target_chars[pos] == '\n' {
                    self.typed.push('\n');
                    // Auto-skip leading spaces on the next line for smooth flow-through typing.
                    let mut next = self.typed.len();
                    while next < self.target_chars.len() && self.target_chars[next] == ' ' {
                        self.typed.push(' ');
                        next += 1;
                    }
                    self.cursor = self.typed.len();
                    self.advance_pre_closed();
                    self.pinned_doc = None;
                    self.last_trigger = TriggerSource::Typing;
                    self.sync_scrolloff();
                    self.persist_progress();
                    cx.notify();
                } else if pos < self.target_chars.len() {
                    self.typed.push('\n');
                    self.cursor = self.typed.len();
                    self.advance_pre_closed();
                    self.pinned_doc = None;
                    self.last_trigger = TriggerSource::Typing;
                    self.sync_scrolloff();
                    self.persist_progress();
                    cx.notify();
                } else {
                    self.pinned_doc = None;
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
                if !ch.is_control() {
                    self.push_typed_char(ch);
                }
            }
            self.pinned_doc = None;
            self.last_trigger = TriggerSource::Typing;
            self.sync_scrolloff();
            self.persist_progress();
            cx.notify();
        } else if event.keystroke.key.as_str() == "space"
            && self.typed.len() < self.target_chars.len()
        {
            self.push_typed_char(' ');
            self.pinned_doc = None;
            self.last_trigger = TriggerSource::Typing;
            self.sync_scrolloff();
            self.persist_progress();
            cx.notify();
        }
    }

    pub(crate) fn stats(&self) -> (usize, usize, usize, usize, bool) {
        let total = self.target_chars.len();
        let filled_len = (self.typed.len() + self.pre_closed.len()).min(total);
        let errors = self
            .typed
            .iter()
            .zip(self.target_chars.iter())
            .filter(|(a, b)| a != b)
            .count();
        let accuracy = (filled_len.saturating_sub(errors) * 100)
            .checked_div(filled_len)
            .unwrap_or(100);
        let done = total > 0 && self.typed.len() >= total;
        (filled_len, total, errors, accuracy, done)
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
        let cursor_pos = self.cursor;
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
                let is_pre_closed = idx >= self.typed.len() && self.pre_closed.contains_key(&idx);
                let (display_ch, text_color) = if idx < self.typed.len() {
                    let typed_ch = self.typed[idx];
                    if typed_ch == ch {
                        (ch, span.accent.unwrap_or(palette::TEXT_TYPED))
                    } else {
                        (ch, palette::TEXT_ERROR)
                    }
                } else if is_pre_closed {
                    (ch, span.accent.unwrap_or(palette::TEXT_TYPED))
                } else {
                    (ch, palette::TEXT_GHOST)
                };

                let mut ch_el = div()
                    .border_b_2()
                    .border_color(if is_pre_closed {
                        rgba(0x22d3ee66)
                    } else {
                        rgba(0x00000000)
                    })
                    .when(is_pre_closed, |el| el.bg(rgba(0x22d3ee1c)))
                    .when(idx <= self.typed.len(), |el| {
                        el.cursor_text().on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |this, _, window, cx| {
                                cx.stop_propagation();
                                this.move_cursor(idx);
                                window.focus(&this.focus_handle, cx);
                                cx.notify();
                            }),
                        )
                    })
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

        let is_active_line = !line.is_static
            && cursor_pos >= line_start_offset
            && cursor_pos <= offset;
        let line_num_label = if line.is_static {
            "··".to_string()
        } else {
            format!("{:02}", line_idx + 1)
        };
        let line_num_color = if is_active_line {
            palette::ACCENT_CYAN
        } else if line.is_static {
            palette::TEXT_GHOST
        } else {
            palette::TEXT_LINE_NUM
        };

        let line_height = (self.code_font_px * 1.85).max(20.0);
        let line_num_px = (self.code_font_px - 2.0).max(10.0);
        let line_end_offset = offset;
        let line_is_clickable = !line.is_static && line_start_offset <= self.typed.len();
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
            .border_color(if is_active_line {
                rgb(palette::ACCENT_CYAN)
            } else {
                rgba(0x00000000)
            })
            .when(is_active_line, |el| el.bg(rgb(0x131823)))
            .when(line_is_clickable, |el| {
                el.cursor_pointer().on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |this, _, window, cx| {
                        let target = this
                            .first_error_in_range(line_start_offset, line_end_offset)
                            .unwrap_or_else(|| line_end_offset.min(this.typed.len()));
                        this.move_cursor(target);
                        window.focus(&this.focus_handle, cx);
                        cx.notify();
                    }),
                )
            })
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

        let ep = self.current_episode();
        let (_typed_len, _total, errors, _accuracy, done) = self.stats();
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
            .child(self.render_topbar(cx))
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
