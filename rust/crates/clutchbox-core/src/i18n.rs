pub struct Strings {
    pub clip_saved: &'static str,
    pub clip_failed: &'static str,
    pub session_saved: &'static str,
    pub recording: &'static str,
    pub session_started: &'static str,
    pub trim_ready: &'static str,
    pub buffer_on: &'static str,
    pub buffer_off: &'static str,
    pub desktop: &'static str,
    pub tray_open: &'static str,
    pub tray_save_clip: &'static str,
    pub tray_record: &'static str,
    pub tray_stop_record: &'static str,
    pub tray_buffer_on: &'static str,
    pub tray_buffer_off: &'static str,
    pub tray_quit: &'static str,
    pub status_recording: &'static str,
    pub status_buffer: &'static str,
    pub status_off: &'static str,
    pub status_offline: &'static str,
    pub tip_recording: &'static str,
    pub tip_buffer: &'static str,
    pub tip_off: &'static str,
    pub tip_offline: &'static str,
    pub community_title: &'static str,
}
pub const ES: Strings = Strings {
    clip_saved: "Clip guardado",
    clip_failed: "No se pudo guardar el clip",
    session_saved: "Sesión guardada",
    recording: "Grabando",
    session_started: "Sesión iniciada: {game}",
    trim_ready: "Recorte listo",
    buffer_on: "Buffer de repetición activo.",
    buffer_off: "Buffer de repetición desactivado.",
    desktop: "Escritorio",
    tray_open: "Abrir ClutchBox",
    tray_save_clip: "Guardar clip",
    tray_record: "Grabar sesión",
    tray_stop_record: "Detener grabación",
    tray_buffer_on: "Activar buffer",
    tray_buffer_off: "Detener buffer",
    tray_quit: "Salir",
    status_recording: "Grabando · {source}",
    status_buffer: "Buffer activo · {source}",
    status_off: "Buffer apagado",
    status_offline: "Sin conexión",
    tip_recording: "ClutchBox — Grabando {source}",
    tip_buffer: "ClutchBox — Buffer activo · {source}",
    tip_off: "ClutchBox — Buffer apagado",
    tip_offline: "ClutchBox — sin conexión",
    community_title: "Medal.tv (externo) — ClutchBox",
};
pub const EN: Strings = Strings {
    clip_saved: "Clip saved",
    clip_failed: "Could not save the clip",
    session_saved: "Session saved",
    recording: "Recording",
    session_started: "Session started: {game}",
    trim_ready: "Edit ready",
    buffer_on: "Replay buffer enabled.",
    buffer_off: "Replay buffer disabled.",
    desktop: "Desktop",
    tray_open: "Open ClutchBox",
    tray_save_clip: "Save clip",
    tray_record: "Record session",
    tray_stop_record: "Stop recording",
    tray_buffer_on: "Enable buffer",
    tray_buffer_off: "Disable buffer",
    tray_quit: "Quit",
    status_recording: "Recording · {source}",
    status_buffer: "Buffer active · {source}",
    status_off: "Buffer off",
    status_offline: "Offline",
    tip_recording: "ClutchBox — Recording {source}",
    tip_buffer: "ClutchBox — Buffer active · {source}",
    tip_off: "ClutchBox — Buffer off",
    tip_offline: "ClutchBox — offline",
    community_title: "Medal.tv (external) — ClutchBox",
};
pub const RU: Strings = Strings {
    clip_saved: "Клип сохранён",
    clip_failed: "Не удалось сохранить клип",
    session_saved: "Сессия сохранена",
    recording: "Запись",
    session_started: "Сессия начата: {game}",
    trim_ready: "Обрезка готова",
    buffer_on: "Буфер повтора включён.",
    buffer_off: "Буфер повтора выключен.",
    desktop: "Рабочий стол",
    tray_open: "Открыть ClutchBox",
    tray_save_clip: "Сохранить клип",
    tray_record: "Записать сессию",
    tray_stop_record: "Остановить запись",
    tray_buffer_on: "Включить буфер",
    tray_buffer_off: "Выключить буфер",
    tray_quit: "Выход",
    status_recording: "Запись · {source}",
    status_buffer: "Буфер активен · {source}",
    status_off: "Буфер выключен",
    status_offline: "Нет связи",
    tip_recording: "ClutchBox — Запись {source}",
    tip_buffer: "ClutchBox — Буфер активен · {source}",
    tip_off: "ClutchBox — Буфер выключен",
    tip_offline: "ClutchBox — нет связи",
    community_title: "Medal.tv (внешний) — ClutchBox",
};
pub fn normalize(language: &str) -> &'static str {
    match language.trim().to_lowercase().split(['-', '_']).next() {
        Some("en") => "en",
        Some("ru") => "ru",
        _ => "es",
    }
}
pub fn strings(language: &str) -> &'static Strings {
    match normalize(language) {
        "en" => &EN,
        "ru" => &RU,
        _ => &ES,
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn normalizes_language_codes() {
        assert_eq!(normalize("ES"), "es");
        assert_eq!(normalize("en-US"), "en");
        assert_eq!(normalize("ru_RU"), "ru");
        assert_eq!(normalize("de"), "es");
        assert_eq!(normalize(""), "es");
    }
    #[test]
    fn every_language_has_its_own_texts() {
        assert_eq!(strings("es").tray_quit, "Salir");
        assert_eq!(strings("en").tray_quit, "Quit");
        assert_eq!(strings("ru").tray_quit, "Выход");
    }
}
