# Episode 01 — First Light

> *"Wait… that entire GPU-accelerated studio window is 180 lines of pure Rust?"*

---

## 1. Cold Open (PRIMM: Predict → Run)

Before reading a single line of explanation, **predict** what you're about to see, then run **Drift**:

```bash
cargo run -p ep01-drift
```

**Predict Before You Run:**
1. Will GPUI look like a generic OS window with gray buttons, or a custom dark hardware studio?
2. Try clicking one of the glowing pads (`KICK`, `SNARE`, `HI-HAT`…). What happens?

---

## 2. The Mental Model

In GPUI, **you never own your views directly**. One root object — `App` — owns all application state and windows. Every frame, GPUI calls `render()` on your root view, and you return a lightweight tree of `div()` elements:

```mermaid
flowchart LR
    A["gpui_platform::application()"] -->|".run(|cx: &mut App|)"| B["cx.open_window(...)"]
    B -->|"cx.new(|_| DriftApp::new())"| C["Entity<DriftApp>"]
    C -->|"Every frame: Render::render()"| D["div() Flexbox Tree"]
    D -->|"GPU Rasterizer"| E["120fps Pixels"]
```

There's **no HTML, no CSS files, and no retained DOM**. Your UI is pure Rust functions chaining styles onto `div()` — Tailwind-style, type-checked at compile time, and rendered straight on the GPU.

---

## 3. The Lab: *Crushed Deck* (Broken-Toy Puzzle)

Instead of a boring "hello box," let's fix a broken hardware deck:

```bash
cargo run -p ep01-lab
```

**1. Introduce (`Ki`):** You'll see 4 neon pads (`01`..`04`) inside a `280px` container — and **Pad `04` is overflowing off the right edge**.
**2. Investigate (`Shō`):** Open [`lab/src/main.rs`](./lab/src/main.rs) and find the red-bordered container. Fix the overflow in **1 line**:
- Add `.flex_wrap()` to snap it into a clean 2×2 grid, **or**
- Replace `.flex_shrink_0()` on `neon_box` with `.flex_1()` so all 4 pads share the width equally.

**3. Break It On Purpose (`Ten`):**
Look for the `// ???:` comment on `.size_full()` in `CrushedDeckLab::render`:
- Delete `.size_full()` and run `cargo run -p ep01-lab`.
- Watch the entire dark background collapse! **Why?** Because a root `div()` shrinks to wrap its children unless you explicitly tell it to fill the window. Put `.size_full()` back when you're done.

---

## 4. The Build: Inside `Drift` (`Ketsu`)

Now open [`drift/src/main.rs`](./drift/src/main.rs) to see how that exact Flexbox pattern builds **Drift**:

1. **`main()` boots the platform:**
   `gpui_platform::application().run(|cx: &mut App| { ... })` starts the OS event loop and hands you `cx: &mut App`.
2. **`open_window()` creates the frame:**
   `Bounds::centered(None, size(px(880.0), px(540.0)), cx)` centers the window, and `cx.new(|_| DriftApp::new())` hands ownership of `DriftApp` to GPUI.
3. **`Render` builds the 4×2 deck:**
   `DriftApp` splits `self.pads` into `top_row` (`0..4`) and `bottom_row` (`4..8`), rendering two horizontal `div().flex().gap_4()` rows inside a vertical `div().flex_col()` container.

### 🔓 Rust Unlock #1: `impl IntoElement` & Builder Chaining

```rust
fn render_pad(pad: &PadSpec) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .h(px(148.0))
        // ...
}
```

- **Why `impl IntoElement`?** Every `div()` call returns a `Div` struct, and each style method (`.flex()`, `.bg(...)`, `.rounded_xl()`) **consumes `self` and returns `Self`**. Instead of spelling out a giant concrete return type, `-> impl IntoElement` tells Rust: *"I'm returning something GPUI knows how to draw."*
- **Why `.child("DRIFT")` works without `.to_string()`:** `.child(...)` accepts anything implementing `IntoElement` — and `&'static str` and `String` both implement it out of the box.

---

## 5. The Climax ("Dope Moment")

Run `cargo run -p ep01-drift` again and inspect what you have from a blank repo:
- Deep obsidian hardware shell (`#0D0F14`)
- Crisp studio telemetry bar (`DRIFT`, `120 BPM`, `25:00`)
- 8 tactile pads with corner indices, keycap badges, and armed vs. idle contrast

---

## 6. Your Turn *(Pick Your Fork)*

Make `Drift` yours in [`drift/src/main.rs`](./drift/src/main.rs):

- **Fork A — Teenage Orange:** Arm Pad `03` (`HI-HAT`), rename Pad `08` to `"SYNTH"`, and give it a bright `0xff6b2b` hardware-orange accent.
- **Fork B — Tight Hardware Rack:** Change `.gap_4()` on the pad rows to `.gap_2()` and adjust pad height `.h(px(148.0))` → `.h(px(120.0))` for a compact MPC feel.

<details>
<summary>Need a hint? (Progressive 3-tier)</summary>

1. **Nudge:** Look at `DriftApp::new()` for `armed: false` and `PadSpec { name, accent, ... }`.
2. **Where:** `render_pad` sets `.h(px(148.0))`, and `DriftApp::render` sets `.gap_4()` on the two row containers.
3. **Snippet:** `PadSpec { index: "03", key: "3", name: "HI-HAT", accent: 0x818cf8, armed: true }`

</details>

### 🔥 Overdrive *(Unguided Stretch)*
Add a **left sidebar** (`w(px(180.0))`) next to the 4×2 pad deck showing a vertical `"STUDIO // BANK A"` label and 3 static preset pills (`DEEP FOCUS`, `LATE NIGHT`, `LO-FI`), using a horizontal `div().flex().gap_6()` wrapper around `[sidebar, pad_deck]`.

---

## 7. Post-Credits Cliffhanger

Go back to the running `Drift` window and **click one of those pads**.

Nothing happens. Not even a flicker. Look at the bottom-right status strip: `STATIC SHELL — CLICKING UNLOCKS IN EP 02`.

Right now, `Drift` is a **painting**, not an **instrument**. Why can't a `Render` function just flip `pad.armed = !pad.armed` on click — and what's the *one* GPUI rule that makes interactive state click?

**Next Episode:** *Episode 02 — Touch & Glow (`Entity<T>`, `cx.listener`, and the `cx.notify()` secret).*
