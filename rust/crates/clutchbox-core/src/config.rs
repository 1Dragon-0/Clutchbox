use crate::paths;
use anyhow::{bail, Context, Result};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub capture: Capture,
    pub library: LibraryConfig,
    pub behavior: Behavior,
    pub share: Share,
    pub ui: Ui,
    pub hotkeys: Hotkeys,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Capture {
    pub monitor: String,
    pub fps: u32,
    pub resolution: String,
    pub codec: String,
    pub bitrate_mode: String,
    pub bitrate_kbps: u32,
    pub quality: String,
    pub audio: String,
    pub audio_inputs: Vec<AudioInput>,
    pub buffer_seconds: u32,
    pub buffer_storage: String,
    pub restart_replay_on_save: bool,
    pub cursor: bool,
    pub low_power: bool,
    pub engine: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AudioInput {
    pub id: String,
    pub label: String,
    pub kind: String,
    pub enabled: bool,
    pub gain_db: f64,
}
impl Default for AudioInput {
    fn default() -> Self {
        Self {
            id: String::new(),
            label: String::new(),
            kind: String::new(),
            enabled: true,
            gain_db: 0.0,
        }
    }
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct LibraryConfig {
    pub dir: String,
    pub max_size_gb: u32,
    pub keep_days: u32,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Behavior {
    pub buffer_mode: String,
    pub window_backend: String,
    pub auto_buffer: bool,
    pub auto_games: bool,
    pub stop_when_game_exits: bool,
    pub game_grace_seconds: u32,
    pub notify: bool,
    pub start_minimized: bool,
    pub close_to_tray: bool,
    pub include_classes: Vec<String>,
    pub exclude_classes: Vec<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Share {
    pub service: String,
    pub expiry_hours: u32,
    pub copy: bool,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Ui {
    pub community_url: String,
    pub language: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Hotkeys {
    pub clip: String,
    pub record: String,
    pub buffer: String,
}
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct ConfigPatch {
    pub monitor: Option<String>,
    pub fps: Option<u32>,
    pub resolution: Option<String>,
    pub bitrate_kbps: Option<u32>,
    pub audio: Option<String>,
    pub audio_inputs: Option<Vec<AudioInput>>,
    pub buffer_seconds: Option<u32>,
    pub buffer_storage: Option<String>,
    pub cursor: Option<bool>,
    pub buffer_mode: Option<String>,
    pub window_backend: Option<String>,
    pub language: Option<String>,
    pub hotkeys: Option<Hotkeys>,
    pub library_max_gb: Option<u32>,
    pub library_keep_days: Option<u32>,
}
impl ConfigPatch {
    pub fn touches_capture(&self) -> bool {
        self.monitor.is_some()
            || self.fps.is_some()
            || self.resolution.is_some()
            || self.bitrate_kbps.is_some()
            || self.audio.is_some()
            || self.audio_inputs.is_some()
            || self.buffer_seconds.is_some()
            || self.buffer_storage.is_some()
            || self.cursor.is_some()
    }
}
pub fn capture_signature(config: &Config) -> String {
    let capture = &config.capture;
    let audio_inputs = capture
        .audio_inputs
        .iter()
        .map(|input| format!("{}:{}", input.id, i32::from(input.enabled)))
        .collect::<Vec<_>>()
        .join(",");
    format!(
        "{}|{}|{}|{}|{}|{}|{}|{}|{}|{}",
        capture.monitor,
        capture.fps,
        capture.resolution,
        capture.bitrate_kbps,
        capture.audio,
        audio_inputs,
        capture.buffer_seconds,
        capture.buffer_storage,
        capture.cursor,
        capture.engine
    )
}
pub fn audio_gain_signature(config: &Config) -> String {
    config
        .capture
        .audio_inputs
        .iter()
        .map(|input| {
            format!(
                "{}:{:.1}:{}",
                input.id,
                input.gain_db,
                i32::from(input.enabled)
            )
        })
        .collect::<Vec<_>>()
        .join(",")
}
impl Default for Capture {
    fn default() -> Self {
        Self {
            monitor: "auto".into(),
            fps: 60,
            resolution: "1920x1080".into(),
            codec: "h264".into(),
            bitrate_mode: "cbr".into(),
            bitrate_kbps: 25_000,
            quality: "very_high".into(),
            audio: "both".into(),
            audio_inputs: Vec::new(),
            buffer_seconds: 60,
            buffer_storage: "ram".into(),
            restart_replay_on_save: false,
            cursor: true,
            low_power: true,
            engine: "gstreamer".into(),
        }
    }
}
impl Default for LibraryConfig {
    fn default() -> Self {
        Self {
            dir: paths::video_root()
                .join("ClutchBox")
                .to_string_lossy()
                .into(),
            max_size_gb: 0,
            keep_days: 0,
        }
    }
}
impl Default for Behavior {
    fn default() -> Self {
        Self {
            buffer_mode: "always".into(),
            window_backend: "auto".into(),
            auto_buffer: true,
            auto_games: true,
            stop_when_game_exits: false,
            game_grace_seconds: 45,
            notify: true,
            start_minimized: true,
            close_to_tray: true,
            include_classes: vec![
                "steam_app_*".into(),
                "gamescope".into(),
                "wine*".into(),
                "proton*".into(),
                "lutris".into(),
                "heroic".into(),
                "minecraft*".into(),
                "prismlauncher".into(),
                "retroarch".into(),
                "dolphin-emu".into(),
                "rpcs3".into(),
                "yuzu".into(),
                "ryujinx".into(),
                "pcsx2*".into(),
                "ppsspp*".into(),
                "dosbox*".into(),
                "love*".into(),
            ],
            exclude_classes: vec![
                "firefox".into(),
                "zen".into(),
                "zen-browser".into(),
                "chromium".into(),
                "google-chrome".into(),
                "brave-browser".into(),
                "vivaldi*".into(),
                "mpv".into(),
                "vlc".into(),
                "celluloid".into(),
                "haruna".into(),
                "foot".into(),
                "kitty".into(),
                "alacritty".into(),
                "wezterm".into(),
                "org.wezfurlong.wezterm".into(),
                "code".into(),
                "codium".into(),
                "zed".into(),
                "thunar".into(),
                "org.gnome.nautilus".into(),
                "dolphin".into(),
                "ark".into(),
                "discord".into(),
                "equibop".into(),
                "vesktop".into(),
                "telegram*".into(),
                "org.telegram.desktop".into(),
                "spotify".into(),
                "clutchbox".into(),
                "caelestia".into(),
                "qs".into(),
                "com.obsproject.studio".into(),
                "obs".into(),
                "gpu-screen-recorder".into(),
                "canon-printer".into(),
                "steam".into(),
                "steamwebhelper".into(),
                "lutris".into(),
                "heroic".into(),
                "prismlauncher".into(),
                "org.prismlauncher.prismlauncher".into(),
            ],
        }
    }
}
impl Default for Share {
    fn default() -> Self {
        Self {
            service: "catbox".into(),
            expiry_hours: 72,
            copy: true,
        }
    }
}
impl Default for Ui {
    fn default() -> Self {
        Self {
            community_url: "https://medal.tv/".into(),
            language: "es".into(),
        }
    }
}
impl Default for Hotkeys {
    fn default() -> Self {
        Self {
            clip: "SUPER + ALT + F8".into(),
            record: "SUPER + ALT + F9".into(),
            buffer: "SUPER + ALT + F10".into(),
        }
    }
}
impl Config {
    pub fn load() -> Self {
        let path = paths::config_path();
        match fs::read_to_string(&path) {
            Ok(text) => toml::from_str(&text).unwrap_or_default(),
            Err(_) => Self::default(),
        }
    }
    pub fn save(&self) -> Result<()> {
        let path = paths::config_path();
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let text = toml::to_string_pretty(self).context("serializando la configuración")?;
        let tmp = path.with_extension("toml.tmp");
        fs::write(&tmp, text)?;
        fs::rename(&tmp, &path)?;
        Ok(())
    }
    pub fn library_dir(&self) -> PathBuf {
        paths::expand_path(&self.library.dir)
    }
    pub fn apply_patch(&mut self, patch: &ConfigPatch) -> Result<()> {
        if let Some(monitor) = &patch.monitor {
            let monitor = monitor.trim();
            if monitor.is_empty() {
                bail!("el monitor no puede estar vacío (usa «auto»)");
            }
            if monitor.chars().count() > 128 {
                bail!("nombre de monitor demasiado largo");
            }
            self.capture.monitor = monitor.to_string();
        }
        if let Some(fps) = patch.fps {
            if !(1..=240).contains(&fps) {
                bail!("los fps deben estar entre 1 y 240");
            }
            self.capture.fps = fps;
        }
        if let Some(resolution) = &patch.resolution {
            let resolution = resolution.trim().to_lowercase();
            if !matches!(resolution.as_str(), "" | "native" | "nativa" | "auto") {
                let Some((width, height)) = resolution.split_once('x') else {
                    bail!("resolución inválida: usa ANCHOxALTO o «nativa»");
                };
                let width: u32 = width.parse().context("ancho inválido")?;
                let height: u32 = height.parse().context("alto inválido")?;
                if !(16..=16384).contains(&width) || !(16..=16384).contains(&height) {
                    bail!("resolución fuera de rango (16..16384)");
                }
                self.capture.resolution = format!("{width}x{height}");
            } else {
                self.capture.resolution = "native".into();
            }
        }
        if let Some(bitrate) = patch.bitrate_kbps {
            if !(500..=100_000).contains(&bitrate) {
                bail!("el bitrate debe estar entre 500 y 100000 kbps");
            }
            self.capture.bitrate_kbps = bitrate;
        }
        if let Some(audio) = &patch.audio {
            if !matches!(
                audio.as_str(),
                "desktop" | "mic" | "both" | "none" | "custom"
            ) {
                bail!("audio inválido: desktop | mic | both | none | custom");
            }
            self.capture.audio = audio.clone();
        }
        if let Some(inputs) = &patch.audio_inputs {
            if inputs.len() > 32 {
                bail!("demasiados dispositivos de audio (máximo 32)");
            }
            let mut clean = Vec::new();
            let mut seen = std::collections::HashSet::new();
            for input in inputs {
                let id = input.id.trim();
                if id.is_empty() {
                    continue;
                }
                if !seen.insert(id.to_string()) {
                    bail!("dispositivo de audio duplicado: {id}");
                }
                if !input.gain_db.is_finite() || !(-60.0..=30.0).contains(&input.gain_db) {
                    bail!("la ganancia de {id} debe estar entre -60 y +30 dB");
                }
                let label = input.label.trim();
                if label.chars().count() > 80 {
                    bail!("el nombre de {id} es demasiado largo (máximo 80 caracteres)");
                }
                let kind = match input.kind.as_str() {
                    "monitor" | "mic" => input.kind.clone(),
                    _ => String::new(),
                };
                clean.push(AudioInput {
                    id: id.to_string(),
                    label: label.to_string(),
                    kind,
                    enabled: input.enabled,
                    gain_db: (input.gain_db * 10.0).round() / 10.0,
                });
            }
            self.capture.audio_inputs = clean;
        }
        if let Some(seconds) = patch.buffer_seconds {
            if !(5..=600).contains(&seconds) {
                bail!("el buffer debe durar entre 5 y 600 segundos");
            }
            self.capture.buffer_seconds = seconds;
        }
        if let Some(storage) = &patch.buffer_storage {
            if !matches!(storage.as_str(), "ram" | "disk") {
                bail!("almacenamiento inválido: ram | disk");
            }
            self.capture.buffer_storage = storage.clone();
        }
        if let Some(cursor) = patch.cursor {
            self.capture.cursor = cursor;
        }
        if let Some(mode) = &patch.buffer_mode {
            if !matches!(mode.as_str(), "always" | "auto" | "manual") {
                bail!("modo de buffer inválido: always | auto | manual");
            }
            self.behavior.buffer_mode = mode.clone();
        }
        if let Some(backend) = &patch.window_backend {
            if !matches!(
                backend.as_str(),
                "auto"
                    | "hyprland"
                    | "wayland"
                    | "kwin"
                    | "kdotool"
                    | "sway"
                    | "x11"
                    | "gnome"
                    | "none"
            ) {
                bail!("backend de ventanas inválido");
            }
            self.behavior.window_backend = backend.clone();
        }
        if let Some(language) = &patch.language {
            let language = language.trim().to_lowercase();
            if !matches!(language.as_str(), "es" | "en" | "ru") {
                bail!("idioma inválido: es | en | ru");
            }
            self.ui.language = language;
        }
        if let Some(max_gb) = patch.library_max_gb {
            if max_gb > 100_000 {
                bail!("el límite de la biblioteca es demasiado grande (máximo 100000 GB)");
            }
            self.library.max_size_gb = max_gb;
        }
        if let Some(days) = patch.library_keep_days {
            if days > 3_650 {
                bail!("los días de conservación deben estar entre 0 y 3650");
            }
            self.library.keep_days = days;
        }
        if let Some(hotkeys) = &patch.hotkeys {
            for (name, value) in [
                ("clip", &hotkeys.clip),
                ("record", &hotkeys.record),
                ("buffer", &hotkeys.buffer),
            ] {
                if value.chars().count() > 64 {
                    bail!("el atajo de {name} es demasiado largo");
                }
            }
            self.hotkeys = hotkeys.clone();
        }
        Ok(())
    }
}
