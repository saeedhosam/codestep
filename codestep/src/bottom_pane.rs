//! Shared height and resize behavior for the lesson terminal and challenge output.
use crate::CodeStepApp;
use gpui::{
    Axis, Context, Div, DragMoveEvent, IntoElement, MouseButton, MouseDownEvent, MouseUpEvent,
    Render, Window, div, prelude::*, px,
};
use gpui_component::resizable::{HandleEdge, resize_handle};

const DEFAULT_HEIGHT: u16 = 180;
const MIN_HEIGHT: u16 = 112;
const MAX_HEIGHT: u16 = 520;

fn max_height(viewport_height: f32) -> u16 {
    ((viewport_height * 0.44).round() as u16).clamp(MIN_HEIGHT, MAX_HEIGHT)
}

fn display_height(preferred: Option<u16>, viewport_height: f32) -> u16 {
    preferred
        .unwrap_or(DEFAULT_HEIGHT)
        .clamp(MIN_HEIGHT, max_height(viewport_height))
}

pub(crate) struct PaneResize {
    start_y: f32,
    start_height: u16,
    preview: Option<u16>,
}

impl PaneResize {
    fn height_at(&self, y: f32, viewport_height: f32) -> u16 {
        let requested = (f32::from(self.start_height) + self.start_y - y).round() as u16;
        display_height(Some(requested), viewport_height)
    }
}

struct PaneDrag;

impl Render for PaneDrag {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
    }
}

impl CodeStepApp {
    pub(crate) fn render_bottom_pane(
        &self,
        viewport_height: f32,
        content: impl IntoElement,
        cx: &mut Context<Self>,
    ) -> Div {
        let preferred = self.all_progress.bottom_pane_height;
        let height = display_height(
            self.bottom_pane_resize
                .as_ref()
                .filter(|_| cx.has_active_drag())
                .and_then(|drag| drag.preview)
                .or(preferred),
            viewport_height,
        );
        div()
            .relative()
            .w_full()
            .h(px(f32::from(height)))
            .flex_shrink_0()
            .child(content)
            .child(
                resize_handle("bottom-pane-divider", Axis::Vertical)
                    .inside(HandleEdge::Leading)
                    .on_drag(PaneDrag, |_, _, _, cx| cx.new(|_| PaneDrag))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, event: &MouseDownEvent, _, _| {
                            this.bottom_pane_resize = Some(PaneResize {
                                start_y: f32::from(event.position.y),
                                start_height: height,
                                preview: None,
                            });
                        }),
                    )
                    .on_drag_move::<PaneDrag>(cx.listener(
                        |this, event: &DragMoveEvent<PaneDrag>, window, cx| {
                            let Some(drag) = &mut this.bottom_pane_resize else {
                                return;
                            };
                            let height = drag.height_at(
                                f32::from(event.event.position.y),
                                f32::from(window.viewport_size().height),
                            );
                            if drag.preview != Some(height) {
                                drag.preview = Some(height);
                                cx.notify();
                            }
                        },
                    ))
                    .on_mouse_up(
                        MouseButton::Left,
                        cx.listener(|this, event: &MouseUpEvent, window, cx| {
                            this.finish_bottom_pane_resize(f32::from(event.position.y), window, cx);
                        }),
                    )
                    .on_mouse_up_out(
                        MouseButton::Left,
                        cx.listener(|this, event: &MouseUpEvent, window, cx| {
                            this.finish_bottom_pane_resize(f32::from(event.position.y), window, cx);
                        }),
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        if this.all_progress.bottom_pane_height.take().is_some() {
                            this.persist_progress();
                            cx.notify();
                        }
                    })),
            )
    }

    fn finish_bottom_pane_resize(&mut self, y: f32, window: &Window, cx: &mut Context<Self>) {
        let Some(drag) = self.bottom_pane_resize.take() else {
            return;
        };
        if drag.preview.is_some() || (cx.has_active_drag() && (drag.start_y - y).abs() >= 3.0) {
            let height = drag.height_at(y, f32::from(window.viewport_size().height));
            if height != drag.start_height {
                self.all_progress.bottom_pane_height = Some(height);
                self.persist_progress();
            }
            cx.notify();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_is_fixed_in_both_compact_and_large_windows() {
        for h in [520.0, 740.0, 1080.0] {
            assert_eq!(display_height(None, h), DEFAULT_HEIGHT);
        }
    }

    #[test]
    fn a_small_window_clamps_display_without_replacing_preference() {
        let saved = Some(340);
        assert_eq!(display_height(saved, 520.0), 229);
        assert_eq!(display_height(saved, 900.0), 340);
        assert_eq!(display_height(Some(0), 520.0), MIN_HEIGHT);
        assert_eq!(display_height(Some(u16::MAX), 1800.0), MAX_HEIGHT);
    }

    #[test]
    fn drag_from_the_divider_grows_upward_and_shrinks_downward() {
        let drag = PaneResize {
            start_y: 550.0,
            start_height: DEFAULT_HEIGHT,
            preview: None,
        };
        assert_eq!(drag.height_at(500.0, 900.0), 230);
        assert_eq!(drag.height_at(600.0, 900.0), 130);
    }
}
