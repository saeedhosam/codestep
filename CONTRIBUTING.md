# Contributing to CodeStep

> **Pre-Alpha Notice:** CodeStep is in very early development. APIs, course schemas, and UI layouts are actively evolving.

## Prerequisites

- Rust toolchain pinned in [`rust-toolchain.toml`](rust-toolchain.toml) (`rustup` installs it automatically).
- **Linux system libraries** (Ubuntu / Debian):

```bash
sudo apt-get update && sudo apt-get install -y \
  pkg-config libasound2-dev libfontconfig1-dev libssl-dev \
  libwayland-dev libxcb1-dev libxcb-render0-dev libxcb-shape0-dev \
  libxcb-xfixes0-dev libxkbcommon-dev libxkbcommon-x11-dev libvulkan-dev
```

## Running Locally

```bash
# Learner app
cargo run -p codestep

# Course authoring studio
cargo run -p codestep-studio
```

## Before Opening a PR

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo run -p course-validate -- --check-cli
```

## Adding or Updating Courses

Courses live as canonical JSON files in `courses/*.json` (bundled directly into `codestep`). See [`codestep/CONTENT_STANDARD.md`](codestep/CONTENT_STANDARD.md) for lesson formatting and `/// @static` rules.

You can author and validate courses visually with **CodeStep Studio** (`codestep-studio`, available as a separate app; see the [Studio install instructions](docs/install.md#codestep-studio)):

- **Contributor Mode (default):** Edit existing courses or create new ones locally, validate them, export canonical JSON, and open a PR adding or updating `courses/*.json`.
- **Admin Mode (maintainers):** Sign in via in-app Supabase Auth or set `CODESTEP_SUPABASE_SERVICE_KEY` to publish course updates directly to the remote catalog.
- **Studio Quick Tips (<60s Quickstart):**
  - **Left File Tree (`⌃B`):** Manage per-lesson workspace files; `A` / `M` / `D` badges show files added, modified, or deleted relative to the previous lesson, and `TARGET` marks the lesson's `active_file`.
  - **Right Course Tree (`⌃⇧E`):** Drag chapter or lesson rows to reorder (including dragging lessons across chapters within the same course); hover a row for `+`/`×` actions.
  - **Editor Modes:** Switch between **Edit (`⌃1`)**, **Diff (`⌃2`)**, and **Learner Preview (`⌃3`)** to author code, inspect inherited line diffs, and try the guided typing flow.
  - **Blank Slate Toggle:** Enable **Blank Slate** on a lesson to start from a fresh workspace instead of inheriting files from the previous lesson.
  - **Authoring Shortcuts:** `⌃S` save, `⌃/` toggle `/// @static`, and `⌃K` toggle `/*@skip*/.../*@endskip*/` on highlighted code.

Validate any course edits from the CLI (zero GPUI dependencies required):

```bash
cargo run -p course-validate -- --check-cli courses/*.json
```

### Publishing & Syncing (CLI)

With `CODESTEP_SUPABASE_URL` and `CODESTEP_SUPABASE_SERVICE_KEY` in the environment or a root `.env.local` (`chmod 600`):

```bash
cargo run -p codestep-studio -- --publish --dry-run courses/my-course.json  # preview delta
cargo run -p codestep-studio -- --publish courses/my-course.json            # push (local wins)
cargo run -p codestep-studio -- --pull                                      # pull (remote wins)
```

- `--publish` refuses to delete lessons that exist only on the remote; add `--force` when the removal is intentional. It snapshots both the local file and the remote course under `<data-dir>/backups/` first.
- `--pull` is the sync model for this repo: Supabase is authoritative, so `courses/*.json` is overwritten by slug. Every overwritten file is backed up and nothing is deleted.
- `--pull` resolves the repo root from the git toplevel; pass `--workspace <dir>` to override. `--all` no longer exists by design — always name the exact file you intend to publish.

## Documentation and screenshots

If a change alters the learner UI, refresh any affected README screenshots from the running app. Use sample lesson input, keep private data out of the frame, and check that image paths and install commands still work.

Open a **Course Request** issue to propose a new hands-on course.
