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

You can author and validate courses visually with **CodeStep Studio** (`codestep-studio`, installable as a separate package via Scoop, Homebrew, AUR, `.deb`, or `install.sh --studio` / `install.ps1 -Studio`):

- **Contributor Mode (default):** Edit existing courses or create new ones locally, validate them, export canonical JSON, and open a PR adding or updating `courses/*.json`.
- **Admin Mode (maintainers):** Sign in via in-app Supabase Auth or set `CODESTEP_SUPABASE_SERVICE_KEY` to publish course updates directly to the remote catalog.
- **Studio Quick Tips:** Drag chapter or lesson rows in the sidebar to reorder them (lessons can also be dragged across chapters within the same course; hover a row for `+`/`×` actions); use `Ctrl+S` to save, `Ctrl+/` to toggle `/// @static`, and `Ctrl+K` to toggle `/*@skip*/.../*@endskip*/` on highlighted code.

Validate any course edits from the CLI (zero GPUI dependencies required):

```bash
cargo run -p course-validate -- --check-cli courses/*.json
```

Open a **Course Request** issue if you'd like to propose a new hands-on course!
