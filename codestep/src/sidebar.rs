use crate::CodeStepApp;
use crate::curriculum::LessonData;
use crate::layout::{LayoutMetrics, ScreenTier};
use gpui::{
    Animation, AnimationExt as _, Context, FontWeight, IntoElement, SharedString, Window, div,
    prelude::*, px, rgb, rgba,
};
use gpui_component::button::{Button, ButtonVariants as _};
use gpui_component::scroll::ScrollableElement as _;
use gpui_component::{Icon, IconName, Sizable as _};
use std::collections::BTreeSet;

impl CodeStepApp {
    pub(crate) fn render_sidebar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let app_colors = self.app_palette();
        let course = self.active_course();
        let project_root = course.project_root_name().to_string();
        let lesson = self.current_lesson();
        let viewed_file = self
            .viewing_file
            .as_deref()
            .unwrap_or(self.active_typing_file.as_str());
        let root_open = !self.collapsed_dirs.contains(&project_root);
        let src_open = !self.collapsed_dirs.contains("src");
        let tests_open = !self.collapsed_dirs.contains("tests");

        let mut all_files: BTreeSet<String> = lesson.project_files.iter().cloned().collect();
        for path in lesson.resolved_files().into_keys() {
            all_files.insert(path);
        }
        all_files.extend(course.runner_config.extra_files.keys().cloned());
        if course.runner_kind != crate::curriculum::RunnerKind::None {
            all_files.insert("Cargo.toml".into());
            if self.cargo_lock_source().is_some() {
                all_files.insert("Cargo.lock".into());
            } else {
                all_files.remove("Cargo.lock");
            }
        }
        let all_files: Vec<String> = all_files.into_iter().collect();

        let src_files: Vec<&str> = all_files
            .iter()
            .map(String::as_str)
            .filter(|f| f.starts_with("src/"))
            .collect();
        let test_files: Vec<&str> = all_files
            .iter()
            .map(String::as_str)
            .filter(|f| f.starts_with("tests/"))
            .collect();
        let root_files: Vec<&str> = all_files
            .iter()
            .map(String::as_str)
            .filter(|f| !f.contains('/'))
            .collect();
        let other_files: Vec<&str> = all_files
            .iter()
            .map(String::as_str)
            .filter(|f| f.contains('/') && !f.starts_with("src/") && !f.starts_with("tests/"))
            .collect();

        let file_count = all_files.len();

