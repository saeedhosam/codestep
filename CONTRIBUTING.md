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
cargo run -p codestep
```

## Before Opening a PR

```bash
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo run -p course-validate -- --check-cli
```

## Adding or Updating Courses

Courses live as canonical JSON files in `courses/*.json` (bundled directly into `codestep`). See [`codestep/CONTENT_STANDARD.md`](codestep/CONTENT_STANDARD.md) for episode formatting and `/// @static` rules.

Validate any course edits (zero GPUI dependencies required):

```bash
cargo run -p course-validate -- --check-cli courses/*.json
```

Open a **Course Request** issue if you'd like to propose a new hands-on course!
