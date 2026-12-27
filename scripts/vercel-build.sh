#!/usr/bin/env bash
set -euo pipefail

if ! command -v rustup >/dev/null 2>&1; then
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal
fi
BIN_DIR="${CARGO_HOME:-$HOME/.cargo}/bin"
mkdir -p "$BIN_DIR"
export PATH="$BIN_DIR:$PATH"

rustup target add wasm32-unknown-unknown

DX_VERSION="0.7.10"
if ! command -v dx >/dev/null 2>&1 || [[ "$(dx --version)" != *"$DX_VERSION"* ]]; then
  TMP_DIR="$(mktemp -d)"
  trap 'rm -rf "$TMP_DIR"' EXIT
  curl -fsSL "https://github.com/DioxusLabs/dioxus/releases/download/v${DX_VERSION}/dx-x86_64-unknown-linux-gnu.tar.gz" -o "$TMP_DIR/dx.tar.gz"
  curl -fsSL "https://github.com/DioxusLabs/dioxus/releases/download/v${DX_VERSION}/dx-x86_64-unknown-linux-gnu.sha256" -o "$TMP_DIR/dx.sha256"
  EXPECTED="$(awk '/\.tar\.gz$/ {print $1; exit}' "$TMP_DIR/dx.sha256")"
  ACTUAL="$(sha256sum "$TMP_DIR/dx.tar.gz" | awk '{print $1}')"
  if [ -z "$EXPECTED" ] || [ "$EXPECTED" != "$ACTUAL" ]; then
    echo "dx SHA-256 mismatch: expected $EXPECTED, got $ACTUAL" >&2
    exit 1
  fi
  tar -xzf "$TMP_DIR/dx.tar.gz" -C "$TMP_DIR"
  DX_BIN="$(find "$TMP_DIR" -type f -name dx | head -n 1)"
  install -m 755 "$DX_BIN" "$BIN_DIR/dx"
fi

rm -rf target/dx/zerius-app/release/web/public
cd crates/zerius-app
dx build --web --release
