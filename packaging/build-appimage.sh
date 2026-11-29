#!/usr/bin/env bash
set -euo pipefail

source "$(dirname "${BASH_SOURCE[0]}")/common.sh"

root=$(root_dir)
version=$(project_version "$root")
out=${OUT:-$root/dist}

build_release "$root"

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

appdir="$work/ClutchBox.AppDir"
stage_tree "$root" "$appdir"

install -Dm644 "$root/assets/clutchbox.desktop" "$appdir/clutchbox.desktop"
sed -i -e 's|^Exec=.*|Exec=AppRun|' -e 's|^TryExec=.*|TryExec=AppRun|' \
  "$appdir/clutchbox.desktop"
install -Dm644 "$root/rust/crates/clutchbox-ui/icons/icon.png" "$appdir/clutchbox.png"
cp "$appdir/clutchbox.png" "$appdir/.DirIcon"

cat > "$appdir/AppRun" <<'EOF'
#!/bin/sh
HERE=$(dirname "$(readlink -f "$0")")
export PATH="$HERE/usr/bin:$PATH"
exec "$HERE/usr/bin/clutchbox-ui" "$@"
EOF
chmod +x "$appdir/AppRun"

tool=${APPIMAGETOOL:-}
if [ -z "$tool" ]; then
  if command -v appimagetool >/dev/null; then
    tool=$(command -v appimagetool)
  else
    tool="$work/appimagetool"
    curl -fsSL --retry 3 \
      https://github.com/AppImage/appimagetool/releases/download/continuous/appimagetool-x86_64.AppImage \
      -o "$tool"
    chmod +x "$tool"
  fi
fi

mkdir -p "$out"
APPIMAGE_EXTRACT_AND_RUN=1 ARCH=x86_64 "$tool" "$appdir" \
  "$out/ClutchBox-${version}-x86_64.AppImage"

echo "$out/ClutchBox-${version}-x86_64.AppImage"
