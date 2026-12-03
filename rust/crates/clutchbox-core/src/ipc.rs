use crate::paths;
use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::fs::OpenOptions;
use std::io::{BufRead, BufReader, BufWriter, Write};
use std::os::unix::net::UnixStream;
use std::os::unix::process::CommandExt;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};
pub const MAX_MESSAGE: usize = 64 * 1024;
pub const IO_TIMEOUT: Duration = Duration::from_secs(300);
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "cmd", rename_all = "snake_case")]
pub enum Request {
    Ping,
    Status,
    Clip {
        seconds: Option<u32>,
        #[serde(default)]
        notify: Option<bool>,
    },
    Buffer {
        action: Action,
    },
    Record {
        action: Action,
    },
    List {
        limit: Option<usize>,
    },
    Scan,
    Monitors,
    Hotkeys,
    UpdateConfig {
        patch: Box<crate::config::ConfigPatch>,
    },
    ResetCapture,
    Open {
        page: Option<String>,
    },
    Trim {
        path: String,
        start: f64,
        end: f64,
        precise: bool,
    },
    Share {
        path: String,
        service: Option<String>,
        expiry_hours: Option<u32>,
    },
    Delete {
        path: String,
        #[serde(default)]
        trash: Option<bool>,
    },
    Favorite {
        path: String,
        favorite: bool,
    },
    Rename {
        path: String,
        name: String,
    },
    Quit,
}
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Action {
    On,
    Off,
    Toggle,
    Status,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Response {
    pub ok: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}
impl Response {
    pub fn ok(data: impl Into<serde_json::Value>) -> Self {
        Self {
            ok: true,
            data: Some(data.into()),
            error: None,
        }
    }
    pub fn empty() -> Self {
        Self {
            ok: true,
            data: None,
            error: None,
        }
    }
    pub fn err(message: impl Into<String>) -> Self {
        Self {
            ok: false,
            data: None,
            error: Some(message.into()),
        }
    }
}
pub fn send(request: &Request) -> Result<Response> {
    let socket = paths::ipc_socket();
    let mut stream = UnixStream::connect(&socket)
        .with_context(|| format!("conectando al daemon en {}", socket.display()))?;
    stream.set_read_timeout(Some(IO_TIMEOUT))?;
    stream.set_write_timeout(Some(Duration::from_secs(10)))?;
    {
        let mut writer = BufWriter::new(&mut stream);
        let text = serde_json::to_string(request)?;
        writeln!(writer, "{text}")?;
        writer.flush()?;
    }
    let mut reader = BufReader::new(&mut stream);
    let mut line = String::new();
    reader.read_line(&mut line)?;
    if line.is_empty() {
        anyhow::bail!("el daemon cerró la conexión sin responder");
    }
    if line.len() > MAX_MESSAGE {
        anyhow::bail!("respuesta del daemon demasiado grande");
    }
    Ok(serde_json::from_str(line.trim())?)
}
pub fn ping() -> bool {
    matches!(send(& Request::Ping), Ok(response) if response.ok)
}
fn daemon_candidates() -> Vec<PathBuf> {
    let mut candidates = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        if let Some(parent) = exe.parent() {
            candidates.push(parent.join("clutchbox-daemon"));
        }
        let is_cli = exe
            .file_name()
            .map(|name| name == "clutchbox")
            .unwrap_or(false);
        if is_cli {
            candidates.push(exe);
        }
    }
    if let Some(paths) = std::env::var_os("PATH") {
        for dir in std::env::split_paths(&paths) {
            candidates.push(dir.join("clutchbox-daemon"));
        }
    }
    candidates
}
pub fn ensure_daemon() -> Result<()> {
    if ping() {
        return Ok(());
    }
    paths::ensure_dirs()?;
    let mut started = false;
    for candidate in daemon_candidates() {
        if !candidate.is_file() {
            continue;
        }
        let mut command = if candidate
            .file_name()
            .map(|name| name == "clutchbox")
            .unwrap_or(false)
        {
            let mut command = Command::new(&candidate);
            command.arg("daemon");
            command
        } else {
            Command::new(&candidate)
        };
        let log = OpenOptions::new()
            .create(true)
            .append(true)
            .open(paths::daemon_log_path())
            .context("abriendo el log del daemon")?;
        command
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::from(log));
        command.process_group(0);
        if command.spawn().is_ok() {
            started = true;
            break;
        }
    }
    if !started {
        anyhow::bail!(
            "no se encontró clutchbox-daemon. Ejecuta `clutchbox daemon` o instala el paquete completo."
        );
    }
    let deadline = Instant::now() + Duration::from_secs(6);
    while Instant::now() < deadline {
        if ping() {
            return Ok(());
        }
        std::thread::sleep(Duration::from_millis(100));
    }
    anyhow::bail!(
        "el daemon no respondió. Revisa {}",
        paths::daemon_log_path().display()
    )
}
