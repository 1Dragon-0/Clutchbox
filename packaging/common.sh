#!/usr/bin/env bash
set -euo pipefail

root_dir() {
  cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd
}

project_version() {
  sed -n 's/^version = "\([^"]*\)"/\1/p' "$1/rust/Cargo.toml" | head -n1
}

build_release() {
  cargo build --release --manifest-path "$1/rust/Cargo.toml" \
    -p clutchbox-cli -p clutchbox-daemon -p clutchbox-ui
}

stage_tree() {
  local root=$1
  local stage=$2
  local bin="$root/rust/target/release"

  install -Dm755 "$bin/clutchbox" "$stage/usr/bin/clutchbox"
  install -Dm755 "$bin/clutchbox-daemon" "$stage/usr/bin/clutchbox-daemon"
  install -Dm755 "$bin/clutchbox-ui" "$stage/usr/bin/clutchbox-ui"

  install -Dm644 "$root/assets/clutchbox.desktop" \
    "$stage/usr/share/applications/clutchbox.desktop"

  install -Dm644 "$root/rust/crates/clutchbox-ui/icons/icon.png" \
    "$stage/usr/share/icons/hicolor/512x512/apps/clutchbox.png"
  install -Dm644 "$root/rust/crates/clutchbox-ui/icons/128x128.png" \
    "$stage/usr/share/icons/hicolor/128x128/apps/clutchbox.png"
  install -Dm644 "$root/rust/crates/clutchbox-ui/icons/32x32.png" \
    "$stage/usr/share/icons/hicolor/32x32/apps/clutchbox.png"

  install -Dm644 "$root/README.md" "$stage/usr/share/doc/clutchbox/README.md"
  install -Dm644 "$root/LICENSE" "$stage/usr/share/doc/clutchbox/LICENSE"
}

write_checksums() {
  local dir=$1
  (
    cd "$dir"
    find . -maxdepth 1 -type f ! -name SHA256SUMS -exec sha256sum {} + \
      | sed 's#  \./#  #' \
      | sort -k2 > SHA256SUMS
  )
}
