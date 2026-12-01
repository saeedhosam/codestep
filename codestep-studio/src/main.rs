#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod local_store;
mod pr_helper;
mod preview_pane;
mod supabase_admin;
mod tree;

use codestep::curriculum::{ChapterData, LessonData, RunnerKind, parse_hex_color};
use codestep::editor_kit::{
    init_editor_kit, new_code_editor, new_multiline_input, new_single_line_input,
};
use codestep::glossary::{SKIP_CLOSE, SKIP_OPEN, TokenDoc, palette, strip_source_annotations};
use codestep::layout::{LayoutMetrics, MIN_WINDOW_SIZE, initial_window_bounds};
use codestep::sandbox::run_course_check;
use gpui::{
    App, Context, Entity, FocusHandle, FontWeight, KeyDownEvent, Render, SharedString,
    Subscription, Task, TitlebarOptions, Window, WindowBounds, WindowOptions, div, prelude::*, px,
    rgb,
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
    courses_dir_for, delete_local_course, export_course_json, import_public_catalog_courses,
    load_local_courses, resolve_workspace_root, save_local_course, save_workspace_path,
    validate_course, validate_course_all,
};
use pr_helper::{create_course_pr, detect_gh_cli, is_git_repo, manual_pr_instructions};
use std::borrow::Cow;
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use supabase_admin::{
    AdminAuth, AdminCourse, delete_course, fetch_all_courses, save_course, sign_in_admin,
    sign_out_admin, try_restore_admin_auth,
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum StudioMode {
    Admin,
    Contributor,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Selection {
    CourseSettings(usize),
    CourseGlossary(usize),
    Chapter {
        course_idx: usize,
        chapter_idx: usize,
    },
    Lesson {
        course_idx: usize,
        chapter_idx: usize,
        lesson_idx: usize,
    },
}

impl Selection {
    fn course_idx(self) -> usize {
        match self {
            Self::CourseSettings(c)
            | Self::CourseGlossary(c)
            | Self::Chapter { course_idx: c, .. }
            | Self::Lesson { course_idx: c, .. } => c,
        }
    }
}

pub(crate) struct StudioApp {
    focus_handle: FocusHandle,
    admin_auth: Option<AdminAuth>,
    auth_generation: u64,
    load_generation: u64,
    pub(crate) workspace_root: PathBuf,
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
    pending_pr_dialog: Option<(AdminCourse, bool, bool)>,
    pending_close_dialog: bool,
    pending_clear_auth_password: bool,
    pub(crate) preview_hovered_doc: Option<TokenDoc>,
    pub(crate) compile_running: bool,
    pub(crate) compile_output: Option<(bool, SharedString)>,
    compile_cancel: Option<Arc<AtomicBool>>,
    compile_generation: u64,
    compile_task: Option<Task<()>>,
    pending_input_load: bool,

    // Admin sign-in dialog state
    auth_email: Entity<InputState>,
    auth_password: Entity<InputState>,
    auth_remember: bool,
    auth_signing_in: bool,
    auth_error: Option<SharedString>,

    // Workspace picker dialog state
    ws_path_input: Entity<InputState>,
    ws_error: Option<SharedString>,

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

    // Chapter inputs
    ch_number: Entity<InputState>,
    ch_title: Entity<InputState>,

    // Lesson inputs
    l_slug: Entity<InputState>,
    l_number: Entity<InputState>,
    l_title: Entity<InputState>,
    l_subtitle: Entity<InputState>,
    l_active_file: Entity<InputState>,
    l_project_files: Entity<InputState>,
    l_lore: Entity<TextareaState>,
    l_source: Entity<EditorState>,

    // Glossary inputs
    g_token: Entity<InputState>,
    g_badge: Entity<InputState>,
    g_title: Entity<InputState>,
    g_summary: Entity<TextareaState>,
    g_accent: Entity<InputState>,

    syncing_inputs: bool,
    _subs: Vec<Subscription>,
}

fn labeled_input(label: &'static str, state: &Entity<InputState>) -> gpui::Div {
    div()
        .flex()
        .flex_col()
        .gap_1()
        .w_full()
        .min_w_0()
        .flex_shrink_0()
        .child(
            div()
                .text_xs()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgb(palette::TEXT_MUTED))
                .child(label),
        )
        .child(Input::new(state))
}

fn labeled_textarea(label: &'static str, state: &Entity<TextareaState>) -> gpui::Div {
    div()
        .flex()
        .flex_col()
        .gap_1()
        .w_full()
        .min_w_0()
        .flex_shrink_0()
        .child(
            div()
                .text_xs()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgb(palette::TEXT_MUTED))
                .child(label),
        )
        .child(Textarea::new(state))
}

fn is_valid_hex_color(raw: &str) -> bool {
    parse_hex_color(raw, 0x0000_0000) == parse_hex_color(raw, 0x00ff_ffff)
}

fn next_unique_lesson_id(chapters: &[ChapterData], ch_idx: usize) -> (usize, String) {
    let mut next_num = chapters.get(ch_idx).map_or(1, |ch| ch.lessons.len() + 1);
    let mut lesson_id = format!("c{}l{:02}", ch_idx + 1, next_num);
    while chapters
        .iter()
        .flat_map(|ch| ch.lessons.iter())
        .any(|l| l.id == lesson_id)
    {
        next_num += 1;
        lesson_id = format!("c{}l{:02}", ch_idx + 1, next_num);
    }
    (next_num, lesson_id)
}

fn course_settings_horizontal_split(vp_w: f32) -> bool {
    vp_w >= 1080.0
}

fn remap_index_after_move(idx: usize, from: usize, to: usize) -> usize {
    if idx == from {
        to
    } else if from < to && idx > from && idx <= to {
        idx - 1
    } else if to < from && idx >= to && idx < from {
        idx + 1
    } else {
        idx
    }
}

fn reorder_chapter_in_course(
    chapters: &mut Vec<ChapterData>,
    course_idx: usize,
    from: usize,
    to: usize,
    selection: Option<Selection>,
) -> (bool, Option<Selection>) {
    if from == to || from >= chapters.len() || to >= chapters.len() {
        return (false, selection);
    }
    let item = chapters.remove(from);
    chapters.insert(to, item);
    let next_selection = selection.map(|sel| match sel {
        Selection::Chapter {
            course_idx: c,
            chapter_idx: ch,
        } if c == course_idx => Selection::Chapter {
            course_idx: c,
            chapter_idx: remap_index_after_move(ch, from, to),
        },
        Selection::Lesson {
            course_idx: c,
            chapter_idx: ch,
            lesson_idx: l,
        } if c == course_idx => Selection::Lesson {
            course_idx: c,
            chapter_idx: remap_index_after_move(ch, from, to),
            lesson_idx: l,
        },
        other => other,
    });
    (true, next_selection)
}

fn reorder_lesson_in_chapter(
    lessons: &mut Vec<LessonData>,
    course_idx: usize,
    chapter_idx: usize,
    from: usize,
    to: usize,
    selection: Option<Selection>,
) -> (bool, Option<Selection>) {
    if from == to || from >= lessons.len() || to >= lessons.len() {
        return (false, selection);
    }
    let item = lessons.remove(from);
    lessons.insert(to, item);
    let next_selection = selection.map(|sel| match sel {
        Selection::Lesson {
            course_idx: c,
            chapter_idx: ch,
            lesson_idx: l,
        } if c == course_idx && ch == chapter_idx => Selection::Lesson {
            course_idx: c,
            chapter_idx: ch,
            lesson_idx: remap_index_after_move(l, from, to),
        },
        other => other,
    });
    (true, next_selection)
}

fn move_lesson_in_course(
    chapters: &mut [ChapterData],
    course_idx: usize,
    from_chapter: usize,
    from_lesson: usize,
    to_chapter: usize,
    to_lesson: Option<usize>,
    selection: Option<Selection>,
) -> (bool, Option<Selection>) {
    if from_chapter >= chapters.len()
        || to_chapter >= chapters.len()
        || from_lesson >= chapters[from_chapter].lessons.len()
    {
        return (false, selection);
    }

    if from_chapter == to_chapter {
        let Some(target_lesson) = to_lesson else {
            return (false, selection);
        };
        return reorder_lesson_in_chapter(
            &mut chapters[from_chapter].lessons,
            course_idx,
            from_chapter,
            from_lesson,
            target_lesson,
            selection,
        );
    }

    let target_len = chapters[to_chapter].lessons.len();
    let insert_at = match to_lesson {
        Some(idx) if idx <= target_len => idx,
        Some(_) => return (false, selection),
        None => target_len,
    };

    let item = chapters[from_chapter].lessons.remove(from_lesson);
    chapters[to_chapter].lessons.insert(insert_at, item);

    let next_selection = selection.map(|sel| match sel {
        Selection::Lesson {
            course_idx: c,
            chapter_idx: ch,
            lesson_idx: l,
        } if c == course_idx => {
            if ch == from_chapter {
                if l == from_lesson {
                    Selection::Lesson {
                        course_idx: c,
                        chapter_idx: to_chapter,
                        lesson_idx: insert_at,
                    }
                } else if l > from_lesson {
                    Selection::Lesson {
                        course_idx: c,
                        chapter_idx: ch,
                        lesson_idx: l - 1,
                    }
                } else {
                    sel
                }
            } else if ch == to_chapter {
                if l >= insert_at {
                    Selection::Lesson {
                        course_idx: c,
                        chapter_idx: ch,
                        lesson_idx: l + 1,
                    }
                } else {
                    sel
                }
            } else {
                sel
            }
        }
        other => other,
    });

    (true, next_selection)
}

