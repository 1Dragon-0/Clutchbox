use crate::paths;
use anyhow::{Context, Result};
use std::fs;
use std::path::Path;
use std::sync::Once;
static MIGRATED: Once = Once::new();
pub fn migrate_legacy_brand() {
    MIGRATED.call_once(|| {
        if let Err(error) = migrate() {
            eprintln!("clutchbox: migración desde Medal incompleta: {error:#}");
        }
    });
}
fn migrate() -> Result<()> {
    let mut moved = false;
    moved |= move_dir(
        &paths::config_home().join("medal"),
        &paths::config_dir(),
        true,
    )?;
    moved |= move_dir(
        &paths::state_home().join("medal"),
        &paths::state_dir(),
        true,
    )?;
    moved |= move_dir(
        &paths::cache_home().join("medal"),
        &paths::cache_dir(),
        true,
    )?;
    moved |= move_dir(
        &paths::data_home().join("tv.medal.linux"),
        &paths::data_home().join("tv.clutchbox.linux"),
        true,
    )?;
    migrate_library()?;
    fix_recorder_paths();
    fix_exclusions();
    if moved {
        eprintln!("clutchbox: datos de Medal migrados a ClutchBox");
    }
    Ok(())
}
fn migrate_library() -> Result<()> {
    if !paths::config_path().is_file() {
        return Ok(());
    }
    let old_lib = paths::video_root().join("Medal");
    let new_lib = paths::video_root().join("ClutchBox");
    let mut config = crate::Config::load();
    let configured = paths::expand_path(&config.library.dir);
    let at_old = configured == old_lib;
    let at_new = configured == new_lib;
    if at_old && !new_lib.exists() && old_lib.exists() {
        move_dir(&old_lib, &new_lib, false)
            .with_context(|| format!("moviendo la biblioteca a {}", new_lib.display()))?;
    }
    if at_old {
        let old_prefix = configured.to_string_lossy().to_string();
        let new_prefix = new_lib.to_string_lossy().to_string();
        rewrite_db_prefix(&old_prefix, &new_prefix)?;
        config.library.dir = new_prefix;
        config
            .save()
            .context("guardando la nueva ruta de la biblioteca")?;
    } else if at_new && !old_lib.exists() {
        rewrite_db_prefix(&old_lib.to_string_lossy(), &new_lib.to_string_lossy())?;
    }
    rewrite_db_prefix(
        &paths::cache_home().join("medal").to_string_lossy(),
        &paths::cache_dir().to_string_lossy(),
    )?;
    Ok(())
}
fn fix_recorder_paths() {
    let path = paths::state_path();
    let Ok(text) = fs::read_to_string(&path) else {
        return;
    };
    let mut fixed = text.clone();
    for (old, new) in [
        (
            paths::video_root()
                .join("Medal")
                .to_string_lossy()
                .to_string(),
            paths::video_root()
                .join("ClutchBox")
                .to_string_lossy()
                .to_string(),
        ),
        (
            paths::cache_home()
                .join("medal")
                .to_string_lossy()
                .to_string(),
            paths::cache_dir().to_string_lossy().to_string(),
        ),
    ] {
        if !old.is_empty() && old != new {
            fixed = fixed.replace(&old, &new);
        }
    }
    if fixed != text {
        let _ = fs::write(&path, fixed);
    }
}
fn fix_exclusions() {
    if !paths::config_path().is_file() {
        return;
    }
    let mut config = crate::Config::load();
    let mut changed = false;
    for class in &mut config.behavior.exclude_classes {
        if class == "medal" {
            *class = "clutchbox".to_string();
            changed = true;
        }
    }
    if changed {
        let _ = config.save();
    }
}
fn rewrite_db_prefix(old: &str, new: &str) -> Result<()> {
    let db = paths::db_path();
    if old.is_empty() || old == new || !db.is_file() {
        return Ok(());
    }
    let conn = rusqlite::Connection::open(&db)
        .with_context(|| format!("abriendo {} para migrar rutas", db.display()))?;
    conn.busy_timeout(std::time::Duration::from_secs(5))?;
    for column in ["path", "thumb"] {
        let sql = format!(
            "UPDATE clips SET {column} = ?1 || substr({column}, length(?2) + 1) \
             WHERE substr({column}, 1, length(?2)) = ?2"
        );
        conn.execute(&sql, rusqlite::params![new, old])?;
    }
    Ok(())
}
fn move_dir(old: &Path, new: &Path, allow_copy: bool) -> Result<bool> {
    if !old.exists() || new.exists() {
        return Ok(false);
    }
    if let Some(parent) = new.parent() {
        fs::create_dir_all(parent)?;
    }
    match fs::rename(old, new) {
        Ok(()) => Ok(true),
        Err(error) if allow_copy => {
            copy_dir(old, new)
                .with_context(|| format!("copiando {} a {}", old.display(), new.display()))?;
            let _ = error;
            Ok(true)
        }
        Err(error) => {
            Err(error).with_context(|| format!("moviendo {} a {}", old.display(), new.display()))
        }
    }
}
fn copy_dir(from: &Path, to: &Path) -> Result<()> {
    fs::create_dir_all(to)?;
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        let target = to.join(entry.file_name());
        let kind = entry.file_type()?;
        if kind.is_dir() {
            copy_dir(&entry.path(), &target)?;
        } else if kind.is_file() {
            fs::copy(entry.path(), &target)?;
        }
    }
    Ok(())
}
