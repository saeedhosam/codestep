# `learn-gpui` — Series Roadmap

> A binge-worthy, research-backed series for learning **pure GPUI** from complete scratch — tailored for developers who know *some* Rust, not all of it.

---

## Why This Series Is Structured This Way

`learn-gpui` is built on four evidence-backed principles from programming education, narrative design, and game design:

1. **Hybrid 4C/ID Architecture (Whole-Task + Part-Task):**
   - Pure project-based tutorials overload beginners' working memory. Pure isolated exercises fail to transfer to real apps.
   - Every episode pairs a tiny, ~50-line **"Broken-Toy" Lab** (`epXX-lab`, *part-task practice* structured as a 4-beat Kishōtenketsu level) with an evolving **Flagship App** (**Drift**, `epXX-drift`, *whole-task application*) so you immediately transfer every superpower into a real product.
2. **In-App Open Loops & Information Gaps (Zeigarnik + Loewenstein):**
   - Every episode opens with a **PRIMM Cold Open** (*Predict → Run → Investigate*) and closes with a **Post-Credits Cliffhanger** that you can *feel* inside the running GPUI app (the TV "Pair Rule": Episode `N`'s broken cue is Episode `N+1`'s opening scene).
3. **Live Visual Diagnostics ("X-Ray Mode"):**
   - Pure-GPUI overlays built into Drift (Render Pulse dot, Flexbox Bounds, Focus & Action Breadcrumb, Event Bus Ticker) make invisible engine mechanics visible at 120fps.
4. **Worked Examples + Faded Scaffolding + Flow:**
   - Every episode compiles and runs out of the box. Tricky Rust idioms (`'static`, closures, `Deref<Target = App>`, `WeakEntity`, `#[derive(IntoElement)]`) appear as short **`🔓 Rust Unlock`** callouts right when needed, plus **"Break It On Purpose"** sabotage experiments.
   - **"Your Turn"** offers divergent creative forks, 3-tier collapsible hints (`Nudge → Signature → Diff`), and an optional **`🔥 Overdrive`** stretch goal for stronger Rust devs.

---

## Companion Launcher & "The Operator" (`cargo run` at Repo Root)

Alongside the episodes, `learn-gpui` includes a pure-GPUI **Studio Launcher** at the workspace root with Drift's exact dark-glass aesthetic:
- Browse Episodes 01–08 as cards with GPUI superpowers & Rust Unlocks
- Launch any `epXX-lab` or `epXX-drift` (or run `cargo check`) in 1 click with a live stdout/stderr drawer
- **The Operator (Adaptive Mentor Sidecar):** Powered by your OpenCode Go / DeepSeek v4.1 Flash (or any OpenAI-compatible) endpoint — see [MENTOR_PROMPT.md](./MENTOR_PROMPT.md). Collapsed by default (`MENTOR // STANDBY`), it automatically reads your active episode, `git diff`, `cargo` errors, and `[XRAY]` state to adapt between Socratic restraint, 4-tier contingent unblocking, and `🔥 Overdrive` pushes (with deterministic offline fallback).

---

## Flagship App: **Drift**

**Drift** is a 120fps, keyboard-first **Tactile Focus & Visual Beat Studio** inspired by Teenage Engineering's hardware aesthetic and Zed's dark glass UI:
- Deep obsidian studio surface (`#0D0F14`) with 1px hairline borders
- 4×2 glowing hardware pad grid with corner indices, keycap badges, and live armed states
- Monospace telemetry bar (BPM readout, Focus Timer, active theme & preset)
- Custom GPU-painted reactive waveform visualizer (`canvas()` + `PathBuilder`)

*Pure GPUI, zero OS audio dependencies in Season 1* — so every learner can `cargo run` with minimal setup friction.

---

## Season 1: Core GPUI — Building *Drift* from Scratch

