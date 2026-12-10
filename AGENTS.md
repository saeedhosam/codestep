# CodeStep Workspace Rules

## GPUI Reference & Build Hygiene
- Check the pinned GPUI dependency source first when working with GPUI APIs. If the local Zed checkout exists at `/home/saeed/projects/references/zed/crates/gpui/`, use it as an additional reference.
- **Never** run `cargo check` or `cargo build` inside `/home/saeed/projects/references/zed/` (it is a massive monorepo). Only check crates inside this workspace (`cargo check -p codestep`, `cargo clippy -p codestep -- -D warnings`, `cargo test -p codestep`).

## Verified GPUI API Invariants
- **Entry point:** `gpui_platform::application().run(|cx: &mut App| { ... })`
- **Render signature:** `fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement`
- **Font weight:** Use `.font_weight(FontWeight::SEMIBOLD)` (there is no `.font_semibold()`).
- **Pixels math:** Convert with `f32::from(px_val)` (`Pixels.0` is private).
- **Scroll events:** Use `on_scroll` / `ScrollEvent` (not deprecated `on_scroll_wheel` / `ScrollWheelEvent`).
- **Floating overlays & tooltips:** Place `.absolute()` **outside** `deferred(...)` (`div().absolute()...child(deferred(card))`) so Taffy never shifts parent tokens by 1px. Put `.id(...).occlude()` and `.on_mouse_down(..., cx.stop_propagation())` on the deferred card so hover/click events never leak to elements underneath. Use `deferred(...).with_priority(n)` for explicit stacking order.
- **Icons & fonts:** Code editors use `"JetBrainsMono Nerd Font"`. Tree/UI icons must use single-character Nerd Font glyphs with `.whitespace_nowrap().flex_shrink_0()` so they never wrap.

## Curriculum & Content Guardrails
- **PC/Desktop-only scope:** Exclude mobile-only gestures (swipe-to-archive, pull-to-refresh).
- **Story voice:** Write lesson `lore` as crisp, plain-English sci-fi dialogue scenes (`VEX:`, `SERA:`, short `[stage beats]`) for **HELIO-OS** (*The Martian* × *Outer Wilds* × *Portal*) — never use pretentious archaic prose or `"you want to..."`.
- **Code formatting & order:** Lesson snippets must follow standard `rustfmt` layout in logical top-to-bottom order (`/// @static` `use` imports → `/// @static` blank spacer → structs/actions → `impl`), with consistent plain `()` delimiters.
- **Runnable-matches-authored invariant:** What the user runs must strictly match what they have written or seen up to that lesson. A runnable binary lesson needs a real `fn main()`; a GPUI binary starts with `gpui_platform::application().run(...)`. `PreviewView` must not display features or data ahead of the authored lesson.

## CodeStep UX Invariants
- **Editor scrolling:** Maintain Neovim-style `scrolloff = 5` lines using `ScrollHandle` so the cursor never hits the bottom edge while typing.
- **Shortcuts:** Keep the lesson toolbar compact. Show shortcuts in hover tooltips and the `Ctrl+/` guide, not as always-visible keycaps. Do not add a top-bar Reset button.
- **Run flow & terminal:** Run (`Ctrl+Enter`) opens the terminal drawer (`Ctrl+` and backtick to toggle). Rust CLI binaries accept live input; the GPUI preview opens after a successful check when the lesson is complete.
- **Local progress persistence:** Save learner progress atomically in the OS standard data directory (`~/.local/share/codestep/progress.json` on Linux).

### One runnable practice loop per lesson
- Use checkpoints only to guide steps that build one runnable example. Once it can run and teach its intended idea, let the learner inspect that result before moving to a different example.
- Give independent demonstrations their own lesson entries and a focused **Run** note. Keep several inputs or outputs together when they answer one comparison, exercise a single implementation, or form one coherent workflow.
- Keep the Rust Book’s conceptual order, complete explanations, examples and credit. Assign stable IDs to new lessons and migrate saved selections and partial input before changing the course layout.
