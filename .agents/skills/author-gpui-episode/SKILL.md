---
name: author-gpui-episode
description: >-
  Use when adding, editing, or reorganizing WildAtlas episodes, seasons, or GPUI
  glossary tooltips inside ghost-proto.
---

# Authoring WildAtlas Episodes in `ghost-proto`

Follow this procedure when adding or updating episodes in `ghost-proto`.

## Steps

1. **Verify GPUI APIs first:** Check `/home/saeed/projects/references/zed/crates/gpui/src/` with `read_file` for any new GPUI primitive you introduce.
2. **Author the episode in `ghost-proto/src/seasons/s<N>.rs`:**
   - Follow [CONTENT_STANDARD.md](../../../ghost-proto/CONTENT_STANDARD.md).
   - Mark `use` imports and blank spacer lines with `/// @static`.
   - Format code in standard `rustfmt` style in logical order (`use` → structs/actions → `impl`).
   - Write `lore` in a Tolkien × Rowling field-chronicle voice (no `"you want to..."`).
   - Update `active_file` and `project_files` so the Zed-style file tree reflects the growing `wild-atlas` codebase.
3. **Update the glossary:** Add beginner-friendly `TokenDoc` entries for any new Rust/GPUI tokens in `ghost-proto/src/glossary.rs` (`lookup_doc`).
4. **Sync the live preview (`ghost-proto/src/preview.rs`):** Confirm that running the episode renders only the UI, state, and interactions actually written or seen up to that episode (and that `s1e01` includes `fn main()`).
5. **Wire new seasons (if added):** Register `#[path = "seasons/s<N>.rs"] mod s<N>;` and include `s<N>::SEASON` in `SEASONS` inside `ghost-proto/src/curriculum.rs`.
6. **Validate:**
   ```bash
   cargo check -p ghost-proto && cargo clippy -p ghost-proto -- -D warnings
   ```
   Optionally test live UI changes with:
   ```bash
   dx serve --hot-patch --package ghost-proto --features hot-reload
   ```
