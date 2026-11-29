<div align="center">

# CodeStep

**Interactive, GPU-accelerated coding courses — learn by typing and running real code.**

[![Status: Pre-Alpha](https://img.shields.io/badge/status-pre--alpha-f43f5e?style=flat-square)](https://github.com/saeedhosam/codestep)
[![Built with Rust & GPUI](https://img.shields.io/badge/built%20with-Rust%20%2B%20GPUI-22d3ee?style=flat-square)](https://www.gpui.rs/)
[![License: MIT](https://img.shields.io/badge/license-MIT-34d399?style=flat-square)](LICENSE)

</div>

> [!WARNING]
> **Pre-Alpha Software:** CodeStep is in very early development. Expect rough edges, breaking changes to course schemas and local progress, and incomplete polish. Bug reports and course ideas are very welcome!

<p align="center">
  <img src="assets/demo.gif" alt="CodeStep walkthrough: Home Page, Ghost-Type editor, tooltips, and terminal" width="880" />
</p>

## Why CodeStep?

- **Hands-on, not passive reading:** Type real, idiomatic code with inline token glossary tooltips on type, hover, or click.
- **Real compiler feedback:** Press `Ctrl+Enter` to run real `cargo check` / `cargo run` inside an isolated per-course sandbox with clickable `rustc` error jumps.
- **Multi-course & offline-first:** Browse courses hosted on Supabase, download the ones you want locally, and keep coding offline.

| Course Catalog & Progress | Ghost-Type Editor & Terminal |
| :---: | :---: |
| ![CodeStep Home Page](assets/home.png) | ![CodeStep Editor](assets/editor.png) |

## Courses Available Today

| Course | Scope | Runner |
| :--- | :--- | :--- |
| **The Rust Book — Hands-On** | 6 seasons · 25 episodes (Ch. 1–16: ownership, traits, lifetimes, concurrency) | `cargo run` |
| **GPUI & HELIO-OS** | 7 seasons · 41 episodes (windows, entities, Taffy flexbox, overlays, custom elements) | `cargo check` + live preview |

## Install

**macOS / Linux (Homebrew)**
```bash
brew tap saeedhosam/tap
brew install codestep
```

**Windows (Scoop)**
```powershell
scoop bucket add saeedhosam https://github.com/saeedhosam/scoop-bucket
scoop install codestep
```

**Arch Linux (AUR / `yay` or direct `pacman -U`)**
```bash
yay -S codestep-bin
# or install the .pkg.tar.zst directly from GitHub Releases:
# sudo pacman -U https://github.com/saeedhosam/codestep/releases/download/v0.1.0/codestep-0.1.0-1-x86_64.pkg.tar.zst
```

**Quick Script (Linux / macOS / Windows)**
```bash
# Linux & macOS
curl -fsSL https://raw.githubusercontent.com/saeedhosam/codestep/main/install.sh | sh
```
```powershell
# Windows (PowerShell)
irm https://raw.githubusercontent.com/saeedhosam/codestep/main/install.ps1 | iex
```

**Debian / Ubuntu (`.deb`)** — download `codestep-v*-amd64.deb` from [GitHub Releases](https://github.com/saeedhosam/codestep/releases).

**From Source**
```bash
git clone https://github.com/saeedhosam/codestep.git
cd codestep
cargo run -p codestep
```

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) for local dev commands, testing, and how to propose new courses. Licensed under [MIT](LICENSE).
