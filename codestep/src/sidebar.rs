use crate::CodeStepApp;
use crate::curriculum::EpisodeData;
use crate::glossary::palette;
use crate::layout::{LayoutMetrics, ScreenTier};
use gpui::{Context, FontWeight, IntoElement, SharedString, div, prelude::*, px, rgb, rgba};

impl CodeStepApp {
    pub(crate) fn render_sidebar(
        &self,
        metrics: &LayoutMetrics,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let course = self.active_course();
        let project_root = course.project_root_name().to_string();
        let ep = self.current_episode();
        let viewed_file = self.viewing_file.as_deref().unwrap_or(&ep.active_file);
        let root_open = !self.collapsed_dirs.contains(&project_root);
        let src_open = !self.collapsed_dirs.contains("src");
        let tests_open = !self.collapsed_dirs.contains("tests");

        let src_files: Vec<&str> = ep
            .project_files
            .iter()
            .map(String::as_str)
            .filter(|f| f.starts_with("src/"))
            .collect();
        let test_files: Vec<&str> = ep
            .project_files
            .iter()
            .map(String::as_str)
            .filter(|f| f.starts_with("tests/"))
            .collect();
        let root_files: Vec<&str> = ep
            .project_files
            .iter()
            .map(String::as_str)
            .filter(|f| !f.contains('/'))
            .collect();

        let file_count = ep.project_files.len();

        div()
            .id("project-sidebar")
            .w(px(metrics.project_sidebar_w))
            .flex_shrink_0()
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
                                .border_color(rgb(palette::BORDER_SUBTLE))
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
                                                .border_color(rgb(palette::BORDER_SUBTLE))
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
                                                        ep.active_file == file,
                                                        cx,
                                                    )
                                                })),
                                        )
                                    })
                                })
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
                                                    self.render_tree_file_row(
                                                        file,
                                                        name,
                                                        viewed_file == file,
                                                        ep.active_file == file,
                                                        cx,
                                                    )
                                                })),
                                        )
                                    })
                                })
                                .children(root_files.iter().map(|&file| {
                                    self.render_tree_file_row(
                                        file,
                                        file,
                                        viewed_file == file,
                                        ep.active_file == file,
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
        let id: SharedString = format!("tree-dir-{dir_key}").into();
        let dir_key_owned = dir_key.to_string();
        let label_owned = label.to_string();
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
                div()
                    .w(px(12.0))
                    .flex_shrink_0()
                    .whitespace_nowrap()
                    .text_xs()
                    .text_color(rgb(palette::TEXT_DIM))
                    .child(chevron),
            )
            .child(
                div()
                    .w(px(16.0))
                    .flex_shrink_0()
                    .whitespace_nowrap()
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
                        palette::TEXT_TYPED
                    } else {
                        palette::TEXT_MUTED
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
        is_active_lesson: bool,
        cx: &mut Context<Self>,
    ) -> gpui::AnyElement {
        let row_id: SharedString = format!("tree-file-{full_path}").into();
        let full_path_owned = full_path.to_string();
        let label_owned = label.to_string();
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
            .cursor_pointer()
            .border_l_2()
            .border_color(if is_viewed {
                rgb(if is_active_lesson {
                    palette::ACCENT_CYAN
                } else {
                    palette::ACCENT_AMBER
                })
            } else {
                rgba(0x00000000)
            })
            .bg(if is_viewed {
                rgba(palette::ACCENT_CYAN_HOVER)
            } else {
                rgba(0x00000000)
            })
            .hover(|s| {
                if is_viewed {
                    s
                } else {
                    s.bg(rgba(0xffffff08))
                }
            })
            .on_click(cx.listener(move |this, _, window, cx| {
                this.open_project_file(&full_path_owned, window, cx);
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
                    .min_w_0()
                    .flex_1()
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
                            .min_w_0()
                            .flex_1()
                            .truncate()
                            .text_xs()
                            .font_weight(if is_viewed {
                                FontWeight::SEMIBOLD
                            } else {
                                FontWeight::NORMAL
                            })
                            .text_color(rgb(if is_viewed {
                                palette::TEXT_TYPED
                            } else {
                                palette::TEXT_MUTED
                            }))
                            .child(label_owned),
                    ),
            )
            .when(is_active_lesson, |el| {
                el.child(
                    div()
                        .w(px(6.0))
                        .h(px(6.0))
                        .flex_shrink_0()
                        .rounded_full()
                        .bg(rgb(palette::ACCENT_CYAN)),
                )
            })
            .into_any_element()
    }

    pub(crate) fn render_lore_sidebar(
        &self,
        ep: &EpisodeData,
        metrics: &LayoutMetrics,
    ) -> impl IntoElement {
        let lore_pad = if metrics.tier == ScreenTier::Compact {
            px(12.0)
        } else {
            px(16.0)
        };
        div()
            .id("lore-sidebar")
            .w(px(metrics.lore_sidebar_w))
            .flex_shrink_0()
            .h_full()
            .p(lore_pad)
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
                    .pb_2()
                    .border_b_1()
                    .border_color(rgb(palette::BORDER_SUBTLE))
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap_2()
                    .child(
                        div()
                            .font_family("JetBrainsMono Nerd Font")
                            .text_sm()
                            .whitespace_nowrap()
                            .flex_shrink_0()
                            .text_color(rgb(palette::ACCENT_PURPLE))
                            .child("\u{f02d}"),
                    )
                    .child(
                        div()
                            .text_xs()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(palette::ACCENT_PURPLE))
                            .child("BRIDGE COMMS"),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2p5()
                    .children(ep.lore.split("\n\n").map(|para| {
                        let color = if para.starts_with('[') {
                            palette::TEXT_DIM
                        } else if para.starts_with("VEX:") {
                            palette::ACCENT_CYAN
                        } else if para.starts_with("SERA") {
                            palette::ACCENT_AMBER
                        } else {
                            palette::TEXT_TYPED
                        };
                        div()
                            .text_sm()
                            .text_color(rgb(color))
                            .child(para.to_string())
                    })),
            )
    }
}
