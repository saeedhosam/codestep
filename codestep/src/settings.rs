use crate::{
    CodeStepApp, chrome,
    layout::LayoutMetrics,
    storage::{EditorTheme, TypingStyle},
};
use gpui::{Context, FontWeight, KeyDownEvent, Modifiers, Window, div, prelude::*, px, rgb};
use gpui_component::{
    IconName, Sizable as _,
    button::{Button, ButtonVariants as _},
    scroll::ScrollableElement as _,
};

impl CodeStepApp {
    pub(crate) fn render_settings_button(&self, cx: &mut Context<Self>) -> Button {
        Button::new("open-settings")
            .rounded(px(0.0))
            .small()
            .ghost()
            .icon(IconName::Settings)
            .label("Settings")
            .on_click(cx.listener(|this, _, window, cx| {
                this.settings_open = true;
                this.selector_open = false;
                this.clear_note_hover();
                window.focus(&this.focus_handle, cx);
                cx.notify();
            }))
    }

    fn close_settings(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.settings_open = false;
        if !self.restore_challenge_editor_focus(window, cx) {
            window.focus(&self.focus_handle, cx);
        }
        cx.notify();
    }

    pub(crate) fn render_settings(
        &self,
        metrics: &LayoutMetrics,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let theme = self.all_progress.editor_theme();
        let typing = self.all_progress.typing_style();

        let swatches = [EditorTheme::Dracula, EditorTheme::Graphite]
            .map(|option| {
                let selected = option == theme;
                let colors = chrome::editor_palette(option);
                let (label, id) = match option {
                    EditorTheme::Dracula => ("Dracula", "settings-theme-dracula"),
                    EditorTheme::Graphite => ("Graphite", "settings-theme-graphite"),
                };
                Button::new(id)
                    .rounded(px(0.0))
                    .outline()
                    .when(selected, |button| button.primary())
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(
                                div()
                                    .w(px(18.0))
                                    .h(px(14.0))
                                    .border_1()
                                    .border_color(rgb(colors.accent))
                                    .bg(rgb(colors.background)),
                            )
                            .child(if selected {
                                format!("{label} (selected)")
                            } else {
                                label.to_owned()
                            }),
                    )
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if this.all_progress.editor_theme() != option {
                            this.all_progress.editor_theme = Some(option);
                            chrome::apply_code_editor_theme(cx, option);
                            this.persist_progress();
                            cx.notify();
                        }
                    }))
            })
            .into_iter();
        let typing_choices = [
            (TypingStyle::Normal, "settings-typing-normal", "Normal"),
            (TypingStyle::Vim, "settings-typing-vim", "Neovim-style"),
        ]
        .map(|(option, id, label)| {
            let selected = option == typing;
            Button::new(id)
                .rounded(px(0.0))
                .outline()
                .when(selected, |button| button.primary())
                .label(if selected {
                    format!("{label} (selected)")
                } else {
                    label.to_owned()
                })
                .on_click(cx.listener(move |this, _, _, cx| {
                    if this.all_progress.typing_style() != option {
                        this.all_progress.typing_style = Some(option);
                        this.reset_vim_mode();
                        this.persist_progress();
                        cx.notify();
                    }
                }))
        })
        .into_iter();

        div()
            .id("settings-page")
            .track_focus(&self.focus_handle)
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                if event.keystroke.key.as_str() == "escape"
                    && event.keystroke.modifiers == Modifiers::default()
                {
                    cx.stop_propagation();
                    this.close_settings(window, cx);
                }
            }))
            .size_full()
            .p(px(metrics.root_pad))
            .bg(rgb(chrome::CANVAS))
            .text_color(rgb(chrome::TEXT))
            .font_family(self.code_font_family)
            .flex()
            .flex_col()
            .gap(px(metrics.root_gap))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_3()
                    .border_b_1()
                    .border_color(rgb(chrome::LINE))
                    .pb_2p5()
                    .flex_shrink_0()
                    .child(
                        Button::new("settings-back")
                            .rounded(px(0.0))
                            .small()
                            .ghost()
                            .icon(IconName::ArrowLeft)
                            .label("Back")
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.close_settings(window, cx);
                            })),
                    )
                    .child(
                        div()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(chrome::ACCENT))
                            .child("~/ settings"),
                    ),
            )
            .child(
                div()
                    .id("settings-scroll")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scrollbar()
                    .child(
                        div()
                            .w_full()
                            .max_w(px(740.0))
                            .flex()
                            .flex_col()
                            .gap_4()
                            .child(self.render_rust_setup(cx))
                            .child(settings_section(
                                "Code editor theme",
                                "Changes the editor colors in lessons and challenges. The surrounding app keeps its current theme.",
                                swatches.map(IntoElement::into_any_element),
                            ))
                            .child(settings_section(
                                "Typing style",
                                "Normal keeps the existing editing keys. Neovim-style uses editing modes in lessons and challenges, without a : command line.",
                                typing_choices.map(IntoElement::into_any_element),
                            )),
                    ),
            )
    }
}

fn settings_section(
    title: &'static str,
    description: &'static str,
    choices: impl Iterator<Item = gpui::AnyElement>,
) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap_2()
        .p_4()
        .border_1()
        .border_color(rgb(chrome::LINE))
        .bg(rgb(chrome::PANEL))
        .child(div().font_weight(FontWeight::SEMIBOLD).child(title))
        .child(
            div()
                .text_sm()
                .text_color(rgb(chrome::MUTED))
                .child(description),
        )
        .child(div().flex().flex_wrap().gap_2().pt_1().children(choices))
}
