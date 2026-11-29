use crate::config::Config;
use crate::window::{self, ActiveWindow};
use globset::{GlobBuilder, GlobSetBuilder};
use std::fs;
#[derive(Debug, Clone, serde::Serialize)]
pub struct Game {
    pub class: String,
    pub title: String,
    pub name: String,
    pub fullscreen: bool,
}
const GAME_EXES: &[&str] = &[
    "wine",
    "proton",
    "gamescope",
    "retroarch",
    "dolphin-emu",
    "rpcs3",
    "yuzu",
    "ryujinx",
    "pcsx2",
    "ppsspp",
    "dosbox",
    "love",
    "scummvm",
];
const LAUNCHER_EXES: &[&str] = &[
    "gamescope",
    "lutris",
    "heroic",
    "prismlauncher",
    "minecraft-launcher",
    "bottles",
    "legendary",
    "rare",
    "itch",
];
fn matches(value: &str, patterns: &[String]) -> bool {
    if value.is_empty() {
        return false;
    }
    let value = value.to_lowercase();
    let mut builder = GlobSetBuilder::new();
    for pattern in patterns {
        if let Ok(glob) = GlobBuilder::new(pattern).case_insensitive(true).build() {
            builder.add(glob);
        }
    }
    builder
        .build()
        .map(|set| set.is_match(&value))
        .unwrap_or(false)
}
fn pretty_name(class: &str, title: &str) -> String {
    let mut title = title.trim().to_string();
    for suffix in [" - Steam", " - Lutris", " (Debug)", " — Steam"] {
        if let Some(stripped) = title.strip_suffix(suffix) {
            title = stripped.trim().to_string();
        }
    }
    if !title.is_empty() {
        return title.chars().take(80).collect();
    }
    let mut name = class.to_string();
    if let Some(rest) = name.strip_prefix("steam_app_") {
        name = format!("Juego de Steam {rest}");
    }
    let name = name.replace(['_', '.'], " ");
    let name = name.trim();
    if name.is_empty() {
        "Juego".into()
    } else {
        name.chars().take(80).collect()
    }
}
pub fn backend_label(cfg: &Config) -> String {
    window::backend_label(&cfg.behavior.window_backend)
}
pub fn active_window(cfg: &Config) -> Option<ActiveWindow> {
    window::active_window(&cfg.behavior.window_backend)
}
pub fn detect_game(cfg: &Config) -> Option<Game> {
    let window = active_window(cfg)?;
    classify(cfg, window)
}
fn classify(cfg: &Config, window: ActiveWindow) -> Option<Game> {
    let class = window.class.trim();
    let title = window.title.trim();
    if class.is_empty() && title.is_empty() {
        return None;
    }
    let excluded = matches(class, &cfg.behavior.exclude_classes)
        || matches(title, &cfg.behavior.exclude_classes);
    if excluded {
        return None;
    }
    let included = matches(class, &cfg.behavior.include_classes)
        || (class.is_empty() && matches(title, &cfg.behavior.include_classes));
    let process_game = window.pid.map(process_is_game).unwrap_or(false);
    let fullscreen = window.fullscreen == Some(true);
    if !(included || process_game || fullscreen) {
        return None;
    }
    Some(Game {
        name: pretty_name(class, title),
        class: class.to_string(),
        title: title.to_string(),
        fullscreen,
    })
}
fn process_is_game(pid: u32) -> bool {
    if let Some(name) = process_name(pid) {
        if name.contains("steamwebhelper") || name == "steam" {
            return false;
        }
    }
    if let Ok(environ) = fs::read(format!("/proc/{pid}/environ")) {
        let environ = String::from_utf8_lossy(&environ);
        for entry in environ.split('\0') {
            for (key, needs_value) in [
                ("SteamGameId=", true),
                ("SteamAppId=", true),
                ("GAMEID=", true),
                ("LUTRIS_GAME_UUID=", true),
                ("INST_MC_DIR=", false),
            ] {
                if let Some(value) = entry.strip_prefix(key) {
                    if !needs_value || (!value.is_empty() && value != "0") {
                        return true;
                    }
                }
            }
        }
    }
    let mut current = Some(pid);
    for depth in 0..5 {
        let Some(pid) = current else {
            break;
        };
        let exe = process_name(pid);
        if let Some(exe) = exe {
            if depth == 0 {
                if exe.ends_with(".exe") || GAME_EXES.iter().any(|game| exe.starts_with(game)) {
                    return true;
                }
            } else if LAUNCHER_EXES.iter().any(|launcher| exe.contains(launcher)) {
                return true;
            }
        }
        current = parent_pid(pid);
    }
    false
}
fn process_name(pid: u32) -> Option<String> {
    let exe = fs::read_link(format!("/proc/{pid}/exe"))
        .ok()
        .and_then(|path| {
            path.file_name()
                .map(|name| name.to_string_lossy().to_lowercase())
        });
    exe.or_else(|| {
        fs::read_to_string(format!("/proc/{pid}/comm"))
            .ok()
            .map(|name| name.trim().to_lowercase())
    })
}
fn parent_pid(pid: u32) -> Option<u32> {
    let stat = fs::read_to_string(format!("/proc/{pid}/stat")).ok()?;
    let rest = stat.rsplit_once(')')?.1;
    rest.split_whitespace().nth(1)?.parse().ok()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn parent_of_current_process() {
        let parent = parent_pid(std::process::id());
        assert!(parent.is_some());
    }
    #[test]
    fn glob_matching() {
        assert!(matches("steam_app_123", &["steam_app_*".into()]));
        assert!(!matches("firefox", &["steam_app_*".into()]));
    }
}
