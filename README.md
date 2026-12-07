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
- **Courses bundled with the app:** Course definitions ship inside the `codestep` binary, so you can browse and start lessons without the catalog. The first run in a sandbox fetches the course's Rust dependencies from crates.io; after that it builds offline.

| Course Catalog & Progress | Ghost-Type Editor & Terminal |
| :---: | :---: |
| ![CodeStep Home Page](assets/home.png) | ![CodeStep Editor](assets/editor.png) |

## Courses Available Today

| Course | Scope | Runner |
| :--- | :--- | :--- |
| **The Rust Book — Hands-On** | 21 chapters · 87 lessons (the complete book, from Hello, World! to the multithreaded web server) | `cargo run` |

**Try it without the ghost text:** In the last lesson of Programming a Guessing Game, choose **Try the guessing-game challenge**. Start with a blank Rust editor and check your program against three inputs. The checker looks at your program’s output, not the way you write it.

> **Book text attribution:** The lesson prose is reproduced from [The Rust Programming Language](https://github.com/rust-lang/book) by Steve Klabnik, Carol Nichols, and Chris Krycho, licensed under MIT/Apache-2.0. See [NOTICE](NOTICE).

## Prerequisites

- **Rust toolchain (`cargo` & `rustc`):** Prebuilt packages such as Scoop don’t need Rust to install or open the app. Running lessons and checking the challenge still need a local Rust toolchain and its platform linker. Install via [rustup.rs](https://rustup.rs/) where your device allows it.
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
brew tap saeedhosam/tap
brew install codestep
```

**Windows (Scoop)**
```powershell
scoop bucket add saeedhosam https://github.com/saeedhosam/scoop-bucket
scoop install codestep
```

**Arch Linux (`pacman`) — CodeStep**
```bash
curl -LO https://github.com/saeedhosam/codestep/releases/download/v0.1.10/codestep-0.1.10-1-x86_64.pkg.tar.zst
sudo pacman -U ./codestep-0.1.10-1-x86_64.pkg.tar.zst
```

**Arch Linux (`pacman`) — CodeStep Studio**
```bash
curl -LO https://github.com/saeedhosam/codestep/releases/download/v0.1.10/codestep-studio-0.1.10-1-x86_64.pkg.tar.zst
sudo pacman -U ./codestep-studio-0.1.10-1-x86_64.pkg.tar.zst
```

> [!NOTE]
> **AUR / `yay` not available yet:** `codestep-bin` and `codestep-studio-bin` have not been registered on the AUR yet, so installing via `yay` is not ready. Use the `pacman -U` commands above for now (local `PKGBUILD`s are in [`packaging/aur/`](packaging/aur/)).

**Debian / Ubuntu (`.deb`)**
```bash
curl -LO https://github.com/saeedhosam/codestep/releases/download/v0.1.10/codestep-v0.1.10-amd64.deb
sudo apt install ./codestep-v0.1.10-amd64.deb
```

**From Source (Cargo)**
```bash
cargo install --git https://github.com/saeedhosam/codestep.git codestep
```

</details>

### Running CLI lessons

**Run** opens an interactive terminal for Rust CLI lessons. Type at the program prompt and press Enter; use **Stop** to end the run. The drawer follows new output at the bottom, pauses when you scroll back, and its down-arrow jumps to the newest output. The separate guessing-game challenge still uses scripted inputs to check your solution.

## CodeStep Studio (Course Authoring)

**CodeStep Studio** (`codestep-studio`) is a separate desktop app for authoring, validating, and publishing CodeStep courses:

- **Contributor Mode (default):** Create or edit courses locally, run validation, export canonical JSON, and open a PR against `courses/*.json`.
- **Admin Mode:** Sign in via in-app Supabase Auth (or set `CODESTEP_SUPABASE_SERVICE_KEY`) to publish courses directly to the remote catalog.

### Publishing & Syncing from the CLI

With `CODESTEP_SUPABASE_URL` and `CODESTEP_SUPABASE_SERVICE_KEY` set in the environment or a `.env.local` at the repo root (`chmod 600`):

```bash
# Inspect the remote -> local delta without writing anything
cargo run -p codestep-studio -- --publish --dry-run courses/rust-the-book.json

# Push one explicit course file (--force only to intentionally drop remote-only lessons)
cargo run -p codestep-studio -- --publish courses/rust-the-book.json

# Remote wins: overwrite courses/*.json from the published catalog
cargo run -p codestep-studio -- --pull
```

`--publish` writes restorable snapshots of the previous local and remote copies to `<data-dir>/backups/` before anything is replaced. `--pull` mirrors the remote catalog into `courses/*.json`, backs up every file it overwrites, and never deletes a local course file. Sync is explicit: `--publish` is the only path that changes Supabase, and `--pull` is the only path that changes local files from the remote.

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
brew tap saeedhosam/tap
brew install codestep-studio
```

**Windows (Scoop)**
```powershell
scoop bucket add saeedhosam https://github.com/saeedhosam/scoop-bucket
scoop install codestep-studio
```

**Arch Linux (`pacman`)**
```bash
curl -LO https://github.com/saeedhosam/codestep/releases/download/v0.1.10/codestep-studio-0.1.10-1-x86_64.pkg.tar.zst
sudo pacman -U ./codestep-studio-0.1.10-1-x86_64.pkg.tar.zst
```

> [!NOTE]
> **AUR / `yay` not available yet:** `codestep-studio-bin` has not been registered on the AUR yet, so installing via `yay` is not ready. Use the `pacman -U` command above for now (local `PKGBUILD` is in [`packaging/aur/codestep-studio-bin/`](packaging/aur/codestep-studio-bin/)).

**Debian / Ubuntu (`.deb`)**
```bash
curl -LO https://github.com/saeedhosam/codestep/releases/download/v0.1.10/codestep-studio-v0.1.10-amd64.deb
sudo apt install ./codestep-studio-v0.1.10-amd64.deb
```

**From Source (Cargo)**
```bash
cargo install --git https://github.com/saeedhosam/codestep.git codestep-studio
```

</details>

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) for local dev commands, testing, and how to propose new courses. Licensed under [MIT](LICENSE).
