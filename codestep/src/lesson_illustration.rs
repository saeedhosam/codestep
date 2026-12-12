//! Interactive Workshop shared by a checkpoint and its Book Notes.
mod model;
use crate::{CodeStepApp, tutor::NativeIllustration, workspace_chrome::AppPalette};
use gpui::{
    Bounds, Context, Div, FontWeight, SharedString, Window, canvas, div, fill, point, prelude::*,
    px, rgb, size, svg,
};
use gpui_component::{
    Sizable as _,
    button::{Button, ButtonVariants as _},
};
use model::{SCENES, SceneAction, SceneDefinition, SceneId, SceneState, find};
use std::time::Instant;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Surface {
    Popup,
    BookNotes,
}

#[derive(Default)]
pub(crate) struct Workshop {
    state: SceneState,
    replay: Option<Instant>,
    map: bool,
    skip: bool,
}

impl Workshop {
    pub(crate) fn restore(&mut self, id: &str) {
        if let Some(scene) = find(id) {
            self.state.apply(scene, SceneAction::Predict(scene.answer));
        }
    }
    pub(crate) fn revealed(&self) -> bool {
        self.skip || self.state.choice.is_some()
    }
}

pub(crate) fn for_lesson(id: &str) -> Option<NativeIllustration> {
    find(id).map(|s| NativeIllustration::Workshop(s.lesson))
}

pub(crate) fn emblem(color: u32, width: f32) -> impl IntoElement {
    svg()
        .data(include_bytes!("lesson_illustration/workshop.svg"))
        .w(px(width))
        .h(px(width * 0.5))
        .flex_shrink_0()
        .text_color(rgb(color))
}

fn strip(
    labels: impl IntoIterator<Item = String>,
    range: (usize, usize),
    colors: &AppPalette,
) -> Div {
    div()
        .w_full()
        .flex()
        .gap(px(2.))
        .children(labels.into_iter().enumerate().map(|(i, label)| {
            let selected = (range.0..range.1).contains(&i);
            div()
                .flex_1()
                .min_w_0()
                .py_1()
                .text_center()
                .text_xs()
                .bg(rgb(if selected {
                    colors.accent
                } else {
                    colors.hover
                }))
                .text_color(rgb(if selected { colors.canvas } else { colors.text }))
                .child(label)
        }))
}

// Mark the position of a borrow, owner or value on a discrete time axis.
fn trace(
    scene: &'static SceneDefinition,
    state: SceneState,
    colors: &'static AppPalette,
    phase: f32,
) -> Div {
    let n = scene.frames.len();
    let mut graph = div().w_full().flex().flex_col().gap_1();
    match scene.id {
        SceneId::Array => {
            return graph.child(strip(
                (1..=5).map(|x| x.to_string()),
                state.range(scene),
                colors,
            ));
        }
        SceneId::Text => {
            let sample = scene.frames[state.step].0;
            return graph.child(strip(
                sample.bytes().map(|b| {
                    if b.is_ascii() {
                        if b == 32 {
                            "␣".into()
                        } else {
                            char::from(b).to_string()
                        }
                    } else {
                        format!("{b:02X}")
                    }
                }),
                state.range(scene),
                colors,
            ));
        }
        SceneId::LastUse => {}
        _ => return machine(scene.id, state.step, colors, phase),
    }
    graph = graph.child(
        div()
            .text_xs()
            .text_color(rgb(colors.info))
            .child("r1, r2   /   shared"),
    );
    graph = graph.child(
        canvas(
            |_, _, _| (),
            move |bounds, _, window, _| {
                let width = f32::from(bounds.size.width);
                let slot = width / n as f32;
                let mut paint = |x: f32, y: f32, w: f32, h: f32, color: u32| {
                    window.paint_quad(fill(
                        Bounds::new(
                            bounds.origin + point(px(x), px(y)),
                            size(px(w.max(0.)), px(h)),
                        ),
                        rgb(color),
                    ));
                };
                for i in 0..n {
                    paint(slot * i as f32, 0., slot - 2., 32., colors.hover);
                }
                let end = slot * (state.step as f32 + phase);
                let shared = if state.late_read { 3.5 } else { 2. };
                paint(0., 5., end.min(slot * shared), 6., colors.info);
                if end > slot * 2. {
                    paint(
                        slot * 2.,
                        21.,
                        end - slot * 2.,
                        6.,
                        if state.conflict(scene) {
                            colors.error
                        } else {
                            colors.success
                        },
                    );
                    if state.late_read {
                        paint(
                            slot * 2.,
                            12.,
                            (end - slot * 2.).min(slot * 1.5),
                            8.,
                            colors.error,
                        );
                    }
                }
                paint((end - 2.).max(0.), 0., 2., 32., colors.warning);
            },
        )
        .w_full()
        .h(px(32.)),
    );
    graph.child(
        div()
            .text_xs()
            .text_right()
            .text_color(rgb(if state.conflict(scene) {
                colors.error
            } else {
                colors.success
            }))
            .child("r3   /   exclusive"),
    )
}

