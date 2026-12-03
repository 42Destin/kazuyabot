#!/usr/bin/env bash
set -e
cd "$(dirname "$0")"
if ! command -v cargo >/dev/null; then
  echo "== Installation de Rust"
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
  source "$HOME/.cargo/env"
fi
if ! command -v cargo-skyline >/dev/null; then
  echo "== Installation de cargo-skyline"
  cargo install cargo-skyline
fi
echo "== Compilation"
cargo skyline build --release
NRO=target/aarch64-skyline-switch/release/libkazuyabot.nro
ls -l "$NRO"
SD="${1:-}"
if [ -n "$SD" ]; then
  DEST="$SD/atmosphere/contents/01006A800016E000/romfs/skyline/plugins"
  mkdir -p "$DEST"
  cp "$NRO" "$DEST/"
  echo "== Copié dans $DEST"
fi
