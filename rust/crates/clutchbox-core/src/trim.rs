use anyhow::{bail, Context, Result};
use chrono::Local;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
pub fn trim(path: &Path, start: f64, end: f64, precise: bool) -> Result<PathBuf> {
    let path = path
        .canonicalize()
        .with_context(|| format!("no se encontró {}", path.display()))?;
    if !path.is_file() {
        bail!("{} no es un archivo", path.display());
    }
    if !start.is_finite() || !end.is_finite() {
        bail!("los tiempos deben ser números válidos");
    }
    if start < 0.0 {
        bail!("el inicio no puede ser negativo");
    }
    if end <= start {
        bail!("el fin debe ser mayor que el inicio");
    }
    if let Some(duration) = crate::library::duration_of(&path) {
        if start > duration {
            bail!("el inicio ({start:.2} s) supera la duración del vídeo ({duration:.2} s)");
        }
        if end > duration + 0.25 {
            bail!("el fin ({end:.2} s) supera la duración del vídeo ({duration:.2} s)");
        }
    }
    let stem = path
        .file_stem()
        .map(|stem| stem.to_string_lossy().to_string())
        .unwrap_or_else(|| "clip".into());
    let stamp = Local::now().format("%Y%m%d_%H%M%S");
    let output = path.with_file_name(format!("{stem}_recorte_{stamp}.mp4"));
    let temp = path.with_file_name(format!("{stem}_recorte_{stamp}.part.mp4"));
    let _ = fs::remove_file(&temp);
    let length = end - start;
    let mut cmd = Command::new("ffmpeg");
    cmd.args(["-y", "-loglevel", "error", "-nostdin"]);
    if precise {
        cmd.args(["-ss", &format!("{start:.3}")])
            .arg("-i")
            .arg(&path)
            .args(["-t", &format!("{length:.3}")])
            .args([
                "-c:v",
                "libx264",
                "-preset",
                "veryfast",
                "-crf",
                "18",
                "-pix_fmt",
                "yuv420p",
                "-c:a",
                "aac",
                "-b:a",
                "192k",
                "-movflags",
                "+faststart",
            ]);
    } else {
        cmd.args(["-ss", &format!("{start:.3}")])
            .arg("-i")
            .arg(&path)
            .args(["-t", &format!("{length:.3}")])
            .args(["-c", "copy", "-avoid_negative_ts", "make_zero"]);
    }
    cmd.arg(&temp)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped());
    let output_process = cmd
        .output()
        .context("ejecutando ffmpeg (¿está instalado?)")?;
    if !output_process.status.success() {
        let _ = fs::remove_file(&temp);
        let stderr = String::from_utf8_lossy(&output_process.stderr);
        bail!(
            "ffmpeg no pudo recortar el vídeo: {}",
            stderr.trim().lines().last().unwrap_or("error desconocido")
        );
    }
    let size = fs::metadata(&temp).map(|meta| meta.len()).unwrap_or(0);
    if size == 0 {
        let _ = fs::remove_file(&temp);
        bail!("el recorte salió vacío");
    }
    fs::rename(&temp, &output).context("moviendo el recorte a su destino")?;
    Ok(output)
}