impl CodeStepApp {
    #[cfg(feature = "desktop-smoke")]
    pub(crate) fn smoke_workshop(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let entry = crate::challenge::entries(self.active_course())
            .find(|e| e.spec.after_lesson == "rb_c4e02_last_use")
            .unwrap();
        self.select_lesson(entry.chapter, entry.lesson, window, cx);
        let source = self.assemble_lesson_files();
        let scene = find("rb_c4e02_last_use").unwrap();
        self.act_on_scene(scene, SceneAction::Predict(1), cx);
        assert!(self.workshop.state.conflict(scene));
        self.act_on_scene(scene, SceneAction::ToggleRead, cx);
        assert!(!self.workshop.state.conflict(scene));
        assert_eq!(source, self.assemble_lesson_files());
        self.workshop.map = true;
        self.show_notes(window, cx);
    }

    pub(crate) fn handle_workshop_key(
        &mut self,
        key: &gpui::Keystroke,
        cx: &mut Context<Self>,
    ) -> bool {
        let mods = &key.modifiers;
        if mods.control || mods.platform || mods.alt || mods.shift {
            return false;
        }
        let Some(NativeIllustration::Workshop(id)) =
            self.tutor_guidance(false).and_then(|g| g.illustration)
        else {
            return false;
        };
        let Some(scene) = find(id) else { return false };
        let state = self.workshop.state;
        let action = match (state.choice, key.key.as_str()) {
            (None, "1") => SceneAction::Predict(0),
            (None, "2") => SceneAction::Predict(1),
            (None, "enter") => {
                self.workshop.skip = true;
                cx.notify();
                return true;
            }
            (Some(_), "left") => SceneAction::Seek(state.step.saturating_sub(1)),
            (Some(_), "right") => SceneAction::Seek(state.step + 1),
            (Some(_), "space") if scene.id == SceneId::LastUse => SceneAction::ToggleRead,
            (Some(_), "up") => SceneAction::End(1),
            (Some(_), "down") => SceneAction::End(-1),
            (Some(_), "[") => SceneAction::Start(-1),
            (Some(_), "]") => SceneAction::Start(1),
            (Some(_), "r") => SceneAction::Retry,
            (Some(_), "p") if !cx.reduce_motion() => {
                self.workshop
                    .state
                    .apply(scene, SceneAction::Seek(scene.frames.len() - 1));
                self.workshop.replay = Some(Instant::now());
                cx.notify();
                return true;
            }
            _ => return false,
        };
        self.act_on_scene(scene, action, cx);
        true
    }

    fn act_on_scene(
        &mut self,
        scene: &'static SceneDefinition,
        action: SceneAction,
        cx: &mut Context<Self>,
    ) {
        self.workshop.replay = None;
        self.workshop.skip = false;
        if self.workshop.state.apply(scene, action)
            && self
                .all_progress
                .workshop
                .discoveries
                .insert(scene.lesson.into())
        {
            self.persist_progress();
        }
        cx.notify();
    }

