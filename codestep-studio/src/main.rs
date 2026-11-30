mod local_store;
mod pr_helper;
mod preview_pane;
mod supabase_admin;
mod tree;

use codestep::curriculum::{EpisodeData, RunnerKind, SeasonData, parse_hex_color};
use codestep::editor_kit::{
    init_editor_kit, new_code_editor, new_multiline_input, new_single_line_input,
};
use codestep::glossary::{TokenDoc, palette};
use codestep::layout::{LayoutMetrics, MIN_WINDOW_SIZE, initial_window_bounds};
use codestep::sandbox::run_course_check;
use gpui::{
    App, Context, Entity, FocusHandle, FontWeight, KeyDownEvent, Render, SharedString,
    Subscription, TitlebarOptions, Window, WindowBounds, WindowOptions, div, prelude::*, px, rgb,
};
use gpui_component::alert::Alert;
use gpui_component::button::{Button, ButtonGroup, ButtonVariants as _};
use gpui_component::clipboard::Clipboard;
use gpui_component::input::{
    Editor, EditorState, Input, InputEvent, InputState, Textarea, TextareaState,
};
use gpui_component::notification::Notification;
use gpui_component::scroll::ScrollableElement as _;
use gpui_component::switch::Switch;
use gpui_component::tag::Tag;
use gpui_component::{IconName, Root, Sizable as _, WindowExt as _, h_resizable, resizable_panel};
use gpui_platform::application;
use local_store::{
    delete_local_course, import_public_catalog_courses, load_local_courses, save_local_course,
    validate_course,
};
use pr_helper::{create_course_pr, detect_gh_cli, manual_pr_instructions};
use std::borrow::Cow;
use std::collections::HashSet;
use supabase_admin::{
    AdminCourse, admin_config, delete_course, export_course_json, fetch_all_courses, save_course,
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum StudioMode {
    Admin,
    Contributor,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Selection {
    CourseSettings(usize),
    CourseGlossary(usize),
    Season {
        course_idx: usize,
        season_idx: usize,
    },
    Episode {
        course_idx: usize,
        season_idx: usize,
        ep_idx: usize,
    },
}

impl Selection {
    fn course_idx(self) -> usize {
        match self {
            Self::CourseSettings(c)
            | Self::CourseGlossary(c)
            | Self::Season { course_idx: c, .. }
            | Self::Episode { course_idx: c, .. } => c,
        }
    }
}

pub(crate) struct StudioApp {
    focus_handle: FocusHandle,
    mode: StudioMode,
    pr_creating: bool,
    pub(crate) courses: Vec<AdminCourse>,
    pub(crate) expanded_courses: HashSet<usize>,
    pub(crate) selection: Option<Selection>,
    pub(crate) dirty_courses: HashSet<String>,
    loading: bool,
    saving: bool,
    edit_revision: u64,
    status_banner: Option<(bool, SharedString)>,
    pending_toast: Option<(bool, SharedString)>,
    pending_pr_dialog: Option<(AdminCourse, bool)>,
    pub(crate) preview_hovered_doc: Option<TokenDoc>,
    pub(crate) compile_running: bool,
    pub(crate) compile_output: Option<(bool, SharedString)>,
    pending_input_load: bool,

    // Course Settings inputs (all gpui-component native widgets)
    c_slug: Entity<InputState>,
    c_title: Entity<InputState>,
    c_tagline: Entity<InputState>,
    c_description: Entity<TextareaState>,
    c_language: Entity<InputState>,
    c_difficulty: Entity<InputState>,
    c_accent: Entity<InputState>,
    c_project_name: Entity<InputState>,
    c_bin_name: Entity<InputState>,
    c_cargo_toml: Entity<EditorState>,

    // Season inputs
    s_number: Entity<InputState>,
    s_title: Entity<InputState>,

    // Episode inputs
    e_slug: Entity<InputState>,
    e_number: Entity<InputState>,
    e_title: Entity<InputState>,
    e_subtitle: Entity<InputState>,
    e_active_file: Entity<InputState>,
    e_project_files: Entity<InputState>,
    e_lore: Entity<TextareaState>,
    e_source: Entity<EditorState>,

    // Glossary inputs
    g_token: Entity<InputState>,
    g_badge: Entity<InputState>,
    g_title: Entity<InputState>,
    g_summary: Entity<TextareaState>,
    g_accent: Entity<InputState>,

    syncing_inputs: bool,
    _subs: Vec<Subscription>,
}

fn labeled_input(label: &'static str, state: &Entity<InputState>) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap_1()
        .flex_1()
        .min_w_0()
        .child(
            div()
                .text_xs()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgb(palette::TEXT_MUTED))
                .child(label),
        )
        .child(Input::new(state))
}

fn labeled_textarea(label: &'static str, state: &Entity<TextareaState>) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap_1()
        .flex_1()
        .min_w_0()
        .child(
            div()
                .text_xs()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgb(palette::TEXT_MUTED))
                .child(label),
        )
        .child(Textarea::new(state))
}

fn labeled_editor(label: &'static str, state: &Entity<EditorState>, height: f32) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap_1()
        .flex_1()
        .min_w_0()
        .child(
            div()
                .text_xs()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgb(palette::TEXT_MUTED))
                .child(label),
        )
        .child(div().w_full().h(px(height)).child(Editor::new(state)))
}

impl StudioApp {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let c_slug = new_single_line_input("e.g. rust-the-book", window, cx);
        let c_title = new_single_line_input("Course title", window, cx);
        let c_tagline = new_single_line_input("Short one-line tagline", window, cx);
        let c_description =
            new_multiline_input("Course catalog description", 3, 6, window, cx);
        let c_language = new_single_line_input("Rust", window, cx);
        let c_difficulty = new_single_line_input("Beginner -> Intermediate", window, cx);
        let c_accent = new_single_line_input("#22d3ee", window, cx);
        let c_project_name = new_single_line_input("project-name", window, cx);
        let c_bin_name = new_single_line_input("bin-name", window, cx);
        let c_cargo_toml = new_code_editor("toml", "[package]\nname = ...", window, cx);

        let s_number = new_single_line_input("01", window, cx);
        let s_title = new_single_line_input("Season title", window, cx);

        let e_slug = new_single_line_input("s1e01", window, cx);
        let e_number = new_single_line_input("01", window, cx);
        let e_title = new_single_line_input("Episode title", window, cx);
        let e_subtitle = new_single_line_input("Short subtitle", window, cx);
        let e_active_file = new_single_line_input("src/main.rs", window, cx);
        let e_project_files = new_single_line_input("Cargo.toml, src/main.rs", window, cx);
        let e_lore = new_multiline_input("Episode dialogue or intro", 3, 8, window, cx);
        let e_source = new_code_editor(
            "rust",
            "/// @static use std::io;\nfn main() {\n    println!(\"hi\");\n}",
            window,
            cx,
        );

        let g_token = new_single_line_input("e.g. Option", window, cx);
        let g_badge = new_single_line_input("e.g. STD ENUM", window, cx);
        let g_title = new_single_line_input("e.g. Option<T>", window, cx);
        let g_summary =
            new_multiline_input("Concise explanation shown in tooltip", 2, 5, window, cx);
        let g_accent = new_single_line_input("#38bdf8", window, cx);

        let watched_inputs = [
            &c_slug,
            &c_title,
            &c_tagline,
            &c_language,
            &c_difficulty,
            &c_accent,
            &c_project_name,
            &c_bin_name,
            &s_number,
            &s_title,
            &e_slug,
            &e_number,
            &e_title,
            &e_subtitle,
            &e_active_file,
            &e_project_files,
        ];
        let mut _subs: Vec<Subscription> = watched_inputs
            .into_iter()
            .map(|inp| {
                cx.subscribe(inp, |this, _, event: &InputEvent, cx| {
                    if matches!(event, InputEvent::Change) {
                        this.apply_inputs_to_model(cx);
                    }
                })
            })
            .collect();

