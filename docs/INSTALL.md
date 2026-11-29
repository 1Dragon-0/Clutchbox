# Installation

ClutchBox is a Linux desktop application. It needs a running PipeWire server, a
ScreenCast portal and the GStreamer plugins used by the capture engine.

## Supported systems

- **Wayland** with PipeWire and `xdg-desktop-portal` (recommended).
- **X11** works for capture through the portal, but game detection is more
  limited.
- Primary target: **Hyprland** on Arch / CachyOS. The window detector also
  supports wlroots compositors, KDE Plasma, Sway, GNOME and X11.

The UI is built with WebKitGTK 4.1, so Debian 12 and Ubuntu 24.04 or newer are
required for the prebuilt packages.

## Packages

Grab the latest `.deb`, `.rpm` or `.AppImage` from
[Releases](https://github.com/1Dragon-0/clutchbox/releases).

```sh
# Debian / Ubuntu
sudo apt install ./clutchbox_1.0.0_amd64.deb

# Fedora
sudo dnf install ./clutchbox-1.0.0-1.x86_64.rpm

# AppImage
chmod +x ClutchBox-1.0.0-x86_64.AppImage
./ClutchBox-1.0.0-x86_64.AppImage
```

## Build dependencies

### Arch / CachyOS

```sh
sudo pacman -S --needed base-devel rust gstreamer gst-plugins-base \
  gst-plugins-good gst-plugins-bad gst-plugins-ugly gst-plugin-pipewire \
  pipewire wireplumber ffmpeg webkit2gtk-4.1 gtk3 libayatana-appindicator \
  xdg-desktop-portal-hyprland
```

### Debian / Ubuntu 24.04+

```sh
sudo apt install build-essential libwebkit2gtk-4.1-dev libgtk-3-dev \
  libayatana-appindicator3-dev librsvg2-dev libgstreamer1.0-dev \
  libgstreamer-plugins-base1.0-dev gstreamer1.0-plugins-base \
  gstreamer1.0-plugins-good gstreamer1.0-plugins-bad \
  gstreamer1.0-plugins-ugly gstreamer1.0-pipewire pipewire ffmpeg \
  xdg-desktop-portal
```

### Fedora

```sh
sudo dnf install gcc gcc-c++ make rust cargo webkit2gtk4.1-devel gtk3-devel \
  libayatana-appindicator-gtk3-devel librsvg2-devel gstreamer1-devel \
  gstreamer1-plugins-base-devel gstreamer1-plugins-good \
  gstreamer1-plugins-bad-free pipewire-gstreamer ffmpeg-free \
  xdg-desktop-portal
```

## Build and install

```sh
git clone https://github.com/1Dragon-0/clutchbox.git
cd clutchbox/rust
cargo build --release
```

Install the three binaries in the same directory:

```sh
install -Dm755 target/release/clutchbox        ~/.local/bin/clutchbox
install -Dm755 target/release/clutchbox-daemon ~/.local/bin/clutchbox-daemon
install -Dm755 target/release/clutchbox-ui     ~/.local/bin/clutchbox-ui
install -Dm644 ../assets/clutchbox.desktop     ~/.local/share/applications/clutchbox.desktop
install -Dm644 crates/clutchbox-ui/icons/icon.png \
  ~/.local/share/icons/hicolor/512x512/apps/clutchbox.png
```

Make sure `~/.local/bin` is in `PATH`. The UI and the CLI look for the daemon
next to their own executable and then in `PATH`.

## First run

```sh
clutchbox
```

The portal asks which screen to share. Pick the monitor you use for games. The
choice is remembered by the portal; if you change monitors, use **Settings →
Choose screen again** (or `clutchbox reset-capture`).

Clips are written to `~/Vídeos/ClutchBox/Clips` (or `~/Videos/ClutchBox/Clips`
when the localized folder does not exist).

## Autostart

ClutchBox has no built-in autostart entry. Add it to your compositor or desktop
session:

```ini
# Hyprland
exec-once = clutchbox --background
```

`--background` starts the UI hidden in the tray.

## Hotkeys

The values in **Settings → Hotkeys** are reference text. On Hyprland, bind the
CLI commands yourself:

```ini
bind = SUPER ALT, F8,  exec, clutchbox clip
bind = SUPER ALT, F9,  exec, clutchbox record toggle
bind = SUPER ALT, F10, exec, clutchbox buffer toggle
```

## Troubleshooting

### The portal does not offer my monitor

Restart the portal and try again:

```sh
systemctl --user restart xdg-desktop-portal xdg-desktop-portal-hyprland
```

On Hyprland the portal may not expose a monitor id; with a single stream
ClutchBox falls back to the monitor selected in Settings.

### A clip has no game audio

Check that the monitor is not muted and that the capture stream is not muted or
at 0 %:

```sh
pactl list short sources
pactl list source-outputs
```

Start the daemon with `CLUTCHBOX_DEBUG_AV=1` to log the audio branches and the
watchdog decisions:

```sh
pkill -f clutchbox-daemon
CLUTCHBOX_DEBUG_AV=1 clutchbox-daemon
```

The log is `~/.cache/clutchbox/daemon.log`.

### The UI does not start

Run it from a terminal to see the error:

```sh
clutchbox-ui
```

Check that WebKitGTK 4.1 is installed (`pkg-config --modversion
webkit2gtk-4.1`).

### Hardware encoding falls back to x264

VAAPI needs a working `/dev/dri/renderD*` device and the GStreamer VAAPI
plugins. ClutchBox automatically falls back to x264 if VAAPI is unavailable.