    pub(crate) fn render_lesson_illustration(
        &self,
        kind: NativeIllustration,
        surface: Surface,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let NativeIllustration::Workshop(id) = kind;
        let Some(scene) = find(id) else { return div() };
        let c = self.app_palette();
        let saved = &self.all_progress.workshop;
        let mut state = self.workshop.state;
        let mut phase = 1.;
        if !cx.reduce_motion()
            && let Some(start) = self.workshop.replay
        {
            let time = start.elapsed().as_secs_f32() / 1.5;
            if time < 1. {
                let frame = time * scene.frames.len() as f32;
                state.step = frame as usize;
                phase = frame.fract();
                window.request_animation_frame();
            }
        }
        let button_id = |key: &str| SharedString::from(format!("workshop-{surface:?}-{id}-{key}"));
        let action = |key: &str, label: &'static str, event: SceneAction| {
            Button::new(button_id(key))
                .xsmall()
                .label(label)
                .on_click(cx.listener(move |this, _, _, cx| this.act_on_scene(scene, event, cx)))
        };
        let row = || div().flex().flex_wrap().items_center().gap_1();
        let mut card = div()
            .w_full()
            .min_w_0()
            .mb_2()
            .p_2()
            .border_1()
            .border_color(rgb(c.line))
            .bg(rgb(c.canvas))
            .text_color(rgb(c.text))
            .text_xs()
            .flex()
            .flex_col()
            .gap_2()
            .child(
                row()
                    .child(emblem(c.warning, 56.))
                    .child(
                        div()
                            .flex_1()
                            .child(div().text_color(rgb(c.warning)).child("WORKSHOP  /  MODEL"))
                            .child(div().font_weight(FontWeight::SEMIBOLD).child(scene.title)),
                    )
                    .when(surface == Surface::BookNotes, |r| {
                        r.child(
                            Button::new(button_id("compact"))
                                .ghost()
                                .xsmall()
                                .label(if saved.compact { "Expand" } else { "Fold" })
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.all_progress.workshop.compact =
                                        !this.all_progress.workshop.compact;
                                    this.persist_progress();
                                    cx.notify();
                                })),
                        )
                    }),
            );
        if surface == Surface::BookNotes && saved.compact {
            return card;
        }
        card = card.child(scene.question);
        if let Some(choice) = state.choice {
            let right = choice == scene.answer;
            let (source, _) = scene.frames[state.step];
            card = card
                .child(
                    div()
                        .text_color(rgb(if right { c.success } else { c.warning }))
                        .child(format!(
                            "{}  ·  {}",
                            if right { "Discovered" } else { "Look again" },
                            scene.choices[choice]
                        )),
                )
                .child(scene.insight)
                .when(
                    right && SCENES.iter().all(|s| saved.discoveries.contains(s.lesson)),
                    |card| {
                        card.child(
                            div()
                                .text_color(rgb(c.success))
                                .child("Workshop complete • Find the dispatch machine on the map."),
                        )
                    },
                )
                .child(
                    div()
                        .font_family(self.code_font_family)
                        .text_color(rgb(c.info))
                        .child(if scene.id == SceneId::Array {
                            "let a = [1, 2, 3, 4, 5];"
                        } else {
                            source
                        }),
                )
                .child(trace(scene, state, c, phase))
                .child(
                    div()
                        .text_color(rgb(if state.conflict(scene) {
                            c.error
                        } else {
                            c.text
                        }))
                        .child(state.caption(scene)),
                )
                .child(
                    row()
                        .children((0..scene.frames.len()).map(|i| {
                            let label = format!("{}", i + 1);
                            action(&label, ["1", "2", "3", "4"][i], SceneAction::Seek(i))
                                .accessibility_label(format!(
                                    "Step {}: {}",
                                    i + 1,
                                    scene.frames[i].0
                                ))
                                .when(state.step == i, |b| b.primary())
                        }))
                        .when(!cx.reduce_motion(), |r| {
                            r.child(
                                Button::new(button_id("replay"))
                                    .ghost()
                                    .xsmall()
                                    .label("Replay")
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.workshop.state.apply(
                                            scene,
                                            SceneAction::Seek(scene.frames.len() - 1),
                                        );
                                        this.workshop.replay = Some(Instant::now());
                                        cx.notify();
                                    })),
                            )
                        })
                        .when(!right, |r| {
                            r.child(action("reset", "Retry", SceneAction::Retry).ghost())
                        }),
                )
                .when(matches!(scene.id, SceneId::Text | SceneId::Array), |g| {
                    g.child(
                        row()
                            .child(action("start-minus", "Start −", SceneAction::Start(-1)))
                            .child(action("start-plus", "Start +", SceneAction::Start(1)))
                            .child(action("end-minus", "End −", SceneAction::End(-1)))
                            .child(action("end-plus", "End +", SceneAction::End(1))),
                    )
                })
                .when(scene.id == SceneId::LastUse, |g| {
                    g.child(action(
                        "toggle",
                        if state.late_read {
                            "Restore lesson order"
                        } else {
                            "Read r1 again"
                        },
                        SceneAction::ToggleRead,
                    ))
                });
        } else {
            card = card.child(
                row()
                    .child(action("a", scene.choices[0], SceneAction::Predict(0)))
                    .child(action("b", scene.choices[1], SceneAction::Predict(1)))
                    .when(surface == Surface::Popup && !self.workshop.skip, |r| {
                        r.child(
                            Button::new(button_id("skip"))
                                .ghost()
                                .xsmall()
                                .label("Read note")
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.workshop.skip = true;
                                    cx.notify();
                                })),
                        )
                    }),
            );
        }
        if surface == Surface::BookNotes {
            card = card.child(
                row().child(
                    Button::new(button_id("map"))
                        .ghost()
                        .xsmall()
                        .label(format!(
                            "{}  ·  {}/{}",
                            if self.workshop.map {
                                "Close map"
                            } else {
                                "Discovery map"
                            },
                            saved.discoveries.len(),
                            SCENES.len()
                        ))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.workshop.map = !this.workshop.map;
                            cx.notify();
                        })),
                ),
            );
            if self.workshop.map {
                card = card.child(self.workshop_map(cx));
            }
        }
        card
    }

    fn workshop_map(&self, cx: &mut Context<Self>) -> Div {
        let saved = &self.all_progress.workshop;
        let chapter = self.selected_chapter;
        let lessons = &self.active_course().chapters[chapter].lessons;
        let mut map = div().flex().flex_col().gap_1();
        let solved: std::collections::BTreeSet<_> = crate::challenge::entries(self.active_course())
            .filter(|e| e.chapter == chapter && saved.mastered.contains(e.spec.id))
            .map(|e| e.lesson)
            .collect();
        for (index, scene) in SCENES.iter().enumerate() {
            let Some(lesson) = lessons.iter().position(|l| l.id == scene.lesson) else {
                continue;
            };
            let found = saved.discoveries.contains(scene.lesson);
            let mastered = solved.contains(&lesson);
            map = map.child(
                Button::new(("workshop-stop", index))
                    .xsmall()
                    .ghost()
                    .label(format!(
                        "{:02}   {}  {}",
                        index + 1,
                        scene.title,
                        match (found, mastered) {
                            (true, true) => "◆ ✓",
                            (true, false) => "◆",
                            (false, true) => "✓",
                            _ => "·",
                        }
                    ))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.select_lesson(chapter, lesson, window, cx)
                    })),
            );
        }
        map.child("◆ Discovery    ✓ Solved challenge").when_some(
            crate::challenge::workshop_boss(self.active_course()),
            |map, boss| {
                map.child(
                    Button::new("workshop-boss")
                        .xsmall()
                        .label(if saved.mastered.contains(boss.spec.id) {
                            "✓ Replay dispatch"
                        } else {
                            "Optional boss • Dispatch"
                        })
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.open_challenge_entry(boss, window, cx)
                        })),
                )
            },
        )
    }
}

