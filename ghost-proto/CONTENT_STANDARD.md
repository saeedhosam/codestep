# Ghost-Type GPUI Content Standard

This document defines the authoring standard for all **WildAtlas** episodes in `ghost-proto/src/curriculum.rs`.

## 1. Episode Source Format

Every `EpisodeSpec` stores a single `pub source: &'static str` field containing real, `rustfmt`-formatted Rust code rather than hand-written `TokenSpan` arrays. `glossary::parse_episode_source(ep.source)` converts the source into `Vec<LineSpec>` at runtime.

### Static Lines (`/// @static`)

- Any line whose trimmed start begins with `/// @static` is marked `is_static: true`.
- `/// @static` and an optional single following space are stripped before tokenizing, preserving any remaining indentation.
- An empty `/// @static` line becomes a blank visual spacer (`spans: vec![]`, `is_static: true`).
- Static lines are displayed with full syntax highlighting and hover/click `TokenDoc` tooltips, **never typed** by the learner.
- Use `/// @static` for:
  - Top-of-file `use ...;` imports
  - Blank spacer lines between top-level sections (`/// @static`)

### Typed Lines

- All non-`@static` lines are `is_static: false` and form the learner's typing target.
- Keep indentation at 4 spaces per level (standard `rustfmt`).
- Keep lines concise (~70–85 chars max) so they fit comfortably between the file-tree and story sidebars.

## 2. Logical Top-to-Bottom Code Order

Every episode must read like a real, self-contained Rust file—no "magic" structs or actions appearing out of nowhere:

1. `/// @static` `use gpui::{ ... };` (and `std` imports if needed)
2. `/// @static` spacer
3. `actions!(...)` or data `struct` / `enum` definitions (`Specimen`, `BiomeTheme`, `SightingEvent`, etc.)
4. View `struct` (`WildAtlas`, `FieldBadge`, etc.)
5. `impl` blocks (`EventEmitter`, helper methods, `impl Render for ...` / `impl RenderOnce for ...`)

## 3. Automatic Tokenization & Glossary (`glossary.rs`)

`parse_episode_source` automatically classifies tokens:

| Construct | Behavior |
| --- | --- |
| Leading spaces / whitespace | Plain (`doc: None`, `auto_skip: false`) |
| `"..."` string literals | `auto_skip: true` with `DOC_STR_LITERAL` |
| `0x...` hex color literals | `auto_skip: true` with `DOC_HEX_SKIP` |
| `#[...]` attributes | Looked up in `lookup_doc` (e.g. `#[derive(IntoElement)]`, `#[gpui::test]`) |
| `actions!` / `prelude::*` | Looked up in `lookup_doc` |
| `cx.<method>` / `window.<method>` | Looked up in `lookup_doc` (e.g. `cx.listener`, `cx.notify`, `window.paint_path`) |
| `.<method>` | Looked up in `lookup_doc` (e.g. `.flex`, `.bg`, `.on_mouse_down`, `.occlude`) |
| Rust keywords & GPUI types | Looked up in `lookup_doc` (`struct`, `impl`, `Context`, `Render`, `div`, `rgb`, ...) |
| Punctuation & delimiters | Plain (`doc: None`, `auto_skip: false`) |

If a new GPUI API is introduced in a curriculum episode, add its entry to `glossary::lookup_doc` so learners get instant inline docs on hover, click, and cursor.

## 4. Episode Metadata Checklist

Every `EpisodeSpec` must provide:
- `id`: e.g. `"s1-e01"`
- `number`: e.g. `"EP 01"`
- `title` & `subtitle`
- `active_file`: e.g. `"src/main.rs"`
- `project_files`: growing WildAtlas file tree for the left sidebar
- `story`: short narrative hook for the right sidebar (`THE STORY`)
- `purpose`: clear explanation of what GPUI concept is learned (`OUR PURPOSE`)
- `next_hook`: teaser for the following episode (`NEXT EPISODE`)
- `source`: standardized Rust source string
