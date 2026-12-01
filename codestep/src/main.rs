#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

pub(crate) use codestep::{courses, curriculum, glossary, layout, sandbox, storage};
mod home;
mod preview;
mod shortcuts;
mod sidebar;
mod terminal;
mod topbar;

use courses::{
    CourseSummary, delete_installed_course, download_course, fetch_catalog, list_installed_courses,
};
use curriculum::*;
use gpui::{
    App, Context, Entity, FocusHandle, Focusable as _, FontWeight, KeyDownEvent, MouseButton,
    ScrollHandle, SharedString, Task, TitlebarOptions, Window, WindowBounds, WindowOptions,
    deferred, div, point, prelude::*, px, rgb, rgba,
};
use gpui_component::button::{Button, ButtonGroup, ButtonVariants as _};
use gpui_component::input::{Editor, EditorState};
use gpui_component::scroll::ScrollableElement as _;
use gpui_component::tag::Tag;
use gpui_component::{
    Icon, IconName, Root, Sizable as _, h_resizable, resizable_panel, v_resizable,
};
use gpui_platform::application;
use layout::{
    LORE_AUTOCOLLAPSE_WIDTH, LayoutMetrics, MIN_WINDOW_SIZE, PROJECT_AUTOCOLLAPSE_WIDTH,
    SINGLE_SIDEBAR_WIDTH, ScreenTier, editor_gutter_metrics, initial_window_bounds,
};
use preview::PreviewView;
use shortcuts::{render_shortcut, shortcut_hint};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use storage::{CourseProgress, SavedProgress, load_progress_with_warning, save_progress};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum AppScreen {
    Home,
    Workspace,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum TriggerSource {
    Typing,
    Hover,
    Pinned,
}

#[derive(Clone, PartialEq, Eq)]
struct ActiveDoc {
    source: TriggerSource,
    line_idx: usize,
    span_idx: usize,
    doc: TokenDoc,
}

pub(crate) struct CodeStepApp {
    pub(crate) screen: AppScreen,
    pub(crate) installed_courses: Vec<CourseBundle>,
    pub(crate) remote_catalog: Vec<CourseSummary>,
    pub(crate) catalog_loading: bool,
    pub(crate) catalog_error: Option<SharedString>,
    pub(crate) downloading_slugs: HashSet<String>,
    pub(crate) active_course: Option<CourseBundle>,
    pub(crate) all_progress: SavedProgress,
    pub(crate) focus_handle: FocusHandle,
    focused_once: bool,
    pub(crate) selected_chapter: usize,
    pub(crate) selected_lesson: usize,
    pub(crate) selector_open: bool,
    pub(crate) expanded_chapter: Option<usize>,
    pub(crate) sidebar_open: bool,
    pub(crate) lore_open: bool,
    pub(crate) preview_view: Entity<PreviewView>,
    pub(crate) preview_open: bool,
    pub(crate) terminal_open: bool,
    pub(crate) terminal_running: bool,
    run_generation: u64,
    run_task: Option<Task<()>>,
    run_cancel: Option<Arc<AtomicBool>>,
    catalog_task: Option<Task<()>>,
    download_tasks: HashMap<String, Task<()>>,
    course_progress_cache: HashMap<String, (usize, usize)>,
    lesson_matched_cache: HashMap<String, usize>,
    pub(crate) terminal_status: SharedString,
    pub(crate) terminal_output: SharedString,
    pub(crate) terminal_scroll: ScrollHandle,
    pub(crate) compiler_error_lines: HashSet<usize>,
    pub(crate) current_lines: Vec<LineSpec>,
    target_lines: Vec<String>,
    line_buffers: Vec<String>,
    cursor_line: usize,
    cursor_col: usize,
    saved_buffers_by_lesson: HashMap<String, Vec<String>>,
    lesson_target_lens: HashMap<String, usize>,
    hovered_doc: Option<(usize, usize, TokenDoc)>,
    pinned_doc: Option<(usize, usize, TokenDoc)>,
    muted_docs: HashSet<String>,
    pub(crate) collapsed_dirs: HashSet<String>,
    pub(crate) viewing_file: Option<String>,
    readonly_editor: Option<Entity<EditorState>>,
    code_font_px: f32,
    code_scroll: ScrollHandle,
    pub(crate) pending_scroll_sync: bool,
    pending_terminal_scroll: bool,
    last_trigger: TriggerSource,
    last_viewport_width: f32,
}

fn char_to_byte_idx(s: &str, char_col: usize) -> usize {
    s.char_indices()
        .nth(char_col)
        .map_or(s.len(), |(byte_idx, _)| byte_idx)
}

/// Finds the contiguous run of `auto_skip` spans containing `cursor_col`.
/// Returns `(run_start_col, run_end_col, last_span_idx_in_run, concatenated_text)`.
fn active_skip_run(
    spans: &[TokenSpan],
    cursor_col: usize,
) -> Option<(usize, usize, usize, String)> {
    let mut col = 0usize;
    let mut i = 0usize;
    while i < spans.len() {
        let len = spans[i].text.chars().count();
        if !spans[i].auto_skip {
            col += len;
            i += 1;
            continue;
        }
        let run_start = col;
        let mut run_end = col + len;
        let mut end_span_idx = i;
        let mut text = spans[i].text.clone();
        i += 1;
        while i < spans.len() && spans[i].auto_skip {
            let next_len = spans[i].text.chars().count();
            run_end += next_len;
            end_span_idx = i;
            text.push_str(&spans[i].text);
            i += 1;
        }
        if cursor_col >= run_start && cursor_col < run_end {
            return Some((run_start, run_end, end_span_idx, text));
        }
        col = run_end;
    }
    None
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

impl CodeStepApp {
    fn new(cx: &mut Context<Self>) -> Self {
        let (all_progress, load_warning) = load_progress_with_warning();
        let installed_courses = list_installed_courses();
        let code_font_px = if all_progress.code_font_px >= 10.0 && all_progress.code_font_px <= 32.0
        {
            all_progress.code_font_px
        } else {
            14.0
        };
        let muted_docs: HashSet<String> = all_progress.muted_docs.iter().cloned().collect();
        let preview_view = cx.new(|_| PreviewView::new());
        let course_progress_cache: HashMap<String, (usize, usize)> = installed_courses
            .iter()
            .map(|c| {
                (
                    c.slug.clone(),
                    Self::compute_course_progress(c, &all_progress),
                )
            })
            .collect();

        let mut app = Self {
            screen: AppScreen::Home,
            installed_courses,
            remote_catalog: Vec::new(),
            catalog_loading: false,
            catalog_error: load_warning.map(SharedString::from),
            downloading_slugs: HashSet::new(),
            active_course: None,
            all_progress,
            focus_handle: cx.focus_handle(),
            focused_once: false,
            selected_chapter: 0,
            selected_lesson: 0,
            selector_open: false,
            expanded_chapter: Some(0),
            sidebar_open: true,
            lore_open: true,
            preview_view,
            preview_open: false,
            terminal_open: false,
            terminal_running: false,
            run_generation: 0,
            run_task: None,
            run_cancel: None,
            catalog_task: None,
            download_tasks: HashMap::new(),
            course_progress_cache,
            lesson_matched_cache: HashMap::new(),
            terminal_status: "IDLE".into(),
            terminal_output: "Press ⌃ ↵ (Run) to compile your code.".into(),
            terminal_scroll: ScrollHandle::new(),
            compiler_error_lines: HashSet::new(),
            current_lines: Vec::new(),
            target_lines: Vec::new(),
            line_buffers: Vec::new(),
            cursor_line: 0,
            cursor_col: 0,
            saved_buffers_by_lesson: HashMap::new(),
            lesson_target_lens: HashMap::new(),
            hovered_doc: None,
            pinned_doc: None,
            muted_docs,
            collapsed_dirs: HashSet::new(),
            viewing_file: None,
            readonly_editor: None,
            code_font_px,
            code_scroll: ScrollHandle::new(),
            pending_scroll_sync: true,
            pending_terminal_scroll: false,
            last_trigger: TriggerSource::Typing,
            last_viewport_width: 0.0,
        };
        app.refresh_catalog(cx);
        app
    }

    fn cancel_active_run(&mut self) {
        if let Some(cancel) = self.run_cancel.take() {
            cancel.store(true, Ordering::Relaxed);
        }
        self.run_task = None;
        self.run_generation = self.run_generation.wrapping_add(1);
        self.terminal_running = false;
    }

    pub(crate) fn refresh_catalog(&mut self, cx: &mut Context<Self>) {
        if self.catalog_loading {
            return;
        }
        self.catalog_loading = true;
        self.catalog_error = None;
        cx.notify();

        let task = cx.spawn(async move |this, cx| {
            let res = cx.background_spawn(async move { fetch_catalog() }).await;
            let _ = this.update(cx, |view, cx| {
                view.catalog_loading = false;
                view.catalog_task = None;
                match res {
                    Ok(catalog) => {
                        view.remote_catalog = catalog;
                        view.catalog_error = None;
                    }
                    Err(err) => {
                        view.catalog_error = Some(err.into());
                    }
                }
                cx.notify();
            });
        });
        self.catalog_task = Some(task);
    }

    pub(crate) fn start_course_download(&mut self, slug: String, cx: &mut Context<Self>) {
        if !self.downloading_slugs.insert(slug.clone()) {
            return;
        }
        self.catalog_error = None;
        cx.notify();

        let slug_key = slug.clone();
        let task = cx.spawn(async move |this, cx| {
            let slug_bg = slug.clone();
            let res = cx
                .background_spawn(async move { download_course(&slug_bg) })
                .await;
            let _ = this.update(cx, |view, cx| {
                view.downloading_slugs.remove(&slug);
                view.download_tasks.remove(&slug);
                match res {
                    Ok(bundle) => {
                        let progress = Self::compute_course_progress(&bundle, &view.all_progress);
                        view.course_progress_cache
                            .insert(bundle.slug.clone(), progress);
                        if let Some(existing) = view
                            .installed_courses
                            .iter_mut()
                            .find(|c| c.slug == bundle.slug)
                        {
                            *existing = bundle;
                        } else {
                            view.installed_courses.push(bundle);
                            view.installed_courses.sort_by(|a, b| a.title.cmp(&b.title));
                        }
                    }
                    Err(err) => {
                        view.catalog_error = Some(err.into());
                    }
                }
                cx.notify();
            });
        });
        self.download_tasks.insert(slug_key, task);
    }

    pub(crate) fn remove_installed_course(&mut self, slug: &str, cx: &mut Context<Self>) {
        if let Err(err) = delete_installed_course(slug) {
            self.catalog_error = Some(err.into());
        } else {
            self.installed_courses.retain(|c| c.slug != slug);
            self.course_progress_cache.remove(slug);
            if self.active_course.as_ref().is_some_and(|c| c.slug == slug) {
                self.cancel_active_run();
                self.active_course = None;
                self.screen = AppScreen::Home;
            }
        }
        cx.notify();
    }

    fn compute_course_progress(
        course: &CourseBundle,
        all_progress: &SavedProgress,
    ) -> (usize, usize) {
        let total_lessons = course.total_lessons();
        let saved = all_progress.courses.get(&course.slug);
        let Some(cp) = saved else {
            return (0, total_lessons);
        };
        let mut completed = 0usize;
        for chapter in &course.chapters {
            for lesson in &chapter.lessons {
                if let Some(saved_str) = cp.typed_by_lesson.get(&lesson.id)
                    && !saved_str.is_empty()
                {
                    let parsed =
                        parse_lesson_source_with_glossary(&lesson.source, &course.glossary);
                    let targets = build_target_lines(&parsed);
                    let total = count_target_chars(&parsed, &targets);
                    let bufs = restore_buffers(&parsed, &targets, saved_str);
                    let matched = count_matched_chars(&parsed, &bufs, &targets);
                    if total > 0 && matched >= total {
                        completed += 1;
                    }
                }
            }
        }
        (completed, total_lessons)
    }

    pub(crate) fn course_lesson_progress(&self, course: &CourseBundle) -> (usize, usize) {
        self.course_progress_cache
            .get(&course.slug)
            .copied()
            .unwrap_or_else(|| (0, course.total_lessons()))
    }

    pub(crate) fn open_course(&mut self, slug: &str, window: &mut Window, cx: &mut Context<Self>) {
        let Some(course) = self
            .installed_courses
            .iter()
            .find(|c| c.slug == slug)
            .cloned()
        else {
            return;
        };
        let Some(first_non_empty) = course.chapters.iter().position(|c| !c.lessons.is_empty())
        else {
            return;
        };

        let saved_course = self
            .all_progress
            .courses
            .get(&course.slug)
            .cloned()
            .unwrap_or_default();

        let mut lesson_target_lens = HashMap::new();
        let mut lesson_matched_cache = HashMap::new();
        let mut saved_buffers_by_lesson: HashMap<String, Vec<String>> = HashMap::new();
        for chapter in &course.chapters {
            for lesson in &chapter.lessons {
                let parsed = parse_lesson_source_with_glossary(&lesson.source, &course.glossary);
                let targets = build_target_lines(&parsed);
                let max_len = count_target_chars(&parsed, &targets);
                lesson_target_lens.insert(lesson.id.clone(), max_len);
                if let Some(saved_str) = saved_course.typed_by_lesson.get(&lesson.id)
                    && !saved_str.is_empty()
                {
                    let bufs = restore_buffers(&parsed, &targets, saved_str);
                    let matched = count_matched_chars(&parsed, &bufs, &targets);
                    lesson_matched_cache.insert(lesson.id.clone(), matched);
                    saved_buffers_by_lesson.insert(lesson.id.clone(), bufs);
                }
            }
        }

        let candidate_chapter = saved_course
            .selected_chapter
            .min(course.chapters.len().saturating_sub(1));
        let selected_chapter = if course.chapters[candidate_chapter].lessons.is_empty() {
            first_non_empty
        } else {
            candidate_chapter
        };
        let selected_lesson = saved_course.selected_lesson.min(
            course.chapters[selected_chapter]
                .lessons
                .len()
                .saturating_sub(1),
        );
        let active_lesson = &course.chapters[selected_chapter].lessons[selected_lesson];
        let current_lines =
            parse_lesson_source_with_glossary(&active_lesson.source, &course.glossary);
        let target_lines = build_target_lines(&current_lines);
        let line_buffers = saved_buffers_by_lesson
            .get(&active_lesson.id)
            .cloned()
            .unwrap_or_else(|| build_empty_buffers(&current_lines, &target_lines));
        let (cursor_line, cursor_col) = Self::initial_cursor(&current_lines, &line_buffers);

        self.cancel_active_run();
        self.all_progress.last_course = Some(course.slug.clone());
        self.active_course = Some(course);
        self.screen = AppScreen::Workspace;
        self.selected_chapter = selected_chapter;
        self.selected_lesson = selected_lesson;
        self.expanded_chapter = Some(selected_chapter);
        self.selector_open = false;
        self.preview_open = false;
        self.terminal_open = false;
        self.terminal_status = "IDLE".into();
        self.terminal_output = "Press ⌃ ↵ (Run) to compile your code.".into();
        self.compiler_error_lines.clear();
        self.current_lines = current_lines;
        self.target_lines = target_lines;
        self.line_buffers = line_buffers;
        self.cursor_line = cursor_line;
        self.cursor_col = cursor_col;
        self.saved_buffers_by_lesson = saved_buffers_by_lesson;
        self.lesson_target_lens = lesson_target_lens;
        self.lesson_matched_cache = lesson_matched_cache;
        self.hovered_doc = None;
        self.pinned_doc = None;
        self.collapsed_dirs.clear();
        self.viewing_file = None;
        self.readonly_editor = None;
        self.code_scroll.set_offset(point(px(0.0), px(0.0)));
        self.pending_scroll_sync = true;
        self.last_trigger = TriggerSource::Typing;
        self.persist_progress();
        window.focus(&self.focus_handle, cx);
        cx.notify();
    }

    pub(crate) fn return_to_home(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.persist_progress();
        self.selector_open = false;
        self.preview_open = false;
        self.hovered_doc = None;
        self.pinned_doc = None;
        self.viewing_file = None;
        self.readonly_editor = None;
        self.cancel_active_run();
        self.terminal_status = "IDLE".into();
        self.screen = AppScreen::Home;
        window.focus(&self.focus_handle, cx);
        cx.notify();
    }

    pub(crate) fn active_course(&self) -> &CourseBundle {
        self.active_course
            .as_ref()
            .expect("workspace accessed without an active course")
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

    fn persist_progress(&mut self) {
        if let Some(course) = self.active_course.clone() {
            let mut typed_map: HashMap<String, String> = HashMap::new();
            let active_lesson_id = self.current_lesson().id.clone();
            for chapter in &course.chapters {
                for lesson in &chapter.lessons {
                    if lesson.id == active_lesson_id {
                        let s = serialize_buffers(&self.current_lines, &self.line_buffers);
                        if !s.is_empty() {
                            typed_map.insert(lesson.id.clone(), s);
                        }
                    } else if let Some(bufs) = self.saved_buffers_by_lesson.get(&lesson.id) {
                        let parsed =
                            parse_lesson_source_with_glossary(&lesson.source, &course.glossary);
                        let s = serialize_buffers(&parsed, bufs);
                        if !s.is_empty() {
                            typed_map.insert(lesson.id.clone(), s);
                        }
                    }
                }
            }
            let active_matched =
                count_matched_chars(&self.current_lines, &self.line_buffers, &self.target_lines);
            self.lesson_matched_cache
                .insert(active_lesson_id.clone(), active_matched);
            let completed = course
                .chapters
                .iter()
                .flat_map(|c| c.lessons.iter())
                .filter(|lesson| {
                    let total = self
                        .lesson_target_lens
                        .get(&lesson.id)
                        .copied()
                        .unwrap_or(0);
                    let matched = self
                        .lesson_matched_cache
                        .get(&lesson.id)
                        .copied()
                        .unwrap_or(0);
                    total > 0 && matched >= total
                })
                .count();
            self.course_progress_cache
                .insert(course.slug.clone(), (completed, course.total_lessons()));

            self.all_progress.last_course = Some(course.slug.clone());
            self.all_progress.courses.insert(
                course.slug,
                CourseProgress {
                    selected_chapter: self.selected_chapter,
                    selected_lesson: self.selected_lesson,
                    typed_by_lesson: typed_map,
                },
            );
        }

        let mut muted: Vec<String> = self.muted_docs.iter().cloned().collect();
        muted.sort();
        self.all_progress.code_font_px = self.code_font_px;
        self.all_progress.muted_docs = muted;
        if let Err(err) = save_progress(&self.all_progress) {
            self.catalog_error = Some(format!("Progress save failed: {err}").into());
        }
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
            let top = f32::from(b.origin.y - viewport.origin.y);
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
        let (_, _, gutter_w) = editor_gutter_metrics(self.code_font_px);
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
        path: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if path == self.current_lesson().active_file {
            self.viewing_file = None;
            self.readonly_editor = None;
            self.pending_scroll_sync = true;
            window.focus(&self.focus_handle, cx);
        } else {
            let source = self.readonly_file_source(path);
            let lang = if path.ends_with(".toml") {
                "toml"
            } else if path.ends_with(".rs") {
                "rust"
            } else {
                "text"
            };
            let ed = codestep::editor_kit::new_code_editor(lang, "", window, cx);
            ed.update(cx, |state, cx| {
                state.set_value(source, window, cx);
            });
            let editor_focus = ed.read(cx).focus_handle(cx);
            self.readonly_editor = Some(ed);
            self.viewing_file = Some(path.to_string());
            self.code_scroll.set_offset(point(px(0.0), px(0.0)));
            window.focus(&editor_focus, cx);
        }
        self.hovered_doc = None;
        self.pinned_doc = None;
        cx.notify();
    }

    fn readonly_file_source(&self, path: &str) -> String {
        let course = self.active_course();
        let raw_source: String = if let Some(extra) = course.runner_config.extra_files.get(path) {
            extra.clone()
        } else if path == "Cargo.toml"
            && let Some(toml) = &course.runner_config.cargo_toml
        {
            toml.clone()
        } else {
            let mut found: Option<&LessonData> = None;
            'outer: for (c_idx, chapter) in course.chapters.iter().enumerate() {
                for (l_idx, lesson) in chapter.lessons.iter().enumerate() {
                    if lesson.active_file == path {
                        found = Some(lesson);
                    }
                    if c_idx == self.selected_chapter && l_idx == self.selected_lesson {
                        break 'outer;
                    }
                }
            }
            if let Some(lesson) = found {
                if let Some(saved_bufs) = self.saved_buffers_by_lesson.get(&lesson.id) {
                    let has_any_typed = saved_bufs.iter().any(|l| !l.trim().is_empty());
                    if has_any_typed {
                        saved_bufs.join("\n")
                    } else {
                        lesson.source.clone()
                    }
                } else {
                    lesson.source.clone()
                }
            } else {
                format!(
                    "// {path}\n// Part of the {} workspace.\n",
                    course.project_root_name()
                )
            }
        };

        codestep::glossary::strip_source_annotations(&raw_source)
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

    pub(crate) fn current_chapter(&self) -> &ChapterData {
        &self.active_course().chapters[self.selected_chapter]
    }

    pub(crate) fn current_lesson(&self) -> &LessonData {
        &self.current_chapter().lessons[self.selected_lesson]
    }

    pub(crate) fn next_lesson_target(&self) -> Option<(usize, usize, &'static str)> {
        let course = self.active_course();
        let cur_chapter = self.current_chapter();
        if self.selected_lesson + 1 < cur_chapter.lessons.len() {
            Some((
                self.selected_chapter,
                self.selected_lesson + 1,
                "Next Lesson",
            ))
        } else {
            ((self.selected_chapter + 1)..course.chapters.len())
                .find(|&c| !course.chapters[c].lessons.is_empty())
                .map(|c| (c, 0, "Next Chapter"))
        }
    }

    fn prev_lesson_target(&self) -> Option<(usize, usize)> {
        let course = self.active_course();
        if self.selected_lesson > 0 {
            Some((self.selected_chapter, self.selected_lesson - 1))
        } else {
            (0..self.selected_chapter)
                .rev()
                .find(|&c| !course.chapters[c].lessons.is_empty())
                .map(|c| (c, course.chapters[c].lessons.len() - 1))
        }
    }

    pub(crate) fn lesson_completion_pct(&self, lesson: &LessonData) -> usize {
        let total = self
            .lesson_target_lens
            .get(&lesson.id)
            .copied()
            .unwrap_or(0);
        if total == 0 {
            return 0;
        }
        let matched = if lesson.id == self.current_lesson().id {
            count_matched_chars(&self.current_lines, &self.line_buffers, &self.target_lines)
        } else {
            self.lesson_matched_cache
                .get(&lesson.id)
                .copied()
                .unwrap_or(0)
        };
        ((matched.min(total) * 100) / total).min(100)
    }

    pub(crate) fn select_lesson(
        &mut self,
        chapter_idx: usize,
        lesson_idx: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some((lesson_id, lesson_source, glossary)) = self
            .active_course
            .as_ref()
            .and_then(|c| c.chapters.get(chapter_idx))
            .and_then(|ch| ch.lessons.get(lesson_idx))
            .map(|lesson| {
                (
                    lesson.id.clone(),
                    lesson.source.clone(),
                    self.active_course().glossary.clone(),
                )
            })
        else {
            return;
        };

        let prev_id = self.current_lesson().id.clone();
        let prev_matched =
            count_matched_chars(&self.current_lines, &self.line_buffers, &self.target_lines);
        self.lesson_matched_cache
            .insert(prev_id.clone(), prev_matched);
        let prev_bufs = std::mem::take(&mut self.line_buffers);
        self.saved_buffers_by_lesson.insert(prev_id, prev_bufs);

        self.selected_chapter = chapter_idx;
        self.selected_lesson = lesson_idx;
        self.expanded_chapter = Some(chapter_idx);
        self.selector_open = false;

        self.current_lines = parse_lesson_source_with_glossary(&lesson_source, &glossary);
        self.target_lines = build_target_lines(&self.current_lines);
        self.line_buffers = self
            .saved_buffers_by_lesson
            .get(&lesson_id)
            .cloned()
            .unwrap_or_else(|| build_empty_buffers(&self.current_lines, &self.target_lines));
        let (ln, col) = Self::initial_cursor(&self.current_lines, &self.line_buffers);
        self.cursor_line = ln;
        self.cursor_col = col;
        self.compiler_error_lines.clear();

        self.hovered_doc = None;
        self.pinned_doc = None;
        self.viewing_file = None;
        self.readonly_editor = None;
        self.preview_open = false;
        self.cancel_active_run();
        self.terminal_status = "IDLE".into();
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

        let course = self.active_course();
        let course_slug = course.slug.clone();
        let runner_kind = course.runner_kind;
        let runner_config = course.runner_config.clone();
        let project_name = course.project_root_name().to_string();
        let bin_name = runner_config
            .bin_name
            .clone()
            .unwrap_or_else(|| project_name.clone());

        let lesson = self.current_lesson();
        let chapter_idx = self.selected_chapter;
        let lesson_idx = self.selected_lesson;
        let lesson_id = lesson.id.clone();
        let lesson_title = lesson.title.clone();
        let lesson_subtitle = lesson.subtitle.clone();
        let is_bin = lesson.source.contains("fn main()");
        let learner_source = self.assemble_learner_source();

        self.cancel_active_run();
        self.terminal_open = true;
        self.terminal_running = true;
        let my_gen = self.run_generation;
        let cancel = Arc::new(AtomicBool::new(false));
        self.run_cancel = Some(cancel.clone());
        self.terminal_status = "RUNNING".into();
        self.selector_open = false;
        self.preview_open = false;
        self.compiler_error_lines.clear();

        let cmd_label = match (runner_kind, is_bin) {
            (RunnerKind::None, _) => format!("codestep verify {lesson_id}"),
            (RunnerKind::RustCli, true) => format!("cargo run --bin {bin_name}"),
            (_, true) => format!("cargo check --bin {bin_name}"),
            (_, false) => "cargo check --lib".to_string(),
        };
        self.terminal_output =
            format!("$ {cmd_label}\n   Checking {project_name} v0.1.0...").into();
        self.pending_scroll_sync = true;
        self.pending_terminal_scroll = true;
        window.focus(&self.focus_handle, cx);
        cx.notify();

        let course_slug_check = course_slug.clone();
        let task = cx.spawn(async move |this, cx| {
            let lesson_title_bg = lesson_title.clone();
            let result = cx
                .background_spawn(async move {
                    sandbox::run_course_check(
                        &course_slug,
                        runner_kind,
                        &runner_config,
                        &learner_source,
                        is_bin,
                        &lesson_title_bg,
                        cancel,
                    )
                })
                .await;

            let _ = this.update(cx, |view, cx| {
                if view.run_generation != my_gen || result.cancelled {
                    return;
                }
                view.run_task = None;
                view.run_cancel = None;
                view.terminal_running = false;
                let still_same_lesson = view.screen == AppScreen::Workspace
                    && view
                        .active_course
                        .as_ref()
                        .is_some_and(|c| c.slug == course_slug_check)
                    && view.selected_chapter == chapter_idx
                    && view.selected_lesson == lesson_idx;
                if !still_same_lesson {
                    view.terminal_status = "IDLE".into();
                    cx.notify();
                    return;
                }
                view.compiler_error_lines = result
                    .error_lines
                    .iter()
                    .map(|&ln| ln.saturating_sub(1))
                    .collect();

                let (_, _, errors, _, done) = view.stats();
                if result.ok && done && errors == 0 {
                    view.terminal_status = "EXIT 0".into();
                    view.terminal_output = result.output.into();
                    if runner_kind == RunnerKind::RustGpui
                        && course_slug_check == DEFAULT_GPUI_COURSE_SLUG
                    {
                        view.preview_view.update(cx, |v, cx| {
                            v.set_lesson(
                                chapter_idx,
                                lesson_idx,
                                lesson_id,
                                lesson_title,
                                lesson_subtitle,
                                cx,
                            )
                        });
                        view.preview_open = true;
                    }
                } else if result.ok {
                    view.terminal_status = "EXIT 0".into();
                    view.terminal_output = format!(
                        "{}note: check passed — finish the remaining lesson lines to complete this lesson.\n",
                        result.output
                    )
                    .into();
                } else {
                    view.terminal_status = "FAILED".into();
                    view.terminal_output = result.output.into();
                }
                view.pending_terminal_scroll = true;
                cx.notify();
            });
        });
        self.run_task = Some(task);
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
        self.viewing_file = None;
        self.readonly_editor = None;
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
        if self.current_lines.get(line_idx).is_none_or(|l| l.is_static) {
            return;
        }
        self.compiler_error_lines.remove(&line_idx);

        let byte_idx = char_to_byte_idx(&self.line_buffers[line_idx], self.cursor_col);
        self.line_buffers[line_idx].insert(byte_idx, ch);
        self.cursor_col += 1;
    }

    fn handle_backspace(&mut self) {
        let line_idx = self.cursor_line;
        if self.current_lines.get(line_idx).is_none_or(|l| l.is_static) {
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
        if self.current_lines.get(line_idx).is_none_or(|l| l.is_static) {
            return;
        }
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
        if self.current_lines.get(line_idx).is_none_or(|l| l.is_static) {
            return;
        }
        self.compiler_error_lines.remove(&line_idx);

        if self.cursor_col == 0 {
            if let Some(prev) = self.prev_editable_line(line_idx) {
                self.cursor_line = prev;
                self.cursor_col = self.line_buffers[prev].chars().count();
            }
            return;
        }

        let chars: Vec<char> = self.line_buffers[line_idx].chars().collect();
        let clamped_col = self.cursor_col.min(chars.len());
        let all_ws_before = chars[..clamped_col].iter().all(|c| c.is_whitespace());
        if all_ws_before {
            let end_b = char_to_byte_idx(&self.line_buffers[line_idx], clamped_col);
            self.line_buffers[line_idx].replace_range(0..end_b, "");
            if let Some(prev) = self.prev_editable_line(line_idx) {
                self.cursor_line = prev;
                self.cursor_col = self.line_buffers[prev].chars().count();
            } else {
                self.cursor_col = 0;
            }
            return;
        }

        let mut new_col = clamped_col;
        while new_col > 0 && chars[new_col - 1].is_whitespace() {
            new_col -= 1;
        }
        while new_col > 0 && !chars[new_col - 1].is_whitespace() {
            new_col -= 1;
        }
        let start_b = char_to_byte_idx(&self.line_buffers[line_idx], new_col);
        let end_b = char_to_byte_idx(&self.line_buffers[line_idx], clamped_col);
        self.line_buffers[line_idx].replace_range(start_b..end_b, "");
        self.cursor_col = new_col;
    }

    fn handle_tab(&mut self) {
        let line_idx = self.cursor_line;
        let Some(line) = self.current_lines.get(line_idx) else {
            return;
        };
        if line.is_static {
            return;
        }
        self.compiler_error_lines.remove(&line_idx);

        // If cursor is inside/at the start of a manually marked `auto_skip` region,
        // insert the remaining characters of that contiguous skip run into the buffer.
        if let Some((run_start, _run_end, _end_span_idx, run_text)) =
            active_skip_run(&line.spans, self.cursor_col)
        {
            let target_slice: String = run_text.chars().skip(self.cursor_col - run_start).collect();
            // Avoid duplicating an auto-closed trailing delimiter if already present.
            let cur_chars: Vec<char> = self.line_buffers[line_idx].chars().collect();
            let mut to_insert = target_slice;
            if let Some(last_ch) = to_insert.chars().last()
                && matches!(last_ch, '"' | ')' | ']' | '}')
                && cur_chars.get(self.cursor_col) == Some(&last_ch)
            {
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

    fn cursor_doc(&self) -> Option<(usize, usize, TokenDoc)> {
        let line = self.current_lines.get(self.cursor_line)?;
        if line.is_static {
            return None;
        }
        let mut offset = 0usize;
        for (span_idx, span) in line.spans.iter().enumerate() {
            let len = span.text.chars().count();
            if self.cursor_col >= offset && self.cursor_col < offset + len {
                return span
                    .doc
                    .as_ref()
                    .map(|doc| (self.cursor_line, span_idx, doc.clone()));
            }
            offset += len;
        }
        None
    }

    fn typing_doc(&self) -> Option<ActiveDoc> {
        let (line_idx, span_idx, doc) = self.cursor_doc()?;
        if self.muted_docs.contains(doc.title.as_ref()) {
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
        if let Some((line_idx, span_idx, doc)) = &self.pinned_doc {
            return Some(ActiveDoc {
                source: TriggerSource::Pinned,
                line_idx: *line_idx,
                span_idx: *span_idx,
                doc: doc.clone(),
            });
        }
        if let Some((line_idx, span_idx, doc)) = &self.hovered_doc
            && !self.muted_docs.contains(doc.title.as_ref())
        {
            return Some(ActiveDoc {
                source: TriggerSource::Hover,
                line_idx: *line_idx,
                span_idx: *span_idx,
                doc: doc.clone(),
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
                    if let Some((c, l)) = self.prev_lesson_target() {
                        self.select_lesson(c, l, window, cx);
                    }
                    return;
                }
                "." => {
                    if let Some((c, l, _)) = self.next_lesson_target() {
                        self.select_lesson(c, l, window, cx);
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
            if self.preview_open || self.viewing_file.is_some() {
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
                window.focus(&self.focus_handle, cx);
                cx.notify();
            } else if self.selector_open {
                self.selector_open = false;
                window.focus(&self.focus_handle, cx);
                cx.notify();
            } else if self.pinned_doc.is_some() {
                self.pinned_doc = None;
                window.focus(&self.focus_handle, cx);
                cx.notify();
            } else if self.viewing_file.is_some() {
                self.viewing_file = None;
                self.readonly_editor = None;
                self.pending_scroll_sync = true;
                window.focus(&self.focus_handle, cx);
                cx.notify();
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
                let len = self
                    .line_buffers
                    .get(self.cursor_line)
                    .map_or(0, |s| s.chars().count());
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
                let indent_len = self
                    .line_buffers
                    .get(self.cursor_line)
                    .map_or(0, |s| leading_spaces(s).chars().count());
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
                self.cursor_col = self
                    .line_buffers
                    .get(self.cursor_line)
                    .map_or(0, |s| s.chars().count());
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

    fn render_preview_overlay(
        &self,
        metrics: &LayoutMetrics,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let lesson = self.current_lesson();
        let backdrop_pad = if metrics.tier == ScreenTier::Compact {
            px(12.0)
        } else {
            px(24.0)
        };
        let card_pad = if metrics.tier == ScreenTier::Compact {
            px(12.0)
        } else {
            px(16.0)
        };

        div().absolute().inset_0().child(
            deferred(
                div()
                    .id("preview-backdrop")
                    .occlude()
                    .size_full()
                    .bg(rgba(0x05070bcc))
                    .flex()
                    .items_center()
                    .justify_center()
                    .p(backdrop_pad)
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
                            .w(px(metrics.preview_modal_w))
                            .h(px(metrics.preview_modal_h))
                            .p(card_pad)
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
                                    .gap_2()
                                    .pb_2()
                                    .border_b_1()
                                    .border_color(rgb(palette::BORDER_SUBTLE))
                                    .flex_shrink_0()
                                    .child(
                                        div()
                                            .flex()
                                            .flex_row()
                                            .items_center()
                                            .min_w_0()
                                            .flex_1()
                                            .gap_2()
                                            .child(
                                                Tag::success().outline().small().child("RUNNING"),
                                            )
                                            .child(
                                                div()
                                                    .min_w_0()
                                                    .truncate()
                                                    .text_sm()
                                                    .font_weight(FontWeight::SEMIBOLD)
                                                    .text_color(rgb(palette::TEXT_TYPED))
                                                    .child(format!(
                                                        "HELIO-OS · {} ({})",
                                                        lesson.title, lesson.active_file
                                                    )),
                                            ),
                                    )
                                    .child(
                                        Button::new("preview-close-btn")
                                            .secondary()
                                            .small()
                                            .icon(IconName::Close)
                                            .label("Close (Esc)")
                                            .on_click(cx.listener(|this, _, window, cx| {
                                                this.preview_open = false;
                                                window.focus(&this.focus_handle, cx);
                                                cx.notify();
                                            })),
                                    ),
                            )
                            .child(
                                div()
                                    .flex_1()
                                    .min_h_0()
                                    .min_w_0()
                                    .child(self.preview_view.clone()),
                            ),
                    ),
            )
            .with_priority(10),
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn render_line(
        &self,
        line_idx: usize,
        line: &LineSpec,
        is_readonly_view: bool,
        typing_doc: Option<&ActiveDoc>,
        hover_doc: Option<&ActiveDoc>,
        metrics: &LayoutMetrics,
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

        let active_skip_end_span = if !line.is_static && is_active_line {
            active_skip_run(&line.spans, self.cursor_col)
                .map(|(_, _, end_span_idx, _)| end_span_idx)
        } else {
            None
        };

        let mut span_elements = Vec::new();
        let mut col = 0usize;

        for (span_idx, span) in line.spans.iter().enumerate() {
            let mut char_elements = Vec::new();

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

                let char_pin_doc = span.doc.clone();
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
                            if let Some(doc) = &char_pin_doc {
                                this.pinned_doc = Some((line_idx, span_idx, doc.clone()));
                                this.last_trigger = TriggerSource::Pinned;
                            }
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

            if active_skip_end_span == Some(span_idx) {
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

            if let Some(doc) = &span.doc {
                let span_id: SharedString = format!("tok-{line_idx}-{span_idx}").into();
                let is_hovered = self
                    .hovered_doc
                    .as_ref()
                    .is_some_and(|(h_line, h_span, _)| *h_line == line_idx && *h_span == span_idx);
                let hover_for_span =
                    hover_doc.filter(|a| a.line_idx == line_idx && a.span_idx == span_idx);
                let typing_for_span = typing_doc.filter(|a| {
                    a.line_idx == line_idx && a.span_idx == span_idx && hover_for_span.is_none()
                });
                let hover_doc_clone = doc.clone();
                let pin_doc_clone = doc.clone();

                let token_el =
                    div()
                        .id(span_id)
                        .relative()
                        .flex()
                        .flex_row()
                        .rounded_sm()
                        .cursor_pointer()
                        .when(is_hovered, |el| el.bg(rgba(palette::ACCENT_CYAN_HOVER)))
                        .on_hover(cx.listener(move |this, hovered: &bool, _window, cx| {
                            if *hovered {
                                if !this.muted_docs.contains(hover_doc_clone.title.as_ref()) {
                                    this.hovered_doc =
                                        Some((line_idx, span_idx, hover_doc_clone.clone()));
                                    this.last_trigger = TriggerSource::Hover;
                                }
                            } else if this.hovered_doc.as_ref().is_some_and(
                                |(h_line, h_span, _)| *h_line == line_idx && *h_span == span_idx,
                            ) {
                                this.hovered_doc = None;
                            }
                            cx.notify();
                        }))
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |this, _, _, cx| {
                                cx.stop_propagation();
                                this.pinned_doc = Some((line_idx, span_idx, pin_doc_clone.clone()));
                                this.last_trigger = TriggerSource::Pinned;
                                cx.notify();
                            }),
                        )
                        .children(char_elements)
                        .when_some(typing_for_span, |el, active| {
                            el.child(self.render_tooltip(active, metrics, cx))
                        })
                        .when_some(hover_for_span, |el, active| {
                            el.child(self.render_tooltip(active, metrics, cx))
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
        let (err_col_w, line_num_w, _) = editor_gutter_metrics(self.code_font_px);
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
                    .w(px(err_col_w))
                    .flex_shrink_0()
                    .pt_0p5()
                    .text_size(px(line_num_px))
                    .font_weight(FontWeight::BOLD)
                    .text_color(rgb(palette::TEXT_ERROR))
                    .child(if line_has_error { "✕" } else { "" }),
            )
            .child(
                div()
                    .w(px(line_num_w))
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

    fn render_tooltip(
        &self,
        active: &ActiveDoc,
        metrics: &LayoutMetrics,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let (trigger_label, trigger_color) = match active.source {
            TriggerSource::Typing => ("[TYPING]", palette::ACCENT_CYAN),
            TriggerSource::Hover => ("[HOVER]", palette::ACCENT_PURPLE),
            TriggerSource::Pinned => ("[PINNED]", palette::ACCENT_EMERALD),
        };
        let is_typing = active.source == TriggerSource::Typing;
        let is_muted = self.muted_docs.contains(active.doc.title.as_ref());
        let title_key = active.doc.title.to_string();
        let badge_text = active.doc.badge.to_string();
        let title_text = active.doc.title.to_string();
        let summary_text = active.doc.summary.to_string();
        let priority = match active.source {
            TriggerSource::Typing => 1,
            TriggerSource::Hover => 3,
            TriggerSource::Pinned => 5,
        };
        let card_id: SharedString =
            format!("tip-{}-{}-{}", active.line_idx, active.span_idx, priority).into();
        let btn_id: SharedString =
            format!("mute-{}-{}-{}", active.line_idx, active.span_idx, priority).into();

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
                        .w(px(metrics.tooltip_w))
                        .max_w(px(metrics.tooltip_w))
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
                                                .child(badge_text),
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
                                    Button::new(btn_id)
                                        .secondary()
                                        .xsmall()
                                        .label(if is_muted { "Show on type" } else { "Got it" })
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            if !this.muted_docs.remove(&title_key) {
                                                this.muted_docs.insert(title_key.clone());
                                            }
                                            this.persist_progress();
                                            cx.notify();
                                        })),
                                ),
                        )
                        .child(
                            div()
                                .text_sm()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(rgb(palette::TEXT_TYPED))
                                .child(title_text),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(rgb(palette::TEXT_MUTED))
                                .child(summary_text),
                        ),
                )
                .with_priority(priority),
            )
    }
}

impl Render for CodeStepApp {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let metrics = LayoutMetrics::from_viewport(window.viewport_size());
        if (f32::from(window.rem_size()) - metrics.rem_px).abs() > 0.01 {
            window.set_rem_size(px(metrics.rem_px));
        }

        if !self.focused_once {
            self.focused_once = true;
            window.focus(&self.focus_handle, cx);
            if let Ok(slug) = std::env::var("CODESTEP_OPEN_COURSE")
                && self.installed_courses.iter().any(|c| c.slug == slug)
            {
                self.open_course(&slug, window, cx);
            }
        }

        if self.screen == AppScreen::Home || self.active_course.is_none() {
            return self.render_home(&metrics, cx).into_any_element();
        }

        // Smart auto-collapse when opening or resizing across narrow breakpoints,
        // without overriding manual user toggles within the same width band.
        let prev_w = self.last_viewport_width;
        let cur_w = metrics.vp_w;
        if (prev_w == 0.0 || prev_w >= LORE_AUTOCOLLAPSE_WIDTH) && cur_w < LORE_AUTOCOLLAPSE_WIDTH {
            self.lore_open = false;
        }
        if (prev_w == 0.0 || prev_w >= PROJECT_AUTOCOLLAPSE_WIDTH)
            && cur_w < PROJECT_AUTOCOLLAPSE_WIDTH
        {
            self.sidebar_open = false;
        }
        self.last_viewport_width = cur_w;

        if self.pending_scroll_sync {
            self.pending_scroll_sync = false;
            cx.on_next_frame(window, |this, _window, cx| {
                if this.sync_scrolloff() {
                    cx.notify();
                }
            });
        }
        if self.pending_terminal_scroll {
            self.pending_terminal_scroll = false;
            cx.on_next_frame(window, |this, _window, cx| {
                this.scroll_terminal_to_bottom();
                cx.notify();
            });
        }

        let project_root = self.active_course().project_root_name().to_string();
        let lesson_number = self.current_lesson().number.clone();
        let lesson_active_file = self.current_lesson().active_file.clone();
        let (_typed_len, _total, errors, _accuracy, done) = self.stats();
        let is_readonly = self.viewing_file.is_some();
        let displayed_file = self
            .viewing_file
            .clone()
            .unwrap_or_else(|| lesson_active_file.clone());
        let typing_doc = if is_readonly { None } else { self.typing_doc() };
        let inspect_doc = self.inspect_doc();

        let mut line_elements = Vec::new();
        if !is_readonly {
            for (line_idx, line) in self.current_lines.iter().enumerate() {
                line_elements.push(self.render_line(
                    line_idx,
                    line,
                    false,
                    typing_doc.as_ref(),
                    inspect_doc.as_ref(),
                    &metrics,
                    cx,
                ));
            }
        }

        let narrow_exclusive = cur_w < SINGLE_SIDEBAR_WIDTH;

        let code_card = div()
            .id("code-card")
            .size_full()
            .p(px(metrics.code_card_pad))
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
                    .gap_2()
                    .flex_shrink_0()
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .min_w_0()
                            .flex_1()
                            .gap_2()
                            .child(
                                div()
                                    .min_w_0()
                                    .truncate()
                                    .text_xs()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(if is_readonly {
                                        palette::ACCENT_AMBER
                                    } else {
                                        palette::ACCENT_CYAN
                                    }))
                                    .child(format!("{project_root}/{displayed_file}")),
                            )
                            .when(is_readonly, |row| {
                                let active = lesson_active_file.clone();
                                row.child(
                                    Button::new("back-to-active-file-btn")
                                        .primary()
                                        .xsmall()
                                        .icon(IconName::ArrowLeft)
                                        .label(format!("Back to {lesson_active_file}"))
                                        .on_click(cx.listener(move |this, _, window, cx| {
                                            this.open_project_file(&active, window, cx);
                                        })),
                                )
                            }),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .flex_shrink_0()
                            .gap_2()
                            .child(
                                ButtonGroup::new("code-zoom-group")
                                    .compact()
                                    .xsmall()
                                    .child(
                                        Button::new("zoom-out-btn")
                                            .secondary()
                                            .xsmall()
                                            .icon(IconName::Minus)
                                            .tooltip("Zoom out (⌃-)")
                                            .on_click(cx.listener(|this, _, window, cx| {
                                                this.zoom_out(cx);
                                                window.focus(&this.focus_handle, cx);
                                            })),
                                    )
                                    .child(
                                        Button::new("zoom-reset-btn")
                                            .secondary()
                                            .xsmall()
                                            .label(format!("{}px", self.code_font_px as u32))
                                            .tooltip("Reset zoom (⌃0)")
                                            .on_click(cx.listener(|this, _, window, cx| {
                                                this.zoom_reset(cx);
                                                window.focus(&this.focus_handle, cx);
                                            })),
                                    )
                                    .child(
                                        Button::new("zoom-in-btn")
                                            .secondary()
                                            .xsmall()
                                            .icon(IconName::Plus)
                                            .tooltip("Zoom in (⌃+)")
                                            .on_click(cx.listener(|this, _, window, cx| {
                                                this.zoom_in(cx);
                                                window.focus(&this.focus_handle, cx);
                                            })),
                                    ),
                            )
                            .child(if is_readonly {
                                Tag::warning().outline().small().child("READ-ONLY")
                            } else {
                                Tag::secondary().small().child("EDITING")
                            }),
                    ),
            )
            .child(if is_readonly && let Some(ed) = &self.readonly_editor {
                div()
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .text_size(px(self.code_font_px))
                    .child(
                        Editor::new(ed)
                            .readonly(true)
                            .bordered(false)
                            .appearance(false)
                            .h_full(),
                    )
                    .into_any_element()
            } else {
                div()
                    .relative()
                    .flex()
                    .flex_col()
                    .flex_1()
                    .min_h_0()
                    .min_w_0()
                    .child(
                        div()
                            .id("code-lines")
                            .flex_1()
                            .min_h_0()
                            .w_full()
                            .overflow_scroll()
                            .track_scroll(&self.code_scroll)
                            .flex()
                            .flex_col()
                            .pb(px((self.code_font_px * 1.85) * 5.0))
                            .children(line_elements),
                    )
                    .vertical_scrollbar(&self.code_scroll)
                    .into_any_element()
            })
            .when(done && errors == 0 && !is_readonly, |card| {
                card.child(
                    div()
                        .mt_3()
                        .pt_2p5()
                        .border_t_1()
                        .border_color(rgb(palette::BORDER_SUBTLE))
                        .flex()
                        .flex_row()
                        .flex_wrap()
                        .items_center()
                        .justify_between()
                        .gap_2()
                        .flex_shrink_0()
                        .child(
                            div()
                                .text_xs()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(rgb(palette::ACCENT_EMERALD))
                                .child(format!(
                                    "Lesson {} complete · 100% accuracy",
                                    lesson_number
                                )),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap_2()
                                .child(
                                    Button::new("inline-run-btn")
                                        .success()
                                        .small()
                                        .icon(IconName::Play)
                                        .on_click(cx.listener(|this, _, w, cx| {
                                            this.trigger_run(w, cx);
                                        }))
                                        .child(
                                            div()
                                                .flex()
                                                .flex_row()
                                                .items_center()
                                                .gap_1p5()
                                                .child("Run")
                                                .child(render_shortcut(
                                                    &["⌃", "↵"],
                                                    palette::ACCENT_EMERALD,
                                                )),
                                        ),
                                )
                                .when_some(self.next_lesson_target(), |row, (nc, nl, label)| {
                                    row.child(
                                        Button::new("inline-next-btn")
                                            .primary()
                                            .small()
                                            .on_click(cx.listener(move |this, _, w, cx| {
                                                this.select_lesson(nc, nl, w, cx);
                                            }))
                                            .child(
                                                div()
                                                    .flex()
                                                    .flex_row()
                                                    .items_center()
                                                    .gap_1p5()
                                                    .child(label)
                                                    .child(render_shortcut(
                                                        &["⌃", "."],
                                                        palette::ACCENT_CYAN,
                                                    )),
                                            ),
                                    )
                                }),
                        ),
                )
            });

        let h_split = h_resizable("workspace-h-split")
            .child(
                resizable_panel()
                    .visible(self.sidebar_open)
                    .fixed()
                    .size(px(metrics.project_sidebar_w))
                    .size_range(px(160.0)..px(360.0))
                    .when(self.sidebar_open, |p| p.child(self.render_sidebar(cx))),
            )
            .child(
                resizable_panel()
                    .size_range(px(320.0)..px(2600.0))
                    .child(code_card),
            )
            .child(
                resizable_panel()
                    .visible(self.lore_open)
                    .fixed()
                    .size(px(metrics.lore_sidebar_w))
                    .size_range(px(180.0)..px(420.0))
                    .when(self.lore_open, |p| {
                        p.child(self.render_lore_sidebar(self.current_lesson(), &metrics))
                    }),
            );

        let workspace_row = div()
            .flex()
            .flex_row()
            .size_full()
            .min_h_0()
            .min_w_0()
            .gap(px(metrics.panel_gap))
            .child(
                div()
                    .id("left-dock-rail")
                    .h_full()
                    .flex_shrink_0()
                    .flex()
                    .flex_col()
                    .items_center()
                    .pt_1()
                    .child(
                        div()
                            .id("sidebar-dock-tab")
                            .w(px(metrics.dock_tab_w))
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
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.sidebar_open = !this.sidebar_open;
                                if this.sidebar_open && narrow_exclusive {
                                    this.lore_open = false;
                                }
                                this.pending_scroll_sync = true;
                                window.focus(&this.focus_handle, cx);
                                cx.notify();
                            }))
                            .child(
                                Icon::new(if self.sidebar_open {
                                    IconName::FolderOpen
                                } else {
                                    IconName::Folder
                                })
                                .small()
                                .text_color(rgb(
                                    if self.sidebar_open {
                                        palette::ACCENT_CYAN
                                    } else {
                                        palette::TEXT_MUTED
                                    },
                                )),
                            )
                            .child(div().w(px(4.0)).h(px(14.0)).rounded_full().bg(rgb(
                                if self.sidebar_open {
                                    palette::ACCENT_CYAN
                                } else {
                                    palette::BORDER_BUTTON
                                },
                            ))),
                    ),
            )
            .child(div().flex_1().min_w_0().h_full().child(h_split))
            .child(
                div()
                    .id("right-dock-rail")
                    .h_full()
                    .flex_shrink_0()
                    .flex()
                    .flex_col()
                    .items_center()
                    .pt_1()
                    .child(
                        div()
                            .id("lore-dock-tab")
                            .w(px(metrics.dock_tab_w))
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
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.lore_open = !this.lore_open;
                                if this.lore_open && narrow_exclusive {
                                    this.sidebar_open = false;
                                }
                                this.pending_scroll_sync = true;
                                window.focus(&this.focus_handle, cx);
                                cx.notify();
                            }))
                            .child(Icon::new(IconName::BookOpen).small().text_color(rgb(
                                if self.lore_open {
                                    palette::ACCENT_PURPLE
                                } else {
                                    palette::TEXT_MUTED
                                },
                            )))
                            .child(div().w(px(4.0)).h(px(14.0)).rounded_full().bg(rgb(
                                if self.lore_open {
                                    palette::ACCENT_PURPLE
                                } else {
                                    palette::BORDER_BUTTON
                                },
                            ))),
                    ),
            );

        let main_area = v_resizable("workspace-v-split")
            .child(
                resizable_panel()
                    .size_range(px(180.0)..px(2000.0))
                    .child(workspace_row),
            )
            .child(
                resizable_panel()
                    .visible(self.terminal_open)
                    .fixed()
                    .size(px(metrics.terminal_h))
                    .size_range(px(120.0)..px(460.0))
                    .when(self.terminal_open, |p| {
                        p.child(self.render_terminal_drawer(cx))
                    }),
            );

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
            .p(px(metrics.root_pad))
            .gap(px(metrics.root_gap))
            .bg(rgb(palette::BG_WINDOW))
            .text_color(rgb(palette::TEXT_TYPED))
            .child(self.render_topbar(&metrics, cx))
            .child(div().flex_1().min_h_0().min_w_0().child(main_area))
            .child(
                div()
                    .flex()
                    .flex_row()
                    .flex_wrap()
                    .items_center()
                    .justify_between()
                    .gap_x_3()
                    .gap_y_1()
                    .flex_shrink_0()
                    .text_xs()
                    .text_color(rgb(palette::TEXT_FOOTER))
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .flex_wrap()
                            .items_center()
                            .gap_x_3()
                            .gap_y_1()
                            .child(shortcut_hint(&["⌃", ","], "Prev"))
                            .child(shortcut_hint(&["⌃", "."], "Next"))
                            .child(shortcut_hint(&["⌃", "↵"], "Run"))
                            .child(shortcut_hint(&["⌃", "~"], "Terminal"))
                            .when(!metrics.compact_footer, |row| {
                                row.child(shortcut_hint(&["⇥"], "Skip"))
                            }),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .flex_wrap()
                            .items_center()
                            .gap_x_3()
                            .gap_y_1()
                            .when(!metrics.compact_footer, |row| {
                                row.child(shortcut_hint(&["⌃", "W"], "Word"))
                            })
                            .child(shortcut_hint(&["⌃", "+/-"], "Zoom"))
                            .child(shortcut_hint(&["⎋"], "Dismiss")),
                    ),
            )
            .when(self.preview_open, |el| {
                el.child(self.render_preview_overlay(&metrics, cx))
            })
            .into_any_element()
    }
}

fn main() {
    let mut args = std::env::args().skip(1);
    if args.next().as_deref() == Some("--download")
        && let Some(slug) = args.next()
    {
        match download_course(&slug) {
            Ok(course) => {
                println!(
                    "Downloaded '{}' ({} chapters, {} lessons)",
                    course.title,
                    course.chapters.len(),
                    course.total_lessons()
                );
                return;
            }
            Err(err) => {
                eprintln!("error: {err}");
                std::process::exit(1);
            }
        }
    }

    application()
        .with_assets(gpui_kit_assets::Assets)
        .run(|cx: &mut App| {
            codestep::editor_kit::init_editor_kit(cx);
            let bounds = initial_window_bounds(cx);
            cx.open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    window_min_size: Some(MIN_WINDOW_SIZE),
                    titlebar: Some(TitlebarOptions {
                        title: Some("CodeStep".into()),
                        ..Default::default()
                    }),
                    app_id: Some("codestep".into()),
                    ..Default::default()
                },
                |window, cx| {
                    let view = cx.new(CodeStepApp::new);
                    cx.new(|cx| Root::new(view, window, cx))
                },
            )
            .unwrap();
            cx.activate(true);
        });
}
