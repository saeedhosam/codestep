# Install CodeStep and CodeStep Studio

Use **CodeStep** to take courses. Use **CodeStep Studio** to author them. Both are available on [GitHub Releases](https://github.com/saeedhosam/codestep/releases/latest); choose the filename starting with `codestep-` or `codestep-studio-` accordingly.

## CodeStep

- **Windows (Scoop):** Run `scoop bucket add saeedhosam https://github.com/saeedhosam/scoop-bucket` once, then `scoop install codestep`. To upgrade, run `scoop update`, then `scoop update codestep`. You can also download and extract the Windows ZIP from Releases.
- **Arch Linux:** Download the `.pkg.tar.zst` from Releases. Open a terminal in its folder and run `sudo pacman -U ./downloaded-file.pkg.tar.zst`, substituting the downloaded filename. Use a capital `U`. This also upgrades an existing install. The Arch packages are not on the AUR yet.
- **Debian or Ubuntu:** Download the `.deb` from Releases and run `sudo apt install ./downloaded-file.deb`, substituting the downloaded filename.
- **macOS and other Linux distributions:** Run the quick install below, or download and extract the archive for your platform from Releases.

```bash
curl -fsSL https://raw.githubusercontent.com/saeedhosam/codestep/main/install.sh | sh
```

## CodeStep Studio

- **Windows (Scoop):** Add the same bucket, then run `scoop install codestep-studio`. To upgrade, run `scoop update`, then `scoop update codestep-studio`.
- **Arch Linux, Debian or Ubuntu:** Follow the same steps above using the `codestep-studio-` package.
- **macOS and other Linux distributions:** Use the quick install with `--studio`:

```bash
curl -fsSL https://raw.githubusercontent.com/saeedhosam/codestep/main/install.sh | sh -s -- --studio
```

## Other options

- **Homebrew (macOS and Linux):** `brew tap saeedhosam/tap`, then `brew install codestep` or `brew install codestep-studio`. If the tap is behind, use the latest release download.
- **Build from source:** `cargo install --git https://github.com/saeedhosam/codestep.git codestep` (or replace the final argument with `codestep-studio`).
- **Appearance:** JetBrainsMono Nerd Font is optional. It supplies the preferred monospace font and file icons.
- **Running Rust lessons:** Prebuilt apps open without Rust installed. Running or checking Rust code requires [Rust](https://rustup.rs/) and the platform linker.
