use std::process::{Command, Stdio};
pub fn send(summary: &str, body: &str, urgency: &str) {
    let summary = summary.to_string();
    let body = body.to_string();
    let urgency = urgency.to_string();
    std::thread::spawn(move || {
        let _ = Command::new("notify-send")
            .args([
                "-a",
                "ClutchBox",
                "-i",
                "clutchbox",
                "-u",
                &urgency,
                "-t",
                "4500",
                "-h",
                "string:x-canonical-private-synchronous:clutchbox",
                &summary,
                &body,
            ])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    });
}
pub fn clip_saved(language: &str, title: &str, duration: &str, size: &str, path: &str) {
    send(
        crate::i18n::strings(language).clip_saved,
        &format!("{title} · {duration} · {size}\n{path}"),
        "normal",
    );
}
pub fn clip_failed(language: &str, error: &str) {
    send(crate::i18n::strings(language).clip_failed, error, "normal");
}
