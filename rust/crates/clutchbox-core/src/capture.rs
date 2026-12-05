use crate::config::Config;
use anyhow::{Context, Result};
use clutchbox_capture::engine::{AudioInputSetting, CaptureEngine, CaptureSettings, Source};
use clutchbox_capture::portal::StreamGeometry;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
static ENGINE: Mutex<Option<CaptureEngine>> = Mutex::new(None);
static STARTING: AtomicBool = AtomicBool::new(false);
static ACTIVE_MONITOR: Mutex<Option<String>> = Mutex::new(None);
static SHARED_MONITORS: Mutex<Vec<String>> = Mutex::new(Vec::new());
fn lock() -> std::sync::MutexGuard<'static, Option<CaptureEngine>> {
    ENGINE
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}
pub fn running() -> bool {
    if STARTING.load(Ordering::SeqCst) {
        return true;
    }
    let mut guard = lock();
    if let Some(engine) = guard.as_ref() {
        if engine.is_alive() {
            return true;
        }
    }
    *guard = None;
    false
}
pub fn recording() -> bool {
    lock()
        .as_ref()
        .map(|engine| engine.is_recording())
        .unwrap_or(false)
}
pub fn encoder() -> Option<String> {
    lock().as_ref().map(|engine| engine.encoder().to_string())
}
pub fn restore_token() -> Option<String> {
    lock().as_ref().and_then(|engine| engine.restore_token())
}
pub fn buffered_seconds() -> f64 {
    lock()
        .as_ref()
        .map(|engine| engine.buffered_seconds())
        .unwrap_or(0.0)
}
fn parse_resolution(text: &str) -> Option<(u32, u32)> {
    let (width, height) = text.split_once('x')?;
    let width = width.trim().parse().ok()?;
    let height = height.trim().parse().ok()?;
    if width < 16 || height < 16 {
        return None;
    }
    Some((width, height))
}
pub fn settings(config: &Config, restore_token: Option<String>) -> CaptureSettings {
    let capture = &config.capture;
    let monitor = crate::monitors::find(&capture.monitor);
    let audio_explicit = capture.audio == "custom" && !capture.audio_inputs.is_empty();
    let audio_inputs = capture
        .audio_inputs
        .iter()
        .filter(|input| input.enabled)
        .map(|input| AudioInputSetting {
            id: input.id.clone(),
            gain_db: input.gain_db,
        })
        .collect();
    CaptureSettings {
        fps: capture.fps.max(1),
        resolution: parse_resolution(&capture.resolution),
        bitrate_kbps: capture.bitrate_kbps.max(500),
        buffer_seconds: capture.buffer_seconds.max(5),
        buffer_storage: capture.buffer_storage.clone(),
        buffer_dir: crate::paths::cache_dir().join("ring"),
        cursor: capture.cursor,
        audio: capture.audio.clone(),
        audio_inputs,
        audio_explicit,
        restore_token,
        source: if capture.engine == "test" {
            Source::Test
        } else {
            Source::Portal
        },
        monitor_name: monitor.as_ref().map(|monitor| monitor.name.clone()),
        monitor_position: monitor.as_ref().map(|monitor| monitor.position()),
        monitor_size: monitor.as_ref().map(|monitor| monitor.size()),
    }
}
pub fn set_audio_gains(config: &Config) -> usize {
    if config.capture.audio != "custom" {
        return 0;
    }
    let mut guard = lock();
    let Some(engine) = guard.as_mut() else {
        eprintln!("clutchbox-capture: ganancia en caliente omitida (motor parado)");
        return 0;
    };
    if !engine.is_alive() {
        eprintln!("clutchbox-capture: ganancia en caliente omitida (motor no vivo)");
        return 0;
    }
    config
        .capture
        .audio_inputs
        .iter()
        .filter(|input| input.enabled)
        .filter(|input| engine.set_audio_gain(&input.id, input.gain_db))
        .count()
}
pub fn audio_activity() -> Vec<clutchbox_capture::engine::AudioActivity> {
    let guard = lock();
    match guard.as_ref() {
        Some(engine) => engine.audio_activity(),
        None => Vec::new(),
    }
}
pub fn engine_age_seconds() -> Option<f64> {
    let guard = lock();
    guard
        .as_ref()
        .filter(|engine| engine.is_alive())
        .map(|engine| engine.age_seconds())
}
pub const MIX_ACTIVITY_KEY: &str = clutchbox_capture::engine::MIX_ACTIVITY_KEY;
pub fn active_monitor() -> Option<String> {
    ACTIVE_MONITOR
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .clone()
}
pub fn shared_monitors() -> Vec<String> {
    SHARED_MONITORS
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
        .clone()
}
fn remember_monitors(engine: &CaptureEngine, configured: &str) {
    let monitors = crate::monitors::list();
    let single = engine.streams().len() == 1;
    let configured_monitor = if configured.is_empty() || configured.eq_ignore_ascii_case("auto") {
        None
    } else {
        monitors
            .iter()
            .find(|monitor| monitor.name.eq_ignore_ascii_case(configured))
            .cloned()
    };
    let identify = |stream: &StreamGeometry| {
        if let Some(id) = stream.id.as_deref() {
            if let Some(found) = monitors
                .iter()
                .find(|monitor| monitor.name.eq_ignore_ascii_case(id))
            {
                return Some(found.clone());
            }
        }
        if single {
            if let Some(found) = configured_monitor.clone() {
                let same_size = match stream.size {
                    Some(size) => {
                        (found.width as i64 - size.0 as i64).abs() <= 2
                            && (found.height as i64 - size.1 as i64).abs() <= 2
                    }
                    None => true,
                };
                if same_size {
                    return Some(found);
                }
            }
        }
        crate::monitors::match_geometry_in(&monitors, stream.position, stream.size)
    };
    let mut shared = Vec::new();
    for stream in engine.streams() {
        if let Some(monitor) = identify(stream) {
            if !shared.contains(&monitor.name) {
                shared.push(monitor.name);
            }
        }
    }
    let active = engine
        .geometry()
        .and_then(|geometry| identify(&geometry))
        .map(|monitor| monitor.name)
        .or_else(crate::monitors::focused_name);
    *ACTIVE_MONITOR
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner) = active;
    *SHARED_MONITORS
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner) = shared;
}
pub fn start(config: &Config, restore_token: Option<String>) -> Result<Option<String>> {
    {
        let mut guard = lock();
        if let Some(engine) = guard.as_ref() {
            if engine.is_alive() {
                return Ok(engine.restore_token());
            }
        }
        *guard = None;
    }
    struct Reset;
    impl Drop for Reset {
        fn drop(&mut self) {
            STARTING.store(false, Ordering::SeqCst);
        }
    }
    if STARTING.swap(true, Ordering::SeqCst) {
        anyhow::bail!("el motor ya se está iniciando (¿diálogo del portal abierto?)");
    }
    let _reset = Reset;
    let settings = settings(config, restore_token);
    let engine = CaptureEngine::start(&settings).context("arrancando el motor GStreamer")?;
    let token = engine.restore_token();
    remember_monitors(&engine, &config.capture.monitor);
    *lock() = Some(engine);
    Ok(token)
}
pub fn stop() {
    if let Some(mut engine) = lock().take() {
        engine.stop();
    }
}
fn unique_path(dir: &Path, prefix: &str) -> Result<PathBuf> {
    std::fs::create_dir_all(dir)?;
    let stamp = chrono::Local::now().format("%Y-%m-%d_%H-%M-%S");
    let mut path = dir.join(format!("{prefix}_{stamp}.mp4"));
    let mut n = 2;
    while path.exists() {
        path = dir.join(format!("{prefix}_{stamp}_{n}.mp4"));
        n += 1;
    }
    Ok(path)
}
pub fn save_clip(config: &Config, seconds: Option<u32>) -> Result<PathBuf> {
    let mut guard = lock();
    let engine = guard
        .as_mut()
        .filter(|engine| engine.is_alive())
        .context("El buffer de repetición no está activo.")?;
    let path = unique_path(&config.library_dir().join("Clips"), "Replay")?;
    engine
        .save_clip(seconds, &path)
        .with_context(|| format!("guardando el clip en {}", path.display()))?;
    Ok(path)
}
pub fn start_recording(config: &Config) -> Result<PathBuf> {
    let mut guard = lock();
    let engine = guard
        .as_mut()
        .filter(|engine| engine.is_alive())
        .context("El buffer de repetición no está activo.")?;
    let path = unique_path(&config.library_dir().join("Grabaciones"), "Sesion")?;
    engine
        .start_recording(&path)
        .with_context(|| format!("iniciando la grabación en {}", path.display()))?;
    Ok(path)
}
pub fn stop_recording() -> Result<Option<PathBuf>> {
    let mut guard = lock();
    let Some(engine) = guard.as_mut() else {
        return Ok(None);
    };
    engine.stop_recording().context("cerrando la grabación")
}