// A wire joins a binding (top) to the storage it can reach (bottom).
// Separated banks make aliasing, copying and moving visually distinct.
fn machine(scene: SceneId, step: usize, colors: &'static AppPalette, phase: f32) -> Div {
    use SceneId::*;
    type Bank = (
        &'static [&'static str],
        &'static [&'static str],
        &'static [(usize, usize)],
    );
    let (names, values, links): Bank = match (scene, step) {
        (Scope, 1) => (&["s"], &["literal • hello"], &[(0, 0)]),
        (Scope, _) => (&["no binding"], &["literal • hello"], &[]),
        (Grow, 0) => (&["s"], &["hello"], &[(0, 0)]),
        (Grow, 1) => (&["s"], &["hello, world!"], &[(0, 0)]),
        (Grow, _) => (&["out of scope"], &["released"], &[]),
        (Clone, 0) => (&["s1", "s2"], &["hello", "hello"], &[(0, 0), (1, 1)]),
        (Clone, 1) => (&["s1", "s2"], &["hello", "hello!"], &[(0, 0), (1, 1)]),
        (Clone, _) => (&["s1 • moved", "s2"], &["hello"], &[(1, 0)]),
        (Copy, 0) => (&["x"], &["5"], &[(0, 0)]),
        (Copy, 1) => (&["x", "y"], &["5", "5"], &[(0, 0), (1, 1)]),
        (Copy, _) => (&["x", "y"], &["5", "6"], &[(0, 0), (1, 1)]),
        (Call, 0) => (&["s", "worker"], &["hello"], &[(0, 0)]),
        (Call, 1) => (&["moved", "worker"], &["hello"], &[(1, 0)]),
        (Call, 2) => (&["moved", "returned"], &["released"], &[]),
        (Call, _) => (&["x"], &["5"], &[(0, 0)]),
        (Return, 0) => (&["s2", "function", "s3"], &["hello"], &[(0, 0)]),
        (Return, 1) => (&["s2", "function", "s3"], &["hello"], &[(1, 0)]),
        (Return, _) => (&["s2", "function", "s3"], &["hello"], &[(2, 0)]),
        (Tuple, 0) => (&["s"], &["hello"], &[(0, 0)]),
        (Tuple, 1) => (&["s", "length"], &["hello", "5"], &[(0, 0), (1, 1)]),
        (Tuple, _) => (&["s2", "len"], &["hello", "5"], &[(0, 0), (1, 1)]),
        (Read, 0) => (&["&s1"], &["s1 • hello"], &[(0, 0)]),
        (Read, 1) => (&["&s1", "&s1"], &["s1 • hello"], &[(0, 0), (1, 0)]),
        (Read, _) => (
            &["&s1", "&s1", "blocked"],
            &["s1 • hello"],
            &[(0, 0), (1, 0)],
        ),
        (Write, 0) => (&["s"], &["hello"], &[(0, 0)]),
        (Write, 1) => (&["caller", "&mut s"], &["hello, world"], &[(1, 0)]),
        (Write, _) => (&["s"], &["hello, world"], &[(0, 0)]),
        (Parameter, i) => (
            &["range", "String", "literal"],
            &["first_word • &str"],
            &[[(0, 0)], [(1, 0)], [(2, 0)]][i],
        ),
        _ => unreachable!("timeline and slice scenes use their own renderers"),
    };
    let bank = move |labels: &'static [&'static str], top: bool| {
        div()
            .flex()
            .gap_1()
            .children(labels.iter().enumerate().map(|(i, name)| {
                let connected = links
                    .iter()
                    .any(|&(a, b)| if top { a == i } else { b == i });
                let color = if !connected {
                    colors.muted
                } else if top {
                    colors.info
                } else {
                    colors.success
                };
                div()
                    .flex_1()
                    .min_w_0()
                    .py_1()
                    .rounded_md()
                    .text_center()
                    .border_1()
                    .border_color(rgb(if connected { color } else { colors.line }))
                    .bg(rgb(colors.panel))
                    .text_color(rgb(color))
                    .child(*name)
            }))
    };
    div()
        .flex()
        .flex_col()
        .child(bank(names, true))
        .child(
            canvas(
                |_, _, _| (),
                move |bounds, _, window, _| {
                    let w = f32::from(bounds.size.width);
                    let h = f32::from(bounds.size.height);
                    for &(a, b) in links {
                        let x = (a as f32 + 0.5) * w / names.len() as f32;
                        let y = (b as f32 + 0.5) * w / values.len() as f32;
                        let mut path = gpui::PathBuilder::stroke(px(1.5));
                        path.move_to(bounds.origin + point(px(x), px(0.)));
                        path.line_to(bounds.origin + point(px(x), px(h * 0.25)));
                        path.line_to(bounds.origin + point(px(y), px(h * 0.75)));
                        path.line_to(bounds.origin + point(px(y), px(h)));
                        if let Ok(path) = path.build() {
                            window.paint_path(path, rgb(colors.info));
                        }
                        let pos = x + (y - x) * ((phase - 0.25) * 2.).clamp(0., 1.);
                        window.paint_quad(fill(
                            Bounds::new(
                                bounds.origin + point(px(pos - 3.), px((h - 6.) * phase)),
                                size(px(6.), px(6.)),
                            ),
                            rgb(colors.warning),
                        ));
                    }
                },
            )
            .w_full()
            .h(px(32.)),
        )
        .child(bank(values, false))
}

