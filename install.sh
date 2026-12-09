#!/usr/bin/env sh
set -eu

IS_STUDIO=0
if [ "${CODESTEP_APP:-}" = "studio" ]; then
  IS_STUDIO=1
fi

for arg in "$@"; do
  case "$arg" in
    --studio) IS_STUDIO=1 ;;
    -h|--help)
      echo "Usage: install.sh [--studio]"
      exit 0
      ;;
    *)
      echo "Unknown option: $arg" >&2
      exit 1
      ;;
  esac
done

if [ "$IS_STUDIO" -eq 1 ]; then
  APP_NAME="codestep-studio"
  DISPLAY_NAME="CodeStep Studio"
  DESKTOP_FILE="codestep-studio.desktop"
else
  APP_NAME="codestep"
  DISPLAY_NAME="CodeStep"
  DESKTOP_FILE="codestep.desktop"
fi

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

TAG="${CODESTEP_VERSION:-$(curl -fsSL "https://api.github.com/repos/$REPO/releases/latest" | grep -m1 '"tag_name":' | sed -E 's/.*"([^"]+)".*/\1/')}"
if [ -z "$TAG" ]; then
  echo "Could not determine latest CodeStep release tag." >&2
  exit 1
fi

ARCHIVE="${APP_NAME}-${TAG}-${ASSET_SUFFIX}"
URL="https://github.com/$REPO/releases/download/${TAG}/${ARCHIVE}"
SHA_URL="${URL}.sha256"
TMP_DIR="$(mktemp -d)"
trap 'rm -rf "$TMP_DIR"' EXIT

echo "Downloading ${DISPLAY_NAME} ${TAG} (${ARCHIVE})..."
curl -fsSL "$URL" -o "$TMP_DIR/$ARCHIVE"
curl -fsSL "$SHA_URL" -o "$TMP_DIR/${ARCHIVE}.sha256"

EXPECTED_SHA="$(awk '{print $1}' "$TMP_DIR/${ARCHIVE}.sha256")"
if command -v sha256sum >/dev/null 2>&1; then
  ACTUAL_SHA="$(sha256sum "$TMP_DIR/$ARCHIVE" | awk '{print $1}')"
elif command -v shasum >/dev/null 2>&1; then
  ACTUAL_SHA="$(shasum -a 256 "$TMP_DIR/$ARCHIVE" | awk '{print $1}')"
else
  echo "Neither sha256sum nor shasum found; cannot verify download integrity." >&2
  exit 1
fi

if [ "$EXPECTED_SHA" != "$ACTUAL_SHA" ]; then
  echo "SHA-256 checksum mismatch for ${ARCHIVE}!" >&2
  echo "  expected: ${EXPECTED_SHA}" >&2
  echo "  actual:   ${ACTUAL_SHA}" >&2
  exit 1
fi
echo "Verified SHA-256 checksum."

tar -xzf "$TMP_DIR/$ARCHIVE" -C "$TMP_DIR"

mkdir -p "$INSTALL_DIR"
BIN_PATH="$(find "$TMP_DIR" -maxdepth 2 -type f -name "$APP_NAME" | head -n1)"
if [ -z "$BIN_PATH" ]; then
  echo "error: could not locate $APP_NAME binary inside archive" >&2
  exit 1
fi
install -m 755 "$BIN_PATH" "$INSTALL_DIR/$APP_NAME"

if [ "$OS" = "Linux" ]; then
  DESKTOP_SRC="$(find "$TMP_DIR" -maxdepth 2 -type f -name "$DESKTOP_FILE" | head -n1 || true)"
  if [ -n "$DESKTOP_SRC" ]; then
    APPS_DIR="${XDG_DATA_HOME:-$HOME/.local/share}/applications"
    mkdir -p "$APPS_DIR"
    install -m 644 "$DESKTOP_SRC" "$APPS_DIR/$DESKTOP_FILE"
  fi
fi

echo "Installed ${APP_NAME} to $INSTALL_DIR/$APP_NAME"
case ":$PATH:" in
  *":$INSTALL_DIR:"*) ;;
  *) echo "Add $INSTALL_DIR to your PATH to run '${APP_NAME}' directly." ;;
esac
