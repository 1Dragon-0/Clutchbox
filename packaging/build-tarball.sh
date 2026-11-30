#!/usr/bin/env bash
set -euo pipefail

source "$(dirname "${BASH_SOURCE[0]}")/common.sh"

root=$(root_dir)
version=$(project_version "$root")
arch=${ARCH:-$(uname -m)}
out=${OUT:-$root/dist}

build_release "$root"

work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT

stage="$work/stage"
stage_tree "$root" "$stage"
install -Dm755 "$root/install.sh" "$stage/usr/share/doc/clutchbox/install.sh"

mkdir -p "$out"
tar czf "$out/clutchbox-${version}-${arch}.tar.gz" -C "$stage" .
write_checksums "$out"

echo "$out/clutchbox-${version}-${arch}.tar.gz"
echo "$out/SHA256SUMS"
