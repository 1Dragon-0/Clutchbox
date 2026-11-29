# Packaging and releases

The `packaging/` directory builds the three release artifacts:

| Script | Output |
|---|---|
| `packaging/build-deb.sh` | `dist/clutchbox_<version>_<arch>.deb` |
| `packaging/build-rpm.sh` | `dist/clutchbox-<version>-1.<arch>.rpm` |
| `packaging/build-appimage.sh` | `dist/ClutchBox-<version>-x86_64.AppImage` |
| `packaging/build-all.sh` | All of the above |

Every package contains:

- `/usr/bin/clutchbox`, `/usr/bin/clutchbox-daemon`, `/usr/bin/clutchbox-ui`
- `/usr/share/applications/clutchbox.desktop`
- the 32, 128 and 512 px icons under `/usr/share/icons/hicolor/`
- `README.md` and `LICENSE` under `/usr/share/doc/clutchbox/`

The version is read from `rust/Cargo.toml`, so bump it there and tag the commit
with the same version (`v1.0.0`).

## Local build

```sh
bash packaging/build-deb.sh
```

Requirements:

- Rust and the Tauri/WebKitGTK build dependencies (see `docs/INSTALL.md`).
- `dpkg-deb` for the `.deb`.
- `rpmbuild` for the `.rpm`.
- `curl` and FUSE (or `APPIMAGE_EXTRACT_AND_RUN=1`) for the AppImage.

Set `OUT` to change the output directory and `ARCH` to override the
architecture:

```sh
OUT=/tmp/clutchbox-packages ARCH=amd64 bash packaging/build-deb.sh
```

Set `APPIMAGETOOL` to use an existing `appimagetool` binary instead of
downloading the continuous release.

## Package dependencies

The `.deb` declares the Debian/Ubuntu runtime packages. The `.rpm` declares the
Fedora names. Fedora users need RPM Fusion enabled for `gstreamer1-libav` (AAC)
and, when VAAPI is not available, for `gstreamer1-plugins-ugly` (x264).

The AppImage does not bundle WebKitGTK, GStreamer or PipeWire: those are system
libraries with tight integration to the desktop, so the AppImage requires them
to be installed.

## GitHub Actions

- `.github/workflows/ci.yml` runs on every push to `main` and on pull requests:
  formatting, Clippy, tests and a release build.
- `.github/workflows/release.yml` runs on tags matching `v*`, builds the three
  packages and attaches them to a GitHub Release.

Create a release with:

```sh
git tag v1.0.0
git push origin v1.0.0
```

The release workflow uses the tag name for the release and the version from
`rust/Cargo.toml` for the artifacts. Keep them in sync.

## Reproducibility

The packages are built on `ubuntu-24.04`, so their binaries link against glibc
2.39 and WebKitGTK 4.1. They run on Ubuntu 24.04+, Debian 13+ and current
Fedora. For older distributions, build from source on the target system.
