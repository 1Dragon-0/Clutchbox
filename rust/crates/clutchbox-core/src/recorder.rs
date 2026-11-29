use crate::config::Config;
use crate::games;
use crate::paths;
use anyhow::{bail, Context, Result};
use serde::{Deserialize, Serialize};
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::os::unix::fs::FileTypeExt;
use std::os::unix::net::UnixStream;
use std::os::unix::process::CommandExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread::sleep;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct RecorderState {
    pub buffer: bool,
    pub recording: bool,
    pub game: String,
    pub started: f64,
    pub pid: Option<u32>,
    pub last_clip: Option<String>,
    pub monitor: String,
    #[serde(default)]
    pub restore_token: Option<String>,
}
pub struct Recorder {
    pub config: Config,
}
impl Recorder {
    pub fn new(config: Config) -> Self {
        Self { config }
    }
    fn socket_path(&self) -> PathBuf {
        paths::gsr_socket()
    }
    fn gstreamer(&self) -> bool {
        self.config.capture.engine != "gsr"
    }
    fn read_state(&self) -> RecorderState {
        fs::read_to_string(paths::state_path())
            .ok()
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default()
    }
    fn write_state(&self, state: &RecorderState) {
        if let Some(parent) = paths::state_path().parent() {
            let _ = fs::create_dir_all(parent);
        }
        if let Ok(text) = serde_json::to_string_pretty(state) {
            let _ = fs::write(paths::state_path(), text + "\n");
        }
    }
    pub fn buffer_running(&self) -> bool {
        if self.gstreamer() {
            return crate::capture::running();
        }
        let socket = self.socket_path();
        let is_socket = fs::metadata(&socket)
            .map(|meta| meta.file_type().is_socket())
            .unwrap_or(false);
        is_socket && UnixStream::connect(&socket).is_ok()
    }
    pub fn desired_buffer(&self) -> bool {
        self.read_state().buffer
    }
    pub fn ensure_buffer(&self) -> Result<bool> {
        if self.buffer_running() {
            return Ok(false);
        }
        if !self.desired_buffer() {
            return Ok(false);
        }
        if !self.gstreamer() {
            let _ = fs::remove_file(self.socket_path());
        }
        self.start_buffer()?;
        Ok(true)
    }
    pub fn recording_active(&self) -> bool {
        if self.gstreamer() {
            return crate::capture::recording();
        }
        self.buffer_running() && self.read_state().recording
    }
    pub fn current_game(&self) -> String {
        self.read_state().game
    }
    pub fn set_current_game(&self, game: &str) {
        let mut state = self.read_state();
        if state.game != game {
            state.game = game.to_string();
            self.write_state(&state);
        }
    }
    pub fn pidof_gpu(&self) -> bool {
        Command::new("pidof")
            .arg("gpu-screen-recorder")
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .map(|status| status.success())
            .unwrap_or(false)
    }
    fn which(name: &str) -> Option<PathBuf> {
        std::env::var_os("PATH").and_then(|paths| {
            std::env::split_paths(&paths)
                .map(|dir| dir.join(name))
                .find(|path| path.is_file())
        })
    }
    fn gsr_cli(&self, args: &[String]) -> Result<String> {
        let output = Command::new("gsr-cli")
            .arg("-ipc")
            .arg(self.socket_path())
            .args(args)
            .output()
            .context("ejecutando gsr-cli (¿está instalado gpu-screen-recorder?)")?;
        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
            let stdout = String::from_utf8_lossy(&output.stdout).trim().to_string();
            bail!("{}", if stderr.is_empty() { stdout } else { stderr });
        }
        Ok(String::from_utf8_lossy(&output.stdout).to_string())
    }
    pub fn focused_monitor(&self) -> String {
        if !self.config.capture.monitor.is_empty() && self.config.capture.monitor != "auto" {
            return self.config.capture.monitor.clone();
        }
        if let Ok(output) = Command::new("hyprctl").args(["-j", "monitors"]).output() {
            if let Ok(monitors) = serde_json::from_slice::<serde_json::Value>(&output.stdout) {
                if let Some(list) = monitors.as_array() {
                    if let Some(monitor) = list
                        .iter()
                        .find(|m| m.get("focused").and_then(|v| v.as_bool()) == Some(true))
                        .or_else(|| list.first())
                    {
                        if let Some(name) = monitor.get("name").and_then(|v| v.as_str()) {
                            return name.to_string();
                        }
                    }
                }
            }
        }
        "screen".into()
    }
    fn build_command(&self) -> Result<Vec<String>> {
        let engine =
            Self::which("gpu-screen-recorder").context("gpu-screen-recorder no está instalado")?;
        let capture = &self.config.capture;
        let root = self.config.library_dir();
        let replays = root.join("Clips");
        let recordings = root.join("Grabaciones");
        fs::create_dir_all(&replays)?;
        fs::create_dir_all(&recordings)?;
        let mut cmd: Vec<String> = vec![
            engine.to_string_lossy().into(),
            "-w".into(),
            self.focused_monitor(),
            "-c".into(),
            "mp4".into(),
            "-f".into(),
            capture.fps.to_string(),
            "-k".into(),
            capture.codec.clone(),
            "-ac".into(),
            "aac".into(),
            "-cursor".into(),
            if capture.cursor { "yes" } else { "no" }.into(),
            "-v".into(),
            "no".into(),
            "-r".into(),
            capture.buffer_seconds.to_string(),
            "-replay-storage".into(),
            capture.buffer_storage.clone(),
            "-restart-replay-on-save".into(),
            if capture.restart_replay_on_save {
                "yes"
            } else {
                "no"
            }
            .into(),
            "-o".into(),
            replays.to_string_lossy().into(),
            "-ro".into(),
            recordings.to_string_lossy().into(),
            "-ipc".into(),
            self.socket_path().to_string_lossy().into(),
        ];
        if !capture.resolution.is_empty() && capture.resolution != "source" {
            cmd.push("-s".into());
            cmd.push(capture.resolution.clone());
        }
        if capture.bitrate_mode == "qp" {
            cmd.push("-bm".into());
            cmd.push("qp".into());
            cmd.push("-q".into());
            cmd.push(capture.quality.clone());
        } else {
            cmd.push("-bm".into());
            cmd.push(capture.bitrate_mode.clone());
            cmd.push("-q".into());
            cmd.push(capture.bitrate_kbps.to_string());
        }
        if capture.audio == "desktop" || capture.audio == "both" {
            cmd.push("-a".into());
            cmd.push("default_output".into());
        }
        if capture.audio == "mic" || capture.audio == "both" {
            cmd.push("-a".into());
            cmd.push("default_input".into());
        }
        if capture.low_power {
            cmd.push("-low-power".into());
            cmd.push("yes".into());
            cmd.push("-fm".into());
            cmd.push("content".into());
        }
        Ok(cmd)
    }
    fn log_tail(&self, lines: usize) -> String {
        fs::read_to_string(paths::log_path())
            .map(|text| {
                let all: Vec<&str> = text.lines().collect();
                let start = all.len().saturating_sub(lines);
                all[start..].join("\n")
            })
            .unwrap_or_default()
    }
    pub fn start_buffer(&self) -> Result<()> {
        if self.buffer_running() {
            return Ok(());
        }
        if self.gstreamer() {
            let mut before = self.read_state();
            let wanted = self.config.capture.monitor.trim();
            if !wanted.is_empty()
                && !wanted.eq_ignore_ascii_case("auto")
                && !before.monitor.is_empty()
                && !before.monitor.eq_ignore_ascii_case(wanted)
            {
                before.restore_token = None;
                self.write_state(&before);
            }
            let token = before.restore_token.clone();
            let token = crate::capture::start(&self.config, token)?;
            let mut state = self.read_state();
            state.buffer = true;
            state.pid = None;
            state.monitor =
                crate::capture::active_monitor().unwrap_or_else(|| self.focused_monitor());
            state.restore_token = token.or(state.restore_token);
            self.write_state(&state);
            return Ok(());
        }
        if self.pidof_gpu() {
            bail!(
                "Ya hay otra instancia de gpu-screen-recorder activa \
                 (¿Caelestia grabando?). Detén esa grabación antes de activar el buffer."
            );
        }
        let _ = fs::remove_file(self.socket_path());
        let cmd = self.build_command()?;
        if let Some(parent) = paths::log_path().parent() {
            fs::create_dir_all(parent)?;
        }
        let mut log = OpenOptions::new()
            .create(true)
            .append(true)
            .open(paths::log_path())
            .context("abriendo el log del motor")?;
        let timestamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let _ = writeln!(log, "\n=== {timestamp} ===");
        let _ = writeln!(log, "{}", cmd.join(" "));
        let mut command = Command::new(&cmd[0]);
        command.args(&cmd[1..]);
        command
            .stdin(Stdio::null())
            .stdout(Stdio::from(log.try_clone()?))
            .stderr(Stdio::from(log));
        command.process_group(0);
        let mut child = command.spawn().context("lanzando gpu-screen-recorder")?;
        let deadline = Instant::now() + Duration::from_secs(6);
        while Instant::now() < deadline {
            if let Some(status) = child.try_wait()? {
                let tail = self.log_tail(12);
                bail!(
                    "gpu-screen-recorder terminó al arrancar ({status}).\n{}",
                    if tail.is_empty() {
                        "Revisa el log."
                    } else {
                        &tail
                    }
                );
            }
            if self.buffer_running() {
                let _ = self.gsr_cli(&["status".into()]);
                let monitor = self.focused_monitor();
                self.write_state(&RecorderState {
                    buffer: true,
                    pid: Some(child.id()),
                    monitor,
                    ..Default::default()
                });
                std::thread::spawn(move || {
                    let _ = child.wait();
                });
                return Ok(());
            }
            sleep(Duration::from_millis(150));
        }
        let _ = child.kill();
        let tail = self.log_tail(12);
        bail!(
            "El buffer no abrió el socket IPC a tiempo.\n{}",
            if tail.is_empty() {
                "Revisa el log."
            } else {
                &tail
            }
        )
    }
    pub fn stop_buffer(&self) -> Result<()> {
        if self.recording_active() {
            let _ = self.stop_recording();
        }
        if self.gstreamer() {
            let token = self.read_state().restore_token;
            self.write_state(&RecorderState {
                restore_token: token,
                ..Default::default()
            });
            crate::capture::stop();
            return Ok(());
        }
        self.write_state(&RecorderState::default());
        if !self.buffer_running() {
            let _ = fs::remove_file(self.socket_path());
            return Ok(());
        }
        let _ = self.gsr_cli(&["stop".into()]);
        let deadline = Instant::now() + Duration::from_secs(10);
        while Instant::now() < deadline && self.pidof_gpu() {
            sleep(Duration::from_millis(200));
        }
        if self.pidof_gpu() {
            if let Some(pid) = self.read_state().pid {
                unsafe {
                    libc::kill(pid as i32, libc::SIGINT);
                }
            }
            sleep(Duration::from_millis(1500));
        }
        let _ = fs::remove_file(self.socket_path());
        self.write_state(&RecorderState::default());
        Ok(())
    }
    pub fn restart_buffer(&self) -> Result<()> {
        let was_running = self.buffer_running();
        self.stop_buffer()?;
        if was_running {
            self.start_buffer()?;
        }
        Ok(())
    }
    fn parse_path(output: &str) -> Option<PathBuf> {
        output
            .lines()
            .rev()
            .map(str::trim)
            .filter(|line| !line.is_empty())
            .map(PathBuf::from)
            .find(|path| path.exists())
    }
    pub fn save_clip(&self, seconds: Option<u32>) -> Result<PathBuf> {
        if !self.buffer_running() {
            bail!("El buffer de repetición no está activo.");
        }
        if self.gstreamer() {
            let path = crate::capture::save_clip(&self.config, seconds)?;
            let mut state = self.read_state();
            state.last_clip = Some(path.to_string_lossy().into());
            self.write_state(&state);
            return Ok(path);
        }
        let mut args = vec!["save-replay".to_string()];
        if let Some(seconds) = seconds {
            args.push(seconds.to_string());
        }
        let output = self.gsr_cli(&args)?;
        let path = Self::parse_path(&output)
            .context("el clip se guardó, pero gsr-cli no devolvió una ruta válida")?;
        let mut state = self.read_state();
        state.last_clip = Some(path.to_string_lossy().into());
        self.write_state(&state);
        Ok(path)
    }
    pub fn start_recording(&self) -> Result<String> {
        if !self.buffer_running() {
            self.start_buffer()?;
            for _ in 0..30 {
                if self.buffer_running() {
                    break;
                }
                sleep(Duration::from_millis(100));
            }
        }
        if self.recording_active() {
            return Ok(self.read_state().game);
        }
        if self.gstreamer() {
            crate::capture::start_recording(&self.config)?;
        } else {
            self.gsr_cli(&["start-replay-recording".into()])?;
        }
        let game = games::detect_game(&self.config)
            .map(|game| game.name)
            .unwrap_or_default();
        let started = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs_f64())
            .unwrap_or(0.0);
        let mut state = self.read_state();
        state.recording = true;
        state.game = game.clone();
        state.started = started;
        if state.monitor.is_empty() {
            state.monitor = self.focused_monitor();
        }
        self.write_state(&state);
        Ok(game)
    }
    pub fn stop_recording(&self) -> Result<Option<PathBuf>> {
        if self.gstreamer() {
            let path = crate::capture::stop_recording()?;
            let mut state = self.read_state();
            state.recording = false;
            state.game.clear();
            state.started = 0.0;
            if let Some(path) = &path {
                state.last_clip = Some(path.to_string_lossy().into());
            }
            self.write_state(&state);
            return Ok(path);
        }
        if !self.buffer_running() {
            let mut state = self.read_state();
            state.recording = false;
            state.game.clear();
            state.started = 0.0;
            self.write_state(&state);
            return Ok(None);
        }
        let output = self.gsr_cli(&["stop-replay-recording".into()])?;
        let path = Self::parse_path(&output);
        let mut state = self.read_state();
        state.recording = false;
        state.game.clear();
        state.started = 0.0;
        if let Some(path) = &path {
            state.last_clip = Some(path.to_string_lossy().into());
        }
        self.write_state(&state);
        Ok(path)
    }
    pub fn status_value(&self) -> serde_json::Value {
        let state = self.read_state();
        let config = crate::config::Config::load();
        let engine = if self.gstreamer() {
            crate::capture::encoder().unwrap_or_else(|| "gstreamer".into())
        } else {
            Self::which("gpu-screen-recorder")
                .map(|path| path.to_string_lossy().into_owned())
                .unwrap_or_else(|| "gpu-screen-recorder (no instalado)".into())
        };
        serde_json::json!(
            { "buffer" : self.buffer_running(), "recording" : self.recording_active(),
            "buffer_mode" : config.behavior.buffer_mode, "window_backend" : crate
            ::games::backend_label(& config), "game" : state.game, "started" : state
            .started, "socket" : if self.gstreamer() { serde_json::Value::Null } else {
            serde_json::json!(self.socket_path()) }, "clip_dir" : self.config
            .library_dir(), "engine" : engine, "engine_kind" : if self.gstreamer() {
            "gstreamer" } else { "gsr" }, "buffered_seconds" : if self.gstreamer() {
            crate ::capture::buffered_seconds() } else { 0.0 }, "monitor" : state
            .monitor, "active_monitor" : if self.gstreamer() { crate
            ::capture::active_monitor() } else { None }, "shared_monitors" : if self
            .gstreamer() { crate ::capture::shared_monitors() } else { Vec::new() }, }
        )
    }
    pub fn forget_token(&self) {
        let mut state = self.read_state();
        state.restore_token = None;
        self.write_state(&state);
    }
}
#[allow(dead_code)]
fn _assert_path_is_socket(path: &Path) -> bool {
    fs::metadata(path)
        .map(|meta| meta.file_type().is_socket())
        .unwrap_or(false)
}