impl CodeStepApp {
    pub(crate) fn workshop_banner(&self, cx: &mut Context<Self>) -> Option<Div> {
        let book = self
            .installed_courses
            .iter()
            .find(|course| course.slug == "rust-the-book")?;
        let progress = &self.all_progress.workshop;
        let discovered = |scene: &SceneDefinition| progress.discoveries.contains(scene.lesson);
        let total = SCENES.iter().filter(|s| discovered(s)).count();
        let next = SCENES.iter().find(|s| !discovered(s)).unwrap_or(&SCENES[0]);
        let (chapter, lesson) = book.chapters.iter().enumerate().find_map(|(i, ch)| {
            ch.lessons
                .iter()
                .position(|l| l.id == next.lesson)
                .map(|j| (i, j))
        })?;
        let c = self.app_palette();
        let complete = total == SCENES.len();
        Some(
            div()
                .flex()
                .items_center()
                .flex_wrap()
                .gap_3()
                .p_3()
                .bg(rgb(c.panel))
                .border_1()
                .border_color(rgb(c.line))
                .child(emblem(if complete { c.success } else { c.warning }, 120.))
                .child(
                    div()
                        .flex_1()
                        .min_w(px(180.))
                        .flex()
                        .flex_col()
                        .gap_1()
                        .child(
                            div()
                                .text_xs()
                                .text_color(rgb(c.warning))
                                .child("THE WORKSHOP   /   RUST  04"),
                        )
                        .child(
                            div()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(rgb(c.text))
                                .child(if complete {
                                    "All 13 discoveries collected"
                                } else {
                                    "Who owns the next move?"
                                }),
                        )
                        .child(div().flex().gap_1().children(SCENES.iter().map(|s| {
                            div().flex_1().h(px(4.)).bg(rgb(if discovered(s) {
                                c.success
                            } else {
                                c.line
                            }))
                        })))
                        .child(div().text_xs().text_color(rgb(c.muted)).child(format!(
                            "{total} / {} discoveries   •   {} challenges solved",
                            SCENES.len(),
                            progress.mastered.len()
                        ))),
                )
                .child(
                    Button::new("home-workshop")
                        .small()
                        .label(if complete {
                            "Revisit the map".into()
                        } else {
                            format!("Explore • {}", next.title)
                        })
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.open_course("rust-the-book", window, cx);
                            this.all_progress.workshop.compact = false;
                            this.select_lesson(chapter, lesson, window, cx);
                            this.show_notes(window, cx);
                            this.workshop.map = complete;
                            cx.notify();
                        })),
                ),
        )
    }
}
