<div align="center">

# CodeStep

**A hands-on home for learning Rust. Write real code, run it, and build your way into the Rust ecosystem.**

[![Status: Pre-Alpha](https://img.shields.io/badge/status-pre--alpha-f43f5e?style=flat-square)](https://github.com/saeedhosam/codestep)
[![Built with Rust & GPUI](https://img.shields.io/badge/built%20with-Rust%20%2B%20GPUI-22d3ee?style=flat-square)](https://www.gpui.rs/)
[![License: MIT](https://img.shields.io/badge/license-MIT-34d399?style=flat-square)](LICENSE)

</div>

> [!WARNING]
> **Pre-Alpha Software:** CodeStep is in very early development. Expect rough edges, breaking changes to course schemas and local progress, and incomplete polish. Bug reports and course ideas are very welcome!

<p align="center">
  <img src="assets/guided-editor.png" alt="The guessing-game lesson with an automatic checkpoint cue and short Book notes" width="880" />
</p>

## Why CodeStep?

**Try [the Ownership Workshop](docs/workshop.md)** in Rust Book Chapter 4. Predict what happens to a binding, replay a borrowing conflict, or slide a slice across UTF-8 bytes. The diagrams leave your editor untouched. Open the discovery map in Book Notes to try the optional dispatch challenge.

- **Hands-on, not passive reading:** Type real code with guided notes. Hover over underlined code for a short explanation when you want one.
- **Guided checkpoints:** Work through the Rust Book in short steps. Book Notes shows the explanation for the current step; use **Full notes** for the longer reference.
- **Real compiler feedback:** Press `Ctrl+Enter` to run real `cargo check` / `cargo run` inside an isolated per-course sandbox with clickable `rustc` error jumps.
- **App zoom:** Hold Ctrl and scroll to resize the whole learner window, or press `Ctrl+0` to reset. The editor’s font buttons still adjust just the code.
- **Courses bundled with the app:** Course definitions ship inside the `codestep` binary, so you can browse and start lessons without the catalog. The first run in a sandbox fetches the course's Rust dependencies from crates.io; after that it builds offline.

![CodeStep’s interactive terminal running the guessing-game lesson and printing You guessed: 42](assets/interactive-terminal.png)

## Why type the code if you can already see it?

Reading a line and writing one are different skills. You can recognize `match` in an example and still get stuck placing its braces, separating the arms, or figuring out why the compiler rejected what you wrote. The faint code keeps you from having to guess the syntax. Typing it lets you notice those details, and running it lets you see what each piece does.

**What “muscle memory” buys you:** Your muscles don't store Rust syntax. With practice, familiar movements can become automatic. In [experiments on skilled typing](https://pubmed.ncbi.nlm.nih.gov/20919783/), thinking at the word level helped typists execute the individual keystrokes. That's a reason to practice writing common patterns instead of only looking at them: the mechanics can get more familiar, leaving you one less thing to think about. Those experiments didn't test learning Rust, and getting the keystrokes right doesn't teach you when to use a `match`.

**Typing is practice, not proof.** With faint code you're following a worked example, not recalling it. [Retrieval-practice experiments](https://pubmed.ncbi.nlm.nih.gov/16507066/) found that recalling studied material improved later retention more than rereading it. That's why CodeStep follows guided practice with challenges: work without faint reference code, retrieve what you can, and use compiler feedback to get unstuck. The goal is to build and debug without the guide, not to get fast at copying it.

## Recommended course order

Start with the Rust Book for the language fundamentals. Try Line Ledger once you know file I/O, error handling and tests. GPUI puts Rust to work in a desktop interface. Finish with wgpu for shaders and 3D rendering. Every course stays open, and Resume returns to your last activity.

Open Notes in any lesson for a two-choice question or an interactive Workshop model. Correct predictions count toward discoveries separately from coding progress.

| Course | Scope | Runner |
| :--- | :--- | :--- |
| **The Rust Book — Hands-On** | 21 chapters · 215 guided lessons and 192 challenges, from Hello, World! to the multithreaded web server. | `cargo run` |
| **Build a Rust CLI · Line Ledger** | 1 chapter · 3 guided lessons. Read a supply file, summarize its entries, add tests, and export the finished Cargo project. | `cargo run` |
| **GPUI Fundamentals and Desktop Apps** | 8 chapters · 32 guided lessons and 24 challenges, covering setup, windows, layouts, state, reusable components, keyboard interactions, efficient rendering, background work, and desktop-app testing. | `cargo run` + Live Preview |
| **Graphics with wgpu: Triangle to Scene** | 8 chapters · 32 guided lessons and 24 challenges, covering `winit` surfaces, WGSL shaders, vertex/index buffers, uniforms/textures, 3D perspective cameras, depth testing, Blinn-Phong lighting, GPU instancing, MSAA, compute shaders, post-processing, and ray-picked scene graphs. | `cargo run` + concept preview |

**Live Teaching Preview & UI Inspector (`Ctrl+Shift+P`):** For GPUI and `wgpu` courses, toggle the docked **Preview** pane from the bottom dock bar or press `Ctrl+Shift+P` (auto-opens side-by-side starting in Chapter 3 for GPUI and Chapter 2 for `wgpu`, and expands into a modal with **Expand**).
- **GPUI UI Inspector:** `LIVE` updates a teaching preview of supported tokens alongside **Bounds** layout overlays, a **Viewport** width switcher (`360px` / `520px` / `Full`), a live **Events** & render log drawer, **Reset**, and **Run App** to compile and launch the real app in its lesson workspace.
- **wgpu concept preview:** Includes WGSL syntax highlighting for `.wgsl` files and an illustrative 2D/3D viewport with **Wireframe**, **Axes**, **Animate**, a **Pipeline** stage/binding/draw-call inspector drawer, interactive 3D orbit/zoom and ray-picking controls, **Reset**, and **Run App** to build and launch the native `wgpu` window. The concept preview does not execute learner shaders.

Native restart after typing is limited to completing the guided source while a native app is running; use **Run App** to try other compilable edits. The lesson workspace is not an OS security sandbox.

**Try it without the ghost text:** Guided lessons have follow-up challenges. Open the lesson browser and choose a numbered **Challenge**. Each opens in a Rust editor without faint reference code, offers optional hints, and checks behavior rather than matching a reference solution. Some give you a function signature so you can focus on its implementation.

**Explore the example.** In Chapter 3.17, choose a number in Book Notes to see where the first matching branch stops the search. Use **Read in depth** for the related Rust Book section or **Search book** to look up another concept offline. Hover over underlined terms for a short definition.

![The branch simulator beside the runnable example](assets/branch-model.png)

**Rust tools in challenges.** With local `rust-analyzer` and `rust-src`, use Ctrl+Space for completions, Ctrl+Shift+Space for signature help and F12 for a definition in your draft. The analyzer works on an isolated copy of the draft. Use **Test** to run the visible cases and **Submit** for the full check. The status line shows Vim mode, save state and cursor position. Press Ctrl+/ for shortcuts.

![Choosing a buffer size with interactive examples in the challenge brief](assets/challenge-studio.png)

> **Book text attribution:** The Rust Book lessons adapt and include excerpts from [The Rust Programming Language](https://github.com/rust-lang/book) by Steve Klabnik, Carol Nichols, and Chris Krycho, licensed under MIT/Apache-2.0. See [NOTICE](NOTICE).

## Install CodeStep

### Windows (Scoop)

```powershell
scoop bucket add saeedhosam https://github.com/saeedhosam/scoop-bucket
scoop install codestep
```

To upgrade:

```powershell
scoop update
scoop update codestep
```

### Arch Linux

On x86-64, this block finds the latest stable release, verifies the download, and installs or upgrades it with capital `-U`.

```bash
repo=https://github.com/saeedhosam/codestep
tag=$(curl -fsSL -o /dev/null -w '%{url_effective}' "$repo/releases/latest") &&
tag=${tag##*/} &&
package="codestep-${tag#v}-1-x86_64.pkg.tar.zst" &&
curl -fLO "$repo/releases/download/$tag/$package" &&
curl -fLO "$repo/releases/download/$tag/$package.sha256" &&
sha256sum -c "$package.sha256" &&
sudo pacman -U "./$package"
```

### macOS (Apple Silicon) and other Linux distributions (x86-64)

```bash
curl -fsSL https://raw.githubusercontent.com/saeedhosam/codestep/main/install.sh | sh
```

The app opens without Rust. To **run lessons** or **check challenges**, install [Rust](https://rustup.rs/) and your platform’s linker. [Other install methods and CodeStep Studio →](docs/install.md)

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

# Validate course JSONs and compile-check CLI, GPUI, or wgpu lessons
cargo run -p course-validate -- courses/*.json
cargo run -p course-validate -- --check-gpui courses/gpui-fundamentals.json
cargo run -p course-validate -- --check-wgpu courses/wgpu-graphics.json

# Push one explicit course file (--force only to intentionally drop remote-only lessons)
cargo run -p codestep-studio -- --publish courses/rust-the-book.json

# Remote wins: overwrite courses/*.json from the published catalog
cargo run -p codestep-studio -- --pull
```

`--publish` writes restorable snapshots of the previous local and remote copies to `<data-dir>/backups/` before anything is replaced. `--pull` mirrors the remote catalog into `courses/*.json`, backs up every file it overwrites, and never deletes a local course file. Sync is explicit: `--publish` is the only path that changes Supabase, and `--pull` is the only path that changes local files from the remote.

For the Studio app, see the [CodeStep Studio install instructions](docs/install.md#codestep-studio).

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) for local dev commands, testing, and how to propose new courses. Licensed under [MIT](LICENSE).

## Support CodeStep

If CodeStep has been useful, you can support it on [Ko-fi](https://ko-fi.com/shossam) or [GitHub Sponsors](https://github.com/sponsors/saeedhosam).
