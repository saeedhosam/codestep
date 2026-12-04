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

- **Hands-on, not passive reading:** Type real, idiomatic code with curated inline token comments—spotted by a glowing dot indicator and opened on hover or click-to-pin.
- **Real compiler feedback:** Press `Ctrl+Enter` to run real `cargo check` / `cargo run` inside an isolated per-course sandbox with clickable `rustc` error jumps.
- **Offline-first out of the box:** Core courses are bundled directly inside the `codestep` binary so you can start Lesson 1 offline in seconds, with optional remote catalog updates.

| Course Catalog & Progress | Ghost-Type Editor & Terminal |
| :---: | :---: |
| ![CodeStep Home Page](assets/home.png) | ![CodeStep Editor](assets/editor.png) |

## Courses Available Today

| Course | Scope | Runner |
| :--- | :--- | :--- |
| **The Rust Book — Hands-On** | 6 chapters · 25 lessons (Ch. 1–16: ownership, traits, lifetimes, concurrency) | `cargo run` |
| **GPUI & HELIO-OS** | 7 chapters · 41 lessons (windows, entities, Taffy flexbox, overlays, custom elements) | `cargo check` + live preview |

## Prerequisites

- **Rust toolchain (`cargo` & `rustc`):** Required to compile and run lesson sandboxes (`Ctrl+Enter`). Install via [rustup.rs](https://rustup.rs/).
- **JetBrainsMono Nerd Font (recommended):** Used by the code editor and file tree icons.

## Install

**Linux & macOS (Quick Install)**
```bash
curl -fsSL https://raw.githubusercontent.com/saeedhosam/codestep/main/install.sh | sh
```

**Windows (PowerShell)**
```powershell
irm https://raw.githubusercontent.com/saeedhosam/codestep/main/install.ps1 | iex
```

<details>
<summary><strong>Other install methods (Homebrew, Scoop, Arch Linux, Debian/Ubuntu, Cargo)</strong></summary>

**macOS & Linux (Homebrew)**
```bash
brew tap saeedhosam/tap && brew install codestep
```

**Windows (Scoop)**
```powershell
scoop bucket add saeedhosam https://github.com/saeedhosam/scoop-bucket
scoop install codestep
```

**Arch Linux (`pacman`) — CodeStep**
```bash
curl -LO https://github.com/saeedhosam/codestep/releases/download/v0.1.7/codestep-0.1.7-1-x86_64.pkg.tar.zst && sudo pacman -U ./codestep-0.1.7-1-x86_64.pkg.tar.zst
```

**Arch Linux (`pacman`) — CodeStep Studio**
```bash
curl -LO https://github.com/saeedhosam/codestep/releases/download/v0.1.7/codestep-studio-0.1.7-1-x86_64.pkg.tar.zst && sudo pacman -U ./codestep-studio-0.1.7-1-x86_64.pkg.tar.zst
```

> [!NOTE]
> **AUR / `yay` not available yet:** `codestep-bin` and `codestep-studio-bin` have not been registered on the AUR yet, so installing via `yay` is not ready. Use the `pacman -U` commands above for now (local `PKGBUILD`s are in [`packaging/aur/`](packaging/aur/)).

**Debian / Ubuntu (`.deb`)**
```bash
curl -LO https://github.com/saeedhosam/codestep/releases/download/v0.1.7/codestep-v0.1.7-amd64.deb && sudo apt install ./codestep-v0.1.7-amd64.deb
```

**From Source (Cargo)**
```bash
cargo install --git https://github.com/saeedhosam/codestep.git codestep
```

</details>

## CodeStep Studio (Course Authoring)

**CodeStep Studio** (`codestep-studio`) is a separate desktop app for authoring, validating, and publishing CodeStep courses:

- **Contributor Mode (default):** Create or edit courses locally, run validation, export canonical JSON, and open a PR against `courses/*.json`.
- **Admin Mode:** Sign in via in-app Supabase Auth (or set `CODESTEP_SUPABASE_SERVICE_KEY`) to publish courses directly to the remote catalog.

**Linux & macOS (Quick Install)**
```bash
curl -fsSL https://raw.githubusercontent.com/saeedhosam/codestep/main/install.sh | sh -s -- --studio
```

**Windows (PowerShell)**
```powershell
$env:CODESTEP_APP="studio"; irm https://raw.githubusercontent.com/saeedhosam/codestep/main/install.ps1 | iex
```

<details>
<summary><strong>Other install methods for CodeStep Studio (Homebrew, Scoop, Arch Linux, Debian/Ubuntu, Cargo)</strong></summary>

**macOS & Linux (Homebrew)**
```bash
brew tap saeedhosam/tap && brew install codestep-studio
```

**Windows (Scoop)**
```powershell
scoop bucket add saeedhosam https://github.com/saeedhosam/scoop-bucket
scoop install codestep-studio
```

**Arch Linux (`pacman`)**
```bash
curl -LO https://github.com/saeedhosam/codestep/releases/download/v0.1.7/codestep-studio-0.1.7-1-x86_64.pkg.tar.zst && sudo pacman -U ./codestep-studio-0.1.7-1-x86_64.pkg.tar.zst
```

> [!NOTE]
> **AUR / `yay` not available yet:** `codestep-studio-bin` has not been registered on the AUR yet, so installing via `yay` is not ready. Use the `pacman -U` command above for now (local `PKGBUILD` is in [`packaging/aur/codestep-studio-bin/`](packaging/aur/codestep-studio-bin/)).

**Debian / Ubuntu (`.deb`)**
```bash
curl -LO https://github.com/saeedhosam/codestep/releases/download/v0.1.7/codestep-studio-v0.1.7-amd64.deb && sudo apt install ./codestep-studio-v0.1.7-amd64.deb
```

**From Source (Cargo)**
```bash
cargo install --git https://github.com/saeedhosam/codestep.git codestep-studio
```

</details>

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) for local dev commands, testing, and how to propose new courses. Licensed under [MIT](LICENSE).
