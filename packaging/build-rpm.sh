#!/usr/bin/env bash
set -euo pipefail

source "$(dirname "${BASH_SOURCE[0]}")/common.sh"

root=$(root_dir)
version=$(project_version "$root")
arch=${ARCH:-x86_64}
out=${OUT:-$root/dist}

command -v rpmbuild >/dev/null || {
  echo "rpmbuild is required to build the .rpm package" >&2
  exit 1
}

build_release "$root"

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

top="$work/rpmbuild"
mkdir -p "$top/BUILD" "$top/RPMS" "$top/SOURCES" "$top/SPECS" "$top/SRPMS"

stage="$work/stage"
stage_tree "$root" "$stage"
tar czf "$top/SOURCES/clutchbox-$version.tar.gz" -C "$stage" .

cat > "$top/SPECS/clutchbox.spec" <<EOF
%define _build_id_links none
Name:           clutchbox
Version:        $version
Release:        1%{?dist}
Summary:        Replay buffer and game clips for Linux
License:        GPL-3.0-or-later
URL:            https://github.com/1Dragon-0/clutchbox
Source0:        clutchbox-%{version}.tar.gz
BuildArch:      $arch
AutoReqProv:    no
Requires:       webkit2gtk4.1
Requires:       gtk3
Requires:       libayatana-appindicator-gtk3
Requires:       gstreamer1
Requires:       gstreamer1-plugins-base
Requires:       gstreamer1-plugins-good
Requires:       gstreamer1-plugins-bad-free
Requires:       gstreamer1-libav
Requires:       gstreamer1-plugins-ugly
Requires:       pipewire-gstreamer
Requires:       pipewire
Requires:       ffmpeg-free
Requires:       xdg-utils
Requires:       xdg-desktop-portal
Requires:       libnotify

%description
ClutchBox keeps the last 60 seconds of the screen and audio in a ring buffer
and saves a clip when requested. It uses the PipeWire ScreenCast portal,
GStreamer, VAAPI/x264 and AAC, and includes a Tauri UI, a tray icon and a CLI.

%prep

%install
rm -rf %{buildroot}
mkdir -p %{buildroot}
tar xf %{SOURCE0} -C %{buildroot}

%files
%{_bindir}/clutchbox
%{_bindir}/clutchbox-daemon
%{_bindir}/clutchbox-ui
%{_datadir}/applications/clutchbox.desktop
%{_datadir}/icons/hicolor/512x512/apps/clutchbox.png
%{_datadir}/icons/hicolor/128x128/apps/clutchbox.png
%{_datadir}/icons/hicolor/32x32/apps/clutchbox.png
%{_docdir}/clutchbox/README.md
%{_docdir}/clutchbox/LICENSE

%changelog
* Sat Nov 29 2026 1Dragon-0 <1Dragon-0@users.noreply.github.com> - $version-1
- Initial release
EOF

rpmbuild --define "_topdir $top" -bb "$top/SPECS/clutchbox.spec"

mkdir -p "$out"
rpm_file=$(find "$top/RPMS" -name '*.rpm' -type f | head -n1)
cp "$rpm_file" "$out/"
echo "$out/$(basename "$rpm_file")"
