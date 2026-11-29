use crate::curriculum::{EpisodeSpec, SeasonSpec};

const S3_E01_SOURCE: &str = r#"/// @static use gpui::{
/// @static     Context, IntoElement, Render, ScrollHandle, Window, div, prelude::*, px,
/// @static     rgb,
/// @static };
/// @static
struct FlightLogView {
    entries: Vec<&'static str>,
    scroll: ScrollHandle,
}

impl Render for FlightLogView {
    fn render(&mut self, _w: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let max_y = f32::from(self.scroll.max_offset().height).max(1.0);
        let progress = (-f32::from(self.scroll.offset().y) / max_y).clamp(0.0, 1.0);
        let thumb_top = progress * 160.0;

        div()
            .relative()
            .flex()
            .size_full()
            .child(
                div()
                    .id("flight-log-scroll")
                    .flex_1()
                    .overflow_y_scroll()
                    .track_scroll(&self.scroll)
                    .flex()
                    .flex_col()
                    .gap_2()
                    .p_4()
                    .children(self.entries.iter().map(|line| div().child(*line))),
            )
            .child(
                div()
                    .w(px(6.))
                    .h_full()
                    .bg(rgb(0x11151e))
                    .child(
                        div()
                            .mt(px(thumb_top))
                            .w(px(6.))
                            .h(px(40.))
                            .rounded_full()
                            .bg(rgb(0x22d3ee)),
                    ),
            )
    }
}"#;

const S3_E02_SOURCE: &str = r#"/// @static use gpui::{
/// @static     Context, IntoElement, Render, ScrollStrategy, UniformListScrollHandle,
/// @static     Window, div, prelude::*, rgb, uniform_list,
/// @static };
/// @static
struct BlackBoxLedger {
    records: Vec<&'static str>,
    scroll: UniformListScrollHandle,
}

impl BlackBoxLedger {
    fn jump_to(&self, index: usize) {
        self.scroll.scroll_to_item(index, ScrollStrategy::Top);
    }
}

impl Render for BlackBoxLedger {
    fn render(&mut self, _w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let count = self.records.len();
        uniform_list(
            "blackbox-ledger",
            count,
            cx.processor(|this, range, _w, _cx| {
                range
                    .map(|idx| {
                        div()
                            .px_4()
                            .py_2()
                            .border_b_1()
                            .border_color(rgb(0x1e2430))
                            .child(this.records[idx])
                    })
                    .collect()
            }),
        )
        .track_scroll(&self.scroll)
        .size_full()
    }
}"#;

const S3_E03_SOURCE: &str = r#"/// @static use gpui::{
/// @static     Animation, AnimationExt, Context, IntoElement, Render, Timer,
/// @static     UniformListScrollHandle, WeakEntity, Window, div, prelude::*, px, rgb,
/// @static     uniform_list,
/// @static };
/// @static use std::time::Duration;
/// @static
struct SignalStream {
    packets: Vec<String>,
    loading: bool,
    scroll: UniformListScrollHandle,
}

impl SignalStream {
    fn fetch_next_batch(&mut self, cx: &mut Context<Self>) {
        if self.loading {
            return;
        }
        self.loading = true;
        cx.spawn(|weak: WeakEntity<Self>, mut cx| async move {
            Timer::after(Duration::from_millis(450)).await;
            let _ = weak.update(&mut cx, |this, cx| {
                this.packets.push("BEACON-09 // 1420.4 MHz · Locked".into());
                this.loading = false;
                cx.notify();
            });
        })
        .detach();
    }
}

impl Render for SignalStream {
    fn render(&mut self, _w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.scroll.is_scrolled_to_end() {
            self.fetch_next_batch(cx);
        }
        let total = self.packets.len() + if self.loading { 3 } else { 0 };
        uniform_list(
            "signal-stream",
            total,
            cx.processor(|this, range, _w, _cx| {
                range
                    .map(|idx| match this.packets.get(idx) {
                        Some(pkt) => div().p_3().child(pkt.clone()).into_any_element(),
                        None => div()
                            .h(px(28.))
                            .my_1()
                            .rounded_md()
                            .bg(rgb(0x1e2430))
                            .with_animation(
                                ("shimmer", idx),
                                Animation::new(Duration::from_millis(900)).repeat(),
                                |el, delta| {
                                    let wave = (delta * std::f32::consts::PI).sin();
                                    el.opacity(0.35 + wave * 0.45)
                                },
                            )
                            .into_any_element(),
                    })
                    .collect()
            }),
        )
        .track_scroll(&self.scroll)
        .size_full()
    }
}"#;

const S3_E04_SOURCE: &str = r#"/// @static use gpui::{
/// @static     Context, IntoElement, ListAlignment, ListScrollEvent, ListState, Render,
/// @static     Window, div, list, prelude::*, rgb,
/// @static };
/// @static
struct CommsFeed {
    messages: Vec<String>,
    list_state: ListState,
    unread: usize,
}

