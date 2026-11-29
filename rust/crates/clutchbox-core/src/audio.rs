use anyhow::{bail, Context, Result};
use serde::{Deserialize, Serialize};
use std::process::Command;
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AudioSource {
    pub id: String,
    pub label: String,
    pub kind: String,
    pub state: String,
    pub default: bool,
    pub description: String,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AudioTest {
    pub peak_db: f64,
    pub rms_db: f64,
    pub samples: usize,
}
pub fn sources() -> Vec<AudioSource> {
    let default_source = pactl_text(&["get-default-source"]);
    let default_sink = pactl_text(&["get-default-sink"]);
    if let Some(mut sources) = sources_from_json(&default_source, &default_sink) {
        sources.sort_by(|a, b| {
            kind_rank(&a.kind)
                .cmp(&kind_rank(&b.kind))
                .then_with(|| b.default.cmp(&a.default))
                .then_with(|| a.label.to_lowercase().cmp(&b.label.to_lowercase()))
        });
        return sources;
    }
    let mut sources = Vec::new();
    if let Ok(output) = Command::new("timeout")
        .args(["2", "pactl", "list", "short", "sources"])
        .output()
    {
        let text = String::from_utf8_lossy(&output.stdout);
        for line in text.lines() {
            let mut fields = line.split_whitespace();
            let _index = fields.next();
            let Some(id) = fields.next() else { continue };
            if id.is_empty() {
                continue;
            }
            let kind = if id.ends_with(".monitor") {
                "monitor"
            } else {
                "mic"
            };
            sources.push(AudioSource {
                id: id.to_string(),
                label: id.to_string(),
                kind: kind.into(),
                state: fields.next().unwrap_or("").to_string(),
                default: (!default_source.is_empty() && id == default_source)
                    || (kind == "monitor"
                        && !default_sink.is_empty()
                        && id.trim_end_matches(".monitor") == default_sink),
                description: String::new(),
            });
        }
    }
    sources.sort_by(|a, b| {
        kind_rank(&a.kind)
            .cmp(&kind_rank(&b.kind))
            .then_with(|| b.default.cmp(&a.default))
    });
    sources
}
fn kind_rank(kind: &str) -> u8 {
    if kind == "monitor" {
        0
    } else {
        1
    }
}
fn sources_from_json(default_source: &str, default_sink: &str) -> Option<Vec<AudioSource>> {
    let output = Command::new("pactl")
        .args(["-f", "json", "list", "sources"])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let list: Vec<serde_json::Value> = serde_json::from_slice(&output.stdout).ok()?;
    let mut sources = Vec::new();
    for item in list {
        let Some(id) = item.get("name").and_then(|value| value.as_str()) else {
            continue;
        };
        if id.is_empty() {
            continue;
        }
        let description = item
            .get("description")
            .and_then(|value| value.as_str())
            .unwrap_or("");
        let monitor_source = item
            .get("monitor_source")
            .and_then(|value| value.as_str())
            .unwrap_or("");
        let kind = if !monitor_source.is_empty() || id.ends_with(".monitor") {
            "monitor"
        } else {
            "mic"
        };
        let default = if kind == "monitor" {
            !default_sink.is_empty() && monitor_source == default_sink
        } else {
            !default_source.is_empty() && id == default_source
        };
        sources.push(AudioSource {
            id: id.to_string(),
            label: friendly_label(description, id, kind),
            kind: kind.into(),
            state: item
                .get("state")
                .and_then(|value| value.as_str())
                .unwrap_or("")
                .to_string(),
            default,
            description: description.to_string(),
        });
    }
    Some(sources)
}
fn friendly_label(description: &str, id: &str, kind: &str) -> String {
    let mut label = description.trim();
    for prefix in ["Monitor of ", "Monitor de "] {
        if let Some(rest) = label.strip_prefix(prefix) {
            label = rest;
            break;
        }
    }
    if label.is_empty() {
        if kind == "monitor" {
            id.trim_end_matches(".monitor").to_string()
        } else {
            id.to_string()
        }
    } else {
        label.to_string()
    }
}
fn pactl_text(args: &[&str]) -> String {
    Command::new("pactl")
        .args(args)
        .output()
        .ok()
        .filter(|output| output.status.success())
        .map(|output| String::from_utf8_lossy(&output.stdout).trim().to_string())
        .unwrap_or_default()
}
pub fn test(id: &str, seconds: u64) -> Result<AudioTest> {
    let id = id.trim();
    if id.is_empty() {
        bail!("falta el identificador del dispositivo");
    }
    let seconds = seconds.clamp(1, 10);
    let output = Command::new("timeout")
        .args([
            "-s",
            "INT",
            &seconds.to_string(),
            "parec",
            "--device",
            id,
            "--format=s16le",
            "--rate=48000",
            "--channels=1",
            "--raw",
        ])
        .output()
        .context("ejecutando parec (¿está instalado pulseaudio-utils?)")?;
    let data = output.stdout;
    if data.len() < 2 {
        let detail = String::from_utf8_lossy(&output.stderr);
        let detail = detail.trim();
        if detail.is_empty() {
            bail!("no se recibió audio de {id}");
        }
        bail!("no se recibió audio de {id}: {detail}");
    }
    let mut peak: f64 = 0.0;
    let mut sum: f64 = 0.0;
    let mut count: usize = 0;
    for chunk in data.chunks_exact(2) {
        let sample = i16::from_le_bytes([chunk[0], chunk[1]]) as f64 / 32768.0;
        peak = peak.max(sample.abs());
        sum += sample * sample;
        count += 1;
    }
    let rms = (sum / count.max(1) as f64).sqrt();
    let to_db = |value: f64| {
        if value <= 0.0 {
            -120.0
        } else {
            (20.0 * value.log10()).clamp(-120.0, 0.0)
        }
    };
    Ok(AudioTest {
        peak_db: (to_db(peak) * 10.0).round() / 10.0,
        rms_db: (to_db(rms) * 10.0).round() / 10.0,
        samples: count,
    })
}
