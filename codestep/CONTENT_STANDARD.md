# CodeStep Content Standard

This document defines the authoring standard for all canonical courses in `courses/*.json` (currently **The Rust Book** in `courses/rust-the-book.json`; the HELIO-OS guidance below remains available for GPUI courses).

## 1. Lesson Source Format

Every lesson in `courses/*.json` stores a `source` string containing real, `rustfmt`-formatted Rust code rather than hand-written `TokenSpan` arrays. `codestep::syntax::parse_lesson_source` converts `source` into `Vec<LineSpec>` at runtime.

### Static Lines (`/// @static`)

- Any line whose trimmed start begins with `/// @static` is marked `is_static: true`.
- `/// @static` and an optional single following space are stripped before tokenizing, preserving any remaining indentation.
- An empty `/// @static` line becomes a blank visual spacer (`spans: vec![]`, `is_static: true`).
- Static lines are displayed with full syntax highlighting and hover/click custom token comments, **never typed** by the learner.
- Use `/// @static` for:
  - Top-of-file `use ...;` imports
  - Blank spacer lines between top-level sections (`/// @static`)

### Manual Skip Regions (`/*@skip*/.../*@endskip*/`)

- Wrap any span of code (on a single line or across multiple lines) in `/*@skip*/.../*@endskip*/` to mark it as skippable with `Tab` (`⇥`) in the learner editor.
- In **CodeStep Studio**, highlight any part of the lesson source and click **Toggle `/*@skip*/` (`⌃K`)** to wrap or unwrap it.
- Markers are stripped before display and compilation while preserving full syntax highlighting and custom token comments inside the skipped region.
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

## 4. Syntax Highlighting & Custom Token Comments (`codestep/src/syntax.rs`)

`parse_lesson_source` tokenizes Rust and GPUI code with automatic syntax coloring (`lookup_syntax_color`) and attaches authored inline comments (`/*@note...*/.../*@endnote*/`):

| Construct | Behavior |
| --- | --- |
| Leading spaces / whitespace | Plain (`note: None`, `auto_skip: false`) |
| `"..."` string literals | Highlighted in emerald (`auto_skip: false` unless inside `/*@skip*/.../*@endskip*/`) |
| `0x...` hex color literals | Highlighted in amber (`auto_skip: false` unless inside `/*@skip*/.../*@endskip*/`) |
| `/*@skip*/.../*@endskip*/` | Marks any enclosed range `auto_skip: true` (stripped before display/compile) |
| `/*@note...*/.../*@endnote*/` | Attaches a `TokenNote` to the enclosed single-line span (`note_group: Some(id)`) |
| Keywords, types, attributes, macros, `cx.*`, `.<method>` | Automatically syntax-colored with zero automatic tooltips |
| Punctuation & delimiters | Plain (`note: None`, `auto_skip: false`) |

### Inline Custom Token Comments (`/*@note...*/.../*@endnote*/`)

Annotate specific tokens or expressions inline using single-line valid Rust block comments:

- **Opening forms** (must stay on one physical line; never put raw literal newlines inside a marker):
  - `/*@note: Body text*/`
  - `/*@note[Title]: Body text*/`
  - `/*@note[Title | #rrggbb]: Body text*/`
  - `/*@note[#rrggbb]: Body text*/`
- **Closing marker:** `/*@endnote*/`
- **Escaping inside header/body:** `*\/` → `*/`, `\n` → newline (use `\\n` in raw JSON strings for multi-paragraph notes), `\\` → `\`.
- **Composition:** Composes cleanly with `/// @static` and `/*@skip*/.../*@endskip*/` in either nesting order.
- **Validation rules:** Every note must stay on a single physical line, have a non-empty body, wrap a non-empty target code span, and use a valid `#rrggbb` hex color if specified.
- **UI behavior:** Annotated token groups show a subtle glowing dot indicator at their top-right corner (defaulting to `#22d3ee` cyan unless `#rrggbb` is set) and a subtle underline. Hovering previews the comment card; clicking pins or unpins it.
- **Authoring in CodeStep Studio:** Select any token or expression in the Edit tab (or place the cursor inside an existing note) and click **`Add / Edit Note` (`⌃M`)**, or click an entry in the **Notes (`N`)** pill bar to edit or remove it.
- **Curating great notes:** Explain a concept once when first introduced—or with a fresh angle when used in a new context—rather than repeating dictionary definitions. Aim for ~3–6 crisp, conversational notes per lesson tied directly to what the code is doing right there.

