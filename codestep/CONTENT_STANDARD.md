# CodeStep Content Standard

This document defines the authoring standard for all canonical courses in `courses/*.json` (including **HELIO-OS** in `courses/gpui-helio-os.json` and **The Rust Book** in `courses/rust-the-book.json`).

## 1. Lesson Source Format

Every lesson in `courses/*.json` stores a `source` string containing real, `rustfmt`-formatted Rust code rather than hand-written `TokenSpan` arrays. `codestep::glossary::parse_lesson_source_with_glossary` converts `source` into `Vec<LineSpec>` at runtime.

### Static Lines (`/// @static`)

- Any line whose trimmed start begins with `/// @static` is marked `is_static: true`.
- `/// @static` and an optional single following space are stripped before tokenizing, preserving any remaining indentation.
- An empty `/// @static` line becomes a blank visual spacer (`spans: vec![]`, `is_static: true`).
- Static lines are displayed with full syntax highlighting and hover/click `TokenDoc` tooltips, **never typed** by the learner.
- Use `/// @static` for:
  - Top-of-file `use ...;` imports
  - Blank spacer lines between top-level sections (`/// @static`)

### Manual Skip Regions (`/*@skip*/.../*@endskip*/`)

- Wrap any span of code (on a single line or across multiple lines) in `/*@skip*/.../*@endskip*/` to mark it as skippable with `Tab` (`⇥`) in the learner editor.
- In **CodeStep Studio**, highlight any part of the lesson source and click **Toggle `/*@skip*/` (`⌃K`)** to wrap or unwrap it.
- Markers are stripped before display and compilation while preserving full syntax highlighting and hover tooltips inside the skipped region.
- Nothing is auto-skipped implicitly (neither string literals nor hex color literals).

### Typed Lines

- All non-`@static` lines are `is_static: false` and form the learner's typing target.
- Keep indentation at 4 spaces per level (standard `rustfmt`).
- Keep lines concise (~70–85 chars max) so they fit comfortably between the file-tree and story sidebars.

## 2. Logical Top-to-Bottom Code Order

Every lesson must read like a real, self-contained Rust file—no "magic" structs or actions appearing out of nowhere:

1. `/// @static` `use ...;` imports
2. `/// @static` spacer
3. `actions!(...)` or data `struct` / `enum` definitions (`Subsystem`, `AlertTheme`, etc.)
4. View `struct` (`HelioOs`, etc.)
5. `impl` blocks (`EventEmitter`, helper methods, `impl Render for ...` / `impl RenderOnce for ...`, `fn main()`)

## 3. Story Voice (HELIO-OS)

- Write `lore` as crisp, plain-English sci-fi dialogue scenes (`VEX:`, `SERA:`, short `[stage beats]`) in the tone of *The Martian* × *Outer Wilds* × *Portal*.
- Never use archaic prose or `"you want to..."`.

## 4. Automatic Tokenization & Glossary (`codestep/src/glossary.rs`)

`parse_lesson_source_with_glossary` merges course-specific `bundle.glossary` entries with built-in Rust/GPUI entries:

| Construct | Behavior |
| --- | --- |
| Leading spaces / whitespace | Plain (`doc: None`, `auto_skip: false`) |
| `"..."` string literals | Highlighted with `DOC_STR_LITERAL` (`auto_skip: false` unless inside `/*@skip*/.../*@endskip*/`) |
| `0x...` hex color literals | Highlighted with `DOC_HEX_SKIP` (`auto_skip: false` unless inside `/*@skip*/.../*@endskip*/`) |
| `/*@skip*/.../*@endskip*/` | Marks any enclosed range `auto_skip: true` (stripped before display/compile) |
| `#[...]` attributes | Looked up in glossary (e.g. `#[derive(IntoElement)]`, `#[gpui::test]`) |
| `actions!` / `prelude::*` | Looked up in glossary |
| `cx.<method>` / `window.<method>` | Looked up in glossary (e.g. `cx.listener`, `cx.notify`) |
| `.<method>` | Looked up in glossary (e.g. `.flex`, `.bg`, `.on_mouse_down`, `.occlude`) |
| Rust keywords & GPUI types | Looked up in glossary (`struct`, `impl`, `Context`, `Render`, `div`, `rgb`, ...) |
| Punctuation & delimiters | Plain (`doc: None`, `auto_skip: false`) |

## 5. Lesson Metadata & Validation Checklist

Every lesson in `courses/*.json` must provide:
- `id`: **course-wide unique** slug (e.g. `"s1e01"`)
- `number`: e.g. `"01"`
- `title` & `subtitle`
- `active_file`: e.g. `"src/main.rs"` (must be listed in `project_files`)
- `project_files`: file tree shown in the left sidebar
- `lore`: short dialogue scene for the right sidebar
- `source`: standardized Rust source string

Validate before opening a PR:

```bash
cargo run -p course-validate -- --check-cli courses/*.json
```
