# learn-gpui Workspace Rules

## GPUI Reference & Build Hygiene
- Use `/home/saeed/projects/references/zed/crates/gpui/` via `read_file` as the authoritative source of truth for modern GPUI APIs — never guess from outdated blog posts.
- **Never** run `cargo check` or `cargo build` inside `/home/saeed/projects/references/zed/` (it is a massive monorepo). Only check crates inside this workspace (`cargo check -p ghost-proto`, `cargo clippy -p ghost-proto -- -D warnings`).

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
- **Lore voice:** Write episode `lore` in a Tolkien × Rowling (Newt Scamander) field-chronicle voice describing the situation and our expedition's mission — **never** write `"you want to..."`.
- **Code formatting & order:** Episode snippets must follow standard `rustfmt` layout in logical top-to-bottom order (`/// @static` `use` imports → `/// @static` blank spacer → structs/actions → `impl`), with consistent plain `()` delimiters.