        div()
            .id("project-sidebar")
            .size_full()
            .p_3()
            .bg(rgb(app_colors.panel))
            .border_1()
            .border_color(rgb(app_colors.line))
            .flex()
            .flex_col()
            .gap_2()
            .overflow_y_scrollbar()
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .px_1()
                    .pb_2()
                    .border_b_1()
                    .border_color(rgb(app_colors.line))
                    .child(
                        div()
                            .text_xs()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(app_colors.muted))
                            .child("files"),
                    )
                    .child(div().text_xs().text_color(rgb(app_colors.muted)).child(
                        if file_count == 1 {
                            "1 file".to_string()
                        } else {
                            format!("{file_count} files")
                        },
                    )),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_0p5()
                    .child(self.render_tree_dir_row(
                        &project_root,
                        &project_root,
                        root_open,
                        true,
                        cx,
                    ))
                    .when(root_open, |el| {
                        el.child(
                            div()
                                .ml_2p5()
                                .pl_2()
                                .border_l_1()
                                .border_color(rgb(app_colors.line))
                                .flex()
                                .flex_col()
                                .gap_0p5()
                                .when(!src_files.is_empty(), |el| {
                                    el.child(
                                        self.render_tree_dir_row("src", "src", src_open, false, cx),
                                    )
                                    .when(src_open, |el| {
                                        el.child(
                                            div()
                                                .ml_2p5()
                                                .pl_2()
                                                .border_l_1()
                                                .border_color(rgb(app_colors.line))
                                                .flex()
                                                .flex_col()
                                                .gap_0p5()
                                                .children(src_files.iter().map(|&file| {
                                                    let name =
                                                        file.strip_prefix("src/").unwrap_or(file);
                                                    self.render_tree_file_row(
                                                        file,
                                                        name,
                                                        viewed_file == file,
                                                        self.file_sessions.contains_key(file),
                                                        cx,
                                                    )
                                                })),
                                        )
                                    })
                                })
                                .when(!test_files.is_empty(), |el| {
                                    el.child(self.render_tree_dir_row(
                                        "tests", "tests", tests_open, false, cx,
                                    ))
                                    .when(tests_open, |el| {
                                        el.child(
                                            div()
                                                .ml_2p5()
                                                .pl_2()
                                                .border_l_1()
                                                .border_color(rgb(app_colors.line))
                                                .flex()
                                                .flex_col()
                                                .gap_0p5()
                                                .children(test_files.iter().map(|&file| {
                                                    let name =
                                                        file.strip_prefix("tests/").unwrap_or(file);
                                                    self.render_tree_file_row(
                                                        file,
                                                        name,
                                                        viewed_file == file,
                                                        self.file_sessions.contains_key(file),
                                                        cx,
                                                    )
                                                })),
                                        )
                                    })
                                })
                                .children(other_files.iter().map(|&file| {
                                    self.render_tree_file_row(
                                        file,
                                        file,
                                        viewed_file == file,
                                        self.file_sessions.contains_key(file),
                                        cx,
                                    )
                                }))
                                .children(root_files.iter().map(|&file| {
                                    self.render_tree_file_row(
                                        file,
                                        file,
                                        viewed_file == file,
                                        self.file_sessions.contains_key(file),
                                        cx,
                                    )
                                })),
                        )
                    }),
            )
    }

    fn render_tree_dir_row(
        &self,
        dir_key: &str,
        label: &str,
        is_open: bool,
        is_root: bool,
        cx: &mut Context<Self>,
    ) -> gpui::AnyElement {
        let app_colors = self.app_palette();
        let id: SharedString = format!("tree-dir-{dir_key}").into();
        let dir_key_owned = dir_key.to_string();
        let label_owned = label.to_string();

        div()
            .id(id)
            .h(px(24.0))
            .px_1p5()
            .cursor_pointer()
            .hover(|s| s.bg(rgba(0xffffff0a)))
            .on_click(cx.listener(move |this, _, window, cx| {
                if !this.collapsed_dirs.remove(&dir_key_owned) {
                    this.collapsed_dirs.insert(dir_key_owned.clone());
                }
                window.focus(&this.focus_handle, cx);
                cx.notify();
            }))
            .flex()
            .flex_row()
            .items_center()
            .gap_1p5()
            .child(
                Icon::new(if is_open {
                    IconName::ChevronDown
                } else {
                    IconName::ChevronRight
                })
                .xsmall()
                .text_color(rgb(app_colors.muted)),
            )
            .child(
                Icon::new(if is_open {
                    IconName::FolderOpen
                } else {
                    IconName::Folder
                })
                .xsmall()
                .text_color(rgb(app_colors.accent)),
            )
            .child(
                div()
                    .min_w_0()
                    .flex_1()
                    .truncate()
                    .text_xs()
                    .font_weight(if is_root {
                        FontWeight::SEMIBOLD
                    } else {
                        FontWeight::MEDIUM
                    })
                    .text_color(rgb(if is_root {
                        app_colors.text
                    } else {
                        app_colors.muted
                    }))
                    .child(label_owned),
            )
            .into_any_element()
    }

    fn render_tree_file_row(
        &self,
        full_path: &str,
        label: &str,
        is_viewed: bool,
        is_editable_file: bool,
        cx: &mut Context<Self>,
    ) -> gpui::AnyElement {
        let app_colors = self.app_palette();
        let row_id: SharedString = format!("tree-file-{full_path}").into();
        let full_path_owned = full_path.to_string();
        let label_owned = label.to_string();
        let has_compiler_err = self
            .compiler_error_map
            .get(full_path)
            .is_some_and(|v| !v.is_empty());
        let is_file_complete = self
            .file_sessions
            .get(full_path)
            .is_some_and(|s| s.stats().is_complete);
        let (icon_name, icon_color) = if label.ends_with(".rs") {
            (IconName::FileText, app_colors.rust_file)
        } else if label.ends_with(".toml") {
            (IconName::Settings, app_colors.warning)
        } else {
            (IconName::File, app_colors.muted)
        };
        div()
            .id(row_id)
            .h(px(26.0))
            .px_2()
            .cursor_pointer()
            .border_l_2()
            .border_color(if is_viewed {
                rgb(if is_editable_file {
                    app_colors.accent
                } else {
                    app_colors.warning
                })
            } else {
                rgba(0x00000000)
            })
            .bg(if is_viewed {
                rgba(app_colors.accent_soft)
            } else {
                rgba(0x00000000)
            })
            .hover(|s| if is_viewed { s } else { s.bg(rgba(0xffffff08)) })
            .on_click(cx.listener(move |this, _, window, cx| {
                this.open_project_file(&full_path_owned, window, cx);
            }))
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .gap_1p5()
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .min_w_0()
                    .flex_1()
                    .gap_2()
                    .child(Icon::new(icon_name).xsmall().text_color(rgb(icon_color)))
                    .child(
                        div()
                            .min_w_0()
                            .flex_1()
                            .truncate()
                            .text_xs()
                            .font_weight(if is_viewed {
                                FontWeight::SEMIBOLD
                            } else {
                                FontWeight::NORMAL
                            })
                            .text_color(rgb(if has_compiler_err {
                                app_colors.error
                            } else if is_viewed {
                                app_colors.text
                            } else {
                                app_colors.muted
                            }))
                            .child(label_owned),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .flex_shrink_0()
                    .gap_1()
                    .when(has_compiler_err, |el| {
                        el.child(
                            div()
                                .w(px(6.0))
                                .h(px(6.0))
                                .rounded_full()
                                .bg(rgb(app_colors.error)),
                        )
                    })
                    .when(
                        is_editable_file && is_file_complete && !has_compiler_err,
                        |el| {
                            el.child(
                                Icon::new(IconName::Check)
                                    .xsmall()
                                    .text_color(rgb(app_colors.success)),
                            )
                        },
                    ),
            )
            .into_any_element()
    }

    pub(crate) fn render_lore_sidebar(
        &self,
        lesson: &LessonData,
        metrics: &LayoutMetrics,
        tutor: Option<&crate::tutor::Guidance>,
        pulse: Option<usize>,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let app_colors = self.app_palette();
        let is_rust_book = self.active_course().slug == "rust-the-book";
        let chapter = self.current_chapter();
        let popups_enabled = self.all_progress.checkpoint_popups_enabled();
        let showing_checkpoint = !self.book_full && tutor.is_some();
        let checkpoint_note = tutor
            .filter(|_| showing_checkpoint)
            .map(crate::tutor::Guidance::book_note);
        let illustration = is_rust_book
            .then(|| crate::lesson_illustration::for_lesson(&lesson.id))
            .flatten();
        let local = crate::reader::local_text(&lesson.lore);
        let prose = self
            .reference_text()
            .or(checkpoint_note.as_deref())
            .unwrap_or(&local);
        let inline = if showing_checkpoint && self.reading_page.is_none() {
            crate::reader::annotated(prose, app_colors.info)
        } else {
            None
        };
        let note = div()
            .w_full()
            .text_sm()
            .text_color(rgb(app_colors.text))
            .when_some(
                illustration.filter(|_| self.reading_page.is_none()),
                |note, kind| {
                    note.child(self.render_lesson_illustration(
                        kind,
                        crate::lesson_illustration::Surface::BookNotes,
                        window,
                        cx,
                    ))
                },
            )
            .when_some(
                tutor.filter(|_| {
                    showing_checkpoint && self.reading_page.is_none() && illustration.is_none()
                }),
                |el, g| {
                    el.child(
                        div()
                            .mb_3()
                            .flex()
                            .flex_col()
                            .gap_2()
                            .child(
                                div()
                                    .flex()
                                    .flex_wrap()
                                    .justify_between()
                                    .gap_1()
                                    .items_center()
                                    .child(
                                        div()
                                            .text_xs()
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(rgb(app_colors.accent))
                                            .child(if g.complete {
                                                "READY TO RUN".to_owned()
                                            } else {
                                                format!("STEP  {:02}   /   {:02}", g.step, g.total)
                                            }),
                                    ),
                            )
                            .child(div().flex().gap_1().children((1..=g.total).map(|n| {
                                div()
                                    .flex_1()
                                    .h(px(3.))
                                    .rounded_full()
                                    .bg(rgb(if n <= g.step {
                                        app_colors.accent
                                    } else {
                                        app_colors.line
                                    }))
                            })))
                            .child(
                                div()
                                    .text_lg()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(lesson.title.clone()),
                            ),
                    )
                },
            )
            .child(if let Some(text) = inline {
                text.into_any_element()
            } else {
                crate::lore::render_lore_with_style(
                    "lore-sidebar",
                    prose,
                    false,
                    crate::lore::LoreStyle {
                        text: app_colors.text,
                        muted: app_colors.muted,
                        dim: app_colors.muted,
                        code: app_colors.info,
                        quote: app_colors.accent,
                        warm: app_colors.warning,
                        mono: self.code_font_family,
                        radius: 0.0,
                    },
                )
                .into_any_element()
            })
            .when(
                lesson.id == "rb_c3e05_ladder" && self.reading_page.is_none(),
                |d| d.child(self.branch_model(cx)),
            )
            .when(showing_checkpoint && self.reading_page.is_none(), |d| {
                d.children(self.chapter_trace(cx))
            });
        // Reveal only the new note. The whole Markdown tree is already laid
        // out and readable; neither the scrollbar nor the heading animates.
        let note = if let Some(index) = self.book_index(cx) {
            index.into_any_element()
        } else if let Some(sequence) = pulse
            .filter(|_| showing_checkpoint && self.reading_page.is_none() && !cx.reduce_motion())
        {
            note.with_animation(
                ("book-checkpoint-note", sequence),
                Animation::new(std::time::Duration::from_millis(220)),
                |note, phase| note.opacity(0.7 + 0.3 * phase),
            )
            .into_any_element()
        } else {
            note.into_any_element()
        };
        let lore_pad = if metrics.tier == ScreenTier::Compact {
            px(12.0)
        } else {
            px(16.0)
        };
        div()
            .id("lore-sidebar")
            .font_family(".SystemUIFont")
            .size_full()
            .min_h_0()
            .min_w_0()
            .p(lore_pad)
            .bg(rgb(app_colors.panel))
            .border_1()
            .border_color(rgb(app_colors.line))
            .flex()
            .flex_col()
            .gap_3()
            .overflow_hidden()
            .child(
                div()
                    .flex_shrink_0()
                    .pb_2()
                    .border_b_1()
                    .border_color(rgb(app_colors.line))
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap_2()
                    .child(
                        Icon::new(IconName::BookOpen)
                            .small()
                            .text_color(rgb(app_colors.accent)),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .flex_1()
                            .min_w_0()
                            .child(
                                div()
                                    .text_xs()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(rgb(app_colors.accent))
                                    .child(if is_rust_book {
                                        "Book Notes"
                                    } else {
                                        "Lesson Notes"
                                    }),
                            )
                            .child(div().text_xs().text_color(rgb(app_colors.muted)).child(
                                if is_rust_book {
                                    format!("The Rust Book  /  Ch. {}", chapter.number)
                                } else {
                                    format!("Chapter {}  /  {}", chapter.number, chapter.title)
                                },
                            )),
                    )
                    .when(
                        tutor.is_some() && !self.searching_book() && self.reading_page.is_none(),
                        |heading| {
                            heading.child(
                                div().ml_auto().child(
                                    Button::new("toggle-full-book-notes")
                                        .ghost()
                                        .xsmall()
                                        .tooltip(if self.book_full {
                                            "Show checkpoint notes"
                                        } else {
                                            "Show the original full lesson notes"
                                        })
                                        .label(if self.book_full {
                                            "Checkpoint"
                                        } else {
                                            "Full notes"
                                        })
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.reading_page = None;
                                            this.book_full = !this.book_full;
                                            cx.notify();
                                        })),
                                ),
                            )
                        },
                    ),
            )
            .when(
                tutor.is_some() && self.reading_page.is_none() && !self.searching_book(),
                |panel| {
                    panel.child(
                        div().flex_shrink_0().child(
                            Button::new("toggle-checkpoint-popups")
                                .toggled(popups_enabled)
                                .accessibility_label("Checkpoint popups")
                                .ghost()
                                .xsmall()
                                .label(if popups_enabled {
                                    "Checkpoint popups: On"
                                } else {
                                    "Checkpoint popups: Off"
                                })
                                .tooltip("Automatically show Book Notes when a checkpoint starts")
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.toggle_checkpoint_popups(window, cx);
                                })),
                        ),
                    )
                },
            )
            // Keep the panel chrome outside the scrollable Markdown viewport.
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .min_w_0()
                    .w_full()
                    .pr_3()
                    .overflow_y_scrollbar()
                    .id(if self.searching_book() {
                        "rust-book-index".to_string()
                    } else if let Some(i) = self.reading_page {
                        format!("book-page-{i}")
                    } else {
                        match tutor.filter(|_| showing_checkpoint) {
                            Some(guide) => {
                                format!(
                                    "book-notes-{}-{}-{}",
                                    lesson.id, guide.step, guide.complete
                                )
                            }
                            None => format!("book-notes-{}-full", lesson.id),
                        }
                    })
                    .child(note),
            )
            .when(is_rust_book, |p| {
                p.child(self.reading_controls(tutor.map_or("", |g| g.chapter_page), cx))
            })
    }
}