impl CommsFeed {
    fn new(cx: &mut Context<Self>) -> Self {
        let mut list_state = ListState::new(0, ListAlignment::Top, gpui::px(200.));
        list_state.set_scroll_handler(cx.listener(|this, ev: &ListScrollEvent, _w, cx| {
            if ev.visible_range.end >= this.messages.len() {
                this.unread = 0;
                cx.notify();
            }
        }));
        Self {
            messages: Vec::new(),
            list_state,
            unread: 0,
        }
    }

    fn push_message(&mut self, body: String, cx: &mut Context<Self>) {
        let idx = self.messages.len();
        self.messages.push(body);
        self.list_state.splice(idx..idx, 1);
        self.unread += 1;
        cx.notify();
    }
}

impl Render for CommsFeed {
    fn render(&mut self, _w: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let messages = self.messages.clone();
        list(self.list_state.clone(), move |idx, _w, _cx| {
            div()
                .p_3()
                .mb_2()
                .rounded_md()
                .bg(rgb(0x11151e))
                .child(messages[idx].clone())
                .into_any_element()
        })
        .size_full()
    }
}"#;

const S3_E05_SOURCE: &str = r#"/// @static use gpui::{
/// @static     Context, IntoElement, MouseButton, Render, Window, div, prelude::*, rgb,
/// @static     uniform_list,
/// @static };
/// @static
#[derive(Clone, Copy, PartialEq, Eq)]
enum SortKey {
    Sector,
    Distance,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum SortDir {
    Asc,
    Desc,
}

struct NavRow {
    sector: &'static str,
    distance_km: u32,
}

struct TelemetryTable {
    rows: Vec<NavRow>,
    order: Vec<usize>,
    sort_key: SortKey,
    sort_dir: SortDir,
}

impl TelemetryTable {
    fn toggle_sort(&mut self, key: SortKey, cx: &mut Context<Self>) {
        if self.sort_key == key {
            self.sort_dir = match self.sort_dir {
                SortDir::Asc => SortDir::Desc,
                SortDir::Desc => SortDir::Asc,
            };
        } else {
            self.sort_key = key;
            self.sort_dir = SortDir::Asc;
        }
        self.order.sort_by(|&a, &b| {
            let ord = match self.sort_key {
                SortKey::Sector => self.rows[a].sector.cmp(self.rows[b].sector),
                SortKey::Distance => self.rows[a].distance_km.cmp(&self.rows[b].distance_km),
            };
            if self.sort_dir == SortDir::Desc { ord.reverse() } else { ord }
        });
        cx.notify();
    }
}

impl Render for TelemetryTable {
    fn render(&mut self, _w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let count = self.order.len();
        div()
            .flex()
            .flex_col()
            .size_full()
            .child(
                div()
                    .flex()
                    .px_4()
                    .py_2()
                    .bg(rgb(0x11151e))
                    .child(
                        div()
                            .flex_1()
                            .cursor_pointer()
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, _, _, cx| {
                                    this.toggle_sort(SortKey::Sector, cx);
                                }),
                            )
                            .child("Sector"),
                    )
                    .child(
                        div()
                            .w_24()
                            .cursor_pointer()
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, _, _, cx| {
                                    this.toggle_sort(SortKey::Distance, cx);
                                }),
                            )
                            .child("Distance"),
                    ),
            )
            .child(
                div().flex_1().overflow_x_scroll().child(
                    uniform_list(
                        "telemetry-table",
                        count,
                        cx.processor(|this, range, _w, _cx| {
                            range
                                .map(|i| {
                                    let r = &this.rows[this.order[i]];
                                    div()
                                        .flex()
                                        .px_4()
                                        .py_2()
                                        .child(div().flex_1().child(r.sector))
                                        .child(div().w_24().child(format!("{} km", r.distance_km)))
                                })
                                .collect()
                        }),
                    )
                    .size_full(),
                ),
            )
    }
}"#;

const S3_E06_SOURCE: &str = r#"/// @static use gpui::{IntoElement, div, prelude::*, px, rgb};
/// @static
struct SensorCard {
    name: &'static str,
    sector: &'static str,
    featured: bool,
}

fn render_sensor_grid(cards: &[SensorCard]) -> impl IntoElement {
    div()
        .size_full()
        .container("sensor-grid")
        .child(
            div()
                .grid()
                .grid_cols(1)
                .gap_4()
                .p_4()
                .container_query("sensor-grid", |width, style| {
                    if width >= px(720.) {
                        style.grid_cols(3)
                    } else if width >= px(460.) {
                        style.grid_cols(2)
                    } else {
                        style
                    }
                })
                .children(cards.iter().map(|card| {
                    div()
                        .p_4()
                        .rounded_md()
                        .bg(rgb(0x11151e))
                        .border_1()
                        .border_color(rgb(0x1e2430))
                        .when(card.featured, |el| el.col_span(2))
                        .child(card.name)
                        .child(card.sector)
                })),
        )
}"#;