## 5. Progressive Codebase, Multi-File Lessons & Blank Slate

Courses can grow a real multi-file Rust workspace across lessons instead of repeating boilerplate from scratch.

### Full Snapshots (`files`) & Linear Inheritance (`blank_slate`)

- **`files`** (`BTreeMap<String, String>`): Each lesson stores a **full materialized snapshot** of every file in its workspace (`path -> full source`). Because every lesson is self-contained and keyed in sorted `BTreeMap` order, reordering or deleting lessons never corrupts downstream snapshots and JSON diffs stay deterministic.
- **`blank_slate`** (`bool`, default `false`): Inheritance is **uniform and linear across the entire course**, including across chapter boundaries (Chapter `N+1` Lesson 1 inherits from Chapter `N`'s last lesson). Set `"blank_slate": true` on a lesson whenever you want to reset the workspace and start from a clean slate with no inherited files or diff.
- **Backward compatibility**: Keep `source` (matching `files[active_file]`) and `project_files` (sorted list of keys in `files`) populated so `v0.1.4` clients continue to load courses cleanly. Other files in `files` are compiled alongside `active_file` in the sandbox and browsable read-only in the learner sidebar.

### Automatic Diffs & Marker Layering

When `blank_slate` is `false`, CodeStep diffs the lesson's `active_file` against the previous lesson's version of that same file and classifies every line automatically:

| Diff Line Kind | Meaning | Learner Editor Behavior |
| --- | --- | --- |
| `Context` | Unchanged inherited line | Pre-filled and read-only (syntax highlighted + custom token comments from current lesson) |
| `Added` | Newly added or modified line | Typed by the learner |
| `Removed` | Deleted line from previous lesson | Rendered as a faded, non-editable `-` row for visual diff context and excluded from compilation |

Explicit authoring markers layer cleanly on top of automatic diffs:
- `/// @static` forces any `Added` line (such as a new `use ...;` import or visual spacer) to be pre-filled and non-typed.
- `/*@skip*/.../*@endskip*/` marks any enclosed range inside `Added` lines as `Tab`-skippable (`⇥`); markers are stripped before display and compilation.
- `/*@note...*/.../*@endnote*/` attaches contextual comment popovers to any span on `Context` or `Added` lines; markers are stripped before display and compilation.

### Allowed vs. Blocked File Paths

- **Allowed**: Normalized relative paths such as `src/main.rs`, `src/lib.rs`, `src/**/*.rs`, and supporting data files (e.g. `data/telemetry.txt`). Paths must not contain `..`, leading `/`, backslashes, case-insensitive duplicates (e.g. `src/Theme.rs` vs. `src/theme.rs`), or file-vs-directory prefix collisions (e.g. `src/ui` vs. `src/ui/mod.rs`).
- **Blocked (reserved)**: `Cargo.toml`, `Cargo.lock`, `build.rs`, `.cargo/**`, and `target/**` are rejected by `course-validate` and the runner sandbox. To configure dependencies or crate metadata, edit `Cargo.toml` in **Course Settings** (`runner_config`).

### Scripted Standard Input (`runner_config.stdin`)

CodeStep's GUI runner is non-interactive: it pipes stdout/stderr but does not attach a live keyboard. Courses whose lessons read from `std::io::stdin()` must declare a course-wide scripted input stream:

```json
"runner_config": {
  "stdin": "50\nfoo\n25\n75\n12\n88\n"
}
```

- The exact string is written to the child process's stdin and then closed, once per run. Every lesson in the course receives the same stream.
- End every line with `\n`. When the stream runs out, `read_line` returns `Ok(0)` (EOF), so loop lessons must check the byte count and `break` on `0` instead of looping forever.
- Keep the script short and deterministic. Include one non-number line when you want to exercise an `Err(_) => continue` recovery path.
- The stream is ignored by lessons that never read stdin.

### Example: Multi-File, Progressive Diff & Blank Slate

```json
[
  {
    "id": "s1e01",
    "number": "01",
    "title": "Boot & Palette",
    "subtitle": "Split theme constants into a module",
    "active_file": "src/main.rs",
    "project_files": ["src/main.rs", "src/theme.rs"],
    "blank_slate": false,
    "files": {
      "src/theme.rs": "pub const ACCENT: &str = \"cyan\";\n",
      "src/main.rs": "/// @static mod theme;\n/// @static\nfn main() {\n    println!(\"HELIO-OS: {}\", theme::ACCENT);\n}\n"
    },
    "lore": "VEX: Core module is up. Pull the accent color from `theme.rs`.",
    "source": "/// @static mod theme;\n/// @static\nfn main() {\n    println!(\"HELIO-OS: {}\", theme::ACCENT);\n}\n"
  },
  {
    "id": "s1e02",
    "number": "02",
    "title": "Status Banner",
    "subtitle": "Modify inherited code with automatic diff",
    "active_file": "src/main.rs",
    "project_files": ["src/main.rs", "src/theme.rs"],
    "blank_slate": false,
    "files": {
      "src/theme.rs": "pub const ACCENT: &str = \"cyan\";\n",
      "src/main.rs": "/// @static mod theme;\n/// @static\nfn main() {\n    let status = /*@skip*/\"NOMINAL\"/*@endskip*/;\n    println!(\"HELIO-OS [{}]: {}\", status, theme::ACCENT);\n}\n"
    },
    "lore": "SERA: Keep `theme.rs` as-is and upgrade the boot banner to include reactor status.",
    "source": "/// @static mod theme;\n/// @static\nfn main() {\n    let status = /*@skip*/\"NOMINAL\"/*@endskip*/;\n    println!(\"HELIO-OS [{}]: {}\", status, theme::ACCENT);\n}\n"
  },
  {
    "id": "s1e03",
    "number": "03",
    "title": "Standalone Diagnostics",
    "subtitle": "Reset the workspace with Blank Slate",
    "active_file": "src/main.rs",
    "project_files": ["src/main.rs"],
    "blank_slate": true,
    "files": {
      "src/main.rs": "fn main() {\n    println!(\"Running isolated diagnostics...\");\n}\n"
    },
    "lore": "VEX: Spin up a clean diagnostic binary with no inherited modules.",
    "source": "fn main() {\n    println!(\"Running isolated diagnostics...\");\n}\n"
  }
]
```

## 6. Lesson Metadata & Validation Checklist

Every lesson in `courses/*.json` must provide:
- `id`: **course-wide unique** slug (e.g. `"s1e01"`)
- `number`: e.g. `"01"`
- `title` & `subtitle`
- `active_file`: e.g. `"src/main.rs"` (must be listed in `project_files` and present in `files` when multi-file)
- `project_files`: file tree shown in the left sidebar
- `files` *(optional for legacy single-file lessons, recommended for progressive/multi-file courses)*: full materialized `path -> source` snapshot map
- `blank_slate` *(optional, defaults to `false`)*: set `true` to opt out of inheriting from the previous lesson
- `lore`: short dialogue scene for the right sidebar
- `source`: standardized Rust source string (matching `files[active_file]`)

Validate before opening a PR:

```bash
cargo run -p course-validate -- --check-cli courses/*.json
```
