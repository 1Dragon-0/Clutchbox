use std::path::PathBuf;
pub const APP_ID: &str = "clutchbox";
pub fn home() -> PathBuf {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("/"))
}
fn xdg(var: &str, fallback: &str) -> PathBuf {
    std::env::var_os(var)
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .unwrap_or_else(|| home().join(fallback))
}
pub fn config_home() -> PathBuf {
    xdg("XDG_CONFIG_HOME", ".config")
}
pub fn state_home() -> PathBuf {
    xdg("XDG_STATE_HOME", ".local/state")
}
pub fn cache_home() -> PathBuf {
    xdg("XDG_CACHE_HOME", ".cache")
}
pub fn data_home() -> PathBuf {
    xdg("XDG_DATA_HOME", ".local/share")
}
pub fn config_dir() -> PathBuf {
    config_home().join(APP_ID)
}
pub fn state_dir() -> PathBuf {
    state_home().join(APP_ID)
}
pub fn cache_dir() -> PathBuf {
    cache_home().join(APP_ID)
}
pub fn data_dir() -> PathBuf {
    data_home().join(APP_ID)
}
pub fn runtime_dir() -> PathBuf {
    let base = std::env::var_os("XDG_RUNTIME_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            let uid = unsafe { libc::getuid() };
            PathBuf::from(format!("/tmp/clutchbox-{uid}"))
        });
    base.join(APP_ID)
}
pub fn config_path() -> PathBuf {
    config_dir().join("config.toml")
}
pub fn state_path() -> PathBuf {
    state_dir().join("recorder.json")
}
pub fn db_path() -> PathBuf {
    state_dir().join("library.db")
}
pub fn thumb_dir() -> PathBuf {
    cache_dir().join("thumbs")
}
pub fn preview_dir() -> PathBuf {
    cache_dir().join("previews")
}
pub fn log_path() -> PathBuf {
    cache_dir().join("gpu-screen-recorder.log")
}
pub fn daemon_log_path() -> PathBuf {
    cache_dir().join("daemon.log")
}
pub fn gsr_socket() -> PathBuf {
    runtime_dir().join("gsr.sock")
}
pub fn ipc_socket() -> PathBuf {
    runtime_dir().join("clutchbox.sock")
}
pub fn video_root() -> PathBuf {
    for name in ["Vídeos", "Videos"] {
        let candidate = home().join(name);
        if candidate.is_dir() {
            return candidate;
        }
    }
    home().join("Vídeos")
}
pub fn expand_path(value: &str) -> PathBuf {
    if value == "~" {
        return home();
    }
    if let Some(rest) = value.strip_prefix("~/") {
        return home().join(rest);
    }
    if let Some(rest) = value.strip_prefix("$HOME/") {
        return home().join(rest);
    }
    PathBuf::from(value)
}
pub fn ensure_dirs() -> std::io::Result<()> {
    for path in [
        config_dir(),
        state_dir(),
        cache_dir(),
        thumb_dir(),
        runtime_dir(),
    ] {
        std::fs::create_dir_all(path)?;
    }
    Ok(())
}
