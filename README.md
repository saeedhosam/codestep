# `learn-gpui` · WildAtlas Studio

> **Learn Rust's GPUI from zero to advanced** through a native desktop ghost-typing studio built in GPUI itself.

Instead of reading dry API docs, you build **WildAtlas** — a desktop wildlife naturalist's field journal — across **7 Seasons (41 PC-focused episodes)** with live token tooltips, a Zed-style project tree, a field-chronicle lore sidebar, an integrated bottom terminal runner, and progressive live previews that match what you've written.

---

## Features

- **Ghost-Typing GPUI Studio (`ghost-proto`):** Monkeytype-style flow-through typing with `Tab` (`⇥`) literal skipping, `Ctrl+W` word delete, `Enter` auto-indent, active-line highlight, and Neovim-style `scrolloff = 5`.
- **Live Token Glossary:** Hover, click-to-pin, or type over Rust & GPUI tokens for instant inline docs (with `Got it` muting).
- **Zed-Style Bottom Terminal (`⌃ ~`):** Pressing **Run (`⌃ ↵`)** opens the colorized bottom terminal drawer, reports typo line/column diagnostics if any, runs `cargo`, and launches the episode's live WildAtlas preview.
- **Local Progress Persistence:** Saves your episode progress, cursor position, font zoom, and muted docs atomically to your OS data directory (`~/.local/share/learn-gpui/progress.json` on Linux, `~/Library/Application Support/learn-gpui/progress.json` on macOS, `%APPDATA%\learn-gpui\progress.json` on Windows).
- **Live Hot-Reload (`subsecond`):** Enabled by default via the `hot-reload` feature for rapid UI iteration with `dx serve`.

---

## Keyboard Shortcuts

| Shortcut | Action |
| :--- | :--- |
| `⌃ ↵` | Run current episode (opens bottom terminal + WildAtlas preview) |
| `⌃ ~` / `⌃ \`` | Toggle Zed-style bottom terminal drawer |
| `⌃ ,` / `⌃ .` | Previous / Next episode |
| `⇥` (`Tab`) | Auto-skip string & hex color literals |
| `⌃ W` | Delete previous word |
| `⌃ +` / `⌃ -` / `⌃ 0` | Zoom editor font in / out / reset (`14px`) |
| `⎋` (`Esc`) | Close preview/dropdown, or reset current episode |

---

## Quick Start

### Prerequisites

- **Rust** (toolchain pinned via [`rust-toolchain.toml`](./rust-toolchain.toml))
- **JetBrainsMono Nerd Font** (recommended for editor code and Zed-style tree icons)
- **Platform dependencies for GPUI**:
  - **Linux:** `libxkbcommon-dev libwayland-dev libx11-dev libfontconfig1-dev libvulkan-dev`
  - **macOS:** Xcode Command Line Tools (`xcode-select --install`)
  - **Windows:** Standard MSVC toolchain

### Run the Studio

```bash
cargo run
```

### Run with Live Hot-Reload (Optional)

```bash
cargo install dioxus-cli
dx serve --hot-patch --package ghost-proto --features hot-reload
```

---

## Curriculum Overview (7 Seasons · 41 Episodes)

1. **Season 01 — Core GPUI · WildAtlas Foundations (7 Episodes):** `fn main()`, `open_window`, `Render`, `Entity<T>`, `Global` themes, `RenderOnce`, `FocusHandle` & `actions!`, `cx.spawn` & `WeakEntity`, `EventEmitter` bus, and GPU `canvas()` radar.
2. **Season 02 — Overlays & Interactive Flows (6 Episodes):** Modals (`deferred` + `occlude`), anchored context menus, tooltips & toasts, command palette, accordions, and multi-step wizards.
3. **Season 03 — Scrolling, Virtualization & Data Views (6 Episodes):** Custom scrollbars, 10k-row `uniform_list`, infinite scroll & shimmer skeletons, variable-height `list`, sortable data tables, and responsive grids.
4. **Season 04 — Text, Inputs & Forms (6 Episodes):** `EntityInputHandler` & clipboard, autocomplete, inline tag chips, range slider & validation, date/time picker, and `InteractiveText` markdown editor.
5. **Season 05 — Media, Drag-and-Drop & Workbench (6 Episodes):** `ImageCache` & SVG icons, zoom/pan loupe, canvas cropper, `ExternalPaths` dropzone, drag-and-drop kanban, and multi-window splits/tabs.
6. **Season 06 — Animation, Undo & Native Chrome (5 Episodes):** Spring physics & reduced motion, undo/redo command stack, custom `Element` layout/paint, OS menus & titlebars, and async disk persistence.
7. **Season 07 — Accessibility, Perf & Production (5 Episodes):** `accesskit` & tab order, GPU `ContentMask` optimization, `#[gpui::test]` automation, leak detection, and desktop packaging.
