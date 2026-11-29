use anyhow::{bail, Context, Result};
use serde::Serialize;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;
use ureq::unversioned::multipart::Form;
const USER_AGENT: &str = "clutchbox/1.0 (clip uploader; +https://medal.tv)";
const TIMEOUT: Duration = Duration::from_secs(300);
const CATBOX_LIMIT: u64 = 200 * 1024 * 1024;
const ZEROX0_LIMIT: u64 = 512 * 1024 * 1024;
#[derive(Debug, Clone, Serialize)]
pub struct UploadResult {
    pub service: String,
    pub url: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expires_hours: Option<u32>,
}
fn validate(path: &Path, limit: u64) -> Result<(PathBuf, u64)> {
    let path = path
        .canonicalize()
        .with_context(|| format!("no se encontró {}", path.display()))?;
    if !path.is_file() {
        bail!("{} no es un archivo", path.display());
    }
    let size = fs::metadata(&path)?.len();
    if size == 0 {
        bail!("el archivo está vacío");
    }
    if size > limit {
        bail!(
            "el archivo pesa {:.1} MB y el servicio admite como máximo {:.0} MB",
            size as f64 / 1_048_576.0,
            limit as f64 / 1_048_576.0
        );
    }
    Ok((path, size))
}
fn truncate(value: &str, max: usize) -> String {
    value.chars().take(max).collect()
}
fn clean_url(body: &str) -> Result<String> {
    let url = body.trim();
    if url.is_empty() || url.len() > 2048 || url.lines().count() != 1 {
        bail!(
            "el servicio devolvió una respuesta inesperada: {}",
            truncate(url, 200)
        );
    }
    if !(url.starts_with("https://") || url.starts_with("http://")) {
        bail!(
            "el servicio devolvió algo que no es una URL: {}",
            truncate(url, 200)
        );
    }
    if url.contains(char::is_whitespace) {
        bail!("la URL devuelta contiene espacios");
    }
    Ok(url.to_string())
}
fn post_form(url: &str, form: Form<'_>, label: &str) -> Result<String> {
    let mut response = ureq::post(url)
        .config()
        .timeout_global(Some(TIMEOUT))
        .http_status_as_error(false)
        .build()
        .header("User-Agent", USER_AGENT)
        .send(form)
        .map_err(|error| anyhow::anyhow!("{label}: error de red: {error}"))?;
    let status = response.status().as_u16();
    let body = response
        .body_mut()
        .read_to_string()
        .with_context(|| format!("leyendo la respuesta de {label}"))?;
    if !(200..300).contains(&status) {
        bail!(
            "{label} respondió HTTP {status}: {}",
            truncate(body.trim(), 300)
        );
    }
    Ok(body)
}
fn share_0x0(path: &Path, expiry_hours: u32) -> Result<UploadResult> {
    let (path, _) = validate(path, ZEROX0_LIMIT)?;
    let expires = expiry_hours.clamp(1, 8760);
    let expires_text = expires.to_string();
    let form = Form::new()
        .text("expires", &expires_text)
        .file("file", &path)
        .context("preparando el formulario de subida")?;
    let body = post_form("https://0x0.st", form, "0x0.st")?;
    Ok(UploadResult {
        service: "0x0.st".into(),
        url: clean_url(&body)?,
        expires_hours: Some(expires),
    })
}
fn share_catbox(path: &Path) -> Result<UploadResult> {
    let (path, _) = validate(path, CATBOX_LIMIT)?;
    let form = Form::new()
        .text("reqtype", "fileupload")
        .file("fileToUpload", &path)
        .context("preparando el formulario de subida")?;
    let body = post_form("https://catbox.moe/user/api.php", form, "catbox.moe")?;
    Ok(UploadResult {
        service: "catbox.moe".into(),
        url: clean_url(&body)?,
        expires_hours: None,
    })
}
fn share_litterbox(path: &Path, expiry_hours: u32) -> Result<UploadResult> {
    let (path, _) = validate(path, CATBOX_LIMIT)?;
    let (time, hours) = match expiry_hours {
        0..=1 => ("1h", 1),
        2..=12 => ("12h", 12),
        13..=24 => ("24h", 24),
        _ => ("72h", 72),
    };
    let form = Form::new()
        .text("reqtype", "fileupload")
        .text("time", time)
        .file("fileToUpload", &path)
        .context("preparando el formulario de subida")?;
    let body = post_form(
        "https://litterbox.catbox.moe/resources/internals/api.php",
        form,
        "litterbox.catbox.moe",
    )?;
    Ok(UploadResult {
        service: format!("litterbox ({time})"),
        url: clean_url(&body)?,
        expires_hours: Some(hours),
    })
}
pub fn share(path: &Path, service: &str, expiry_hours: u32) -> Result<UploadResult> {
    let service = service.trim().to_lowercase();
    match service.as_str() {
        "0x0" | "0x0.st" | "zero" => share_0x0(path, expiry_hours),
        "catbox" | "catbox.moe" => share_catbox(path),
        "litterbox" | "litterbox.catbox.moe" => share_litterbox(path, expiry_hours),
        other => bail!("servicio desconocido: {other} (usa catbox, litterbox o 0x0)"),
    }
}