        for ta in [&c_description, &e_lore] {
            _subs.push(cx.subscribe(ta, |this, _, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Change) {
                    this.apply_inputs_to_model(cx);
                }
            }));
        }

        for ed in [&c_cargo_toml, &e_source] {
            _subs.push(cx.subscribe(ed, |this, _, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Change) {
                    this.apply_inputs_to_model(cx);
                }
            }));
        }

        let mode = if admin_config().is_ok() {
            StudioMode::Admin
        } else {
            StudioMode::Contributor
        };

        let mut app = Self {
            focus_handle: cx.focus_handle(),
            mode,
            pr_creating: false,
            courses: Vec::new(),
            expanded_courses: HashSet::new(),
            selection: None,
            dirty_courses: HashSet::new(),
            loading: false,
            saving: false,
            edit_revision: 0,
            status_banner: None,
            pending_toast: None,
            pending_pr_dialog: None,
            preview_hovered_doc: None,
            compile_running: false,
            compile_output: None,
            pending_input_load: false,
            c_slug,
            c_title,
            c_tagline,
            c_description,
            c_language,
            c_difficulty,
            c_accent,
            c_project_name,
            c_bin_name,
            c_cargo_toml,
            s_number,
            s_title,
            e_slug,
            e_number,
            e_title,
            e_subtitle,
            e_active_file,
            e_project_files,
            e_lore,
            e_source,
            g_token,
            g_badge,
            g_title,
            g_summary,
            g_accent,
            syncing_inputs: false,
            _subs,
        };
        app.reload_courses(cx);
        app
    }

    fn reload_courses(&mut self, cx: &mut Context<Self>) {
        if self.loading {
            return;
        }
        let mode = self.mode;
        self.loading = true;
        self.status_banner = Some((
            true,
            match mode {
                StudioMode::Admin => "Loading courses from Supabase...".into(),
                StudioMode::Contributor => "Loading courses from local courses/*.json...".into(),
            },
        ));
        cx.notify();

        cx.spawn(async move |this, cx| {
            let res = cx
                .background_spawn(async move {
                    match mode {
                        StudioMode::Admin => fetch_all_courses(),
                        StudioMode::Contributor => load_local_courses(),
                    }
                })
                .await;
            let _ = this.update(cx, |view, cx| {
                view.loading = false;
                match res {
                    Ok(courses) => {
                        let count = courses.len();
                        view.courses = courses;
                        view.dirty_courses.clear();
                        view.expanded_courses.clear();
                        if !view.courses.is_empty() {
                            view.expanded_courses.insert(0);
                            view.select(Selection::CourseSettings(0), cx);
                        } else {
                            view.selection = None;
                        }
                        view.status_banner = Some((
                            true,
                            match mode {
                                StudioMode::Admin => {
                                    format!("Loaded {count} courses from Supabase.").into()
                                }
                                StudioMode::Contributor => format!(
                                    "Loaded {count} local courses from courses/ (Contributor Mode)."
                                )
                                .into(),
                            },
                        ));
                    }
                    Err(err) => {
                        view.status_banner = Some((false, err.into()));
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn pull_public_catalog(&mut self, cx: &mut Context<Self>) {
        if self.loading {
            return;
        }
        self.loading = true;
        self.status_banner = Some((
            true,
            "Importing published courses from public catalog into courses/...".into(),
        ));
        cx.notify();

        cx.spawn(async move |this, cx| {
            let res = cx
                .background_spawn(async move { import_public_catalog_courses() })
                .await;
            let _ = this.update(cx, |view, cx| {
                view.loading = false;
                match res {
                    Ok(courses) => {
                        let count = courses.len();
                        view.courses = courses;
                        view.dirty_courses.clear();
                        view.expanded_courses.clear();
                        if !view.courses.is_empty() {
                            view.expanded_courses.insert(0);
                            view.select(Selection::CourseSettings(0), cx);
                        } else {
                            view.selection = None;
                        }
                        view.status_banner = None;
                        view.pending_toast = Some((
                            true,
                            format!("Imported {count} published courses into courses/.").into(),
                        ));
                    }
                    Err(err) => {
                        let msg: SharedString = err.into();
                        view.status_banner = Some((false, msg.clone()));
                        view.pending_toast = Some((false, msg));
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn select(&mut self, sel: Selection, cx: &mut Context<Self>) {
        self.selection = Some(sel);
        self.compile_output = None;
        self.preview_hovered_doc = None;
        self.pending_input_load = true;
        cx.notify();
    }

    fn load_selection_into_inputs(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(sel) = self.selection else {
            return;
        };
        self.syncing_inputs = true;
        match sel {
            Selection::CourseSettings(c_idx) => {
                if let Some(c) = self.courses.get(c_idx) {
                    let b = &c.bundle;
                    let hex = c.accent_hex();
                    self.c_slug
                        .update(cx, |i, cx| i.set_value(b.slug.clone(), window, cx));
                    self.c_title
                        .update(cx, |i, cx| i.set_value(b.title.clone(), window, cx));
                    self.c_tagline
                        .update(cx, |i, cx| i.set_value(b.tagline.clone(), window, cx));
                    self.c_description
                        .update(cx, |i, cx| i.set_value(b.description.clone(), window, cx));
                    self.c_language
                        .update(cx, |i, cx| i.set_value(b.language.clone(), window, cx));
                    self.c_difficulty
                        .update(cx, |i, cx| i.set_value(b.difficulty.clone(), window, cx));
                    self.c_accent
                        .update(cx, |i, cx| i.set_value(hex, window, cx));
                    self.c_project_name.update(cx, |i, cx| {
                        i.set_value(
                            b.runner_config.project_name.clone().unwrap_or_default(),
                            window,
                            cx,
                        )
                    });
                    self.c_bin_name.update(cx, |i, cx| {
                        i.set_value(
                            b.runner_config.bin_name.clone().unwrap_or_default(),
                            window,
                            cx,
                        )
                    });
                    self.c_cargo_toml.update(cx, |e, cx| {
                        e.set_value(
                            b.runner_config.cargo_toml.clone().unwrap_or_default(),
                            window,
                            cx,
                        )
                    });
                }
            }
            Selection::CourseGlossary(_) => {
                self.g_token
                    .update(cx, |i, cx| i.set_value(String::new(), window, cx));
                self.g_badge
                    .update(cx, |i, cx| i.set_value(String::new(), window, cx));
                self.g_title
                    .update(cx, |i, cx| i.set_value(String::new(), window, cx));
                self.g_summary
                    .update(cx, |i, cx| i.set_value(String::new(), window, cx));
                self.g_accent
                    .update(cx, |i, cx| i.set_value(String::new(), window, cx));
            }
            Selection::Season {
                course_idx,
                season_idx,
            } => {
                if let Some(s) = self
                    .courses
                    .get(course_idx)
                    .and_then(|c| c.bundle.seasons.get(season_idx))
                {
                    self.s_number
                        .update(cx, |i, cx| i.set_value(s.number.clone(), window, cx));
                    self.s_title
                        .update(cx, |i, cx| i.set_value(s.title.clone(), window, cx));
                }
            }
            Selection::Episode {
                course_idx,
                season_idx,
                ep_idx,
            } => {
                if let Some(ep) = self
                    .courses
                    .get(course_idx)
                    .and_then(|c| c.bundle.seasons.get(season_idx))
                    .and_then(|s| s.episodes.get(ep_idx))
                {
                    self.e_slug
                        .update(cx, |i, cx| i.set_value(ep.id.clone(), window, cx));
                    self.e_number
                        .update(cx, |i, cx| i.set_value(ep.number.clone(), window, cx));
                    self.e_title
                        .update(cx, |i, cx| i.set_value(ep.title.clone(), window, cx));
                    self.e_subtitle
                        .update(cx, |i, cx| i.set_value(ep.subtitle.clone(), window, cx));
                    self.e_active_file.update(cx, |i, cx| {
                        i.set_value(ep.active_file.clone(), window, cx)
                    });
                    self.e_project_files.update(cx, |i, cx| {
                        i.set_value(ep.project_files.join(", "), window, cx)
                    });
                    self.e_lore
                        .update(cx, |i, cx| i.set_value(ep.lore.clone(), window, cx));
                    self.e_source
                        .update(cx, |e, cx| e.set_value(ep.source.clone(), window, cx));
                }
            }
        }
        self.syncing_inputs = false;
    }

    fn apply_inputs_to_model(&mut self, cx: &mut Context<Self>) {
        if self.syncing_inputs {
            return;
        }
        let Some(sel) = self.selection else {
            return;
        };
        let c_idx = sel.course_idx();
        if c_idx >= self.courses.len() {
            return;
        }

        match sel {
            Selection::CourseSettings(_) => {
                let slug = self.c_slug.read(cx).value().trim().to_string();
                let title = self.c_title.read(cx).value().to_string();
                let tagline = self.c_tagline.read(cx).value().to_string();
                let description = self.c_description.read(cx).value().to_string();
                let language = self.c_language.read(cx).value().to_string();
                let difficulty = self.c_difficulty.read(cx).value().to_string();
                let accent_raw = self.c_accent.read(cx).value().to_string();
                let proj = self.c_project_name.read(cx).value().trim().to_string();
                let bin = self.c_bin_name.read(cx).value().trim().to_string();
                let toml = self.c_cargo_toml.read(cx).value().to_string();

                let slug_taken = !slug.is_empty()
                    && self
                        .courses
                        .iter()
                        .enumerate()
                        .any(|(i, c)| i != c_idx && c.bundle.slug == slug);
                let old_slug = {
                    let course = &mut self.courses[c_idx];
                    if !slug.is_empty() && !slug_taken && course.bundle.slug != slug {
                        Some(std::mem::replace(&mut course.bundle.slug, slug))
                    } else {
                        None
                    }
                };
                if let Some(old_slug) = old_slug
                    && !self
                        .courses
                        .iter()
                        .enumerate()
                        .any(|(i, c)| i != c_idx && c.bundle.slug == old_slug)
                {
                    self.dirty_courses.remove(&old_slug);
                }
                let course = &mut self.courses[c_idx];
                course.bundle.title = title;
                course.bundle.tagline = tagline;
                course.bundle.description = description;
                course.bundle.language = language;
                course.bundle.difficulty = difficulty;
                course.bundle.accent_color =
                    parse_hex_color(&accent_raw, course.bundle.accent_color);
                course.bundle.runner_config.project_name =
                    if proj.is_empty() { None } else { Some(proj) };
                course.bundle.runner_config.bin_name =
                    if bin.is_empty() { None } else { Some(bin) };
                if toml.trim().is_empty() {
                    course.bundle.runner_config.cargo_toml = None;
                    course.bundle.runner_config.extra_files.remove("Cargo.toml");
                } else {
                    course.bundle.runner_config.cargo_toml = Some(toml.clone());
                    course
                        .bundle
                        .runner_config
                        .extra_files
                        .insert("Cargo.toml".to_string(), toml);
                }
            }
            Selection::CourseGlossary(_) => {}
            Selection::Season { season_idx, .. } => {
                let number = self.s_number.read(cx).value().trim().to_string();
                let title = self.s_title.read(cx).value().to_string();
                if let Some(s) = self.courses[c_idx].bundle.seasons.get_mut(season_idx) {
                    s.number = number;
                    s.title = title;
                }
            }
            Selection::Episode {
                season_idx, ep_idx, ..
            } => {
                let id = self.e_slug.read(cx).value().trim().to_string();
                let number = self.e_number.read(cx).value().trim().to_string();
                let title = self.e_title.read(cx).value().to_string();
                let subtitle = self.e_subtitle.read(cx).value().to_string();
                let active_file = self.e_active_file.read(cx).value().trim().to_string();
                let project_files: Vec<String> = self
                    .e_project_files
                    .read(cx)
                    .value()
                    .split(',')
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty())
                    .collect();
                let lore = self.e_lore.read(cx).value().to_string();
                let source = self.e_source.read(cx).value().to_string();

                if let Some(ep) = self.courses[c_idx]
                    .bundle
                    .seasons
                    .get_mut(season_idx)
                    .and_then(|s| s.episodes.get_mut(ep_idx))
                {
                    if !id.is_empty() {
                        ep.id = id;
                    }
                    ep.number = number;
                    ep.title = title;
                    ep.subtitle = subtitle;
                    ep.active_file = active_file;
                    ep.project_files = project_files;
                    ep.lore = lore;
                    ep.source = source;
                }
            }
        }

        let slug = self.courses[c_idx].bundle.slug.clone();
        self.mark_dirty(slug);
        cx.notify();
    }

    fn toggle_static_on_source_cursor(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !matches!(self.selection, Some(Selection::Episode { .. })) {
            return;
        }
        self.e_source.update(cx, |editor, cx| {
            let pos = editor.cursor_position();
            let row = pos.line as usize;
            let full = editor.value().to_string();
            let mut lines: Vec<String> = full.split('\n').map(String::from).collect();
            if row < lines.len() {
                let cur = &mut lines[row];
                if let Some(rest) = cur.strip_prefix("/// @static ") {
                    *cur = rest.to_string();
                } else if let Some(rest) = cur.strip_prefix("/// @static") {
                    *cur = rest.to_string();
                } else {
                    *cur = format!("/// @static {cur}");
                }
                editor.replace_all(lines.join("\n"), window, cx);
                editor.set_cursor_position(pos, window, cx);
            }
        });
    }

    fn mark_dirty(&mut self, slug: String) {
        self.edit_revision = self.edit_revision.wrapping_add(1);
        self.dirty_courses.insert(slug);
    }

    pub(crate) fn add_course(&mut self, cx: &mut Context<Self>) {
        let mut n = self.courses.len() + 1;
        let mut slug = format!("new-course-{n}");
        while self.courses.iter().any(|c| c.bundle.slug == slug) {
            n += 1;
            slug = format!("new-course-{n}");
        }
        let draft = AdminCourse::new_draft(slug.clone());
        self.courses.push(draft);
        let idx = self.courses.len() - 1;
        self.expanded_courses.insert(idx);
        self.mark_dirty(slug);
        self.select(Selection::CourseSettings(idx), cx);
    }

    pub(crate) fn delete_course_at(&mut self, c_idx: usize, cx: &mut Context<Self>) {
        let Some(course) = self.courses.get(c_idx) else {
            return;
        };
        let slug = course.bundle.slug.clone();
        let disk_slug = course.local_file_slug.clone();
        let remote_id = course.remote_id.clone();
        self.courses.remove(c_idx);
        self.expanded_courses = self
            .expanded_courses
            .iter()
            .filter_map(|&idx| {
                if idx == c_idx {
                    None
                } else if idx > c_idx {
                    Some(idx - 1)
                } else {
                    Some(idx)
                }
            })
            .collect();
        self.dirty_courses.remove(&slug);
        self.compile_output = None;
        self.preview_hovered_doc = None;
        self.selection = if self.courses.is_empty() {
            None
        } else {
            Some(Selection::CourseSettings(0))
        };
        self.pending_input_load = true;
        let mode = self.mode;
        if mode == StudioMode::Contributor && disk_slug.is_none() {
            self.status_banner = None;
            self.pending_toast = Some((true, format!("Removed unsaved draft '{slug}'.").into()));
            cx.notify();
            return;
        }
        let target_label = disk_slug.clone().unwrap_or_else(|| slug.clone());
        self.status_banner = Some((
            true,
            match mode {
                StudioMode::Admin => format!("Deleting '{slug}' from Supabase...").into(),
                StudioMode::Contributor => format!("Deleting courses/{target_label}.json...").into(),
            },
        ));
        cx.notify();

        cx.spawn(async move |this, cx| {
            let slug_bg = slug.clone();
            let disk_slug_bg = disk_slug.clone();
            let res = cx
                .background_spawn(async move {
                    match mode {
                        StudioMode::Admin => delete_course(remote_id.as_deref(), &slug_bg),
                        StudioMode::Contributor => match disk_slug_bg {
                            Some(ds) => delete_local_course(&ds),
                            None => Ok(()),
                        },
                    }
                })
                .await;
            let _ = this.update(cx, |view, cx| {
                match res {
                    Ok(()) => {
                        view.status_banner = None;
                        view.pending_toast = Some((
                            true,
                            match mode {
                                StudioMode::Admin => {
                                    format!("Deleted '{slug}' from Supabase.").into()
                                }
                                StudioMode::Contributor => {
                                    format!("Deleted local courses/{target_label}.json.").into()
                                }
                            },
                        ));
                    }
                    Err(err) => {
                        let msg: SharedString = err.into();
                        view.status_banner = Some((false, msg.clone()));
                        view.pending_toast = Some((false, msg));
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn add_season(&mut self, c_idx: usize, cx: &mut Context<Self>) {
        let Some(course) = self.courses.get_mut(c_idx) else {
            return;
        };
        let mut next_num = course.bundle.seasons.len() + 1;
        while course
            .bundle
            .seasons
            .iter()
            .any(|s| s.number == format!("{next_num:02}"))
        {
            next_num += 1;
        }
        course.bundle.seasons.push(SeasonData {
            number: format!("{next_num:02}"),
            title: format!("Season {next_num}"),
            episodes: Vec::new(),
        });
        let s_idx = course.bundle.seasons.len() - 1;
        let slug = course.bundle.slug.clone();
        self.mark_dirty(slug);
        self.select(
            Selection::Season {
                course_idx: c_idx,
                season_idx: s_idx,
            },
            cx,
        );
    }

    pub(crate) fn delete_season(&mut self, c_idx: usize, s_idx: usize, cx: &mut Context<Self>) {
        let Some(course) = self.courses.get_mut(c_idx) else {
            return;
        };
        if s_idx < course.bundle.seasons.len() {
            course.bundle.seasons.remove(s_idx);
            let slug = course.bundle.slug.clone();
            self.mark_dirty(slug);
            self.select(Selection::CourseSettings(c_idx), cx);
        }
    }

    pub(crate) fn move_season(
        &mut self,
        c_idx: usize,
        s_idx: usize,
        delta: isize,
        cx: &mut Context<Self>,
    ) {
        let Some(course) = self.courses.get_mut(c_idx) else {
            return;
        };
        let target = s_idx as isize + delta;
        if target < 0 || target as usize >= course.bundle.seasons.len() {
            return;
        }
        course.bundle.seasons.swap(s_idx, target as usize);
        let slug = course.bundle.slug.clone();
        self.mark_dirty(slug);
        self.select(
            Selection::Season {
                course_idx: c_idx,
                season_idx: target as usize,
            },
            cx,
        );
    }

    pub(crate) fn add_episode(&mut self, c_idx: usize, s_idx: usize, cx: &mut Context<Self>) {
        let Some(course) = self.courses.get_mut(c_idx) else {
            return;
        };
        let Some(season) = course.bundle.seasons.get_mut(s_idx) else {
            return;
        };
        let mut next_num = season.episodes.len() + 1;
        let mut ep_id = format!("s{}e{:02}", s_idx + 1, next_num);
        while season.episodes.iter().any(|e| e.id == ep_id) {
            next_num += 1;
            ep_id = format!("s{}e{:02}", s_idx + 1, next_num);
        }
        season.episodes.push(EpisodeData {
            id: ep_id,
            number: format!("{next_num:02}"),
            title: format!("Episode {next_num}"),
            subtitle: "Short episode subtitle".to_string(),
            active_file: "src/main.rs".to_string(),
            project_files: vec!["Cargo.toml".to_string(), "src/main.rs".to_string()],
            lore: "[Intro]\n\nDescribe what the learner will build.".to_string(),
            source: "fn main() {\n    println!(\"step\");\n}".to_string(),
        });
        let ep_idx = season.episodes.len() - 1;
        let slug = course.bundle.slug.clone();
        self.mark_dirty(slug);
        self.select(
            Selection::Episode {
                course_idx: c_idx,
                season_idx: s_idx,
                ep_idx,
            },
            cx,
        );
    }

    pub(crate) fn delete_episode(
        &mut self,
        c_idx: usize,
        s_idx: usize,
        ep_idx: usize,
        cx: &mut Context<Self>,
    ) {
        let Some(course) = self.courses.get_mut(c_idx) else {
            return;
        };
        if let Some(season) = course.bundle.seasons.get_mut(s_idx)
            && ep_idx < season.episodes.len()
        {
            season.episodes.remove(ep_idx);
            let slug = course.bundle.slug.clone();
            self.mark_dirty(slug);
            self.select(
                Selection::Season {
                    course_idx: c_idx,
                    season_idx: s_idx,
                },
                cx,
            );
        }
    }

    pub(crate) fn move_episode(
        &mut self,
        c_idx: usize,
        s_idx: usize,
        ep_idx: usize,
        delta: isize,
        cx: &mut Context<Self>,
    ) {
        let Some(course) = self.courses.get_mut(c_idx) else {
            return;
        };
        let Some(season) = course.bundle.seasons.get_mut(s_idx) else {
            return;
        };
        let target = ep_idx as isize + delta;
        if target < 0 || target as usize >= season.episodes.len() {
            return;
        }
        season.episodes.swap(ep_idx, target as usize);
        let slug = course.bundle.slug.clone();
        self.mark_dirty(slug);
        self.select(
            Selection::Episode {
                course_idx: c_idx,
                season_idx: s_idx,
                ep_idx: target as usize,
            },
            cx,
        );
    }

    pub(crate) fn confirm_delete_course(
        &mut self,
        c_idx: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some((slug, title, disk_slug)) = self.courses.get(c_idx).map(|c| {
            (
                c.bundle.slug.clone(),
                c.bundle.title.clone(),
                c.local_file_slug.clone(),
            )
        }) else {
            return;
        };
        let desc = match self.mode {
            StudioMode::Admin => {
                "This removes the course from Supabase and cannot be undone.".to_string()
            }
            StudioMode::Contributor => match disk_slug {
                Some(ds) => {
                    format!("This deletes the local courses/{ds}.json file in your checkout.")
                }
                None => "This removes this unsaved draft course from Studio.".to_string(),
            },
        };
        let entity = cx.entity().downgrade();
        window.open_alert_dialog(cx, move |alert, _, _| {
            let entity = entity.clone();
            let slug = slug.clone();
            let desc = desc.clone();
            alert
                .confirm()
                .title(format!("Delete course \"{title}\"?"))
                .description(desc)
                .on_ok(move |_, _, cx| {
                    let _ = entity.update(cx, |this, cx| {
                        if let Some(idx) = this.courses.iter().position(|c| c.bundle.slug == slug) {
                            this.delete_course_at(idx, cx);
                        }
                    });
                    true
                })
        });
    }

    pub(crate) fn confirm_delete_season(
        &mut self,
        c_idx: usize,
        s_idx: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some((course_slug, season_num, season_title)) = self.courses.get(c_idx).and_then(|c| {
            c.bundle
                .seasons
                .get(s_idx)
                .map(|s| (c.bundle.slug.clone(), s.number.clone(), s.title.clone()))
        }) else {
            return;
        };
        let label = format!("S{season_num} · {season_title}");
        let entity = cx.entity().downgrade();
        window.open_alert_dialog(cx, move |alert, _, _| {
            let entity = entity.clone();
            let course_slug = course_slug.clone();
            let season_num = season_num.clone();
            let season_title = season_title.clone();
            alert
                .confirm()
                .title(format!("Delete season \"{label}\"?"))
                .description("All episodes inside this season will be removed.")
                .on_ok(move |_, _, cx| {
                    let _ = entity.update(cx, |this, cx| {
                        if let Some(ci) = this
                            .courses
                            .iter()
                            .position(|c| c.bundle.slug == course_slug)
                            && let Some(si) = this.courses[ci]
                                .bundle
                                .seasons
                                .iter()
                                .position(|s| s.number == season_num && s.title == season_title)
                        {
                            this.delete_season(ci, si, cx);
                        }
                    });
                    true
                })
        });
    }

    pub(crate) fn confirm_delete_episode(
        &mut self,
        c_idx: usize,
        s_idx: usize,
        ep_idx: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some((course_slug, season_num, ep_id, label)) = self.courses.get(c_idx).and_then(|c| {
            let season = c.bundle.seasons.get(s_idx)?;
            let ep = season.episodes.get(ep_idx)?;
            Some((
                c.bundle.slug.clone(),
                season.number.clone(),
                ep.id.clone(),
                format!("E{} · {}", ep.number, ep.title),
            ))
        }) else {
            return;
        };
        let entity = cx.entity().downgrade();
        window.open_alert_dialog(cx, move |alert, _, _| {
            let entity = entity.clone();
            let course_slug = course_slug.clone();
            let season_num = season_num.clone();
            let ep_id = ep_id.clone();
            alert
                .confirm()
                .title(format!("Delete episode \"{label}\"?"))
                .description("This removes the episode from the current season.")
                .on_ok(move |_, _, cx| {
                    let _ = entity.update(cx, |this, cx| {
                        if let Some(ci) = this
                            .courses
                            .iter()
                            .position(|c| c.bundle.slug == course_slug)
                            && let Some(si) = this.courses[ci]
                                .bundle
                                .seasons
                                .iter()
                                .position(|s| s.number == season_num)
                            && let Some(ei) = this.courses[ci].bundle.seasons[si]
                                .episodes
                                .iter()
                                .position(|e| e.id == ep_id)
                        {
                            this.delete_episode(ci, si, ei, cx);
                        }
                    });
                    true
                })
        });
    }

    fn save_selected_course(&mut self, cx: &mut Context<Self>) {
        if self.saving {
            return;
        }
        let Some(sel) = self.selection else {
            return;
        };
        let c_idx = sel.course_idx();
        let Some(course) = self.courses.get(c_idx).cloned() else {
            return;
        };
        let slug = course.bundle.slug.clone();
        let local_id = course.local_id;
        let save_rev = self.edit_revision;
        let mode = self.mode;

        if mode == StudioMode::Contributor {
            if let Err(err) = validate_course(&course) {
                let msg: SharedString = err.into();
                self.status_banner = Some((false, msg.clone()));
                self.pending_toast = Some((false, msg));
                cx.notify();
                return;
            }
            match save_local_course(&course) {
                Ok(path) => {
                    if let Some(c) = self.courses.iter_mut().find(|c| c.local_id == local_id) {
                        c.local_file_slug = Some(slug.clone());
                    }
                    self.dirty_courses.remove(&slug);
                    self.status_banner = None;
                    self.pending_toast = Some((
                        true,
                        format!("Saved {} — ready to Create Pull Request!", path.display()).into(),
                    ));
                }
                Err(err) => {
                    let msg: SharedString = err.into();
                    self.status_banner = Some((false, msg.clone()));
                    self.pending_toast = Some((false, msg));
                }
            }
            cx.notify();
            return;
        }

        self.saving = true;
        self.status_banner = Some((true, format!("Saving '{slug}' to Supabase...").into()));
        cx.notify();

        cx.spawn(async move |this, cx| {
            let res = cx
                .background_spawn(async move { save_course(&course) })
                .await;
            let _ = this.update(cx, |view, cx| {
                view.saving = false;
                match res {
                    Ok(remote_id) => {
                        if let Some(c) = view.courses.iter_mut().find(|c| c.local_id == local_id) {
                            c.remote_id = Some(remote_id);
                        }
                        if view.edit_revision == save_rev {
                            view.dirty_courses.remove(&slug);
                        }
                        view.status_banner = None;
                        view.pending_toast =
                            Some((true, format!("Saved '{slug}' to Supabase!").into()));
                    }
                    Err(err) => {
                        let msg: SharedString = err.into();
                        view.status_banner = Some((false, msg.clone()));
                        view.pending_toast = Some((false, msg));
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn sync_selected_to_repo(&mut self, cx: &mut Context<Self>) {
        let Some(sel) = self.selection else {
            return;
        };
        let c_idx = sel.course_idx();
        let Some(course) = self.courses.get(c_idx) else {
            return;
        };
        if let Err(err) = validate_course(course) {
            let msg: SharedString = err.into();
            self.status_banner = Some((false, msg.clone()));
            self.pending_toast = Some((false, msg));
            cx.notify();
            return;
        }
        let slug = course.bundle.slug.clone();
        match save_local_course(course) {
            Ok(path) => {
                if let Some(c) = self.courses.get_mut(c_idx) {
                    c.local_file_slug = Some(slug);
                }
                self.status_banner = None;
                self.pending_toast = Some((true, format!("Wrote {}", path.display()).into()));
            }
            Err(err) => {
                let msg: SharedString = err.into();
                self.status_banner = Some((false, msg.clone()));
                self.pending_toast = Some((false, msg));
            }
        }
        cx.notify();
    }

    fn start_create_pr(&mut self, course: AdminCourse, cx: &mut Context<Self>) {
        if self.pr_creating {
            return;
        }
        let slug = course.bundle.slug.clone();
        let local_id = course.local_id;
        let save_rev = self.edit_revision;
        self.pr_creating = true;
        self.status_banner = Some((
            true,
            format!("Creating GitHub Pull Request for '{slug}'...").into(),
        ));
        cx.notify();

        cx.spawn(async move |this, cx| {
            let res = cx
                .background_spawn(async move { create_course_pr(&course) })
                .await;
            let _ = this.update(cx, |view, cx| {
                view.pr_creating = false;
                match res {
                    Ok(pr_url) => {
                        if let Some(c) = view.courses.iter_mut().find(|c| c.local_id == local_id) {
                            c.local_file_slug = Some(slug.clone());
                        }
                        if view.edit_revision == save_rev {
                            view.dirty_courses.remove(&slug);
                        }
                        let msg: SharedString = format!("Pull Request ready: {pr_url}").into();
                        view.status_banner = Some((true, msg.clone()));
                        view.pending_toast = Some((true, msg));
                    }
                    Err(err) => {
                        let msg: SharedString = err.into();
                        view.status_banner = Some((false, msg.clone()));
                        view.pending_toast = Some((false, msg));
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn prepare_pr_dialog(&mut self, cx: &mut Context<Self>) {
        if self.pr_creating {
            return;
        }
        let Some(sel) = self.selection else {
            return;
        };
        let c_idx = sel.course_idx();
        let Some(course) = self.courses.get(c_idx).cloned() else {
            return;
        };
        if let Err(err) = validate_course(&course) {
            let msg: SharedString = err.into();
            self.status_banner = Some((false, msg.clone()));
            self.pending_toast = Some((false, msg));
            cx.notify();
            return;
        }
        if let Err(err) = save_local_course(&course) {
            let msg: SharedString = err.into();
            self.status_banner = Some((false, msg.clone()));
            self.pending_toast = Some((false, msg));
            cx.notify();
            return;
        }
        let slug = course.bundle.slug.clone();
        if let Some(c) = self.courses.get_mut(c_idx) {
            c.local_file_slug = Some(slug.clone());
        }
        self.dirty_courses.remove(&slug);
        self.pr_creating = true;
        cx.notify();

        // Preserve pre-save `course.local_file_slug` on `pr_course` so `create_course_pr`
        // can still stage a tracked old file's deletion if the course slug was renamed.
        let pr_course = course;
        cx.spawn(async move |this, cx| {
            let has_gh = cx.background_spawn(async move { detect_gh_cli() }).await;
            let _ = this.update(cx, |view, cx| {
                view.pr_creating = false;
                view.pending_pr_dialog = Some((pr_course, has_gh));
                cx.notify();
            });
        })
        .detach();
    }

    fn show_pr_dialog(
        &self,
        course: AdminCourse,
        has_gh: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let instructions: SharedString =
            manual_pr_instructions(&course.bundle.slug, &course.bundle.title).into();
        let title_str = course.bundle.title.clone();
        let entity = cx.entity().downgrade();

        window.open_dialog(cx, move |dialog, _, _| {
            let instructions_copy = instructions.clone();
            let instructions_view = instructions.clone();
            let course_for_pr = course.clone();
            let entity = entity.clone();

            dialog
                .title(format!("Submit \"{title_str}\" via Pull Request"))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_3()
                        .child(
                            div()
                                .text_xs()
                                .text_color(rgb(palette::TEXT_MUTED))
                                .child(if has_gh {
                                    "Saved to courses/. Click 'Push & Create PR' to create a branch, commit, push to your fork, and open a PR with GitHub CLI — or copy the git commands below:"
                                } else {
                                    "Saved to courses/. GitHub CLI (`gh`) is not authenticated, so run these commands to open your Pull Request:"
                                }),
                        )
                        .child(
                            div()
                                .p_3()
                                .rounded_lg()
                                .bg(rgb(0x090b0f))
                                .border_1()
                                .border_color(rgb(palette::BORDER_SUBTLE))
                                .font_family("JetBrainsMono Nerd Font")
                                .text_xs()
                                .text_color(rgb(palette::TEXT_TYPED))
                                .child(instructions_view),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .items_center()
                                .justify_between()
                                .gap_2()
                                .child(
                                    Clipboard::new("st-copy-pr-cmds")
                                        .value(instructions_copy)
                                        .label("Copy Git Commands"),
                                )
                                .when(has_gh, |row| {
                                    row.child(
                                        Button::new("st-auto-pr-btn")
                                            .success()
                                            .small()
                                            .icon(IconName::ExternalLink)
                                            .label("Push & Create PR (gh)")
                                            .on_click(move |_, window, cx| {
                                                window.close_dialog(cx);
                                                let _ = entity.update(cx, |this, cx| {
                                                    this.start_create_pr(course_for_pr.clone(), cx);
                                                });
                                            }),
                                    )
                                }),
                        ),
                )
        });
    }

    fn bump_selected_version(&mut self, cx: &mut Context<Self>) {
        let Some(sel) = self.selection else {
            return;
        };
        let c_idx = sel.course_idx();
        if let Some(course) = self.courses.get_mut(c_idx) {
            course.bundle.version += 1;
            let v = course.bundle.version;
            let slug = course.bundle.slug.clone();
            self.mark_dirty(slug);
            self.pending_toast = Some((
                true,
                format!("Bumped version to v{v}. Click Save to publish update.").into(),
            ));
            cx.notify();
        }
    }

    fn export_selected_json(&mut self, cx: &mut Context<Self>) {
        let Some(sel) = self.selection else {
            return;
        };
        let Some(course) = self.courses.get(sel.course_idx()) else {
            return;
        };
        match export_course_json(course) {
            Ok(path) => {
                self.pending_toast = Some((true, format!("Exported {}", path.display()).into()));
            }
            Err(err) => {
                let msg: SharedString = err.into();
                self.status_banner = Some((false, msg.clone()));
                self.pending_toast = Some((false, msg));
            }
        }
        cx.notify();
    }

    pub(crate) fn run_test_compile(
        &mut self,
        c_idx: usize,
        s_idx: usize,
        ep_idx: usize,
        cx: &mut Context<Self>,
    ) {
        if self.compile_running {
            return;
        }
        let Some(course) = self.courses.get(c_idx) else {
            return;
        };
        let Some(ep) = course
            .bundle
            .seasons
            .get(s_idx)
            .and_then(|s| s.episodes.get(ep_idx))
        else {
            return;
        };

        let slug = course.bundle.slug.clone();
        let runner_kind = course.bundle.runner_kind;
        let runner_config = course.bundle.runner_config.clone();
        let ep_title = ep.title.clone();
        let clean_source: String = ep
            .source
            .lines()
            .map(|l| {
                let t = l.trim_start();
                if let Some(rest) = t.strip_prefix("/// @static") {
                    rest.strip_prefix(' ').unwrap_or(rest)
                } else {
                    l
                }
            })
            .collect::<Vec<_>>()
            .join("\n");
        let is_bin = clean_source.contains("fn main()");

        self.compile_running = true;
        self.compile_output = Some((true, "Running cargo check/run...".into()));
        cx.notify();

        cx.spawn(async move |this, cx| {
            let res = cx
                .background_spawn(async move {
                    run_course_check(
                        &slug,
                        runner_kind,
                        &runner_config,
                        &clean_source,
                        is_bin,
                        &ep_title,
                    )
                })
                .await;
            let _ = this.update(cx, |view, cx| {
                view.compile_running = false;
                let still_selected = view.selection
                    == Some(Selection::Episode {
                        course_idx: c_idx,
                        season_idx: s_idx,
                        ep_idx,
                    });
                if still_selected {
                    view.compile_output = Some((res.ok, res.output.into()));
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn save_glossary_entry(&mut self, c_idx: usize, cx: &mut Context<Self>) {
        let token = self.g_token.read(cx).value().trim().to_string();
        if token.is_empty() {
            self.status_banner = Some((false, "Token key cannot be empty.".into()));
            cx.notify();
            return;
        }
        let badge = self.g_badge.read(cx).value().trim().to_string();
        let title = self.g_title.read(cx).value().trim().to_string();
        let summary = self.g_summary.read(cx).value().trim().to_string();
        let accent = parse_hex_color(self.g_accent.read(cx).value().as_ref(), palette::ACCENT_CYAN);

        if let Some(course) = self.courses.get_mut(c_idx) {
            course.bundle.glossary.insert(
                token.clone(),
                TokenDoc {
                    badge: Cow::Owned(if badge.is_empty() {
                        "TOKEN".to_string()
                    } else {
                        badge
                    }),
                    title: Cow::Owned(if title.is_empty() {
                        token.clone()
                    } else {
                        title
                    }),
                    summary: Cow::Owned(summary),
                    accent,
                },
            );
            let slug = course.bundle.slug.clone();
            self.mark_dirty(slug);
            self.status_banner = Some((true, format!("Saved glossary token '{token}'.").into()));
            cx.notify();
        }
    }

    fn handle_global_key(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let mods = &event.keystroke.modifiers;
        if (mods.control || mods.platform) && !mods.alt {
            match event.keystroke.key.as_str() {
                "s" => self.save_selected_course(cx),
                "/" => self.toggle_static_on_source_cursor(window, cx),
                _ => {}
            }
        }
    }

    fn render_center_pane(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let Some(sel) = self.selection else {
            return div()
                .flex_1()
                .h_full()
                .p_6()
                .rounded_xl()
                .bg(rgb(palette::BG_CARD))
                .border_1()
                .border_color(rgb(palette::BORDER_SUBTLE))
                .flex()
                .items_center()
                .justify_center()
                .text_sm()
                .text_color(rgb(palette::TEXT_DIM))
                .child("Select a course, season, or episode on the left — or click + Course.")
                .into_any_element();
        };

        let body: gpui::AnyElement = match sel {
            Selection::CourseSettings(c_idx) => {
                let course = &self.courses[c_idx];
                let published = course.published;
                let runner = course.bundle.runner_kind;
                let accent = course.bundle.accent_color;
                let version = course.bundle.version;

                div()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .justify_between()
                            .child(
                                div()
                                    .text_sm()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(palette::TEXT_TYPED))
                                    .child(format!("Course Settings · v{version}")),
                            )
                            .child(
                                Switch::new("st-toggle-pub")
                                    .small()
                                    .checked(published)
                                    .label(if published { "Published (Live)" } else { "Draft" })
                                    .on_click(cx.listener(move |this, checked: &bool, _, cx| {
                                        if let Some(c) = this.courses.get_mut(c_idx) {
                                            c.published = *checked;
                                            let slug = c.bundle.slug.clone();
                                            this.mark_dirty(slug);
                                            cx.notify();
                                        }
                                    })),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .gap_3()
                            .child(labeled_input("Slug", &self.c_slug))
                            .child(labeled_input("Title", &self.c_title)),
                    )
                    .child(labeled_input("Tagline", &self.c_tagline))
                    .child(labeled_textarea("Description", &self.c_description))
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_end()
                            .gap_3()
                            .child(labeled_input("Language", &self.c_language))
                            .child(labeled_input("Difficulty", &self.c_difficulty))
                            .child(labeled_input("Accent Hex", &self.c_accent))
                            .child(
                                div()
                                    .w(px(28.0))
                                    .h(px(28.0))
                                    .rounded_md()
                                    .bg(rgb(accent))
                                    .border_1()
                                    .border_color(rgb(palette::BORDER_BUTTON))
                                    .flex_shrink_0(),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .child(
                                div()
                                    .text_xs()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(palette::TEXT_MUTED))
                                    .child("Runner Kind"),
                            )
                            .child(
                                ButtonGroup::new("st-runner-group").small().children(
                                    [
                                        (RunnerKind::RustCli, "rust_cli (cargo run)"),
                                        (RunnerKind::RustGpui, "rust_gpui (cargo check + preview)"),
                                        (RunnerKind::None, "none (typing only)"),
                                    ]
                                    .into_iter()
                                    .map(|(rk, label)| {
                                        let active = runner == rk;
                                        let id: SharedString = format!("st-rk-{label}").into();
                                        let btn = Button::new(id)
                                            .small()
                                            .label(label)
                                            .on_click(cx.listener(move |this, _, _, cx| {
                                                if let Some(c) = this.courses.get_mut(c_idx) {
                                                    c.bundle.runner_kind = rk;
                                                    let slug = c.bundle.slug.clone();
                                                    this.mark_dirty(slug);
                                                    cx.notify();
                                                }
                                            }));
                                        if active { btn.primary() } else { btn.secondary() }
                                    }),
                                ),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .gap_3()
                            .child(labeled_input("Project Name", &self.c_project_name))
                            .child(labeled_input("Binary Name", &self.c_bin_name)),
                    )
                    .child(labeled_editor("Sandbox Cargo.toml", &self.c_cargo_toml, 190.0))
                    .into_any_element()
            }
            Selection::CourseGlossary(c_idx) => {
                let mut keys: Vec<String> = self.courses[c_idx]
                    .bundle
                    .glossary
                    .keys()
                    .cloned()
                    .collect();
                keys.sort();

                let token_rows: Vec<gpui::AnyElement> = keys
                    .into_iter()
                    .map(|k| {
                        let doc = self.courses[c_idx].bundle.glossary[&k].clone();
                        let edit_key = k.clone();
                        let del_key = k.clone();
                        let doc_for_edit = doc.clone();
                        let row_id: SharedString = format!("st-g-row-{k}").into();
                        let del_id: SharedString = format!("st-g-del-{k}").into();

                        div()
                            .id(row_id)
                            .p_2()
                            .rounded_md()
                            .bg(rgb(0x111622))
                            .border_1()
                            .border_color(rgb(palette::BORDER_SUBTLE))
                            .cursor_pointer()
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.g_token.update(cx, |i, cx| {
                                    i.set_value(edit_key.clone(), window, cx)
                                });
                                this.g_badge.update(cx, |i, cx| {
                                    i.set_value(doc_for_edit.badge.to_string(), window, cx)
                                });
                                this.g_title.update(cx, |i, cx| {
                                    i.set_value(doc_for_edit.title.to_string(), window, cx)
                                });
                                this.g_summary.update(cx, |i, cx| {
                                    i.set_value(doc_for_edit.summary.to_string(), window, cx)
                                });
                                this.g_accent.update(cx, |i, cx| {
                                    i.set_value(
                                        format!("#{:06x}", doc_for_edit.accent & 0x00ff_ffff),
                                        window,
                                        cx,
                                    )
                                });
                            }))
                            .flex()
                            .flex_row()
                            .items_center()
                            .justify_between()
                            .gap_2()
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .min_w_0()
                                    .flex_1()
                                    .gap_0p5()
                                    .child(
                                        div()
                                            .flex()
                                            .flex_row()
                                            .items_center()
                                            .gap_1p5()
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .font_weight(FontWeight::SEMIBOLD)
                                                    .text_color(rgb(doc.accent))
                                                    .child(k),
                                            )
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .text_color(rgb(palette::TEXT_DIM))
                                                    .child(format!("[{}]", doc.badge)),
                                            ),
                                    )
                                    .child(
                                        div()
                                            .truncate()
                                            .text_xs()
                                            .text_color(rgb(palette::TEXT_MUTED))
                                            .child(doc.summary.to_string()),
                                    ),
                            )
                            .child(
                                Button::new(del_id)
                                    .ghost()
                                    .xsmall()
                                    .icon(IconName::Close)
                                    .tooltip("Remove glossary token")
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        cx.stop_propagation();
                                        if let Some(c) = this.courses.get_mut(c_idx) {
                                            c.bundle.glossary.remove(&del_key);
                                            let slug = c.bundle.slug.clone();
                                            this.mark_dirty(slug);
                                            cx.notify();
                                        }
                                    })),
                            )
                            .into_any_element()
                    })
                    .collect();

                div()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .child(
                        div()
                            .text_sm()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(palette::TEXT_TYPED))
                            .child("Course Glossary Tokens (click a token below to edit)"),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .gap_2()
                            .child(labeled_input("Token Key", &self.g_token))
                            .child(labeled_input("Badge", &self.g_badge))
                            .child(labeled_input("Accent Hex", &self.g_accent)),
                    )
                    .child(labeled_input("Display Title", &self.g_title))
                    .child(labeled_textarea("Tooltip Summary", &self.g_summary))
                    .child(
                        div().flex().flex_row().child(
                            Button::new("st-save-gloss-btn")
                                .primary()
                                .small()
                                .icon(IconName::Plus)
                                .label("Add / Update Token")
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.save_glossary_entry(c_idx, cx);
                                })),
                        ),
                    )
                    .child(div().flex().flex_col().gap_1p5().children(token_rows))
                    .into_any_element()
            }
            Selection::Season { .. } => div()
                .flex()
                .flex_col()
                .gap_3()
                .child(
                    div()
                        .text_sm()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(palette::TEXT_TYPED))
                        .child("Season Settings"),
                )
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .gap_3()
                        .child(labeled_input("Number (e.g. 01)", &self.s_number))
                        .child(labeled_input("Season Title", &self.s_title)),
                )
                .into_any_element(),
            Selection::Episode { .. } => div()
                .flex()
                .flex_col()
                .gap_3()
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .gap_2()
                        .child(labeled_input("Episode Slug", &self.e_slug))
                        .child(labeled_input("Number", &self.e_number))
                        .child(labeled_input("Active File", &self.e_active_file)),
                )
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .gap_2()
                        .child(labeled_input("Title", &self.e_title))
                        .child(labeled_input("Subtitle", &self.e_subtitle)),
                )
                .child(labeled_input(
                    "Project Files (comma-separated)",
                    &self.e_project_files,
                ))
                .child(labeled_textarea("Lore / Context", &self.e_lore))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_1()
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .items_center()
                                .justify_between()
                                .child(
                                    div()
                                        .text_xs()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(rgb(palette::TEXT_MUTED))
                                        .child(
                                            "Source Code (prefix static lines with /// @static)",
                                        ),
                                )
                                .child(
                                    Button::new("st-toggle-static-btn")
                                        .secondary()
                                        .xsmall()
                                        .label("Toggle /// @static (⌃/)")
                                        .on_click(cx.listener(|this, _, window, cx| {
                                            this.toggle_static_on_source_cursor(window, cx);
                                        })),
                                ),
                        )
                        .child(div().w_full().h(px(340.0)).child(Editor::new(&self.e_source))),
                )
                .into_any_element(),
        };

        div()
            .id("studio-center-pane")
            .size_full()
            .p_4()
            .rounded_xl()
            .bg(rgb(palette::BG_CARD))
            .border_1()
            .border_color(rgb(palette::BORDER_SUBTLE))
            .overflow_y_scrollbar()
            .child(body)
            .into_any_element()
    }
}

impl Render for StudioApp {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let metrics = LayoutMetrics::from_viewport(window.viewport_size());
        if (f32::from(window.rem_size()) - metrics.rem_px).abs() > 0.01 {
            window.set_rem_size(px(metrics.rem_px));
        }

        if self.pending_input_load {
            self.pending_input_load = false;
            self.load_selection_into_inputs(window, cx);
        }

        if let Some((ok, msg)) = self.pending_toast.take() {
            let note = if ok {
                Notification::success(msg)
            } else {
                Notification::error(msg)
            };
            window.push_notification(note, cx);
        }

        if let Some((course, has_gh)) = self.pending_pr_dialog.take() {
            self.show_pr_dialog(course, has_gh, window, cx);
        }

        let tree_w = (metrics.vp_w * 0.21).clamp(220.0, 320.0);
        let preview_w = (metrics.vp_w * 0.32).clamp(300.0, 500.0);
        let has_dirty = !self.dirty_courses.is_empty();
        let selected_ep = match self.selection {
            Some(Selection::Episode {
                course_idx,
                season_idx,
                ep_idx,
            }) => Some((course_idx, season_idx, ep_idx)),
            _ => None,
        };

        let split = h_resizable("studio-split")
            .child(
                resizable_panel()
                    .fixed()
                    .size(px(tree_w))
                    .size_range(px(200.0)..px(420.0))
                    .child(self.render_tree(cx)),
            )
            .child(
                resizable_panel()
                    .size_range(px(320.0)..px(2400.0))
                    .child(self.render_center_pane(cx)),
            )
            .child(
                resizable_panel()
                    .visible(selected_ep.is_some())
                    .fixed()
                    .size(px(preview_w))
                    .size_range(px(260.0)..px(600.0))
                    .when_some(selected_ep, |p, (c, s, e)| {
                        p.child(self.render_episode_preview_pane(c, s, e, cx))
                    }),
            );

        div()
            .id("studio-root")
            .track_focus(&self.focus_handle)
            .on_key_down(cx.listener(Self::handle_global_key))
            .flex()
            .flex_col()
            .size_full()
            .p(px(metrics.root_pad))
            .gap(px(metrics.root_gap))
            .bg(rgb(palette::BG_WINDOW))
            .text_color(rgb(palette::TEXT_TYPED))
            .child(
                div()
                    .flex()
                    .flex_row()
                    .flex_wrap()
                    .items_center()
                    .justify_between()
                    .gap_2()
                    .pb_2p5()
                    .border_b_1()
                    .border_color(rgb(palette::BORDER_SUBTLE))
                    .flex_shrink_0()
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap_2p5()
                            .child(
                                Tag::primary()
                                    .outline()
                                    .small()
                                    .child("CodeStep Studio"),
                            )
                            .child(match self.mode {
                                StudioMode::Admin => {
                                    Tag::success().outline().small().child("ADMIN · SUPABASE")
                                }
                                StudioMode::Contributor => {
                                    Tag::info().outline().small().child("CONTRIBUTOR · LOCAL GIT")
                                }
                            })
                            .child(if self.saving || self.pr_creating {
                                Tag::warning().outline().small().child("Working...")
                            } else if has_dirty {
                                Tag::warning().outline().small().child("● Unsaved changes")
                            } else {
                                Tag::success().outline().small().child("✓ Synced")
                            }),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap_2()
                            .child(
                                Button::new("st-bump-ver-btn")
                                    .secondary()
                                    .small()
                                    .icon(IconName::ArrowUp)
                                    .label("Bump Version")
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.bump_selected_version(cx);
                                    })),
                            )
                            .when(self.mode == StudioMode::Admin, |row| {
                                row.child(
                                    Button::new("st-sync-repo-btn")
                                        .secondary()
                                        .small()
                                        .icon(IconName::FileText)
                                        .label("Sync to courses/")
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.sync_selected_to_repo(cx);
                                        })),
                                )
                                .child(
                                    Button::new("st-export-btn")
                                        .secondary()
                                        .small()
                                        .label("Export JSON")
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.export_selected_json(cx);
                                        })),
                                )
                            })
                            .when(self.mode == StudioMode::Contributor, |row| {
                                row.child(
                                    Button::new("st-pull-catalog-btn")
                                        .secondary()
                                        .small()
                                        .icon(IconName::RefreshCw)
                                        .loading(self.loading)
                                        .label("Pull Live Catalog")
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.pull_public_catalog(cx);
                                        })),
                                )
                            })
                            .child(
                                Button::new("st-reload-btn")
                                    .secondary()
                                    .small()
                                    .icon(IconName::RefreshCw)
                                    .loading(self.loading)
                                    .label("Reload")
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.reload_courses(cx);
                                    })),
                            )
                            .child(match self.mode {
                                StudioMode::Admin => Button::new("st-save-btn")
                                    .success()
                                    .small()
                                    .icon(IconName::Check)
                                    .loading(self.saving)
                                    .label("Save to Supabase (⌃S)")
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.save_selected_course(cx);
                                    })),
                                StudioMode::Contributor => Button::new("st-save-local-btn")
                                    .secondary()
                                    .small()
                                    .icon(IconName::Check)
                                    .label("Save Local (⌃S)")
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.save_selected_course(cx);
                                    })),
                            })
                            .when(self.mode == StudioMode::Contributor, |row| {
                                row.child(
                                    Button::new("st-create-pr-btn")
                                        .primary()
                                        .small()
                                        .icon(IconName::ExternalLink)
                                        .loading(self.pr_creating)
                                        .label("Create Pull Request")
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.prepare_pr_dialog(cx);
                                        })),
                                )
                            }),
                    ),
            )
            .when_some(self.status_banner.clone(), |root, (ok, msg)| {
                let alert = if ok {
                    Alert::success("st-status-alert", msg)
                } else {
                    Alert::error("st-status-alert", msg)
                };
                root.child(alert.small().on_close(cx.listener(|this, _, _, cx| {
                    this.status_banner = None;
                    cx.notify();
                })))
            })
            .child(div().flex_1().min_h_0().min_w_0().child(split))
    }
}

fn main() {
    application()
        .with_assets(gpui_kit_assets::Assets)
        .run(|cx: &mut App| {
        init_editor_kit(cx);
        let bounds = initial_window_bounds(cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                window_min_size: Some(MIN_WINDOW_SIZE),
                titlebar: Some(TitlebarOptions {
                    title: Some("CodeStep Studio".into()),
                    ..Default::default()
                }),
                app_id: Some("codestep-studio".into()),
                ..Default::default()
            },
            |window, cx| {
                let view = cx.new(|cx| StudioApp::new(window, cx));
                cx.new(|cx| Root::new(view, window, cx))
            },
        )
        .unwrap();
        cx.activate(true);
    });
}
