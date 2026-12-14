#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
GUI_MANIFEST="$ROOT_DIR/gui/Cargo.toml"
LINUX_DIR="$ROOT_DIR/dist/linux"
WINDOWS_DIR="$ROOT_DIR/dist/windows"

mkdir -p "$LINUX_DIR" "$WINDOWS_DIR"

cargo build --release --manifest-path "$GUI_MANIFEST"
cp "$ROOT_DIR/gui/target/release/gui" "$LINUX_DIR/ferris-morse-linux"
chmod +x "$LINUX_DIR/ferris-morse-linux"

if [[ "${1:-}" == "--all" || "${1:-}" == "--windows" ]]; then
  WINDOWS_TARGET="x86_64-pc-windows-gnu"

  rustup target add "$WINDOWS_TARGET"

  if ! command -v x86_64-w64-mingw32-gcc >/dev/null 2>&1; then
    echo "Windows build skipped: x86_64-w64-mingw32-gcc is not installed." >&2
    echo "Install the MinGW-w64 toolchain and run: ./build-release.sh --all" >&2
    exit 2
  fi

  cargo build --release --manifest-path "$GUI_MANIFEST" --target "$WINDOWS_TARGET"
  cp "$ROOT_DIR/gui/target/$WINDOWS_TARGET/release/gui.exe" "$WINDOWS_DIR/ferris-morse-windows.exe"
fi

echo "Linux executable: $LINUX_DIR/ferris-morse-linux"
if [[ -f "$WINDOWS_DIR/ferris-morse-windows.exe" ]]; then
  echo "Windows executable: $WINDOWS_DIR/ferris-morse-windows.exe"
fi
