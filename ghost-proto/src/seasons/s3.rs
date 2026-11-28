use crate::curriculum::{EpisodeSpec, SeasonSpec};

// ===========================================================================
// SEASON 03: Scrolling, Virtualization & Data Views (6 Episodes)
// ===========================================================================

const S3_E01_SOURCE: &str = r#"/// @static use gpui::{
/// @static     Context, IntoElement, Render, ScrollHandle, Window, div, prelude::*, px, rgb,
/// @static };
/// @static
struct FieldNotesView {
    notes: Vec<&'static str>,
    scroll: ScrollHandle,
}

impl Render for FieldNotesView {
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
                    .id("field-notes-scroll")
                    .flex_1()
                    .overflow_y_scroll()
                    .track_scroll(&self.scroll)
                    .flex()
                    .flex_col()
                    .gap_2()
                    .p_4()
                    .children(self.notes.iter().map(|line| div().child(*line))),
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
struct TaxonomicLedger {
    species: Vec<&'static str>,
    scroll: UniformListScrollHandle,
}

impl TaxonomicLedger {
    fn jump_to(&self, index: usize) {
        self.scroll.scroll_to_item(index, ScrollStrategy::Top);
    }
}

impl Render for TaxonomicLedger {
    fn render(&mut self, _w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let count = self.species.len();
        uniform_list(
            "taxonomic-ledger",
            count,
            cx.processor(|this, range, _w, _cx| {
                range
                    .map(|idx| {
                        div()
                            .px_4()
                            .py_2()
                            .border_b_1()
                            .border_color(rgb(0x1e2430))
                            .child(this.species[idx])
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
struct ArchiveFeed {
    species: Vec<String>,
    loading: bool,
    scroll: UniformListScrollHandle,
}

impl ArchiveFeed {
    fn fetch_next_page(&mut self, cx: &mut Context<Self>) {
        if self.loading {
            return;
        }
        self.loading = true;
        cx.spawn(|weak: WeakEntity<Self>, mut cx| async move {
            Timer::after(Duration::from_millis(450)).await;
            let _ = weak.update(&mut cx, |this, cx| {
                this.species.push("Panthera uncia · High Ridge".into());
                this.loading = false;
                cx.notify();
            });
        })
        .detach();
    }
}

impl Render for ArchiveFeed {
    fn render(&mut self, _w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.scroll.is_scrolled_to_end() {
            self.fetch_next_page(cx);
        }
        let rows = self.species.len() + usize::from(self.loading);
        uniform_list(
            "archive-feed",
            rows,
            cx.processor(|this, range, _w, _cx| {
                range
                    .map(|idx| match this.species.get(idx) {
                        Some(entry) => div().p_3().child(entry.clone()).into_any_element(),
                        None => div()
                            .h(px(28.))
                            .rounded_md()
                            .bg(rgb(0x1a202c))
                            .with_animation(
                                "skeleton-shimmer",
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
struct JournalFeed {
    entries: Vec<String>,
    list_state: ListState,
    at_bottom: bool,
}

impl JournalFeed {
    fn new(cx: &mut Context<Self>) -> Self {
        let mut list_state = ListState::new(0, ListAlignment::Top, gpui::px(240.));
        list_state.set_scroll_handler(cx.listener(|this, ev: &ListScrollEvent, _w, cx| {
            this.at_bottom = !ev.is_scrolled;
            cx.notify();
        }));
        Self {
            entries: Vec::new(),
            list_state,
            at_bottom: true,
        }
    }

    fn append_entry(&mut self, note: String, cx: &mut Context<Self>) {
        let end = self.entries.len();
        self.entries.push(note);
        self.list_state.splice(end..end, 1);
        cx.notify();
    }
}

impl Render for JournalFeed {
    fn render(&mut self, _w: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let entries = self.entries.clone();
        list(self.list_state.clone(), move |idx, _w, _cx| {
            div()
                .p_3()
                .mb_2()
                .rounded_md()
                .bg(rgb(0x11151e))
                .child(entries[idx].clone())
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
#[derive(Clone, Copy, PartialEq)]
enum SortKey {
    Species,
    Altitude,
}

#[derive(Clone, Copy, PartialEq)]
enum SortDir {
    Asc,
    Desc,
}

struct SightingRow {
    species: &'static str,
    altitude_m: u32,
}

struct ObservationTable {
    rows: Vec<SightingRow>,
    visible: Vec<usize>,
    sort_key: SortKey,
    sort_dir: SortDir,
}

impl ObservationTable {
    fn toggle_sort(&mut self, key: SortKey, cx: &mut Context<Self>) {
        self.sort_dir = if self.sort_key == key && self.sort_dir == SortDir::Asc {
            SortDir::Desc
        } else {
            SortDir::Asc
        };
        self.sort_key = key;
        self.visible.sort_by(|&a, &b| {
            let ord = match self.sort_key {
                SortKey::Species => self.rows[a].species.cmp(self.rows[b].species),
                SortKey::Altitude => self.rows[a].altitude_m.cmp(&self.rows[b].altitude_m),
            };
            if self.sort_dir == SortDir::Asc { ord } else { ord.reverse() }
        });
        cx.notify();
    }
}

impl Render for ObservationTable {
    fn render(&mut self, _w: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let count = self.visible.len();
        div()
            .flex()
            .flex_col()
            .size_full()
            .child(
                div()
                    .flex()
                    .justify_between()
                    .px_4()
                    .py_2()
                    .bg(rgb(0x161b26))
                    .child(
                        div()
                            .cursor_pointer()
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, _, _, cx| {
                                    this.toggle_sort(SortKey::Species, cx);
                                }),
                            )
                            .child("Species"),
                    )
                    .child(
                        div()
                            .cursor_pointer()
                            .on_mouse_down(
                                MouseButton::Left,
                                cx.listener(|this, _, _, cx| {
                                    this.toggle_sort(SortKey::Altitude, cx);
                                }),
                            )
                            .child("Altitude (m)"),
                    ),
            )
            .child(
                uniform_list(
                    "obs-table",
                    count,
                    cx.processor(|this, range, _w, _cx| {
                        range
                            .map(|idx| {
                                let row = &this.rows[this.visible[idx]];
                                div()
                                    .flex()
                                    .justify_between()
                                    .px_4()
                                    .py_2()
                                    .child(row.species)
                                    .child(format!("{} m", row.altitude_m))
                            })
                            .collect()
                    }),
                )
                .flex_1(),
            )
    }
}"#;

const S3_E06_SOURCE: &str = r#"/// @static use gpui::{IntoElement, container_query, div, prelude::*, px, rgb};
/// @static
struct SpecimenGrid {
    specimens: Vec<&'static str>,
}

fn render_specimen_grid(grid: &SpecimenGrid) -> impl IntoElement {
    let items = grid.specimens.clone();
    container_query(move |size, _w, _cx| {
        let cols: u16 = if size.width > px(720.) {
            4
        } else if size.width > px(460.) {
            2
        } else {
            1
        };

        div()
            .grid()
            .grid_cols(cols)
            .gap_3()
            .p_4()
            .children(items.iter().enumerate().map(|(idx, name)| {
                let mut card = div()
                    .p_4()
                    .rounded_md()
                    .border_1()
                    .bg(rgb(0x11151e))
                    .border_color(rgb(0x1e2430))
                    .child(*name);
                if idx == 0 && cols >= 2 {
                    card = card.col_span(2);
                }
                card
            }))
    })
}"#;

pub const SEASON: SeasonSpec = SeasonSpec {
    number: "03",
    title: "Scrolling, Virtualization & Data Views",
    episodes: &[
        EpisodeSpec {
            id: "s3e01",
            number: "01",
            title: "Scrollable Notes & Custom Scrollbar",
            subtitle: "overflow_y_scroll, ScrollHandle, & custom thumb chrome",
            active_file: "src/notes.rs",
            project_files: &["Cargo.toml", "src/main.rs", "src/notes.rs"],
            lore: "Rain-speckled notes on the Clouded Salamander now spill past the bottom brass rim of our narrow glass pane. By binding overflow_y_scroll() to a ScrollHandle and reading its offset against max_offset, we paint a slender cyan thumb that tracks our depth down the scroll.",
            source: S3_E01_SOURCE,
        },
        EpisodeSpec {
            id: "s3e02",
            number: "02",
            title: "10k-Species Taxonomic Ledger",
            subtitle: "uniform_list, UniformListScrollHandle, & cx.processor",
            active_file: "src/ledger.rs",
            project_files: &["Cargo.toml", "src/main.rs", "src/notes.rs", "src/ledger.rs"],
            lore: "Word of our expedition has crossed the sea, and ten thousand pressed ferns, iridescent beetles, and abyssal oddities arrive by post. Painting ten thousand cards at once would buckle the strongest loom, so uniform_list, cx.processor, and UniformListScrollHandle weave only the rows resting in sight.",
            source: S3_E02_SOURCE,
        },
        EpisodeSpec {
            id: "s3e03",
            number: "03",
            title: "Infinite Scroll & Shimmer Skeletons",
            subtitle: "is_scrolled_to_end, cx.spawn, & with_animation shimmer",
            active_file: "src/archive.rs",
            project_files: &[
                "Cargo.toml",
                "src/main.rs",
                "src/notes.rs",
                "src/ledger.rs",
                "src/archive.rs",
            ],
            lore: "Beyond the mist-veiled outer atolls, survey skiffs send specimen manifests ashore one crate at a time. Whenever is_scrolled_to_end() touches the rim, cx.spawn dispatches a courier for the next page while pale with_animation shimmer bars hold the lantern-light steady.",
            source: S3_E03_SOURCE,
        },
        EpisodeSpec {
            id: "s3e04",
            number: "04",
            title: "Field Journal Feed",
            subtitle: "Variable-height list(ListState, ...), ListScrollEvent, & splice",
            active_file: "src/feed.rs",
            project_files: &[
                "Cargo.toml",
                "src/main.rs",
                "src/notes.rs",
                "src/ledger.rs",
                "src/archive.rs",
                "src/feed.rs",
            ],
            lore: "No two entries in a naturalist's chronicle share the same stature: one crisp line marks a darting Kingfisher, while three crowded paragraphs trace a Ghost Orchid's midnight bloom. Variable-height list(ListState, ...) measures each passage on its own, listening to ListScrollEvent and weaving fresh sightings in via splice().",
            source: S3_E04_SOURCE,
        },
        EpisodeSpec {
            id: "s3e05",
            number: "05",
            title: "Field Observation Data Table",
            subtitle: "Sticky flex header, SortKey/SortDir, & indexed uniform_list",
            active_file: "src/table.rs",
            project_files: &[
                "Cargo.toml",
                "src/main.rs",
                "src/notes.rs",
                "src/ledger.rs",
                "src/archive.rs",
                "src/feed.rs",
                "src/table.rs",
            ],
            lore: "Before early snow seals the upper passes, our cartographers must rank sightings by altitude or species without disturbing the master archive. A sticky flex header anchors clickable SortKey and SortDir controls while a derived index Vec orders every row smoothly inside uniform_list.",
            source: S3_E05_SOURCE,
        },
        EpisodeSpec {
            id: "s3e06",
            number: "06",
            title: "Responsive Specimen Grid",
            subtitle: "container_query, CSS Grid grid_cols, & col_span",
            active_file: "src/grid.rs",
            project_files: &[
                "Cargo.toml",
                "src/main.rs",
                "src/notes.rs",
                "src/ledger.rs",
                "src/archive.rs",
                "src/feed.rs",
                "src/table.rs",
                "src/grid.rs",
            ],
            lore: "A map table in base camp spreads wide across cedar planks, yet a brass field-slate on a windy ridge offers scarce a hand's breadth. With container_query measuring the chamber and CSS Grid's grid_cols and col_span arranging each specimen card, the atlas adapts cleanly to every pane.",
            source: S3_E06_SOURCE,
        },
    ],
};
