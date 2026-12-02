#!/usr/bin/env bash
set -euo pipefail

source "$(dirname "${BASH_SOURCE[0]}")/common.sh"

root=$(root_dir)
version=$(project_version "$root")
arch=${ARCH:-$(dpkg --print-architecture)}
out=${OUT:-$root/dist}

command -v dpkg-deb >/dev/null || {
  echo "dpkg-deb is required to build the .deb package" >&2
  exit 1
}

build_release "$root"

stage=$(mktemp -d)
trap 'rm -rf "$stage"' EXIT

stage_tree "$root" "$stage"

mkdir -p "$stage/DEBIAN"
cat > "$stage/DEBIAN/control" <<EOF
Package: clutchbox
Version: $version
Section: video
Priority: optional
Architecture: $arch
Maintainer: 1Dragon-0 <1Dragon-0@users.noreply.github.com>
Homepage: https://github.com/1Dragon-0/clutchbox
Depends: libwebkit2gtk-4.1-0, libgtk-3-0, libayatana-appindicator3-1, libgstreamer1.0-0, gstreamer1.0-plugins-base, gstreamer1.0-plugins-good, gstreamer1.0-plugins-bad, gstreamer1.0-plugins-ugly, gstreamer1.0-libav, gstreamer1.0-pipewire, pipewire, ffmpeg, xdg-utils, libnotify-bin, xdg-desktop-portal
Description: Replay buffer and game clips for Linux
 ClutchBox keeps the last 60 seconds of the screen and audio in a ring buffer
 and saves a clip when requested. It uses the PipeWire ScreenCast portal,
 GStreamer, VAAPI/x264 and AAC, and includes a Tauri UI, a tray icon and a CLI.
EOF

mkdir -p "$out"
dpkg-deb --build --root-owner-group "$stage" \
  "$out/clutchbox_${version}_${arch}.deb"
echo "$out/clutchbox_${version}_${arch}.deb"
