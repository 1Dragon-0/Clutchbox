use crate::config::Config;
use crate::paths;
use anyhow::{Context, Result};
use chrono::{DateTime, Local};
use rusqlite::{params, Connection, OptionalExtension, Row};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, UNIX_EPOCH};
use walkdir::WalkDir;
const VIDEO_EXTENSIONS: &[&str] = &["mp4", "mkv", "mov", "webm"];
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Clip {
    pub path: String,
    pub game: String,
    pub kind: String,
    pub created: f64,
    pub duration: f64,
    pub width: u32,
    pub height: u32,
    pub fps: f64,
    pub size: u64,
    pub thumb: String,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub favorite: bool,
}
impl Clip {
    pub fn file(&self) -> PathBuf {
        PathBuf::from(&self.path)
    }
    pub fn kind_label(&self) -> &'static str {
        match self.kind.as_str() {
            "recording" => "Sesión",
            "edit" => "Recorte",
            _ => "Clip",
        }
    }
    pub fn title(&self) -> String {
        if !self.name.trim().is_empty() {
            return self.name.clone();
        }
        if !self.game.is_empty() {
            return self.game.clone();
        }
        let stamp = DateTime::from_timestamp(self.created as i64, 0)
            .map(|dt| dt.with_timezone(&Local).format("%d/%m %H:%M").to_string())
            .unwrap_or_else(|| "--/-- --:--".into());
        format!("{} · {stamp}", self.kind_label())
    }
    pub fn duration_text(&self) -> String {
        format_duration(self.duration)
    }
    pub fn size_text(&self) -> String {
        format_size(self.size)
    }
    pub fn resolution_text(&self) -> String {
        if self.width > 0 && self.height > 0 {
            format!("{}×{}", self.width, self.height)
        } else {
            "—".into()
        }
    }
}
#[derive(Debug, Clone, Serialize)]
pub struct Stats {
    pub count: usize,
    pub size: u64,
    pub duration: f64,
}
pub fn format_duration(seconds: f64) -> String {
    let total = seconds.max(0.0).round() as u64;
    let hours = total / 3600;
    let minutes = (total % 3600) / 60;
    let secs = total % 60;
    if hours > 0 {
        format!("{hours}:{minutes:02}:{secs:02}")
    } else {
        format!("{minutes}:{secs:02}")
    }
}
pub fn format_size(size: u64) -> String {
    let mut value = size as f64;
    for unit in ["B", "KB", "MB", "GB", "TB"] {
        if value < 1024.0 || unit == "TB" {
            return if unit == "B" || unit == "KB" {
                format!("{value:.0} {unit}")
            } else {
                format!("{value:.1} {unit}")
            };
        }
        value /= 1024.0;
    }
    format!("{size} B")
}
pub fn infer_kind(path: &Path) -> String {
    let name = path
        .file_name()
        .map(|name| name.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    if name.contains("recorte") || name.contains("edit") {
        return "edit".into();
    }
    if name.starts_with("replay_") {
        return "clip".into();
    }
    if name.starts_with("recording_") || name.starts_with("video_") {
        return "recording".into();
    }
    if path
        .parent()
        .and_then(|parent| parent.file_name())
        .map(|name| name == "Grabaciones")
        .unwrap_or(false)
    {
        return "recording".into();
    }
    "clip".into()
}
#[derive(Debug, Default, Clone, Copy)]
struct Probe {
    duration: f64,
    width: u32,
    height: u32,
    fps: f64,
}
fn probe(path: &Path) -> Probe {
    let output = match Command::new("ffprobe")
        .args([
            "-v",
            "error",
            "-print_format",
            "json",
            "-show_format",
            "-show_streams",
        ])
        .arg(path)
        .output()
    {
        Ok(output) => output,
        Err(_) => return Probe::default(),
    };
    let Ok(data) = serde_json::from_slice::<serde_json::Value>(&output.stdout) else {
        return Probe::default();
    };
    let mut info = Probe::default();
    if let Some(duration) = data
        .get("format")
        .and_then(|f| f.get("duration"))
        .and_then(|d| d.as_str())
        .and_then(|d| d.parse::<f64>().ok())
    {
        info.duration = duration;
    }
    if let Some(streams) = data.get("streams").and_then(|s| s.as_array()) {
        if let Some(stream) = streams
            .iter()
            .find(|s| s.get("codec_type").and_then(|v| v.as_str()) == Some("video"))
        {
            info.width = stream.get("width").and_then(|v| v.as_u64()).unwrap_or(0) as u32;
            info.height = stream.get("height").and_then(|v| v.as_u64()).unwrap_or(0) as u32;
            let rate = stream
                .get("avg_frame_rate")
                .and_then(|v| v.as_str())
                .filter(|r| *r != "0/0")
                .or_else(|| stream.get("r_frame_rate").and_then(|v| v.as_str()))
                .unwrap_or("0/0");
            if let Some((num, den)) = rate.split_once('/') {
                if let (Ok(num), Ok(den)) = (num.parse::<f64>(), den.parse::<f64>()) {
                    if den > 0.0 {
                        info.fps = (num / den * 10.0).round() / 10.0;
                    }
                }
            }
            if info.duration == 0.0 {
                if let Some(duration) = stream
                    .get("duration")
                    .and_then(|v| v.as_str())
                    .and_then(|d| d.parse::<f64>().ok())
                {
                    info.duration = duration;
                }
            }
        }
    }
    info
}
pub fn duration_of(path: &Path) -> Option<f64> {
    let info = probe(path);
    (info.duration > 0.0).then_some(info.duration)
}
fn thumbnail(path: &Path, duration: f64) -> Option<PathBuf> {
    let thumb_dir = paths::thumb_dir();
    fs::create_dir_all(&thumb_dir).ok()?;
    let mut hasher = Sha256::new();
    hasher.update(path.to_string_lossy().as_bytes());
    let key = format!("{:x}", hasher.finalize());
    let out = thumb_dir.join(format!("{key}.jpg"));
    if let (Ok(thumb_meta), Ok(path_meta)) = (fs::metadata(&out), fs::metadata(path)) {
        if let (Ok(thumb_mod), Ok(path_mod)) = (thumb_meta.modified(), path_meta.modified()) {
            if thumb_mod >= path_mod {
                return Some(out);
            }
        }
    }
    let timestamp = if duration > 0.0 {
        (duration * 0.15).clamp(0.2, 5.0)
    } else {
        0.2
    };
    for ts in [timestamp, 0.0] {
        let status = Command::new("ffmpeg")
            .args(["-y", "-loglevel", "error", "-ss"])
            .arg(format!("{ts:.3}"))
            .arg("-i")
            .arg(path)
            .args(["-frames:v", "1", "-vf", "scale=640:-2", "-q:v", "3"])
            .arg(&out)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .ok()?;
        if status.success() {
            if let Ok(meta) = fs::metadata(&out) {
                if meta.len() > 0 {
                    return Some(out);
                }
            }
        }
    }
    None
}
fn row_to_clip(row: &Row<'_>) -> rusqlite::Result<Clip> {
    Ok(Clip {
        path: row.get(0)?,
        game: row.get(1)?,
        kind: row.get(2)?,
        created: row.get(3)?,
        duration: row.get(4)?,
        width: row.get(5)?,
        height: row.get(6)?,
        fps: row.get(7)?,
        size: row.get::<_, i64>(8)? as u64,
        thumb: row.get(9)?,
        name: row.get(10)?,
        favorite: row.get::<_, i64>(11)? != 0,
    })
}
const COLUMNS: &str =
    "path, game, kind, created, duration, width, height, fps, size, thumb, name, favorite";
pub struct Library {
    conn: Connection,
    root: PathBuf,
}
impl Library {
    pub fn open(config: &Config) -> Result<Self> {
        paths::ensure_dirs()?;
        let root = config.library_dir();
        fs::create_dir_all(&root)?;
        let conn = Connection::open(paths::db_path()).context("abriendo library.db")?;
        conn.busy_timeout(Duration::from_secs(5))?;
        conn.execute_batch(
            "PRAGMA journal_mode=WAL;
             PRAGMA synchronous=NORMAL;
             CREATE TABLE IF NOT EXISTS clips (
                 path TEXT PRIMARY KEY,
                 game TEXT NOT NULL DEFAULT '',
                 kind TEXT NOT NULL DEFAULT 'clip',
                 created REAL NOT NULL,
                 duration REAL NOT NULL DEFAULT 0,
                 width INTEGER NOT NULL DEFAULT 0,
                 height INTEGER NOT NULL DEFAULT 0,
                 fps REAL NOT NULL DEFAULT 0,
                 size INTEGER NOT NULL DEFAULT 0,
                 thumb TEXT NOT NULL DEFAULT '',
                 name TEXT NOT NULL DEFAULT '',
                 favorite INTEGER NOT NULL DEFAULT 0
             );
             CREATE INDEX IF NOT EXISTS clips_created ON clips(created DESC);",
        )?;
        for statement in [
            "ALTER TABLE clips ADD COLUMN name TEXT NOT NULL DEFAULT ''",
            "ALTER TABLE clips ADD COLUMN favorite INTEGER NOT NULL DEFAULT 0",
        ] {
            let _ = conn.execute(statement, []);
        }
        Ok(Self { conn, root })
    }
    pub fn root(&self) -> &Path {
        &self.root
    }
    pub fn get(&self, path: &Path) -> Result<Option<Clip>> {
        let key = path.to_string_lossy().to_string();
        Ok(self
            .conn
            .query_row(
                &format!("SELECT {COLUMNS} FROM clips WHERE path = ?1"),
                params![key],
                row_to_clip,
            )
            .optional()?)
    }
    pub fn register(&self, path: &Path, game: Option<&str>, kind: Option<&str>) -> Result<Clip> {
        let path = path
            .canonicalize()
            .with_context(|| format!("canonicalizando {}", path.display()))?;
        let metadata = fs::metadata(&path)?;
        let existing = self.get(&path)?;
        let info = probe(&path);
        let thumb = thumbnail(&path, info.duration);
        let created = metadata
            .modified()
            .ok()
            .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
            .map(|duration| duration.as_secs_f64())
            .unwrap_or(0.0);
        let game = game
            .filter(|value| !value.is_empty())
            .map(str::to_string)
            .or_else(|| existing.as_ref().map(|clip| clip.game.clone()))
            .unwrap_or_default();
        let kind = kind
            .map(str::to_string)
            .or_else(|| existing.as_ref().map(|clip| clip.kind.clone()))
            .unwrap_or_else(|| infer_kind(&path));
        let key = path.to_string_lossy().to_string();
        let thumb_text = thumb
            .map(|thumb| thumb.to_string_lossy().to_string())
            .unwrap_or_default();
        self.conn
            .execute(
                "INSERT INTO clips (path, game, kind, created, duration, width, height, fps, size, thumb) \
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10) \
             ON CONFLICT(path) DO UPDATE SET \
                 game=excluded.game, kind=excluded.kind, created=excluded.created, \
                 duration=excluded.duration, width=excluded.width, height=excluded.height, \
                 fps=excluded.fps, size=excluded.size, thumb=excluded.thumb",
                params![
                    key, game, kind, created, info.duration, info.width, info.height,
                    info.fps, metadata.len() as i64, thumb_text
                ],
            )?;
        Ok(Clip {
            path: key,
            game,
            kind,
            created,
            duration: info.duration,
            width: info.width,
            height: info.height,
            fps: info.fps,
            size: metadata.len(),
            thumb: thumb_text,
            name: existing
                .as_ref()
                .map(|clip| clip.name.clone())
                .unwrap_or_default(),
            favorite: existing.as_ref().map(|clip| clip.favorite).unwrap_or(false),
        })
    }
    pub fn scan(&self) -> Result<Vec<Clip>> {
        let mut found = HashSet::new();
        if self.root.exists() {
            for entry in WalkDir::new(&self.root)
                .follow_links(false)
                .into_iter()
                .filter_map(|entry| entry.ok())
                .filter(|entry| entry.file_type().is_file())
            {
                let path = entry.path();
                let is_video = path
                    .extension()
                    .map(|ext| {
                        VIDEO_EXTENSIONS.contains(&ext.to_string_lossy().to_lowercase().as_str())
                    })
                    .unwrap_or(false);
                if !is_video {
                    continue;
                }
                if let Ok(clip) = self.register(path, None, None) {
                    found.insert(clip.path);
                }
            }
        }
        let mut missing = Vec::new();
        {
            let mut stmt = self.conn.prepare("SELECT path, thumb FROM clips")?;
            let rows = stmt.query_map([], |row| {
                Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?))
            })?;
            for row in rows.flatten() {
                if !found.contains(&row.0) {
                    missing.push(row);
                }
            }
        }
        for (path, thumb) in missing {
            self.conn
                .execute("DELETE FROM clips WHERE path = ?1", params![path])?;
            if !thumb.is_empty() {
                let _ = fs::remove_file(thumb);
            }
        }
        self.list(None)
    }
    pub fn list(&self, limit: Option<usize>) -> Result<Vec<Clip>> {
        let sql = match limit {
            Some(_) => {
                format!("SELECT {COLUMNS} FROM clips ORDER BY created DESC LIMIT ?1")
            }
            None => format!("SELECT {COLUMNS} FROM clips ORDER BY created DESC"),
        };
        let mut stmt = self.conn.prepare(&sql)?;
        let map_row = |row: &Row<'_>| row_to_clip(row);
        let clips: Vec<Clip> = match limit {
            Some(limit) => stmt
                .query_map(params![limit as i64], map_row)?
                .collect::<rusqlite::Result<Vec<_>>>()?,
            None => stmt
                .query_map([], map_row)?
                .collect::<rusqlite::Result<Vec<_>>>()?,
        };
        Ok(clips)
    }
    pub fn update_game(&self, path: &Path, game: &str) -> Result<()> {
        let key = path.to_string_lossy().to_string();
        self.conn.execute(
            "UPDATE clips SET game = ?1 WHERE path = ?2",
            params![game, key],
        )?;
        Ok(())
    }
    pub fn set_favorite(&self, path: &Path, favorite: bool) -> Result<()> {
        let key = path.to_string_lossy().to_string();
        self.conn.execute(
            "UPDATE clips SET favorite = ?1 WHERE path = ?2",
            params![i64::from(favorite), key],
        )?;
        Ok(())
    }
    pub fn rename(&self, path: &Path, name: &str) -> Result<()> {
        let name = name.trim();
        if name.chars().count() > 120 {
            anyhow::bail!("el nombre es demasiado largo (máximo 120 caracteres)");
        }
        let key = path.to_string_lossy().to_string();
        self.conn.execute(
            "UPDATE clips SET name = ?1 WHERE path = ?2",
            params![name, key],
        )?;
        Ok(())
    }
    pub fn enforce_limits(&self, max_size_gb: u32, keep_days: u32) -> Result<Vec<Clip>> {
        if max_size_gb == 0 && keep_days == 0 {
            return Ok(Vec::new());
        }
        let clips = self.list(None)?;
        if clips.is_empty() {
            return Ok(Vec::new());
        }
        let newest = clips[0].path.clone();
        let now = std::time::SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|duration| duration.as_secs_f64())
            .unwrap_or(0.0);
        let mut doomed: Vec<Clip> = Vec::new();
        let mut seen = HashSet::new();
        if keep_days > 0 {
            let cutoff = now - f64::from(keep_days) * 86_400.0;
            for clip in &clips {
                if clip.favorite || clip.path == newest || clip.created <= 0.0 {
                    continue;
                }
                if clip.created < cutoff {
                    seen.insert(clip.path.clone());
                    doomed.push(clip.clone());
                }
            }
        }
        if max_size_gb > 0 {
            let limit = u64::from(max_size_gb) * 1024 * 1024 * 1024;
            let mut total: u64 = clips
                .iter()
                .filter(|clip| !seen.contains(&clip.path))
                .map(|clip| clip.size)
                .sum();
            for clip in clips.iter().rev() {
                if total <= limit {
                    break;
                }
                if clip.favorite || clip.path == newest || seen.contains(&clip.path) {
                    continue;
                }
                total = total.saturating_sub(clip.size);
                seen.insert(clip.path.clone());
                doomed.push(clip.clone());
            }
        }
        for clip in &doomed {
            if let Err(error) = self.delete(clip, true) {
                eprintln!("clutchbox: no se pudo borrar {}: {error:#}", clip.path);
            }
        }
        Ok(doomed)
    }
    pub fn delete(&self, clip: &Clip, trash: bool) -> Result<()> {
        let path = clip.file();
        let mut moved = false;
        if trash {
            moved = Command::new("gio")
                .arg("trash")
                .arg(&path)
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status()
                .map(|status| status.success())
                .unwrap_or(false);
        }
        if !moved {
            fs::remove_file(&path).ok();
        }
        if !clip.thumb.is_empty() {
            let _ = fs::remove_file(&clip.thumb);
        }
        self.conn
            .execute("DELETE FROM clips WHERE path = ?1", params![clip.path])?;
        Ok(())
    }
    pub fn stats(&self) -> Result<Stats> {
        let (count, size, duration) = self.conn.query_row(
            "SELECT COUNT(*), COALESCE(SUM(size), 0), COALESCE(SUM(duration), 0) FROM clips",
            [],
            |row| {
                Ok((
                    row.get::<_, i64>(0)? as usize,
                    row.get::<_, i64>(1)? as u64,
                    row.get::<_, f64>(2)?,
                ))
            },
        )?;
        Ok(Stats {
            count,
            size,
            duration,
        })
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::time::SystemTime;
    fn temp_library(tag: &str) -> Library {
        let root =
            std::env::temp_dir().join(format!("clutchbox-limits-{}-{tag}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        let conn = Connection::open(root.join("library.db")).unwrap();
        conn.execute_batch(
            "CREATE TABLE clips (
                 path TEXT PRIMARY KEY,
                 game TEXT NOT NULL DEFAULT '',
                 kind TEXT NOT NULL DEFAULT 'clip',
                 created REAL NOT NULL,
                 duration REAL NOT NULL DEFAULT 0,
                 width INTEGER NOT NULL DEFAULT 0,
                 height INTEGER NOT NULL DEFAULT 0,
                 fps REAL NOT NULL DEFAULT 0,
                 size INTEGER NOT NULL DEFAULT 0,
                 thumb TEXT NOT NULL DEFAULT '',
                 name TEXT NOT NULL DEFAULT '',
                 favorite INTEGER NOT NULL DEFAULT 0
             );",
        )
        .unwrap();
        Library {
            conn,
            root: root.clone(),
        }
    }
    fn add(library: &Library, name: &str, created: f64, size: u64, favorite: bool) -> PathBuf {
        let path = library.root.join(format!("{name}.mp4"));
        fs::write(&path, b"x").unwrap();
        library
            .conn
            .execute(
                "INSERT INTO clips (path, game, created, size, favorite)
                 VALUES (?1, 'prueba', ?2, ?3, ?4)",
                params![
                    path.to_string_lossy().to_string(),
                    created,
                    size as i64,
                    i64::from(favorite)
                ],
            )
            .unwrap();
        path
    }
    #[test]
    fn limits_never_delete_favorites_or_newest() {
        let library = temp_library("fav");
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_secs_f64();
        let old = now - 10.0 * 86_400.0;
        let mid = now - 2.0 * 86_400.0;
        let doomed = add(&library, "viejo", old, 900 * 1024 * 1024, false);
        let favorite = add(&library, "favorito", old - 5.0, 900 * 1024 * 1024, true);
        let newer = add(&library, "reciente", mid, 900 * 1024 * 1024, false);
        let newest = add(&library, "ultimo", now, 900 * 1024 * 1024, false);
        let removed = library.enforce_limits(1, 0).unwrap();
        let paths: Vec<_> = removed.iter().map(|clip| clip.path.clone()).collect();
        assert_eq!(
            paths,
            vec![
                doomed.to_string_lossy().to_string(),
                newer.to_string_lossy().to_string()
            ]
        );
        assert!(!doomed.exists());
        assert!(!newer.exists());
        assert!(favorite.exists());
        assert!(newest.exists());
        let removed = library.enforce_limits(0, 1).unwrap();
        assert!(removed.is_empty());
        assert!(favorite.exists());
    }
}
