use anyhow::{Context, Result};
use clutchbox_capture::engine::{CaptureEngine, CaptureSettings, Source};
use std::path::Path;
fn main() -> Result<()> {
    let dir = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "/tmp/opencode".into());
    let dir = Path::new(&dir);
    std::fs::create_dir_all(dir)?;
    let settings = CaptureSettings {
        fps: 30,
        resolution: Some((1280, 720)),
        bitrate_kbps: 4000,
        buffer_seconds: 10,
        buffer_storage: "ram".into(),
        buffer_dir: std::env::temp_dir().join("clutchbox-selftest-ring"),
        cursor: false,
        audio: "desktop".into(),
        audio_inputs: Vec::new(),
        audio_explicit: false,
        restore_token: None,
        source: Source::Test,
        monitor_name: None,
        monitor_position: None,
        monitor_size: None,
    };
    println!("arrancando motor (fuente de prueba)…");
    let engine = CaptureEngine::start(&settings).context("arrancando el motor")?;
    println!("encoder: {}", engine.encoder());
    std::thread::sleep(std::time::Duration::from_secs(4));
    println!("buffer: {:.2} s", engine.buffered_seconds());
    let clip = dir.join("selftest-clip.mp4");
    let _ = std::fs::remove_file(&clip);
    engine.save_clip(Some(3), &clip).context("guardando clip")?;
    println!(
        "clip: {} ({} bytes)",
        clip.display(),
        std::fs::metadata(&clip)?.len()
    );
    let rec = dir.join("selftest-rec.mp4");
    let _ = std::fs::remove_file(&rec);
    engine
        .start_recording(&rec)
        .context("iniciando grabación")?;
    std::thread::sleep(std::time::Duration::from_secs(3));
    let saved = engine.stop_recording().context("parando grabación")?;
    println!("grabación: {:?}", saved);
    Ok(())
}
