#!/usr/bin/env bash
set -euo pipefail

REPO="Bigyohann/ungravity"
INSTALL_DIR="${UNGRAVITY_INSTALL_DIR:-$HOME/.local/bin}"

os="$(uname -s)"
arch="$(uname -m)"

case "$os" in
  Darwin)
    case "$arch" in
      arm64) target="aarch64-apple-darwin" ;;
      x86_64) target="x86_64-apple-darwin" ;;
      *) echo "Unsupported macOS arch: $arch" >&2; exit 1 ;;
    esac
    ;;
  Linux)
    case "$arch" in
      x86_64) target="x86_64-unknown-linux-gnu" ;;
      aarch64|arm64) target="aarch64-unknown-linux-gnu" ;;
      *) echo "Unsupported Linux arch: $arch" >&2; exit 1 ;;
    esac
    ;;
  *)
    echo "Unsupported OS: $os" >&2
    exit 1
    ;;
esac

mkdir -p "$INSTALL_DIR"
url="https://github.com/$REPO/releases/latest/download/ungravity-$target.tar.gz"
echo "Downloading Ungravity CLI ($target)..."
curl -fsSL "$url" | tar -xz -C "$INSTALL_DIR"
chmod +x "$INSTALL_DIR/ungravity"

echo "Installed ungravity to $INSTALL_DIR/ungravity"
echo "Run: ungravity doctor"