pub const SEASON: SeasonSpec = SeasonSpec {
    number: "03",
    title: "Black Box Archive · Virtual Lists",
    episodes: &[
        EpisodeSpec {
            id: "s3e01",
            number: "01",
            title: "Flight Log & Custom Scrollbar",
            subtitle: "overflow_y_scroll, ScrollHandle, & custom thumb chrome",
            active_file: "src/flight_log.rs",
            project_files: &[
                "Cargo.toml",
                "src/main.rs",
                "src/modal.rs",
                "src/wizard.rs",
                "src/flight_log.rs",
            ],
            lore: "[Airlock-B clunks open. Commander Sera steps onto the bridge holding a charred orange Black Box.]\n\nSERA: \"Glad to see you awake. I pulled the flight recorder from the corridor—72 hours of logs from while we were frozen.\"\n\nVEX: \"First, give the log viewer overflow_y_scroll and a custom ScrollHandle thumb so we can actually scroll through it.\"",
            source: S3_E01_SOURCE,
        },
        EpisodeSpec {
            id: "s3e02",
            number: "02",
            title: "10k-Entry Black Box Ledger",
            subtitle: "uniform_list, UniformListScrollHandle, & cx.processor",
            active_file: "src/blackbox.rs",
            project_files: &[
                "Cargo.toml",
                "src/main.rs",
                "src/flight_log.rs",
                "src/blackbox.rs",
            ],
            lore: "SERA: \"There are ten thousand flight-bus entries in this drive!\"\n\nVEX: \"Do NOT render ten thousand divs at once unless you want the bridge display to melt. Use uniform_list so GPUI only paints the twenty rows visible in the viewport.\"",
            source: S3_E02_SOURCE,
        },
        EpisodeSpec {
            id: "s3e03",
            number: "03",
            title: "Infinite Signal Stream & Shimmer",
            subtitle: "is_scrolled_to_end, cx.spawn, & with_animation shimmer",
            active_file: "src/stream.rs",
            project_files: &[
                "Cargo.toml",
                "src/main.rs",
                "src/flight_log.rs",
                "src/blackbox.rs",
                "src/stream.rs",
            ],
            lore: "VEX: \"Wait—the Black Box is still streaming encrypted packets from that mystery beacon outside.\"\n\nSERA: \"Don't freeze the screen while each batch decrypts. Watch is_scrolled_to_end() and show animated shimmer skeletons while the next packets arrive.\"",
            source: S3_E03_SOURCE,
        },
        EpisodeSpec {
            id: "s3e04",
            number: "04",
            title: "Crew Comms Feed",
            subtitle: "Variable-height list(ListState, ...), ListScrollEvent, & splice",
            active_file: "src/comms.rs",
            project_files: &[
                "Cargo.toml",
                "src/main.rs",
                "src/flight_log.rs",
                "src/blackbox.rs",
                "src/stream.rs",
                "src/comms.rs",
            ],
            lore: "SERA: \"Some crew transcripts are one-line status pings; others are full emergency reports. A fixed-height list cuts them off!\"\n\nVEX: \"Switch to GPUI's variable-height list() with ListState and splice() so every message gets the exact height it needs.\"",
            source: S3_E04_SOURCE,
        },
        EpisodeSpec {
            id: "s3e05",
            number: "05",
            title: "Sector Telemetry Table",
            subtitle: "Sticky flex header, SortKey/SortDir, & indexed uniform_list",
            active_file: "src/table.rs",
            project_files: &[
                "Cargo.toml",
                "src/main.rs",
                "src/flight_log.rs",
                "src/blackbox.rs",
                "src/stream.rs",
                "src/comms.rs",
                "src/table.rs",
            ],
            lore: "[A line flashes amber at the bottom of the Black Box log.]\n\nVEX: \"Uh... Commander? Someone manually diverted Helios-9 toward this beacon at 03:14 ship-time—using YOUR keycard.\"\n\nSERA: \"That's impossible, I was in cryo! Build a sortable TelemetryTable right now so we can trace every course change by distance.\"",
            source: S3_E05_SOURCE,
        },
        EpisodeSpec {
            id: "s3e06",
            number: "06",
            title: "Responsive Sensor Grid",
            subtitle: "container_query, CSS Grid grid_cols, & col_span",
            active_file: "src/grid.rs",
            project_files: &[
                "Cargo.toml",
                "src/main.rs",
                "src/flight_log.rs",
                "src/blackbox.rs",
                "src/stream.rs",
                "src/comms.rs",
                "src/table.rs",
                "src/grid.rs",
            ],
            lore: "SERA: \"I'm pulling this up on my wrist tablet while you watch the main bridge wall. Everything's squished!\"\n\nVEX: \"Use container_query with CSS Grid's grid_cols and col_span so the sensor cards adapt automatically from one column to three.\"",
            source: S3_E06_SOURCE,
        },
    ],
};
