# `learn-gpui`

> **Learn Rust's GPUI from complete scratch** — not as a dry API reference, but as a binge-worthy series.

Every episode gives you:
1. **A Cold Open** — a 15-second hook that makes you ask *"wait, how does that work?"*
2. **A Tiny Lab (`epXX-lab`)** — one isolated GPUI superpower in ~50 lines of code.
3. **The Flagship Build (`epXX-drift`)** — you immediately port that superpower into **Drift**, a 120fps tactile focus & visual beat studio.
4. **Just-In-Time Rust Unlocks** — concise explanations of the Rust idioms (`'static`, closures, `IntoElement`, `WeakEntity`) right when they show up.
5. **A Cliffhanger** — exposing the exact limitation that the next episode solves.

See the full season arc in [ROADMAP.md](./ROADMAP.md).

---

## Prerequisites

- **Rust** (latest stable via [rustup](https://rustup.rs/))
- **Platform dependencies for GPUI**:
  - **Linux:** Wayland or X11 dev libraries, Vulkan/OpenGL drivers, and `fontconfig` (on Debian/Ubuntu: `libxkbcommon-dev libwayland-dev libx11-dev libfontconfig1-dev libvulkan-dev`).
  - **macOS:** Xcode + Xcode Command Line Tools (`xcode-select --install`).
  - **Windows:** Standard MSVC toolchain (Win32 + DirectWrite are built in).

*Note: The first `cargo run` compiles `gpui` once into the shared workspace `target/` directory. After that, switching between labs and episodes rebuilds in seconds.*

---

## Quick Start

1. **Open the Studio Launcher** (browse episodes, run labs/Drift in 1 click, and summon **The Operator** mentor):
   ```bash
   cargo run
   ```
2. **Or run the Ghost-Type Studio directly:**
   ```bash
   cargo run -p ghost-proto
   ```
3. **Optional — Live Rust Hot-Reload (`subsecond` via `dx`):**
   Every crate exposes a `hot-reload` feature wired to GPUI's built-in `subsecond` hot-patcher (debug builds only):
   ```bash
   cargo install dioxus-cli
   dx serve --hot-patch --package ghost-proto --features hot-reload
   ```

To wire **The Operator** to OpenCode Go (`DeepSeek v4.1 Flash` or any OpenAI-compatible API), configure `~/.config/learn-gpui/mentor.toml`:
```toml
base_url = "https://opencode.ai/zen/go/v1"
api_key = "your-key"
model = "deepseek-v4.1-flash"
```
Or export env vars (e.g. in Nushell):
```nu
$env.MENTOR_BASE_URL = "https://opencode.ai/zen/go/v1"
$env.MENTOR_API_KEY = "your-key"
$env.MENTOR_MODEL = "deepseek-v4.1-flash"
```
*(Without an API key, The Operator runs in deterministic offline mode with `cargo` diagnostics and progressive hints. See [MENTOR_PROMPT.md](./MENTOR_PROMPT.md).)*

---

## Episodes

### Season 1: Core GPUI — Building *Drift*

- **Episode 01 — First Light** ([Guide](./season-1/ep01-first-light/EPISODE.md))
  - Lab: `cargo run -p ep01-lab`
  - Drift: `cargo run -p ep01-drift`
  - *You'll learn:* `gpui_platform::application`, `open_window`, `Render`, `div()` Flexbox layout, and builder chaining.
