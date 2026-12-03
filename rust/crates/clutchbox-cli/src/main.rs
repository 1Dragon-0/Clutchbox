use anyhow::{bail, Context, Result};
use clap::{Parser, Subcommand, ValueEnum};
use clutchbox_core::ipc::{Action, Request};
use clutchbox_core::library::{format_duration, format_size, Clip};
use clutchbox_core::paths;
use std::fs::OpenOptions;
use std::os::unix::process::CommandExt;
use std::path::PathBuf;
use std::process::{Command, Stdio};
#[derive(Parser)]
#[command(
    name = "clutchbox",
    version,
    about = "ClutchBox for Linux — núcleo Rust"
)]
struct Cli {
    #[arg(long, global = true)]
    json: bool,
    #[arg(long)]
    background: bool,
    #[command(subcommand)]
    command: Option<Commands>,
}
#[derive(Subcommand)]
enum Commands {
    Status,
    Clip {
        seconds: Option<u32>,
    },
    Buffer {
        #[arg(value_enum)]
        action: ActionArg,
    },
    Record {
        #[arg(value_enum)]
        action: ActionArg,
    },
    Scan,
    List {
        #[arg(long)]
        limit: Option<usize>,
    },
    Trim {
        file: String,
        #[arg(long)]
        start: f64,
        #[arg(long)]
        end: f64,
        #[arg(long)]
        precise: bool,
    },
    Delete {
        file: String,
        #[arg(long)]
        permanent: bool,
    },
    Favorite {
        file: String,
        #[arg(long)]
        off: bool,
    },
    Rename {
        file: String,
        name: String,
    },
    Share {
        file: String,
        #[arg(long)]
        service: Option<String>,
        #[arg(long)]
        expiry: Option<u32>,
    },
    Daemon,
    Ping,
    Window,
    Monitors,
    Hotkeys,
    Audio,
    AudioTest {
        id: String,
        #[arg(long, default_value_t = 3)]
        seconds: u64,
    },
    ResetCapture,
    Open {
        page: Option<String>,
    },
}
#[derive(Debug, Clone, Copy, ValueEnum)]
enum ActionArg {
    #[value(alias = "start")]
    On,
    #[value(alias = "stop")]
    Off,
    Toggle,
    Status,
}
impl From<ActionArg> for Action {
    fn from(value: ActionArg) -> Self {
        match value {
            ActionArg::On => Action::On,
            ActionArg::Off => Action::Off,
            ActionArg::Toggle => Action::Toggle,
            ActionArg::Status => Action::Status,
        }
    }
}
fn main() {
    #[cfg(unix)]
    unsafe {
        libc::signal(libc::SIGPIPE, libc::SIG_DFL);
    }
    if let Err(error) = run() {
        let message = format!("{error:#}");
        eprintln!("Error: {message}");
        use std::io::IsTerminal;
        if !std::io::stdout().is_terminal() {
            let _ = std::process::Command::new("notify-send")
                .args(["-a", "ClutchBox", "-i", "clutchbox", "ClutchBox", &message])
                .status();
        }
        std::process::exit(1);
    }
}
fn run() -> Result<()> {
    clutchbox_core::migrate::migrate_legacy_brand();
    let cli = Cli::parse();
    let Some(command) = cli.command else {
        return launch_ui(if cli.background {
            &["--background"]
        } else {
            &[]
        });
    };
    if matches!(command, Commands::Daemon) {
        return clutchbox_core::daemon::run();
    }
    if let Commands::Open { page } = &command {
        let community = matches!(page.as_deref(), Some("community") | Some("2"));
        return launch_ui(if community { &["--community"] } else { &[] });
    }
    if let Commands::Window = &command {
        return show_window(cli.json);
    }
    if matches!(&command, Commands::Audio) {
        return show_audio(cli.json);
    }
    if let Commands::AudioTest { id, seconds } = &command {
        return show_audio_test(id, *seconds, cli.json);
    }
    clutchbox_core::ipc::ensure_daemon()?;
    let request = match command {
        Commands::Status => Request::Status,
        Commands::Clip { seconds } => Request::Clip {
            seconds,
            notify: None,
        },
        Commands::Buffer { action } => Request::Buffer {
            action: action.into(),
        },
        Commands::Record { action } => Request::Record {
            action: action.into(),
        },
        Commands::Scan => Request::Scan,
        Commands::List { limit } => Request::List { limit },
        Commands::Trim {
            file,
            start,
            end,
            precise,
        } => Request::Trim {
            path: file,
            start,
            end,
            precise,
        },
        Commands::Delete { file, permanent } => Request::Delete {
            path: file,
            trash: Some(!permanent),
        },
        Commands::Favorite { file, off } => Request::Favorite {
            path: file,
            favorite: !off,
        },
        Commands::Rename { file, name } => Request::Rename { path: file, name },
        Commands::Share {
            file,
            service,
            expiry,
        } => Request::Share {
            path: file,
            service,
            expiry_hours: expiry,
        },
        Commands::Ping => Request::Ping,
        Commands::Monitors => Request::Monitors,
        Commands::Hotkeys => Request::Hotkeys,
        Commands::ResetCapture => Request::ResetCapture,
        Commands::Open { page } => Request::Open { page },
        Commands::Window => unreachable!(),
        Commands::Audio | Commands::AudioTest { .. } => unreachable!(),
        Commands::Daemon => unreachable!(),
    };
    let response = clutchbox_core::ipc::send(&request)?;
    if !response.ok {
        bail!(
            "{}",
            response
                .error
                .unwrap_or_else(|| "error desconocido del daemon".into())
        );
    }
    let data = response.data.unwrap_or(serde_json::Value::Null);
    if cli.json {
        println!("{}", serde_json::to_string_pretty(&data)?);
        return Ok(());
    }
    print_human(&request, &data)
}
fn show_window(json: bool) -> Result<()> {
    let config = clutchbox_core::config::Config::load();
    let backend = clutchbox_core::games::backend_label(&config);
    let window = clutchbox_core::games::active_window(&config);
    let game = clutchbox_core::games::detect_game(&config);
    if json {
        println!(
            "{}",
            serde_json::to_string_pretty(&serde_json::json!({ "backend" : backend,
            "window" : window, "game" : game, }))?
        );
        return Ok(());
    }
    println!("Detección: {backend}");
    match &window {
        Some(window) => {
            let fullscreen = match window.fullscreen {
                Some(true) => "sí",
                Some(false) => "no",
                None => "desconocida",
            };
            let pid = window
                .pid
                .map(|pid| format!(" pid={pid}"))
                .unwrap_or_default();
            println!(
                "Ventana: class=\"{}\" title=\"{}\"{} pantalla completa={fullscreen}",
                window.class, window.title, pid
            );
        }
        None => println!("Ventana: ninguna o no se puede leer en este escritorio"),
    }
    match &game {
        Some(game) => println!("Juego: {} [{}]", game.name, game.class),
        None => println!("Juego: no detectado"),
    }
    if backend == "ninguno" {
        println!(
            "Sugerencia: este escritorio no expone la ventana activa. Usa el modo \
             «Todo el escritorio» o instala kdotool (KDE) / una extensión de GNOME."
        );
    }
    Ok(())
}
fn show_audio(json: bool) -> Result<()> {
    let sources = clutchbox_core::audio::sources();
    if json {
        println!("{}", serde_json::to_string_pretty(&sources)?);
        return Ok(());
    }
    if sources.is_empty() {
        println!("No se detectaron fuentes de audio (¿PulseAudio/PipeWire activo?).");
        return Ok(());
    }
    for source in sources {
        let default = if source.default {
            " (predeterminado)"
        } else {
            ""
        };
        let kind = if source.kind == "monitor" {
            "salida"
        } else {
            "entrada"
        };
        println!("{kind}: {}{default}", source.label);
        println!("  {}", source.id);
    }
    Ok(())
}
fn show_audio_test(id: &str, seconds: u64, json: bool) -> Result<()> {
    let test = clutchbox_core::audio::test(id, seconds)?;
    if json {
        println!("{}", serde_json::to_string_pretty(&test)?);
        return Ok(());
    }
    println!(
        "{id}: pico {:.1} dBFS · media {:.1} dBFS ({} muestras)",
        test.peak_db, test.rms_db, test.samples
    );
    if test.peak_db <= -119.0 {
        println!("Sin señal. Comprueba que el dispositivo no esté mudo y que algo esté sonando.");
    }
    Ok(())
}
fn launch_ui(args: &[&str]) -> Result<()> {
    let mut candidates: Vec<PathBuf> = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        if let Some(parent) = exe.parent() {
            candidates.push(parent.join("clutchbox-ui"));
        }
    }
    if let Some(value) = std::env::var_os("PATH") {
        for dir in std::env::split_paths(&value) {
            candidates.push(dir.join("clutchbox-ui"));
        }
    }
    for candidate in candidates {
        if !candidate.is_file() {
            continue;
        }
        std::fs::create_dir_all(paths::cache_dir())?;
        let log = OpenOptions::new()
            .create(true)
            .append(true)
            .open(paths::cache_dir().join("ui.log"))
            .context("abriendo el log de la UI")?;
        let mut command = Command::new(candidate);
        command
            .args(args)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::from(log));
        command.process_group(0);
        command.spawn().context("lanzando clutchbox-ui")?;
        return Ok(());
    }
    bail!(
        "no se encontró clutchbox-ui. Instala el paquete completo o ejecuta `cargo run -p clutchbox-ui`."
    )
}
fn print_human(request: &Request, data: &serde_json::Value) -> Result<()> {
    match request {
        Request::Status => {
            let buffer = data
                .get("buffer")
                .and_then(|value| value.as_bool())
                .unwrap_or(false);
            let recording = data
                .get("recording")
                .and_then(|value| value.as_bool())
                .unwrap_or(false);
            println!("Buffer:      {}", if buffer { "activo" } else { "parado" });
            println!("Grabación:   {}", if recording { "sí" } else { "no" });
            if let Some(game) = data.get("game").and_then(|value| value.as_str()) {
                if !game.is_empty() {
                    println!("Juego:       {game}");
                }
            }
            if let Some(dir) = data.get("clip_dir").and_then(|value| value.as_str()) {
                println!("Carpeta:     {dir}");
            }
        }
        Request::Clip { .. } => {
            let clip: Clip = serde_json::from_value(data.clone())?;
            println!("{}", clip.path);
        }
        Request::Buffer { .. } => {
            if let Some(message) = data.get("message").and_then(|value| value.as_str()) {
                println!("{message}");
            } else {
                let active = data
                    .get("buffer")
                    .and_then(|value| value.as_bool())
                    .unwrap_or(false);
                println!("Buffer: {}", if active { "activo" } else { "parado" });
            }
        }
        Request::Record { .. } => {
            if let Some(clip) = data.get("clip") {
                if let Ok(clip) = serde_json::from_value::<Clip>(clip.clone()) {
                    println!("{}", clip.path);
                } else {
                    println!("{data}");
                }
            } else if let Some(game) = data.get("game").and_then(|value| value.as_str()) {
                println!("{game}");
            } else {
                let recording = data
                    .get("recording")
                    .and_then(|value| value.as_bool())
                    .unwrap_or(false);
                println!("Grabación: {}", if recording { "sí" } else { "no" });
            }
        }
        Request::List { .. } | Request::Scan => {
            let clips: Vec<Clip> = serde_json::from_value(data.clone())?;
            if clips.is_empty() {
                println!("No hay clips.");
                return Ok(());
            }
            for clip in &clips {
                println!(
                    "{:>10}  {:>8}  {:>10}  {:9}  {}  ({})",
                    clip.created as i64,
                    format_duration(clip.duration),
                    format_size(clip.size),
                    clip.kind,
                    clip.title(),
                    clip.path
                );
            }
            let size: u64 = clips.iter().map(|clip| clip.size).sum();
            let duration: f64 = clips.iter().map(|clip| clip.duration).sum();
            println!(
                "\n{} elementos · {} · {}",
                clips.len(),
                format_size(size),
                format_duration(duration)
            );
        }
        Request::Ping => println!("pong"),
        Request::Trim { .. } => {
            let clip: Clip = serde_json::from_value(data.clone())?;
            println!("{}", clip.path);
        }
        Request::Share { .. } => {
            let url = data
                .get("url")
                .and_then(|value| value.as_str())
                .unwrap_or_default();
            let service = data
                .get("service")
                .and_then(|value| value.as_str())
                .unwrap_or("enlace");
            println!("{url}");
            match data.get("expires_hours").and_then(|value| value.as_u64()) {
                Some(hours) => println!("({service}, caduca en {hours} h)"),
                None => println!("({service})"),
            }
        }
        Request::Open { .. } => {
            println!("{data}");
        }
        Request::Monitors => {
            let active = data
                .get("active")
                .and_then(|value| value.as_str())
                .unwrap_or("—");
            let shared: Vec<&str> = data
                .get("shared")
                .and_then(|value| value.as_array())
                .map(|list| list.iter().filter_map(|item| item.as_str()).collect())
                .unwrap_or_default();
            if let Some(monitors) = data.get("monitors").and_then(|value| value.as_array()) {
                for monitor in monitors {
                    let name = monitor
                        .get("name")
                        .and_then(|value| value.as_str())
                        .unwrap_or("?");
                    let width = monitor
                        .get("width")
                        .and_then(|value| value.as_u64())
                        .unwrap_or(0);
                    let height = monitor
                        .get("height")
                        .and_then(|value| value.as_u64())
                        .unwrap_or(0);
                    let x = monitor
                        .get("x")
                        .and_then(|value| value.as_i64())
                        .unwrap_or(0);
                    let y = monitor
                        .get("y")
                        .and_then(|value| value.as_i64())
                        .unwrap_or(0);
                    let marks = [
                        if name == active { "activo" } else { "" },
                        if shared.contains(&name) {
                            "compartido"
                        } else {
                            ""
                        },
                    ]
                    .into_iter()
                    .filter(|mark| !mark.is_empty())
                    .collect::<Vec<_>>()
                    .join(", ");
                    println!(
                        "{name:<12} {width}x{height} en ({x},{y}){}",
                        if marks.is_empty() {
                            String::new()
                        } else {
                            format!("  [{marks}]")
                        }
                    );
                }
            }
        }
        Request::Hotkeys => {
            let backend = data
                .get("backend")
                .and_then(|value| value.as_str())
                .unwrap_or("desconocido");
            println!("Backend: {backend}");
            if let Some(detail) = data.get("detail").and_then(|value| value.as_str()) {
                if !detail.is_empty() {
                    println!("Estado:  {detail}");
                }
            }
            if let Some(hotkeys) = data.get("hotkeys") {
                for (label, key) in [("Clip", "clip"), ("Grabar", "record"), ("Buffer", "buffer")] {
                    let value = hotkeys
                        .get(key)
                        .and_then(|value| value.as_str())
                        .unwrap_or("—");
                    println!("{label:<8} {value}");
                }
            }
        }
        Request::Delete { .. } => {
            let path = data
                .get("path")
                .and_then(|value| value.as_str())
                .unwrap_or("");
            println!("Borrado: {path}");
        }
        Request::Favorite { .. } | Request::Rename { .. } => {
            let clip: Clip = serde_json::from_value(data.clone())?;
            let mark = if clip.favorite { "★ " } else { "" };
            println!("{mark}{} ({})", clip.title(), clip.path);
        }
        Request::UpdateConfig { .. } => println!("Ajustes guardados."),
        Request::ResetCapture => println!("Permiso de captura olvidado."),
        Request::Quit => println!("adios"),
    }
    Ok(())
}
