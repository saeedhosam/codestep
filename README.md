# `learn-gpui` · HELIO-OS Studio

> **Learn Rust's GPUI from zero to advanced** through a native desktop coding studio built in GPUI itself.

You wake up from cryosleep aboard **ISV *Helios-9***, drifting 4.2 light-years off course with a wiped bridge OS. Across **7 Seasons (41 desktop GPUI episodes)** with sarcastic ship AI **VEX** and **Commander Sera**, you rebuild **HELIO-OS** from scratch — compiling your real code with `cargo` in an integrated bottom terminal while uncovering a sci-fi mystery.

---

## Features

- **Editable Ghost-Guided Studio (`ghost-proto`):** Real per-line editing (insert, backspace, delete, arrows, `Home`/`End`, `Ctrl+W`, click any line/char) with ghost-text guidance, `Tab` (`⇥`) literal skipping, visible red error highlights + gutter `✕` icons, and Neovim-style `scrolloff = 5`.
- **Real `cargo` / `rustc` Bottom Terminal (`⌃ ~`):** Pressing **Run (`⌃ ↵`)** writes your actual buffer to a local Cargo sandbox, runs real `cargo check --offline` against the shared workspace cache, highlights `rustc` error lines in the gutter, lets you click any `--> src/...:<line>:<col>` error to jump straight to it, and launches the live **HELIO-OS** cockpit preview once it compiles cleanly.
- **Live Token Glossary:** Hover, click-to-pin, or type over Rust & GPUI tokens for instant inline docs (with `Got it` muting).
- **Edge Dock Tabs:** Slim vertical folder (left) and book (right) dock tabs toggle the Zed-style Project Tree and Bridge Comms story panel cleanly without cluttering the topbar.
- **Local Progress Persistence:** Saves your per-episode buffers, font zoom, and muted docs atomically in your OS data directory (`~/.local/share/learn-gpui/progress.json` on Linux).
- **Live Hot-Reload (`subsecond`):** Enabled by default via the `hot-reload` feature for instant UI iteration with `dx serve`.

---

## Keyboard Shortcuts

| Shortcut | Action |
| :--- | :--- |
| `⌃ ↵` | Compile & run current episode with real `cargo` |
| `⌃ ~` / `⌃ \`` | Toggle Zed-style bottom terminal drawer |
| `⌃ ,` / `⌃ .` | Previous / Next episode |
| `⇥` (`Tab`) | Auto-insert string & hex color literals (or 4 spaces) |
| `⌃ W` | Delete previous word |
| `⌃ +` / `⌃ -` / `⌃ 0` | Zoom editor font in / out / reset (`14px`) |
| `⎋` (`Esc`) | Close preview/dropdown, or reset current episode |

---

## Quick Start

```bash
cargo run
```

Optional live hot-reload:
```bash
cargo install dioxus-cli
dx serve --hot-patch --package ghost-proto --features hot-reload
```

---

## Curriculum Overview (7 Seasons · 41 Episodes)

1. **Season 01 — Cold Boot · Core GPUI (7 Episodes):** `fn main()`, `open_window`, `Render`, `Entity<T>`, `Global` alert themes, `RenderOnce`, `FocusHandle` & `actions!`, `cx.spawn` & `WeakEntity`, `EventEmitter` bus, and GPU `canvas()` deep-space radar.
2. **Season 02 — Bulkhead & Overrides · Overlays (6 Episodes):** Override modals (`deferred` + `occlude`), anchored deck menus, sensor tooltips & alert toasts, `Cmd+K` flight command palette, diagnostics accordion, and airlock pressurization wizard.
3. **Season 03 — Black Box Archive · Virtual Lists (6 Episodes):** Flight log scrollbar, 10k-row `uniform_list`, infinite signal stream with shimmer skeletons, variable-height comms `list()`, sortable telemetry table, and responsive sensor grid.
4. **Season 04 — Signal Decoder · Text & Forms (6 Episodes):** `EntityInputHandler` & clipboard, frequency autocomplete, editable anomaly tags, thruster burn range slider & validation, mission timestamp picker, and `InteractiveText` markdown editor.
5. **Season 05 — Hull Cameras & Drone Bay · Media (6 Episodes):** `ImageCache` & SVG badges, optical zoom/pan loupe, canvas hull-plate cropper, `ExternalPaths` dropzone, repair triage kanban, and multi-window bridge workbench.
6. **Season 06 — Warp Core · Motion & Native Chrome (5 Episodes):** Spring physics & `reduce_motion()`, flight-plan undo/redo stack, custom `Element` reactor meter, native OS chrome/menus/notifications, and async black-box vault persistence.
7. **Season 07 — Escape Velocity · Production GPUI (5 Episodes):** `accesskit` & tab order, 120fps `ContentMask` optimization, `#[gpui::test]` pre-flight tests, leak detection, and final `HELIO-OS v1.0` release build.
