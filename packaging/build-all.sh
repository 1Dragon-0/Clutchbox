#!/usr/bin/env bash
set -euo pipefail

here=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)

bash "$here/build-deb.sh"
bash "$here/build-rpm.sh"
bash "$here/build-appimage.sh"
bash "$here/build-tarball.sh"