impl StudioApp {
    fn mode(&self) -> StudioMode {
        if self.admin_auth.is_some() {
            StudioMode::Admin
        } else {
            StudioMode::Contributor
        }
    }

    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let c_slug = new_single_line_input("e.g. rust-the-book", window, cx);
        let c_title = new_single_line_input("Course title", window, cx);
        let c_tagline = new_single_line_input("Short one-line tagline", window, cx);
        let c_description = new_multiline_input("Course catalog description", 3, 6, window, cx);
        let c_language = new_single_line_input("Rust", window, cx);
        let c_difficulty = new_single_line_input("Beginner -> Intermediate", window, cx);
        let c_accent = new_single_line_input("#22d3ee", window, cx);
        let c_project_name = new_single_line_input("Optional — e.g. hello_rust", window, cx);
        let c_bin_name = new_single_line_input("Optional — matches [[bin]] name", window, cx);
        let c_cargo_toml = new_code_editor(
            "toml",
            "[package]\nname = \"my-course-lab\"\nversion = \"0.1.0\"\nedition = \"2024\"\n",
            window,
            cx,
        );

        let ch_number = new_single_line_input("01", window, cx);
        let ch_title = new_single_line_input("Chapter title", window, cx);

        let l_slug = new_single_line_input("c1l01", window, cx);
        let l_number = new_single_line_input("01", window, cx);
        let l_title = new_single_line_input("Lesson title", window, cx);
        let l_subtitle = new_single_line_input("Short subtitle", window, cx);
        let l_active_file = new_single_line_input("src/main.rs", window, cx);
        let l_project_files = new_single_line_input("Cargo.toml, src/main.rs", window, cx);
        let l_lore = new_multiline_input("Lesson dialogue or intro", 3, 8, window, cx);
        let l_source = new_code_editor(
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

        let auth_email = new_single_line_input("admin@example.com", window, cx);
        let auth_password = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("Password")
                .masked(true)
        });
        let ws_path_input = new_single_line_input("/path/to/codestep-workspace", window, cx);

        let watched_inputs = [
            &c_slug,
            &c_title,
            &c_tagline,
            &c_language,
            &c_difficulty,
            &c_accent,
            &c_project_name,
            &c_bin_name,
            &ch_number,
            &ch_title,
            &l_slug,
            &l_number,
            &l_title,
            &l_subtitle,
            &l_active_file,
            &l_project_files,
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

        for ta in [&c_description, &l_lore] {
            _subs.push(cx.subscribe(ta, |this, _, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Change) {
                    this.apply_inputs_to_model(cx);
                }
            }));
        }

        for ed in [&c_cargo_toml, &l_source] {
            _subs.push(cx.subscribe(ed, |this, _, event: &InputEvent, cx| {
                if matches!(event, InputEvent::Change) {
                    this.apply_inputs_to_model(cx);
                }
            }));
        }

        let admin_auth = try_restore_admin_auth();
        let workspace_root = resolve_workspace_root(None);

        let mut app = Self {
            focus_handle: cx.focus_handle(),
            admin_auth,
            auth_generation: 0,
            load_generation: 0,
            workspace_root,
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
            pending_close_dialog: false,
            pending_clear_auth_password: false,
            preview_hovered_doc: None,
            compile_running: false,
            compile_output: None,
            compile_cancel: None,
            compile_generation: 0,
            compile_task: None,
            pending_input_load: false,
            auth_email,
            auth_password,
            auth_remember: true,
            auth_signing_in: false,
            auth_error: None,
            ws_path_input,
            ws_error: None,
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
            ch_number,
            ch_title,
            l_slug,
            l_number,
            l_title,
            l_subtitle,
            l_active_file,
            l_project_files,
            l_lore,
            l_source,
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
        self.cancel_test_compile(false, cx);
        self.load_generation = self.load_generation.wrapping_add(1);
        let task_auth_gen = self.auth_generation;
        let task_load_gen = self.load_generation;
        let auth_opt = self.admin_auth.clone();
        let ws = self.workspace_root.clone();
        let is_admin = auth_opt.is_some();

        self.loading = true;
        self.status_banner = Some((
            true,
            if is_admin {
                "Loading courses from Supabase...".into()
            } else {
                format!("Loading courses from {}...", courses_dir_for(&ws).display()).into()
            },
        ));
        cx.notify();

        cx.spawn(async move |this, cx| {
            let (updated_auth, res) = cx
                .background_spawn(async move {
                    if let Some(mut auth) = auth_opt {
                        let res = fetch_all_courses(&mut auth);
                        (Some(auth), res)
                    } else {
                        let res = load_local_courses(&ws);
                        (None, res)
                    }
                })
                .await;
            let _ = this.update(cx, |view, cx| {
                if view.load_generation != task_load_gen {
                    return;
                }
                view.loading = false;
                if let Some(auth) = updated_auth
                    && view.auth_generation == task_auth_gen
                    && view.admin_auth.is_some()
                {
                    view.admin_auth = Some(auth);
                }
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
                            if is_admin {
                                format!("Loaded {count} courses from Supabase.").into()
                            } else {
                                format!(
                                    "Loaded {count} local courses from {} (Contributor Mode).",
                                    courses_dir_for(&view.workspace_root).display()
                                )
                                .into()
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

    fn open_admin_sign_in_dialog(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.auth_error = None;
        self.auth_signing_in = false;
        self.auth_password
            .update(cx, |i, cx| i.set_value(String::new(), window, cx));
        let entity = cx.entity();

        window.open_dialog(cx, move |dialog, _, cx| {
            let state = entity.read(cx);
            let email = state.auth_email.clone();
            let password = state.auth_password.clone();
            let remember = state.auth_remember;
            let signing_in = state.auth_signing_in;
            let error = state.auth_error.clone();
            let entity_toggle = entity.clone();
            let entity_cancel = entity.clone();
            let entity_submit = entity.clone();

            dialog
                .title("Admin Sign In (Supabase)")
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_3()
                        .child(
                            div()
                                .text_xs()
                                .text_color(rgb(palette::TEXT_MUTED))
                                .child(
                                    "Sign in with a Supabase account listed in public.studio_admins to edit and publish live courses.",
                                ),
                        )
                        .child(labeled_input("Email", &email))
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
                                        .child("Password"),
                                )
                                .child(Input::new(&password).mask_toggle()),
                        )
                        .child(
                            Switch::new("st-auth-remember")
                                .small()
                                .checked(remember)
                                .label("Remember session on this machine")
                                .on_click(move |checked: &bool, _, cx| {
                                    entity_toggle.update(cx, |this, cx| {
                                        this.auth_remember = *checked;
                                        cx.notify();
                                    });
                                }),
                        )
                        .when_some(error, |col, err| {
                            col.child(Alert::error("st-auth-error", err).small())
                        })
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .items_center()
                                .justify_end()
                                .gap_2()
                                .pt_1()
                                .child(
                                    Button::new("st-auth-cancel-btn")
                                        .secondary()
                                        .small()
                                        .label("Cancel")
                                        .on_click(move |_, window, cx| {
                                            entity_cancel.update(cx, |this, cx| {
                                                this.auth_password.update(cx, |i, cx| {
                                                    i.set_value(String::new(), window, cx)
                                                });
                                                this.auth_error = None;
                                                cx.notify();
                                            });
                                            window.close_dialog(cx);
                                        }),
                                )
                                .child(
                                    Button::new("st-auth-submit-btn")
                                        .primary()
                                        .small()
                                        .icon(IconName::Check)
                                        .loading(signing_in)
                                        .label(if signing_in {
                                            "Signing In..."
                                        } else {
                                            "Sign In"
                                        })
                                        .on_click(move |_, _, cx| {
                                            entity_submit.update(cx, |this, cx| {
                                                this.submit_admin_sign_in(cx);
                                            });
                                        }),
                                ),
                        ),
                )
        });
    }

    fn submit_admin_sign_in(&mut self, cx: &mut Context<Self>) {
        if self.auth_signing_in {
            return;
        }
        let email = self.auth_email.read(cx).value().trim().to_string();
        let password = self.auth_password.read(cx).value().to_string();
        let remember = self.auth_remember;

        if email.is_empty() || password.is_empty() {
            self.auth_error = Some("Email and password are required.".into());
            cx.notify();
            return;
        }

        self.auth_signing_in = true;
        self.auth_error = None;
        cx.notify();

        cx.spawn(async move |this, cx| {
            let res = cx
                .background_spawn(async move { sign_in_admin(&email, &password, remember) })
                .await;
            let _ = this.update(cx, |view, cx| {
                view.auth_signing_in = false;
                match res {
                    Ok(auth) => {
                        let label = auth.label();
                        view.auth_generation = view.auth_generation.wrapping_add(1);
                        view.admin_auth = Some(auth);
                        view.auth_error = None;
                        view.pending_clear_auth_password = true;
                        view.pending_close_dialog = true;
                        view.pending_toast = Some((true, format!("Signed in as {label}.").into()));
                        view.reload_courses(cx);
                    }
                    Err(err) => {
                        view.auth_error = Some(err.into());
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn sign_out(&mut self, cx: &mut Context<Self>) {
        self.cancel_test_compile(false, cx);
        if let Err(err) = sign_out_admin() {
            let msg: SharedString = err.into();
            self.status_banner = Some((false, msg.clone()));
            self.pending_toast = Some((false, msg));
            cx.notify();
            return;
        }
        self.auth_generation = self.auth_generation.wrapping_add(1);
        self.admin_auth = None;
        self.pending_toast = Some((true, "Signed out — switched to Contributor Mode.".into()));
        self.reload_courses(cx);
    }

    pub(crate) fn open_workspace_dialog(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let current = self.workspace_root.display().to_string();
        self.ws_error = None;
        self.ws_path_input
            .update(cx, |i, cx| i.set_value(current, window, cx));
        let entity = cx.entity();

        window.open_dialog(cx, move |dialog, _, cx| {
            let state = entity.read(cx);
            let path_input = state.ws_path_input.clone();
            let err = state.ws_error.clone();
            let current_ws = state.workspace_root.display().to_string();
            let entity_apply = entity.clone();
            let entity_reset = entity.clone();

            dialog
                .title("Workspace Directory")
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_3()
                        .child(
                            div()
                                .text_xs()
                                .text_color(rgb(palette::TEXT_MUTED))
                                .child(
                                    "Point Studio to a local CodeStep checkout or courses workspace. Courses are read from and exported to <workspace>/courses/.",
                                ),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(rgb(palette::TEXT_DIM))
                                .child(format!("Current: {current_ws}")),
                        )
                        .child(labeled_input("Workspace Path", &path_input))
                        .when_some(err, |col, msg| {
                            col.child(Alert::error("st-ws-error", msg).small())
                        })
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .items_center()
                                .justify_between()
                                .gap_2()
                                .pt_1()
                                .child(
                                    Button::new("st-ws-reset-btn")
                                        .secondary()
                                        .small()
                                        .label("Reset to Default")
                                        .on_click(move |_, window, cx| {
                                            let mut close = false;
                                            entity_reset.update(cx, |this, cx| {
                                                match save_workspace_path(None) {
                                                    Ok(()) => {
                                                        this.workspace_root =
                                                            resolve_workspace_root(None);
                                                        this.ws_error = None;
                                                        let display =
                                                            this.workspace_root.display().to_string();
                                                        this.pending_toast = Some((
                                                            true,
                                                            format!(
                                                                "Workspace reset to {display}"
                                                            )
                                                            .into(),
                                                        ));
                                                        if this.mode() == StudioMode::Contributor {
                                                            this.reload_courses(cx);
                                                        }
                                                        close = true;
                                                    }
                                                    Err(e) => {
                                                        this.ws_error = Some(e.into());
                                                    }
                                                }
                                                cx.notify();
                                            });
                                            if close {
                                                window.close_dialog(cx);
                                            }
                                        }),
                                )
                                .child(
                                    div()
                                        .flex()
                                        .flex_row()
                                        .items_center()
                                        .gap_2()
                                        .child(
                                            Button::new("st-ws-cancel-btn")
                                                .secondary()
                                                .small()
                                                .label("Cancel")
                                                .on_click(|_, window, cx| {
                                                    window.close_dialog(cx);
                                                }),
                                        )
                                        .child(
                                            Button::new("st-ws-apply-btn")
                                                .primary()
                                                .small()
                                                .icon(IconName::Check)
                                                .label("Apply & Reload")
                                                .on_click(move |_, window, cx| {
                                                    let mut close = false;
                                                    entity_apply.update(cx, |this, cx| {
                                                        let raw = this
                                                            .ws_path_input
                                                            .read(cx)
                                                            .value()
                                                            .trim()
                                                            .to_string();
                                                        let path = Path::new(&raw);
                                                        if raw.is_empty() || !path.is_dir() {
                                                            this.ws_error = Some(
                                                                format!(
                                                                    "Directory does not exist: {raw}"
                                                                )
                                                                .into(),
                                                            );
                                                        } else {
                                                            match save_workspace_path(Some(path)) {
                                                                Ok(()) => {
                                                                    this.workspace_root =
                                                                        path.to_path_buf();
                                                                    this.ws_error = None;
                                                                    this.pending_toast = Some((
                                                                        true,
                                                                        format!(
                                                                            "Workspace set to {}",
                                                                            path.display()
                                                                        )
                                                                        .into(),
                                                                    ));
                                                                    if this.mode()
                                                                        == StudioMode::Contributor
                                                                    {
                                                                        this.reload_courses(cx);
                                                                    }
                                                                    close = true;
                                                                }
                                                                Err(e) => {
                                                                    this.ws_error = Some(e.into());
                                                                }
                                                            }
                                                        }
                                                        cx.notify();
                                                    });
                                                    if close {
                                                        window.close_dialog(cx);
                                                    }
                                                }),
                                        ),
                                ),
                        ),
                )
        });
    }

    fn pull_public_catalog(&mut self, cx: &mut Context<Self>) {
        self.cancel_test_compile(false, cx);
        self.load_generation = self.load_generation.wrapping_add(1);
        let task_load_gen = self.load_generation;
        let ws = self.workspace_root.clone();
        self.loading = true;
        self.status_banner = Some((
            true,
            format!(
                "Importing published courses from public catalog into {}...",
                courses_dir_for(&ws).display()
            )
            .into(),
        ));
        cx.notify();

        cx.spawn(async move |this, cx| {
            let res = cx
                .background_spawn(async move { import_public_catalog_courses(&ws) })
                .await;
            let _ = this.update(cx, |view, cx| {
                if view.load_generation != task_load_gen {
                    return;
                }
                view.loading = false;
                match res {
                    Ok((courses, imported)) => {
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
                            format!(
                                "Imported {imported} published courses into {}.",
                                courses_dir_for(&view.workspace_root).display()
                            )
                            .into(),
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
        if self.selection != Some(sel) {
            self.cancel_test_compile(false, cx);
        }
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
            Selection::Chapter {
                course_idx,
                chapter_idx,
            } => {
                if let Some(ch) = self
                    .courses
                    .get(course_idx)
                    .and_then(|c| c.bundle.chapters.get(chapter_idx))
                {
                    self.ch_number
                        .update(cx, |i, cx| i.set_value(ch.number.clone(), window, cx));
                    self.ch_title
                        .update(cx, |i, cx| i.set_value(ch.title.clone(), window, cx));
                }
            }
            Selection::Lesson {
                course_idx,
                chapter_idx,
                lesson_idx,
            } => {
                if let Some(lesson) = self
                    .courses
                    .get(course_idx)
                    .and_then(|c| c.bundle.chapters.get(chapter_idx))
                    .and_then(|ch| ch.lessons.get(lesson_idx))
                {
                    self.l_slug
                        .update(cx, |i, cx| i.set_value(lesson.id.clone(), window, cx));
                    self.l_number
                        .update(cx, |i, cx| i.set_value(lesson.number.clone(), window, cx));
                    self.l_title
                        .update(cx, |i, cx| i.set_value(lesson.title.clone(), window, cx));
                    self.l_subtitle
                        .update(cx, |i, cx| i.set_value(lesson.subtitle.clone(), window, cx));
                    self.l_active_file.update(cx, |i, cx| {
                        i.set_value(lesson.active_file.clone(), window, cx)
                    });
                    self.l_project_files.update(cx, |i, cx| {
                        i.set_value(lesson.project_files.join(", "), window, cx)
                    });
                    self.l_lore
                        .update(cx, |i, cx| i.set_value(lesson.lore.clone(), window, cx));
                    self.l_source
                        .update(cx, |e, cx| e.set_value(lesson.source.clone(), window, cx));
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
            Selection::Chapter { chapter_idx, .. } => {
                let number = self.ch_number.read(cx).value().trim().to_string();
                let title = self.ch_title.read(cx).value().to_string();
                if let Some(ch) = self.courses[c_idx].bundle.chapters.get_mut(chapter_idx) {
                    ch.number = number;
                    ch.title = title;
                }
            }
            Selection::Lesson {
                chapter_idx,
                lesson_idx,
                ..
            } => {
                let id = self.l_slug.read(cx).value().trim().to_string();
                let number = self.l_number.read(cx).value().trim().to_string();
                let title = self.l_title.read(cx).value().to_string();
                let subtitle = self.l_subtitle.read(cx).value().to_string();
                let active_file = self.l_active_file.read(cx).value().trim().to_string();
                let project_files: Vec<String> = self
                    .l_project_files
                    .read(cx)
                    .value()
                    .split(',')
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty())
                    .collect();
                let lore = self.l_lore.read(cx).value().to_string();
                let source = self.l_source.read(cx).value().to_string();

                if let Some(lesson) = self.courses[c_idx]
                    .bundle
                    .chapters
                    .get_mut(chapter_idx)
                    .and_then(|ch| ch.lessons.get_mut(lesson_idx))
                {
                    if !id.is_empty() {
                        lesson.id = id;
                    }
                    lesson.number = number;
                    lesson.title = title;
                    lesson.subtitle = subtitle;
                    lesson.active_file = active_file;
                    lesson.project_files = project_files;
                    lesson.lore = lore;
                    lesson.source = source;
                }
            }
        }

        let slug = self.courses[c_idx].bundle.slug.clone();
        self.mark_dirty(slug);
        cx.notify();
    }

    fn toggle_static_on_source_cursor(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !matches!(self.selection, Some(Selection::Lesson { .. })) {
            return;
        }
        self.l_source.update(cx, |editor, cx| {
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

    fn toggle_skip_on_source_selection(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !matches!(self.selection, Some(Selection::Lesson { .. })) {
            return;
        }
        let mut applied = false;
        self.l_source.update(cx, |editor, cx| {
            let full = editor.value().to_string();
            let range = editor.selected_range();
            if let Some((updated, new_sel)) = toggle_skip_in_source(&full, range) {
                editor.replace_all(updated, window, cx);
                editor.set_selected_range(new_sel, cx);
                applied = true;
            }
        });
        if !applied {
            window.push_notification(
                Notification::info(
                    "Highlight any code in Source Code, then press ⌃K to mark it skippable.",
                ),
                cx,
            );
        }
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
        let Some(course) = self.courses.get(c_idx).cloned() else {
            return;
        };
        self.cancel_test_compile(false, cx);
        let slug = course.bundle.slug.clone();
        let disk_slug = course.local_file_slug.clone();
        let has_remote = course.remote_id.is_some();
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

        let mode = self.mode();
        if (mode == StudioMode::Contributor && disk_slug.is_none())
            || (mode == StudioMode::Admin && !has_remote)
        {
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
                StudioMode::Contributor => {
                    format!("Deleting courses/{target_label}.json...").into()
                }
            },
        ));
        cx.notify();

        let task_auth_gen = self.auth_generation;
        let auth_opt = self.admin_auth.clone();
        let ws = self.workspace_root.clone();

        cx.spawn(async move |this, cx| {
            let (updated_auth, res) = cx
                .background_spawn(async move {
                    if let Some(mut auth) = auth_opt {
                        let res = delete_course(&mut auth, &course);
                        (Some(auth), res)
                    } else {
                        let res = delete_local_course(&ws, &course);
                        (None, res)
                    }
                })
                .await;
            let _ = this.update(cx, |view, cx| {
                if let Some(auth) = updated_auth
                    && view.auth_generation == task_auth_gen
                    && view.admin_auth.is_some()
                {
                    view.admin_auth = Some(auth);
                }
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

    pub(crate) fn add_chapter(&mut self, c_idx: usize, cx: &mut Context<Self>) {
        let Some(course) = self.courses.get_mut(c_idx) else {
            return;
        };
        let mut next_num = course.bundle.chapters.len() + 1;
        while course
            .bundle
            .chapters
            .iter()
            .any(|ch| ch.number == format!("{next_num:02}"))
        {
            next_num += 1;
        }
        course.bundle.chapters.push(ChapterData {
            number: format!("{next_num:02}"),
            title: format!("Chapter {next_num}"),
            lessons: Vec::new(),
        });
        let ch_idx = course.bundle.chapters.len() - 1;
        let slug = course.bundle.slug.clone();
        self.mark_dirty(slug);
        self.select(
            Selection::Chapter {
                course_idx: c_idx,
                chapter_idx: ch_idx,
            },
            cx,
        );
    }

    pub(crate) fn delete_chapter(&mut self, c_idx: usize, ch_idx: usize, cx: &mut Context<Self>) {
        let Some(course) = self.courses.get_mut(c_idx) else {
            return;
        };
        if ch_idx < course.bundle.chapters.len() {
            course.bundle.chapters.remove(ch_idx);
            let slug = course.bundle.slug.clone();
            self.mark_dirty(slug);
            self.select(Selection::CourseSettings(c_idx), cx);
        }
    }

    pub(crate) fn reorder_chapter(
        &mut self,
        drag_course_idx: usize,
        target_course_idx: usize,
        from: usize,
        to: usize,
        cx: &mut Context<Self>,
    ) {
        if drag_course_idx != target_course_idx {
            return;
        }
        let Some(course) = self.courses.get_mut(target_course_idx) else {
            return;
        };
        let (changed, next_sel) = reorder_chapter_in_course(
            &mut course.bundle.chapters,
            target_course_idx,
            from,
            to,
            self.selection,
        );
        if !changed {
            return;
        }
        let slug = course.bundle.slug.clone();
        if self.selection != next_sel && self.compile_running {
            self.cancel_test_compile(false, cx);
            self.compile_output = None;
        }
        self.selection = next_sel;
        self.mark_dirty(slug);
        cx.notify();
    }

    pub(crate) fn add_lesson(&mut self, c_idx: usize, ch_idx: usize, cx: &mut Context<Self>) {
        let Some(course) = self.courses.get_mut(c_idx) else {
            return;
        };
        if ch_idx >= course.bundle.chapters.len() {
            return;
        }
        let (next_num, lesson_id) = next_unique_lesson_id(&course.bundle.chapters, ch_idx);
        let chapter = &mut course.bundle.chapters[ch_idx];
        chapter.lessons.push(LessonData {
            id: lesson_id,
            number: format!("{next_num:02}"),
            title: format!("Lesson {next_num}"),
            subtitle: "Short lesson subtitle".to_string(),
            active_file: "src/main.rs".to_string(),
            project_files: vec!["Cargo.toml".to_string(), "src/main.rs".to_string()],
            lore: "[Intro]\n\nDescribe what the learner will build.".to_string(),
            source: "fn main() {\n    println!(\"step\");\n}".to_string(),
        });
        let lesson_idx = chapter.lessons.len() - 1;
        let slug = course.bundle.slug.clone();
        self.mark_dirty(slug);
        self.select(
            Selection::Lesson {
                course_idx: c_idx,
                chapter_idx: ch_idx,
                lesson_idx,
            },
            cx,
        );
    }

    pub(crate) fn delete_lesson(
        &mut self,
        c_idx: usize,
        ch_idx: usize,
        lesson_idx: usize,
        cx: &mut Context<Self>,
    ) {
        let Some(course) = self.courses.get_mut(c_idx) else {
            return;
        };
        if let Some(chapter) = course.bundle.chapters.get_mut(ch_idx)
            && lesson_idx < chapter.lessons.len()
        {
            chapter.lessons.remove(lesson_idx);
            let slug = course.bundle.slug.clone();
            self.mark_dirty(slug);
            self.select(
                Selection::Chapter {
                    course_idx: c_idx,
                    chapter_idx: ch_idx,
                },
                cx,
            );
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn move_lesson(
        &mut self,
        drag_course_idx: usize,
        drag_chapter_idx: usize,
        drag_lesson_idx: usize,
        target_course_idx: usize,
        target_chapter_idx: usize,
        target_lesson_idx: Option<usize>,
        cx: &mut Context<Self>,
    ) {
        if drag_course_idx != target_course_idx {
            return;
        }
        let Some(course) = self.courses.get_mut(target_course_idx) else {
            return;
        };
        let (changed, next_sel) = move_lesson_in_course(
            &mut course.bundle.chapters,
            target_course_idx,
            drag_chapter_idx,
            drag_lesson_idx,
            target_chapter_idx,
            target_lesson_idx,
            self.selection,
        );
        if !changed {
            return;
        }
        let slug = course.bundle.slug.clone();
        if self.selection != next_sel && self.compile_running {
            self.cancel_test_compile(false, cx);
            self.compile_output = None;
        }
        self.selection = next_sel;
        self.mark_dirty(slug);
        cx.notify();
    }

    pub(crate) fn confirm_delete_course(
        &mut self,
        c_idx: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some((slug, title, disk_slug, has_remote)) = self.courses.get(c_idx).map(|c| {
            (
                c.bundle.slug.clone(),
                c.bundle.title.clone(),
                c.local_file_slug.clone(),
                c.remote_id.is_some(),
            )
        }) else {
            return;
        };
        let desc = match self.mode() {
            StudioMode::Admin => {
                if has_remote {
                    "This removes the course from Supabase and cannot be undone.".to_string()
                } else {
                    "This removes this unsaved draft course from Studio.".to_string()
                }
            }
            StudioMode::Contributor => match disk_slug {
                Some(ds) => {
                    format!("This deletes the local courses/{ds}.json file in your workspace.")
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

    pub(crate) fn confirm_delete_chapter(
        &mut self,
        c_idx: usize,
        ch_idx: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some((course_slug, chapter_num, chapter_title)) =
            self.courses.get(c_idx).and_then(|c| {
                c.bundle
                    .chapters
                    .get(ch_idx)
                    .map(|ch| (c.bundle.slug.clone(), ch.number.clone(), ch.title.clone()))
            })
        else {
            return;
        };
        let label = format!("C{chapter_num} · {chapter_title}");
        let entity = cx.entity().downgrade();
        window.open_alert_dialog(cx, move |alert, _, _| {
            let entity = entity.clone();
            let course_slug = course_slug.clone();
            let chapter_num = chapter_num.clone();
            let chapter_title = chapter_title.clone();
            alert
                .confirm()
                .title(format!("Delete chapter \"{label}\"?"))
                .description("All lessons inside this chapter will be removed.")
                .on_ok(move |_, _, cx| {
                    let _ = entity.update(cx, |this, cx| {
                        if let Some(ci) = this
                            .courses
                            .iter()
                            .position(|c| c.bundle.slug == course_slug)
                            && let Some(chi) =
                                this.courses[ci].bundle.chapters.iter().position(|ch| {
                                    ch.number == chapter_num && ch.title == chapter_title
                                })
                        {
                            this.delete_chapter(ci, chi, cx);
                        }
                    });
                    true
                })
        });
    }

    pub(crate) fn confirm_delete_lesson(
        &mut self,
        c_idx: usize,
        ch_idx: usize,
        lesson_idx: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some((course_slug, chapter_num, lesson_id, label)) =
            self.courses.get(c_idx).and_then(|c| {
                let chapter = c.bundle.chapters.get(ch_idx)?;
                let lesson = chapter.lessons.get(lesson_idx)?;
                Some((
                    c.bundle.slug.clone(),
                    chapter.number.clone(),
                    lesson.id.clone(),
                    format!("L{} · {}", lesson.number, lesson.title),
                ))
            })
        else {
            return;
        };
        let entity = cx.entity().downgrade();
        window.open_alert_dialog(cx, move |alert, _, _| {
            let entity = entity.clone();
            let course_slug = course_slug.clone();
            let chapter_num = chapter_num.clone();
            let lesson_id = lesson_id.clone();
            alert
                .confirm()
                .title(format!("Delete lesson \"{label}\"?"))
                .description("This removes the lesson from the current chapter.")
                .on_ok(move |_, _, cx| {
                    let _ = entity.update(cx, |this, cx| {
                        if let Some(ci) = this
                            .courses
                            .iter()
                            .position(|c| c.bundle.slug == course_slug)
                            && let Some(chi) = this.courses[ci]
                                .bundle
                                .chapters
                                .iter()
                                .position(|ch| ch.number == chapter_num)
                            && let Some(li) = this.courses[ci].bundle.chapters[chi]
                                .lessons
                                .iter()
                                .position(|l| l.id == lesson_id)
                        {
                            this.delete_lesson(ci, chi, li, cx);
                        }
                    });
                    true
                })
        });
    }

    fn validate_selected_course(&mut self, cx: &mut Context<Self>) {
        let Some(sel) = self.selection else {
            return;
        };
        let Some(course) = self.courses.get(sel.course_idx()) else {
            return;
        };
        let errors = validate_course_all(course);
        if errors.is_empty() {
            self.status_banner = None;
            self.pending_toast = Some((true, "Course valid — 0 issues".into()));
        } else {
            let count = errors.len();
            let detail = format!(
                "Validation failed ({count} issue(s)):\n• {}",
                errors.join("\n• ")
            );
            self.status_banner = Some((false, detail.into()));
            self.pending_toast = Some((
                false,
                format!("Validation failed with {count} issue(s) — see banner above.").into(),
            ));
        }
        cx.notify();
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

        let Some(mut auth) = self.admin_auth.clone() else {
            if let Err(err) = validate_course(&course) {
                let msg: SharedString = err.into();
                self.status_banner = Some((false, msg.clone()));
                self.pending_toast = Some((false, msg));
                cx.notify();
                return;
            }
            match save_local_course(&self.workspace_root, &course) {
                Ok(path) => {
                    if let Some(c) = self.courses.iter_mut().find(|c| c.local_id == local_id) {
                        c.local_file_slug = Some(slug.clone());
                    }
                    self.dirty_courses.remove(&slug);
                    self.status_banner = None;
                    self.pending_toast = Some((
                        true,
                        format!("Saved {} — ready to Propose PR!", path.display()).into(),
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
        };

        let task_auth_gen = self.auth_generation;
        self.saving = true;
        self.status_banner = Some((true, format!("Saving '{slug}' to Supabase...").into()));
        cx.notify();

        cx.spawn(async move |this, cx| {
            let (updated_auth, res) = cx
                .background_spawn(async move {
                    let res = save_course(&mut auth, &course);
                    (auth, res)
                })
                .await;
            let _ = this.update(cx, |view, cx| {
                view.saving = false;
                if view.auth_generation == task_auth_gen && view.admin_auth.is_some() {
                    view.admin_auth = Some(updated_auth);
                }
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
        match save_local_course(&self.workspace_root, course) {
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
        let ws = self.workspace_root.clone();
        self.pr_creating = true;
        self.status_banner = Some((
            true,
            format!("Creating GitHub Pull Request for '{slug}'...").into(),
        ));
        cx.notify();

        cx.spawn(async move |this, cx| {
            let res = cx
                .background_spawn(async move { create_course_pr(&ws, &course) })
                .await;
            let _ = this.update(cx, |view, cx| {
                view.pr_creating = false;
                match res {
                    Ok(outcome) => {
                        if let Some(c) = view.courses.iter_mut().find(|c| c.local_id == local_id) {
                            c.local_file_slug = Some(slug.clone());
                        }
                        if view.edit_revision == save_rev {
                            view.dirty_courses.remove(&slug);
                        }
                        let verb = if outcome.updated_existing {
                            "Updated PR"
                        } else {
                            "Created PR"
                        };
                        let msg: SharedString =
                            format!("{verb} ({}): {}", outcome.branch, outcome.url).into();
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
        self.pr_creating = true;
        cx.notify();

        let ws = self.workspace_root.clone();
        let pr_course = course;
        cx.spawn(async move |this, cx| {
            let (in_git, has_gh) = cx
                .background_spawn(async move {
                    let in_git = is_git_repo(&ws);
                    let has_gh = in_git && detect_gh_cli();
                    (in_git, has_gh)
                })
                .await;
            let _ = this.update(cx, |view, cx| {
                view.pr_creating = false;
                view.pending_pr_dialog = Some((pr_course, in_git, has_gh));
                cx.notify();
            });
        })
        .detach();
    }

    fn show_pr_dialog(
        &self,
        course: AdminCourse,
        in_git: bool,
        has_gh: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let instructions: SharedString = manual_pr_instructions(
            &self.workspace_root,
            &course.bundle.slug,
            &course.bundle.title,
        )
        .into();
        let title_str = course.bundle.title.clone();
        let entity = cx.entity().downgrade();

        window.open_dialog(cx, move |dialog, _, _| {
            let instructions_copy = instructions.clone();
            let instructions_view = instructions.clone();
            let course_for_pr = course.clone();
            let entity_pr = entity.clone();
            let entity_export = entity.clone();

            dialog
                .title(format!("Propose \"{title_str}\" via Pull Request"))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_3()
                        .child(
                            div()
                                .text_xs()
                                .text_color(rgb(palette::TEXT_MUTED))
                                .child(if in_git && has_gh {
                                    "Saved to courses/. Click 'Push & Create PR (gh)' to create a branch, commit, push to your fork, and open a PR with GitHub CLI — or copy the git commands below:"
                                } else if in_git {
                                    "Saved to courses/. GitHub CLI (`gh`) is not authenticated, so run these commands to open your Pull Request:"
                                } else {
                                    "Saved to your workspace. This folder is not a Git repository, so follow these steps to submit your course JSON:"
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
                                        .label(if in_git {
                                            "Copy Git Commands"
                                        } else {
                                            "Copy Instructions"
                                        }),
                                )
                                .child(
                                    div()
                                        .flex()
                                        .flex_row()
                                        .items_center()
                                        .gap_2()
                                        .when(!in_git, |row| {
                                            row.child(
                                                Button::new("st-pr-export-btn")
                                                    .secondary()
                                                    .small()
                                                    .icon(IconName::FileText)
                                                    .label("Export JSON")
                                                    .on_click(move |_, _, cx| {
                                                        let _ = entity_export.update(
                                                            cx,
                                                            |this, cx| {
                                                                this.export_selected_json(cx);
                                                            },
                                                        );
                                                    }),
                                            )
                                        })
                                        .when(in_git && has_gh, |row| {
                                            row.child(
                                                Button::new("st-auto-pr-btn")
                                                    .success()
                                                    .small()
                                                    .icon(IconName::ExternalLink)
                                                    .label("Push & Create PR (gh)")
                                                    .on_click(move |_, window, cx| {
                                                        window.close_dialog(cx);
                                                        let _ = entity_pr.update(cx, |this, cx| {
                                                            this.start_create_pr(
                                                                course_for_pr.clone(),
                                                                cx,
                                                            );
                                                        });
                                                    }),
                                            )
                                        }),
                                ),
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
                format!("Bumped version to v{v}. Click Save to persist update.").into(),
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
        let dest = courses_dir_for(&self.workspace_root);
        match export_course_json(course, &dest) {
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

    pub(crate) fn cancel_test_compile(&mut self, show_notice: bool, cx: &mut Context<Self>) {
        if let Some(flag) = self.compile_cancel.take() {
            flag.store(true, Ordering::Relaxed);
        }
        self.compile_task = None;
        self.compile_generation = self.compile_generation.wrapping_add(1);
        if self.compile_running {
            self.compile_running = false;
            if show_notice {
                self.compile_output = Some((false, "Compilation cancelled.".into()));
            }
            cx.notify();
        }
    }

    pub(crate) fn run_test_compile(
        &mut self,
        c_idx: usize,
        ch_idx: usize,
        lesson_idx: usize,
        cx: &mut Context<Self>,
    ) {
        self.cancel_test_compile(false, cx);

        let Some(course) = self.courses.get(c_idx) else {
            return;
        };
        let Some(lesson) = course
            .bundle
            .chapters
            .get(ch_idx)
            .and_then(|ch| ch.lessons.get(lesson_idx))
        else {
            return;
        };

        let slug = course.bundle.slug.clone();
        let runner_kind = course.bundle.runner_kind;
        let runner_config = course.bundle.runner_config.clone();
        let lesson_title = lesson.title.clone();
        let clean_source = strip_source_annotations(&lesson.source);
        let is_bin = lesson.active_file.ends_with("main.rs") || clean_source.contains("fn main(");

        let cancel_flag = Arc::new(AtomicBool::new(false));
        let cancel_bg = Arc::clone(&cancel_flag);
        self.compile_cancel = Some(cancel_flag);
        self.compile_generation = self.compile_generation.wrapping_add(1);
        let compile_gen = self.compile_generation;
        self.compile_running = true;
        self.compile_output = Some((true, "Running cargo check/run...".into()));
        cx.notify();

        let task = cx.spawn(async move |this, cx| {
            let res = cx
                .background_spawn(async move {
                    run_course_check(
                        &slug,
                        runner_kind,
                        &runner_config,
                        &clean_source,
                        is_bin,
                        &lesson_title,
                        cancel_bg,
                    )
                })
                .await;
            let _ = this.update(cx, |view, cx| {
                if view.compile_generation != compile_gen {
                    return;
                }
                view.compile_running = false;
                view.compile_cancel = None;
                view.compile_task = None;
                let still_selected = view.selection
                    == Some(Selection::Lesson {
                        course_idx: c_idx,
                        chapter_idx: ch_idx,
                        lesson_idx,
                    });
                if still_selected {
                    if res.cancelled {
                        view.compile_output = Some((false, "Compilation cancelled.".into()));
                    } else {
                        view.compile_output = Some((res.ok, res.output.into()));
                    }
                }
                cx.notify();
            });
        });
        self.compile_task = Some(task);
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
        let accent = parse_hex_color(
            self.g_accent.read(cx).value().as_ref(),
            palette::ACCENT_CYAN,
        );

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
                "k" => self.toggle_skip_on_source_selection(window, cx),
                _ => {}
            }
        }
    }

    fn render_center_pane(&self, vp_w: f32, cx: &mut Context<Self>) -> impl IntoElement {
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
                .child("Select a course, chapter, or lesson on the left — or click + Course.")
                .into_any_element();
        };

        let body: gpui::AnyElement = match sel {
            Selection::CourseSettings(c_idx) => {
                let Some(course) = self.courses.get(c_idx) else {
                    return div().into_any_element();
                };
                let published = course.published;
                let runner = course.bundle.runner_kind;
                let accent = course.bundle.accent_color;
                let version = course.bundle.version;
                let horizontal_split = course_settings_horizontal_split(vp_w);
                let slug_input = self.c_slug.read(cx).value();
                let slug_trimmed = slug_input.trim();
                let slug_duplicate = !slug_trimmed.is_empty()
                    && self
                        .courses
                        .iter()
                        .enumerate()
                        .any(|(i, c)| i != c_idx && c.bundle.slug == slug_trimmed);
                let accent_raw = self.c_accent.read(cx).value();
                let accent_invalid = !is_valid_hex_color(accent_raw.as_ref());

                let form_inner = div()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_start()
                            .gap_3()
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .flex()
                                    .flex_col()
                                    .gap_1()
                                    .child(labeled_input("Slug", &self.c_slug))
                                    .when(slug_duplicate, |col| {
                                        col.child(
                                            div()
                                                .text_xs()
                                                .text_color(rgb(palette::TEXT_ERROR))
                                                .child("Slug already used by another course."),
                                        )
                                    }),
                            )
                            .child(labeled_input("Title", &self.c_title).flex_1()),
                    )
                    .child(labeled_input("Tagline", &self.c_tagline))
                    .child(labeled_textarea("Description", &self.c_description))
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_start()
                            .gap_3()
                            .child(labeled_input("Language", &self.c_language).flex_1())
                            .child(labeled_input("Difficulty", &self.c_difficulty).flex_1()),
                    )
                    .child(
                        div()
                            .w(px(200.0))
                            .flex_shrink_0()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .child(
                                div()
                                    .text_xs()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(palette::TEXT_MUTED))
                                    .child("Accent Hex"),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .gap_2()
                                    .child(
                                        div()
                                            .flex_1()
                                            .min_w_0()
                                            .child(Input::new(&self.c_accent)),
                                    )
                                    .child(
                                        div()
                                            .id("st-accent-swatch")
                                            .w(px(28.0))
                                            .h(px(28.0))
                                            .rounded_md()
                                            .bg(rgb(accent))
                                            .border_1()
                                            .border_color(rgb(if accent_invalid {
                                                palette::TEXT_ERROR
                                            } else {
                                                palette::BORDER_BUTTON
                                            }))
                                            .flex_shrink_0(),
                                    ),
                            )
                            .when(accent_invalid, |col| {
                                col.child(
                                    div()
                                        .text_xs()
                                        .text_color(rgb(palette::TEXT_ERROR))
                                        .child("Use #RRGGBB (e.g. #22d3ee)."),
                                )
                            }),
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
                                        (
                                            RunnerKind::RustCli,
                                            "Rust CLI",
                                            "Compiles and runs each lesson with cargo run",
                                        ),
                                        (
                                            RunnerKind::RustGpui,
                                            "GPUI Preview",
                                            "Type-checks and launches GPUI preview windows",
                                        ),
                                        (
                                            RunnerKind::None,
                                            "Typing Only",
                                            "Ghost-typing practice only — no Cargo runner",
                                        ),
                                    ]
                                    .into_iter()
                                    .map(|(rk, label, tip)| {
                                        let active = runner == rk;
                                        let id: SharedString = format!("st-rk-{label}").into();
                                        let btn = Button::new(id)
                                            .small()
                                            .label(label)
                                            .tooltip(tip)
                                            .on_click(cx.listener(move |this, _, _, cx| {
                                                if let Some(c) = this.courses.get_mut(c_idx) {
                                                    c.bundle.runner_kind = rk;
                                                    let slug = c.bundle.slug.clone();
                                                    this.mark_dirty(slug);
                                                    cx.notify();
                                                }
                                            }));
                                        if active {
                                            btn.primary()
                                        } else {
                                            btn.secondary()
                                        }
                                    }),
                                ),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .gap_3()
                            .child(labeled_input("Project Name", &self.c_project_name).flex_1())
                            .child(labeled_input("Binary Name", &self.c_bin_name).flex_1()),
                    );

                let form_col: gpui::AnyElement = if horizontal_split {
                    form_inner
                        .id("st-course-settings-form")
                        .flex_1()
                        .min_w_0()
                        .min_h_0()
                        .overflow_y_scrollbar()
                        .pr_2()
                        .into_any_element()
                } else {
                    form_inner.w_full().flex_shrink_0().into_any_element()
                };

                let code_col = div()
                    .when(horizontal_split, |el| el.flex_1().min_w_0().min_h_0())
                    .when(!horizontal_split, |el| el.w_full().flex_shrink_0())
                    .flex()
                    .flex_col()
                    .gap_1p5()
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_0p5()
                            .flex_shrink_0()
                            .child(
                                div()
                                    .text_xs()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(palette::TEXT_MUTED))
                                    .child("Sandbox Cargo.toml"),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(rgb(palette::TEXT_DIM))
                                    .child(if runner == RunnerKind::None {
                                        "Not used when Runner Kind is Typing Only"
                                    } else {
                                        "Cargo manifest used to compile and run lessons in this course"
                                    }),
                            ),
                    )
                    .child(
                        div()
                            .w_full()
                            .when(horizontal_split, |el| el.flex_1().min_h(px(220.0)))
                            .when(!horizontal_split, |el| el.h(px(280.0)).flex_shrink_0())
                            .child(Editor::new(&self.c_cargo_toml).h_full()),
                    );

                let split_body: gpui::AnyElement = if horizontal_split {
                    div()
                        .flex_1()
                        .min_h_0()
                        .min_w_0()
                        .flex()
                        .flex_row()
                        .gap_4()
                        .child(form_col)
                        .child(code_col)
                        .into_any_element()
                } else {
                    div()
                        .id("st-course-settings-split")
                        .flex_1()
                        .min_h_0()
                        .min_w_0()
                        .overflow_y_scrollbar()
                        .pr_2()
                        .flex()
                        .flex_col()
                        .gap_4()
                        .child(form_col)
                        .child(code_col)
                        .into_any_element()
                };

                div()
                    .size_full()
                    .min_h_0()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .child(
                        div()
                            .flex_shrink_0()
                            .flex()
                            .flex_row()
                            .items_center()
                            .justify_between()
                            .pb_2()
                            .border_b_1()
                            .border_color(rgb(palette::BORDER_SUBTLE))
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
                                    .label(if published {
                                        "Published (Live)"
                                    } else {
                                        "Draft"
                                    })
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
                    .child(split_body)
                    .into_any_element()
            }
            Selection::CourseGlossary(c_idx) => {
                let Some(course) = self.courses.get(c_idx) else {
                    return div().into_any_element();
                };
                let mut keys: Vec<String> = course.bundle.glossary.keys().cloned().collect();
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
                                this.g_token
                                    .update(cx, |i, cx| i.set_value(edit_key.clone(), window, cx));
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
                    .id("st-glossary-pane")
                    .size_full()
                    .min_h_0()
                    .overflow_y_scrollbar()
                    .pr_2()
                    .flex()
                    .flex_col()
                    .gap_3()
                    .child(
                        div()
                            .pb_2()
                            .border_b_1()
                            .border_color(rgb(palette::BORDER_SUBTLE))
                            .flex_shrink_0()
                            .text_sm()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(palette::TEXT_TYPED))
                            .child("Course Glossary Tokens (click a token below to edit)"),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .gap_3()
                            .flex_shrink_0()
                            .child(labeled_input("Token Key", &self.g_token).flex_1())
                            .child(labeled_input("Badge", &self.g_badge).flex_1())
                            .child(
                                labeled_input("Accent Hex", &self.g_accent)
                                    .w(px(136.0))
                                    .flex_shrink_0(),
                            ),
                    )
                    .child(labeled_input("Display Title", &self.g_title))
                    .child(labeled_textarea("Tooltip Summary", &self.g_summary))
                    .child(
                        div().flex().flex_row().flex_shrink_0().child(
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
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_1p5()
                            .flex_shrink_0()
                            .children(token_rows),
                    )
                    .into_any_element()
            }
            Selection::Chapter { .. } => div()
                .id("st-chapter-pane")
                .size_full()
                .min_h_0()
                .overflow_y_scrollbar()
                .pr_2()
                .flex()
                .flex_col()
                .gap_3()
                .child(
                    div()
                        .pb_2()
                        .border_b_1()
                        .border_color(rgb(palette::BORDER_SUBTLE))
                        .flex_shrink_0()
                        .text_sm()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(palette::TEXT_TYPED))
                        .child("Chapter Settings"),
                )
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .gap_3()
                        .flex_shrink_0()
                        .child(
                            labeled_input("Number (e.g. 01)", &self.ch_number)
                                .w(px(140.0))
                                .flex_shrink_0(),
                        )
                        .child(labeled_input("Chapter Title", &self.ch_title).flex_1()),
                )
                .into_any_element(),
            Selection::Lesson { .. } => div()
                .id("st-lesson-pane")
                .size_full()
                .min_h_0()
                .overflow_y_scrollbar()
                .pr_2()
                .flex()
                .flex_col()
                .gap_3()
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .gap_3()
                        .flex_shrink_0()
                        .child(labeled_input("Lesson Slug", &self.l_slug).flex_1())
                        .child(
                            labeled_input("Number", &self.l_number)
                                .w(px(110.0))
                                .flex_shrink_0(),
                        )
                        .child(labeled_input("Active File", &self.l_active_file).flex_1()),
                )
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .gap_3()
                        .flex_shrink_0()
                        .child(labeled_input("Title", &self.l_title).flex_1())
                        .child(labeled_input("Subtitle", &self.l_subtitle).flex_1()),
                )
                .child(labeled_input(
                    "Project Files (comma-separated)",
                    &self.l_project_files,
                ))
                .child(labeled_textarea("Lore / Context", &self.l_lore))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_1p5()
                        .flex_shrink_0()
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .flex_wrap()
                                .items_center()
                                .justify_between()
                                .gap_2()
                                .child(
                                    div()
                                        .text_xs()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(rgb(palette::TEXT_MUTED))
                                        .child(
                                            "Source Code (/// @static lines · /*@skip*/.../*@endskip*/ skips)",
                                        ),
                                )
                                .child(
                                    div()
                                        .flex()
                                        .flex_row()
                                        .items_center()
                                        .gap_1p5()
                                        .child(
                                            Button::new("st-toggle-skip-btn")
                                                .secondary()
                                                .xsmall()
                                                .label("Toggle /*@skip*/ (⌃K)")
                                                .on_click(cx.listener(|this, _, window, cx| {
                                                    this.toggle_skip_on_source_selection(window, cx);
                                                })),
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
                                ),
                        )
                        .child(
                            div()
                                .w_full()
                                .h(px(360.0))
                                .child(Editor::new(&self.l_source).h_full()),
                        ),
                )
                .into_any_element(),
        };

        div()
            .id("studio-center-pane")
            .size_full()
            .min_h_0()
            .p_4()
            .rounded_xl()
            .bg(rgb(palette::BG_CARD))
            .border_1()
            .border_color(rgb(palette::BORDER_SUBTLE))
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

        if self.pending_clear_auth_password {
            self.pending_clear_auth_password = false;
            self.auth_password
                .update(cx, |i, cx| i.set_value(String::new(), window, cx));
        }

        if self.pending_close_dialog {
            self.pending_close_dialog = false;
            window.close_dialog(cx);
        }

        if let Some((ok, msg)) = self.pending_toast.take() {
            let note = if ok {
                Notification::success(msg)
            } else {
                Notification::error(msg)
            };
            window.push_notification(note, cx);
        }

        if let Some((course, in_git, has_gh)) = self.pending_pr_dialog.take() {
            self.show_pr_dialog(course, in_git, has_gh, window, cx);
        }

        let tree_w = (metrics.vp_w * 0.21).clamp(220.0, 320.0);
        let preview_w = (metrics.vp_w * 0.32).clamp(300.0, 500.0);
        let has_dirty = !self.dirty_courses.is_empty();
        let mode = self.mode();
        let admin_badge_label = self
            .admin_auth
            .as_ref()
            .map(|a| format!("ADMIN · {}", a.label()));
        let can_sign_out = self
            .admin_auth
            .as_ref()
            .is_some_and(|a| !a.is_service_key());
        let selected_lesson = match self.selection {
            Some(Selection::Lesson {
                course_idx,
                chapter_idx,
                lesson_idx,
            }) => Some((course_idx, chapter_idx, lesson_idx)),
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
                    .child(self.render_center_pane(metrics.vp_w, cx)),
            )
            .child(
                resizable_panel()
                    .visible(selected_lesson.is_some())
                    .fixed()
                    .size(px(preview_w))
                    .size_range(px(260.0)..px(600.0))
                    .when_some(selected_lesson, |p, (c, ch, l)| {
                        p.child(self.render_lesson_preview_pane(c, ch, l, cx))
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
                            .child(Tag::primary().outline().small().child("CodeStep Studio"))
                            .child(if let Some(label) = admin_badge_label {
                                Tag::success().outline().small().child(label)
                            } else {
                                Tag::info().outline().small().child("CONTRIBUTOR · LOCAL")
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
                            .flex_wrap()
                            .items_center()
                            .gap_2()
                            .child(
                                Button::new("st-validate-btn")
                                    .secondary()
                                    .small()
                                    .icon(IconName::Check)
                                    .label("Validate")
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.validate_selected_course(cx);
                                    })),
                            )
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
                            .child(
                                Button::new("st-export-btn")
                                    .secondary()
                                    .small()
                                    .icon(IconName::FileText)
                                    .label("Export JSON")
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.export_selected_json(cx);
                                    })),
                            )
                            .when(mode == StudioMode::Admin, |row| {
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
                            })
                            .when(mode == StudioMode::Contributor, |row| {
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
                            .child(match mode {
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
                            .when(mode == StudioMode::Contributor, |row| {
                                row.child(
                                    Button::new("st-create-pr-btn")
                                        .primary()
                                        .small()
                                        .icon(IconName::ExternalLink)
                                        .loading(self.pr_creating)
                                        .label("Propose PR")
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.prepare_pr_dialog(cx);
                                        })),
                                )
                                .child(
                                    Button::new("st-admin-signin-btn")
                                        .secondary()
                                        .small()
                                        .icon(IconName::User)
                                        .label("Admin Sign In")
                                        .on_click(cx.listener(|this, _, window, cx| {
                                            this.open_admin_sign_in_dialog(window, cx);
                                        })),
                                )
                            })
                            .when(can_sign_out, |row| {
                                row.child(
                                    Button::new("st-admin-signout-btn")
                                        .secondary()
                                        .small()
                                        .label("Sign Out")
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.sign_out(cx);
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

fn toggle_skip_in_source(
    source: &str,
    range: std::ops::Range<usize>,
) -> Option<(String, std::ops::Range<usize>)> {
    let start = range.start.min(source.len());
    let end = range.end.min(source.len());
    if !source.is_char_boundary(start) || !source.is_char_boundary(end) {
        return None;
    }

    if start < end {
        let selected = &source[start..end];
        if let Some(inner) = selected
            .strip_prefix(SKIP_OPEN)
            .and_then(|s| s.strip_suffix(SKIP_CLOSE))
        {
            let mut out = String::with_capacity(source.len() - SKIP_OPEN.len() - SKIP_CLOSE.len());
            out.push_str(&source[..start]);
            out.push_str(inner);
            out.push_str(&source[end..]);
            return Some((out, start..(start + inner.len())));
        }

        if source[..start].ends_with(SKIP_OPEN) && source[end..].starts_with(SKIP_CLOSE) {
            let new_start = start - SKIP_OPEN.len();
            let mut out = String::with_capacity(source.len() - SKIP_OPEN.len() - SKIP_CLOSE.len());
            out.push_str(&source[..new_start]);
            out.push_str(selected);
            out.push_str(&source[(end + SKIP_CLOSE.len())..]);
            return Some((out, new_start..(new_start + selected.len())));
        }

        let mut out = String::with_capacity(source.len() + SKIP_OPEN.len() + SKIP_CLOSE.len());
        out.push_str(&source[..start]);
        out.push_str(SKIP_OPEN);
        out.push_str(selected);
        out.push_str(SKIP_CLOSE);
        out.push_str(&source[end..]);
        let new_start = start + SKIP_OPEN.len();
        return Some((out, new_start..(new_start + selected.len())));
    }

    // Collapsed cursor: if inside an existing `/*@skip*/.../*@endskip*/`, unwrap it.
    let before = &source[..start];
    let open_pos = before.rfind(SKIP_OPEN)?;
    let after_open = open_pos + SKIP_OPEN.len();
    if before[after_open..].contains(SKIP_CLOSE) {
        return None;
    }
    let close_rel = source[start..].find(SKIP_CLOSE)?;
    let close_pos = start + close_rel;
    let inner = &source[after_open..close_pos];

    let mut out = String::with_capacity(source.len() - SKIP_OPEN.len() - SKIP_CLOSE.len());
    out.push_str(&source[..open_pos]);
    out.push_str(inner);
    out.push_str(&source[(close_pos + SKIP_CLOSE.len())..]);
    let new_cursor = start.saturating_sub(SKIP_OPEN.len());
    Some((out, new_cursor..new_cursor))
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

#[cfg(test)]
mod tests {
    use super::{
        Selection, course_settings_horizontal_split, is_valid_hex_color, move_lesson_in_course,
        next_unique_lesson_id, reorder_chapter_in_course, reorder_lesson_in_chapter,
        toggle_skip_in_source,
    };
    use codestep::curriculum::{ChapterData, LessonData};

    fn sample_lesson(id: &str, num: &str, title: &str) -> LessonData {
        LessonData {
            id: id.to_string(),
            number: num.to_string(),
            title: title.to_string(),
            subtitle: String::new(),
            active_file: "src/main.rs".to_string(),
            project_files: vec!["src/main.rs".to_string()],
            lore: String::new(),
            source: "fn main() {}".to_string(),
        }
    }

    fn sample_chapter(num: &str, title: &str) -> ChapterData {
        ChapterData {
            number: num.to_string(),
            title: title.to_string(),
            lessons: vec![],
        }
    }

    #[test]
    fn toggle_skip_wraps_and_unwraps_selection() {
        let src = "div().bg(rgb(0x0b0e14))";
        let start = src.find("rgb").unwrap();
        let end = start + "rgb(0x0b0e14)".len();

        let (wrapped, sel) = toggle_skip_in_source(src, start..end).unwrap();
        assert_eq!(wrapped, "div().bg(/*@skip*/rgb(0x0b0e14)/*@endskip*/)");
        assert_eq!(&wrapped[sel.clone()], "rgb(0x0b0e14)");

        let (unwrapped, sel2) = toggle_skip_in_source(&wrapped, sel).unwrap();
        assert_eq!(unwrapped, src);
        assert_eq!(&unwrapped[sel2], "rgb(0x0b0e14)");
    }

    #[test]
    fn toggle_skip_unwraps_from_collapsed_cursor_inside() {
        let src = "let s = /*@skip*/\"hello\"/*@endskip*/;";
        let cursor = src.find("hello").unwrap() + 2;
        let (unwrapped, sel) = toggle_skip_in_source(src, cursor..cursor).unwrap();
        assert_eq!(unwrapped, "let s = \"hello\";");
        assert_eq!(sel.start, sel.end);

        // Collapsed cursor outside any skip block is a no-op.
        assert!(toggle_skip_in_source(&unwrapped, 0..0).is_none());
    }

    #[test]
    fn reorder_chapter_remaps_selection_and_preserves_fields() {
        let mut chapters = vec![
            sample_chapter("00", "Prologue"),
            sample_chapter("01", "Foundations"),
            sample_chapter("02", "Ownership"),
        ];

        // Self-drop and OOB are no-ops
        assert_eq!(
            reorder_chapter_in_course(&mut chapters, 0, 1, 1, None),
            (false, None)
        );
        assert_eq!(
            reorder_chapter_in_course(&mut chapters, 0, 0, 5, None),
            (false, None)
        );

        // Move chapter 0 down to index 2 while a lesson inside chapter 2 is selected
        let sel = Some(Selection::Lesson {
            course_idx: 0,
            chapter_idx: 2,
            lesson_idx: 1,
        });
        let (changed, next_sel) = reorder_chapter_in_course(&mut chapters, 0, 0, 2, sel);
        assert!(changed);
        assert_eq!(
            chapters
                .iter()
                .map(|ch| ch.number.as_str())
                .collect::<Vec<_>>(),
            vec!["01", "02", "00"]
        );
        assert_eq!(
            next_sel,
            Some(Selection::Lesson {
                course_idx: 0,
                chapter_idx: 1,
                lesson_idx: 1,
            })
        );

        // Move chapter 2 back up to index 0 while chapter 2 itself is selected
        let (changed, next_sel) = reorder_chapter_in_course(
            &mut chapters,
            0,
            2,
            0,
            Some(Selection::Chapter {
                course_idx: 0,
                chapter_idx: 2,
            }),
        );
        assert!(changed);
        assert_eq!(chapters[0].number, "00");
        assert_eq!(chapters[0].title, "Prologue");
        assert_eq!(
            next_sel,
            Some(Selection::Chapter {
                course_idx: 0,
                chapter_idx: 0,
            })
        );
    }

    #[test]
    fn reorder_lesson_remaps_selection_and_preserves_ids() {
        let mut lessons = vec![
            sample_lesson("c1l01", "01", "Hello"),
            sample_lesson("c1l02", "1a", "Borrow"),
            sample_lesson("c1l03", "03", "Slices"),
        ];

        // Self-drop / OOB are no-ops
        assert!(!reorder_lesson_in_chapter(&mut lessons, 0, 0, 2, 2, None).0);
        assert!(!reorder_lesson_in_chapter(&mut lessons, 0, 0, 9, 0, None).0);

        // Drag lesson 0 below lesson 2 while lesson 2 is selected -> selection shifts to 1
        let sel = Some(Selection::Lesson {
            course_idx: 0,
            chapter_idx: 0,
            lesson_idx: 2,
        });
        let (changed, next_sel) = reorder_lesson_in_chapter(&mut lessons, 0, 0, 0, 2, sel);
        assert!(changed);
        assert_eq!(
            lessons.iter().map(|l| l.id.as_str()).collect::<Vec<_>>(),
            vec!["c1l02", "c1l03", "c1l01"]
        );
        assert_eq!(lessons[0].number, "1a");
        assert_eq!(
            next_sel,
            Some(Selection::Lesson {
                course_idx: 0,
                chapter_idx: 0,
                lesson_idx: 1,
            })
        );

        // Selection in a different chapter is untouched
        let other_sel = Some(Selection::Lesson {
            course_idx: 0,
            chapter_idx: 1,
            lesson_idx: 0,
        });
        let (changed, next_sel) = reorder_lesson_in_chapter(&mut lessons, 0, 0, 2, 0, other_sel);
        assert!(changed);
        assert_eq!(next_sel, other_sel);
    }

    #[test]
    fn course_settings_split_breakpoint_guards_narrow_viewports() {
        assert!(!course_settings_horizontal_split(760.0));
        assert!(!course_settings_horizontal_split(1079.0));
        assert!(course_settings_horizontal_split(1080.0));
        assert!(course_settings_horizontal_split(1440.0));
    }

    #[test]
    fn hex_color_validation_accepts_valid_and_rejects_invalid() {
        assert!(is_valid_hex_color("#22d3ee"));
        assert!(is_valid_hex_color("#000000"));
        assert!(is_valid_hex_color("#FFFFFF"));
        assert!(is_valid_hex_color("38bdf8"));
        assert!(!is_valid_hex_color(""));
        assert!(!is_valid_hex_color("#"));
        assert!(!is_valid_hex_color("#12345g"));
        assert!(!is_valid_hex_color("#zzzzzz"));
        assert!(!is_valid_hex_color("not-a-color"));
    }

    #[test]
    fn move_lesson_across_chapters_inserts_appends_and_remaps_selection() {
        let mut ch0 = sample_chapter("01", "Intro");
        ch0.lessons = vec![
            sample_lesson("c1l01", "01", "A"),
            sample_lesson("c1l02", "02", "B"),
            sample_lesson("c1l03", "03", "C"),
        ];
        let mut ch1 = sample_chapter("02", "Core");
        ch1.lessons = vec![
            sample_lesson("c2l01", "01", "X"),
            sample_lesson("c2l02", "02", "Y"),
        ];
        let ch2 = sample_chapter("03", "Empty");
        let mut chapters = vec![ch0, ch1, ch2];

        // No-ops: dropping onto own chapter header, self-drop, or OOB indices.
        assert!(!move_lesson_in_course(&mut chapters, 0, 0, 1, 0, None, None).0);
        assert!(!move_lesson_in_course(&mut chapters, 0, 0, 1, 0, Some(1), None).0);
        assert!(!move_lesson_in_course(&mut chapters, 0, 9, 0, 1, None, None).0);
        assert!(!move_lesson_in_course(&mut chapters, 0, 0, 9, 1, None, None).0);
        assert!(!move_lesson_in_course(&mut chapters, 0, 0, 0, 1, Some(9), None).0);

        // 1. Move B (0, 1) into chapter 1 at index 1 (before Y) while B itself is selected.
        let (changed, next_sel) = move_lesson_in_course(
            &mut chapters,
            0,
            0,
            1,
            1,
            Some(1),
            Some(Selection::Lesson {
                course_idx: 0,
                chapter_idx: 0,
                lesson_idx: 1,
            }),
        );
        assert!(changed);
        assert_eq!(
            chapters[0]
                .lessons
                .iter()
                .map(|l| l.id.as_str())
                .collect::<Vec<_>>(),
            vec!["c1l01", "c1l03"]
        );
        assert_eq!(
            chapters[1]
                .lessons
                .iter()
                .map(|l| l.id.as_str())
                .collect::<Vec<_>>(),
            vec!["c2l01", "c1l02", "c2l02"]
        );
        // Immutable id & number preserved
        assert_eq!(chapters[1].lessons[1].id, "c1l02");
        assert_eq!(chapters[1].lessons[1].number, "02");
        assert_eq!(
            next_sel,
            Some(Selection::Lesson {
                course_idx: 0,
                chapter_idx: 1,
                lesson_idx: 1,
            })
        );

        // 2. Move A (0, 0) into chapter 1 at index 0 while Y (1, 2) is selected -> Y shifts to (1, 3).
        let (changed, next_sel) = move_lesson_in_course(
            &mut chapters,
            0,
            0,
            0,
            1,
            Some(0),
            Some(Selection::Lesson {
                course_idx: 0,
                chapter_idx: 1,
                lesson_idx: 2,
            }),
        );
        assert!(changed);
        assert_eq!(
            next_sel,
            Some(Selection::Lesson {
                course_idx: 0,
                chapter_idx: 1,
                lesson_idx: 3,
            })
        );

        // 3. Append X (1, 1) onto empty chapter 2 header (None) while Y (1, 3) is selected -> Y shifts to (1, 2).
        let (changed, next_sel) = move_lesson_in_course(
            &mut chapters,
            0,
            1,
            1,
            2,
            None,
            Some(Selection::Lesson {
                course_idx: 0,
                chapter_idx: 1,
                lesson_idx: 3,
            }),
        );
        assert!(changed);
        assert_eq!(
            chapters[2]
                .lessons
                .iter()
                .map(|l| l.id.as_str())
                .collect::<Vec<_>>(),
            vec!["c2l01"]
        );
        assert_eq!(
            next_sel,
            Some(Selection::Lesson {
                course_idx: 0,
                chapter_idx: 1,
                lesson_idx: 2,
            })
        );

        // 4. Selection in another course is untouched.
        let other_course_sel = Some(Selection::Lesson {
            course_idx: 1,
            chapter_idx: 0,
            lesson_idx: 0,
        });
        let (changed, next_sel) =
            move_lesson_in_course(&mut chapters, 0, 2, 0, 0, None, other_course_sel);
        assert!(changed);
        assert_eq!(next_sel, other_course_sel);
        assert!(chapters[2].lessons.is_empty());
        assert_eq!(
            chapters[0]
                .lessons
                .iter()
                .map(|l| l.id.as_str())
                .collect::<Vec<_>>(),
            vec!["c1l03", "c2l01"]
        );
    }

    #[test]
    fn next_unique_lesson_id_avoids_collisions_across_chapters() {
        let mut ch0 = sample_chapter("01", "First");
        ch0.lessons = vec![sample_lesson("c2l01", "01", "Moved from Ch2")];
        let ch1 = sample_chapter("02", "Second");
        let chapters = vec![ch0, ch1];

        // Chapter 1 is empty, so naive local check would emit "c2l01", which collides with ch0!
        let (num, id) = next_unique_lesson_id(&chapters, 1);
        assert_eq!(num, 2);
        assert_eq!(id, "c2l02");
    }
}