| Ep | Title | Cold Open (Hook) | Isolated Lab (`lab`) | GPUI Superpower + *Rust Unlock* | The Climax ("Dope Moment") | Cliffhanger |
|---|---|---|---|---|---|---|
| **01** | **First Light** | Run `ep01-drift` — a sleek dark-glass studio window snaps open at 120fps. *"That's pure Rust?!"* | **Flexbox Sandbox:** 4 neon pads you rearrange from column to row/grid in 60 seconds. | `gpui_platform::application`, `open_window`, `Render`, `div()` Flexbox styling. *Unlock: `impl IntoElement` & builder chaining.* | **Drift's Studio Shell** — obsidian frame, telemetry header, and an 8-pad hardware grid. | You click a pad… and **nothing happens**. It's a painting, not an instrument. |
| **02** | **Touch & Glow** | Add a `bool` to a pad and click it — why does the terminal print `toggled!` while the UI stays frozen? | **The Stubborn Button:** Fix a broken counter with one magic call (`cx.notify()`). | `Entity<T>`, `Context<Self>`, `cx.listener`, `on_mouse_down`, hover/active styles. *Unlock: Closures + `'static` without tears.* | **Pads Come Alive** — clicking any pad lights it up with a crisp neon border, glow, and live active counter. | Copy-pasting pad code 8 times is already ugly… and what if we want themes? |
| **03** | **Components & Themes** | Switch one value and the entire studio transforms from *Midnight Cyber* to *Warm Matcha* to *Sunset Synth*. | **Pill Factory:** Build a reusable glowing button with `#[derive(IntoElement)]`. | `RenderOnce`, `IntoElement`, `Global` theme state, design tokens. *Unlock: Traits & derive macros in GPUI.* | **Live Theme Switcher + Modular Deck** — Drift gets a real design system and 1-click theme morphing. | Clicking with a mouse feels slow. A real studio should be played like a piano. |
| **04** | **Play It Like an Instrument** | Mash `1–8` and `Space` — nothing responds until you discover GPUI's invisible spotlight: **Focus**. | **Focus Spotlight:** Two boxes competing for focus; watch actions bubble up. | `FocusHandle`, `actions!`, `bind_keys`, `on_action`, `track_focus`. *Unlock: Unit structs & action macros.* | **Full Keyboard Playability** — tap `1–8` to toggle pads, `Space` to arm/pause, `T` to cycle themes, with crisp focus rings. | The pads glow, the keys work… but **time is frozen**. There's no rhythm, no pulse, no timer. |
| **05** | **Heartbeat** | Drop a `std::thread::sleep` into a handler and watch the window freeze solid. Now fix it the GPUI way. | **Async Stopwatch:** A smooth 60fps ticking timer that never blocks clicks. | `cx.spawn`, `AsyncApp`, `WeakEntity<T>`, `Timer::after`. *Unlock: `async/await` + why `WeakEntity` prevents zombie crashes.* | **Live Beat Sequencer + Focus Timer** — a glowing playhead sweeps across your pads at live BPM while a Pomodoro timer ticks smoothly above it. | Now `Drift` has a Timer, a Sequencer, and a Theme — and `main.rs` is turning into spaghetti. |
| **06** | **Nervous System** | How does Zed keep 50+ panels in sync without a god-struct? Watch decoupled entities talk via events. | **Radio Tower:** A `Broadcaster` emits pulses; two independent `Receiver` views react live. | Multi-entity architecture, `EventEmitter`, `cx.emit`, `cx.subscribe`, `Subscription`. *Unlock: RAII `_subscriptions` storage.* | **Preset Bank & Live Studio HUD** — switching presets (*Deep Focus*, *Late Night*, *Rainy Lo-Fi*) cleanly reconfigures pads, BPM, and mood across separate views. | Everything is built out of rectangles (`div()`). What if we want **real GPU graphics**? |
| **07** | **Raw GPU Magic** | Break out of boxes: draw a smooth, glowing animated wave directly on the GPU canvas. | **Neon Wave Lab:** 40 lines of `canvas()` + `PathBuilder` drawing a live sine wave. | `canvas()`, `PathBuilder`, `PaintQuad`, `Window::request_animation_frame`. *Unlock: Geometry types (`Bounds`, `Pixels`, `point`, `size`).* | **120fps Live Reactive Visualizer** — Drift's centerpiece! A buttery GPU-painted waveform + beat rings reacting dynamically to active pads and BPM. | It's gorgeous… now how do we make it feel like a real, shippable desktop app? |
| **08** | **Season Finale: Ship Drift v1.0** | Strip away the clunky OS titlebar, add custom window chrome, smooth spring motion, and a quick-command overlay. | **Overlay & Modal Lab:** Floating command sheet with backdrop dim and `Escape` to dismiss. | `WindowOptions` / custom titlebar, overlays/stacking, `spring` / animations, multi-file craft. *Unlock: Structuring a real GPUI app.* | **Drift v1.0** — a genuinely jaw-dropping, keyboard-first, 120fps tactile focus & visual beat studio. | *Season 2 Teaser:* Custom `Element`, text input (`EntityInputHandler`), drag-and-drop, multi-window, and `gpui-component`. |

---

## Season 2: Deep GPUI & Production Craft *(Planned After Season 1)*

- **S2E1: Under the Hood** — Writing a Custom `Element` (`request_layout` → `prepaint` → `paint`)
- **S2E2: Text Input & IME from Scratch** — `EntityInputHandler`, cursors, and selections
- **S2E3: Drag & Drop** — Reordering pads and dragging presets
- **S2E4: Multi-Window Apps** — Pop-out mini focus timer window
- **S2E5: Batteries Included** — Introducing `gpui-component` (when to build raw vs. when to reach for a library)
