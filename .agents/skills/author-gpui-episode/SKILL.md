---
name: author-gpui-episode
description: >-
  Use when adding, editing, or reorganizing HELIO-OS / CodeStep episodes, seasons,
  or GPUI glossary tooltips inside courses/*.json and codestep.
---

# Authoring Episodes in CodeStep

Follow this procedure when adding or updating episodes in `courses/*.json` and `codestep`.

## Steps

1. **Verify GPUI APIs first:** Check `/home/saeed/projects/references/zed/crates/gpui/src/` with `read_file` for any new GPUI primitive you introduce. Never run `cargo` inside the Zed repo.
2. **Author the episode in `courses/<slug>.json` (e.g. `courses/gpui-helio-os.json`):**
   - Follow [CONTENT_STANDARD.md](../../../codestep/CONTENT_STANDARD.md).
   - Mark `use` imports and blank spacer lines with `/// @static`.
   - Format code in standard `rustfmt` style in logical order (`use` → structs/actions → `impl` → `fn main()`).
   - Write `lore` as crisp, plain-English sci-fi dialogue scenes (`VEX:`, `SERA:`, short `[stage beats]`) for **HELIO-OS** (*The Martian* × *Outer Wilds* × *Portal*) — never archaic prose or `"you want to..."`.
   - Ensure `id` is unique across the entire course and `active_file` is present in `project_files`.
3. **Update the glossary:** Add beginner-friendly `TokenDoc` entries to the course's `bundle.glossary` map or `codestep/src/glossary.rs` (`lookup_doc`).
4. **Sync the live preview (`codestep/src/preview.rs`):** For `gpui-helio-os`, confirm that running the episode renders only the UI, state, and interactions actually written or seen up to that episode (and that `s1e01` includes `fn main()`).
5. **Validate:**
   ```bash
   cargo run -p course-validate -- --check-cli courses/*.json
   cargo clippy --workspace --all-targets -- -D warnings
   cargo test --workspace
   ```
   Optionally test live UI changes with:
   ```bash
   dx serve --hot-patch --package codestep --features hot-reload
   ```
