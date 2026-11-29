#!/usr/bin/env sh
set -eu

REPO="saeedhosam/codestep"
INSTALL_DIR="${CODESTEP_INSTALL_DIR:-$HOME/.local/bin}"

OS="$(uname -s)"
ARCH="$(uname -m)"

case "$OS" in
  Linux)
    case "$ARCH" in
      x86_64|amd64) ASSET_SUFFIX="x86_64-linux.tar.gz" ;;
      *) echo "Unsupported Linux architecture: $ARCH" >&2; exit 1 ;;
    esac
    ;;
  Darwin)
    case "$ARCH" in
      arm64|aarch64) ASSET_SUFFIX="aarch64-macos.tar.gz" ;;
      *) echo "Unsupported macOS architecture: $ARCH (currently Apple Silicon arm64)" >&2; exit 1 ;;
    esac
    ;;
  *)
    echo "Unsupported OS: $OS" >&2
    exit 1
    ;;
esac

TAG="${CODESTEP_VERSION:-$(curl -fsSL "https://api.github.com/repos/$REPO/releases" | grep -m1 '"tag_name":' | sed -E 's/.*"([^"]+)".*/\1/')}"
if [ -z "$TAG" ]; then
  echo "Could not determine latest CodeStep release tag." >&2
  exit 1
fi

ARCHIVE="codestep-${TAG}-${ASSET_SUFFIX}"
URL="https://github.com/$REPO/releases/download/${TAG}/${ARCHIVE}"
TMP_DIR="$(mktemp -d)"
trap 'rm -rf "$TMP_DIR"' EXIT

echo "Downloading CodeStep ${TAG} (${ARCHIVE})..."
curl -fsSL "$URL" -o "$TMP_DIR/$ARCHIVE"
tar -xzf "$TMP_DIR/$ARCHIVE" -C "$TMP_DIR"

mkdir -p "$INSTALL_DIR"
BIN_PATH="$(find "$TMP_DIR" -maxdepth 2 -type f -name codestep | head -n1)"
install -m 755 "$BIN_PATH" "$INSTALL_DIR/codestep"

echo "Installed codestep to $INSTALL_DIR/codestep"
case ":$PATH:" in
  *":$INSTALL_DIR:"*) ;;
  *) echo "Add $INSTALL_DIR to your PATH to run 'codestep' directly." ;;
esac
