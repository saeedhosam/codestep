# Install CodeStep and CodeStep Studio

Use **CodeStep** to take courses. Use **CodeStep Studio** to author them. Both are available on [GitHub Releases](https://github.com/saeedhosam/codestep/releases/latest); choose the filename starting with `codestep-` or `codestep-studio-` accordingly.

## CodeStep

- **Windows (Scoop):** Run `scoop bucket add saeedhosam https://github.com/saeedhosam/scoop-bucket` once, then `scoop install codestep`. To upgrade, run `scoop update`, then `scoop update codestep`. You can also download and extract the Windows ZIP from Releases.
- **Arch Linux (x86-64):** Use the [copyable Arch command in the README](../README.md#arch-linux). It downloads and verifies the latest stable package before running `pacman -U` on the local file. The `packaging/aur` PKGBUILDs are maintainer references for manual builds; use the command above for the latest release.
- **Debian or Ubuntu (x86-64):** Download the `.deb` from Releases and run `sudo apt install ./downloaded-file.deb`, substituting the downloaded filename.
- **macOS (Apple Silicon) and Linux (x86-64):** Run the quick install below, or download and extract the archive for your platform from Releases.

```bash
curl -fsSL https://raw.githubusercontent.com/saeedhosam/codestep/main/install.sh | sh
```

## CodeStep Studio

- **Windows (Scoop):** Add the same bucket, then run `scoop install codestep-studio`. To upgrade, run `scoop update`, then `scoop update codestep-studio`.
- **Arch Linux, Debian or Ubuntu:** Follow the same steps above using the `codestep-studio-` package. For the Arch command, change `package="codestep-` to `package="codestep-studio-`.
- **macOS (Apple Silicon) and Linux (x86-64):** Use the quick install with `--studio`:

```bash
curl -fsSL https://raw.githubusercontent.com/saeedhosam/codestep/main/install.sh | sh -s -- --studio
```

## Other options

- **Homebrew:** The old tap is behind the current release. Use the quick install or a direct release download for the latest build.
- **Build from source (development branch):** `cargo install --locked --git https://github.com/saeedhosam/codestep.git codestep` (or replace the final argument with `codestep-studio`). Use the prebuilt download if you want the latest stable version.
- **Appearance:** JetBrainsMono Nerd Font is optional. It supplies the preferred monospace font and file icons.
- **Running Rust lessons:** Prebuilt apps open without Rust installed. Running or checking Rust code requires [Rust](https://rustup.rs/) and the platform linker.

## Optional Rust tools for challenges

Challenge documentation uses `rust-analyzer`; formatting uses `rustfmt`. These are separate from CodeStep. For Rustup installations, run `rustup component add rust-analyzer rust-src rustfmt` for the toolchain you use. The matching `rust-src` component helps documentation lookups for standard-library items. With system Rust, install the equivalent tools through your system package manager.

CodeStep needs to find these executables on its own `PATH`. If they work in your shell but not in the app, try launching CodeStep from that shell. Test and Submit do not require these optional tools.
