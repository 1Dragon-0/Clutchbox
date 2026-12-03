use crate::config::{Config, Hotkeys};
use crate::paths;
use anyhow::{bail, Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;
use zbus::blocking::{Connection, MessageIterator, Proxy};
use zbus::zvariant::{DynamicType, ObjectPath, OwnedObjectPath, OwnedValue};

const DEST: &str = "org.freedesktop.portal.Desktop";
const PATH: &str = "/org/freedesktop/portal/desktop";
const REGISTRY: &str = "org.freedesktop.host.portal.Registry";
const SHORTCUTS: &str = "org.freedesktop.portal.GlobalShortcuts";
const REQUEST: &str = "org.freedesktop.portal.Request";
const ACTIONS: [ShortcutAction; 3] = [
    ShortcutAction::Clip,
    ShortcutAction::Record,
    ShortcutAction::Buffer,
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ShortcutAction {
    Clip,
    Record,
    Buffer,
}

impl ShortcutAction {
    pub fn id(self) -> &'static str {
        match self {
            Self::Clip => "clip",
            Self::Record => "record",
            Self::Buffer => "buffer",
        }
    }

    fn description(self) -> &'static str {
        match self {
            Self::Clip => "Guardar clip",
            Self::Record => "Grabar o detener",
            Self::Buffer => "Activar o parar el buffer",
        }
    }

    fn trigger(self, hotkeys: &Hotkeys) -> &str {
        match self {
            Self::Clip => &hotkeys.clip,
            Self::Record => &hotkeys.record,
            Self::Buffer => &hotkeys.buffer,
        }
    }

    fn from_id(id: &str) -> Option<Self> {
        match id {
            "clip" => Some(Self::Clip),
            "record" => Some(Self::Record),
            "buffer" => Some(Self::Buffer),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ShortcutStatus {
    pub backend: String,
    pub portal: bool,
    pub hyprland: bool,
    pub detail: String,
    pub hotkeys: Hotkeys,
}

impl Default for ShortcutStatus {
    fn default() -> Self {
        Self {
            backend: "unavailable".into(),
            portal: false,
            hyprland: is_hyprland(),
            detail: "el daemon no inició los atajos".into(),
            hotkeys: Hotkeys::default(),
        }
    }
}

#[derive(Default, Serialize, Deserialize)]
struct Applied {
    triggers: Vec<String>,
}

pub struct Shortcuts {
    status: Arc<Mutex<ShortcutStatus>>,
    control: Arc<Mutex<Option<Sender<Hotkeys>>>>,
    desired: Arc<Mutex<Hotkeys>>,
}

impl Shortcuts {
    pub fn start<F>(handler: F) -> Self
    where
        F: Fn(ShortcutAction) + Send + Sync + 'static,
    {
        let hotkeys = Config::load().hotkeys;
        let status = Arc::new(Mutex::new(ShortcutStatus {
            backend: "starting".into(),
            portal: false,
            hyprland: is_hyprland(),
            detail: String::new(),
            hotkeys: hotkeys.clone(),
        }));
        let control = Arc::new(Mutex::new(None));
        let desired = Arc::new(Mutex::new(hotkeys.clone()));
        let shared = Arc::clone(&status);
        let control_slot = Arc::clone(&control);
        let wanted = Arc::clone(&desired);
        let handler = Arc::new(handler);
        thread::spawn(move || {
            if let Err(error) = run_portal(hotkeys, shared.clone(), control_slot, wanted, handler) {
                let mut guard = lock(&shared);
                guard.backend = "unavailable".into();
                guard.portal = false;
                guard.detail = format!("{error:#}");
            }
        });
        Self {
            status,
            control,
            desired,
        }
    }

    pub fn status(&self) -> ShortcutStatus {
        lock(&self.status).clone()
    }

    pub fn apply(&self, hotkeys: &Hotkeys) -> Result<()> {
        *lock(&self.desired) = hotkeys.clone();
        {
            let mut guard = lock(&self.status);
            guard.hotkeys = hotkeys.clone();
        }
        if is_hyprland() {
            apply_hyprland(hotkeys)?;
            let mut guard = lock(&self.status);
            if guard.portal {
                guard.backend = "hyprland".into();
            }
            return Ok(());
        }
        if let Some(sender) = lock(&self.control).as_ref() {
            let _ = sender.send(hotkeys.clone());
        }
        Ok(())
    }

    pub fn shutdown(&self) {
        if is_hyprland() {
            let _ = clear_hyprland();
        }
    }
}

fn lock<T>(value: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    value
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

pub fn is_hyprland() -> bool {
    std::env::var_os("HYPRLAND_INSTANCE_SIGNATURE").is_some()
        || std::env::var("XDG_CURRENT_DESKTOP")
            .map(|value| value.to_lowercase().contains("hyprland"))
            .unwrap_or(false)
}

fn applied_path() -> PathBuf {
    paths::state_dir().join("shortcuts.json")
}

fn read_applied() -> Applied {
    fs::read_to_string(applied_path())
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

fn write_applied(applied: &Applied) -> Result<()> {
    let path = applied_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(&path, serde_json::to_vec_pretty(applied)?)
        .with_context(|| format!("guardando {}", path.display()))
}

fn lua_string(value: &str) -> String {
    let mut out = String::with_capacity(value.len() + 2);
    out.push('"');
    for ch in value.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            _ => out.push(ch),
        }
    }
    out.push('"');
    out
}

fn eval(code: &str) -> Result<()> {
    let output = Command::new("hyprctl")
        .arg("eval")
        .arg(code)
        .output()
        .context("ejecutando hyprctl (¿Hyprland está disponible?)")?;
    if !output.status.success() {
        bail!(
            "hyprctl eval falló: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        );
    }
    let stdout = String::from_utf8_lossy(&output.stdout);
    if stdout.trim() != "ok" {
        bail!("hyprctl eval devolvió: {}", stdout.trim());
    }
    Ok(())
}

fn unbind(trigger: &str) {
    let _ = eval(&format!("hl.unbind({})", lua_string(trigger)));
}

fn clear_hyprland() -> Result<()> {
    let applied = read_applied();
    for trigger in &applied.triggers {
        unbind(trigger);
    }
    write_applied(&Applied::default())
}

pub fn apply_hyprland(hotkeys: &Hotkeys) -> Result<()> {
    if !is_hyprland() {
        return Ok(());
    }
    clear_hyprland().ok();
    let mut applied = Applied::default();
    for action in ACTIONS {
        let trigger = action.trigger(hotkeys).trim();
        if trigger.is_empty() {
            continue;
        }
        unbind(trigger);
        let code = format!(
            "hl.bind({}, hl.dsp.global({}), {{ description = {} }})",
            lua_string(trigger),
            lua_string(&format!("{}:{}", paths::APP_ID, action.id())),
            lua_string(&format!("ClutchBox: {}", action.description())),
        );
        eval(&code).with_context(|| format!("aplicando el atajo {}", action.id()))?;
        applied.triggers.push(trigger.to_string());
    }
    write_applied(&applied)
}

fn parse_trigger(trigger: &str) -> Option<(u64, String)> {
    let mut modmask = 0u64;
    let mut parts = trigger
        .split('+')
        .map(str::trim)
        .filter(|part| !part.is_empty());
    let mut key = String::new();
    for part in parts.by_ref() {
        let upper = part.to_uppercase();
        let bit = match upper.as_str() {
            "SHIFT" => 1,
            "CAPS" | "CAPSLOCK" => 2,
            "CTRL" | "CONTROL" => 4,
            "ALT" | "MOD1" => 8,
            "MOD2" => 16,
            "MOD3" => 32,
            "SUPER" | "META" | "LOGO" | "MOD4" => 64,
            "MOD5" => 128,
            _ => {
                key = part.to_string();
                break;
            }
        };
        modmask |= bit;
    }
    if key.is_empty() {
        key = parts.next()?.to_string();
    }
    Some((modmask, key))
}

fn hyprland_ready(hotkeys: &Hotkeys) -> bool {
    let Ok(output) = Command::new("hyprctl").args(["binds", "-j"]).output() else {
        return false;
    };
    if !output.status.success() {
        return false;
    }
    let Ok(binds) = serde_json::from_slice::<Vec<serde_json::Value>>(&output.stdout) else {
        return false;
    };
    for action in ACTIONS {
        let description = format!("ClutchBox: {}", action.description());
        if !binds.iter().any(|bind| {
            bind.get("description").and_then(|value| value.as_str()) == Some(description.as_str())
        }) {
            return false;
        }
        let trigger = action.trigger(hotkeys).trim();
        if trigger.is_empty() {
            continue;
        }
        let Some((modmask, key)) = parse_trigger(trigger) else {
            return false;
        };
        let count = binds
            .iter()
            .filter(|bind| {
                let bind_key = bind.get("key").and_then(|value| value.as_str());
                let bind_mods = bind.get("modmask").and_then(|value| value.as_u64());
                bind_key
                    .map(|value| value.eq_ignore_ascii_case(&key))
                    .unwrap_or(false)
                    && bind_mods == Some(modmask)
            })
            .count();
        if count > 1 {
            return false;
        }
    }
    true
}

fn sender_token(conn: &Connection) -> String {
    conn.unique_name()
        .map(|name| name.as_str().trim_start_matches(':').replace('.', "_"))
        .unwrap_or_else(|| "0".into())
}

fn request_path(conn: &Connection, token: &str) -> String {
    format!(
        "/org/freedesktop/portal/desktop/request/{}/{}",
        sender_token(conn),
        token
    )
}

fn unique_token(prefix: &str) -> String {
    use std::sync::atomic::{AtomicU64, Ordering};
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let n = COUNTER.fetch_add(1, Ordering::Relaxed);
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    format!("clutchbox_{prefix}_{stamp}_{n}")
}

fn wait_response(mut signals: MessageIterator, timeout: Duration) -> Result<zbus::Message> {
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        let message = signals.next();
        let _ = tx.send(message);
    });
    match rx.recv_timeout(timeout) {
        Ok(Some(Ok(message))) => Ok(message),
        Ok(Some(Err(error))) => Err(error).context("leyendo la respuesta del portal"),
        Ok(None) => bail!("el portal cerró sin responder"),
        Err(_) => bail!("el portal no respondió a tiempo"),
    }
}

fn response_rule(path: &str) -> Result<zbus::MatchRule<'static>> {
    use zbus::message::Type;
    let rule = zbus::MatchRule::builder()
        .msg_type(Type::Signal)
        .interface(REQUEST)?
        .member("Response")?
        .path(path.to_string())?
        .build();
    Ok(rule.into_owned())
}

fn call_request<B>(
    conn: &Connection,
    proxy: &Proxy<'_>,
    method: &str,
    body: B,
    token: &str,
) -> Result<HashMap<String, OwnedValue>>
where
    B: serde::Serialize + DynamicType,
{
    let expected = request_path(conn, token);
    let signals = MessageIterator::for_match_rule(response_rule(&expected)?, conn, Some(8))
        .with_context(|| format!("escuchando la respuesta de {method}"))?;
    let returned: OwnedObjectPath = proxy
        .call(method, &body)
        .with_context(|| format!("llamando a GlobalShortcuts.{method}"))?;
    let signals = if returned.as_str() != expected {
        MessageIterator::for_match_rule(response_rule(returned.as_str())?, conn, Some(8))?
    } else {
        signals
    };
    let message = wait_response(signals, Duration::from_secs(120))?;
    let (code, results): (u32, HashMap<String, OwnedValue>) = message
        .body()
        .deserialize()
        .context("respuesta del portal inválida")?;
    match code {
        0 => Ok(results),
        1 => bail!("permiso de atajos cancelado en el portal"),
        2 => bail!("el portal rechazó la petición de atajos"),
        other => bail!("el portal devolvió un error (código {other})"),
    }
}

fn ov_str(text: &str) -> OwnedValue {
    zbus::zvariant::Str::from(text).into()
}

fn option(token: String) -> HashMap<String, OwnedValue> {
    let mut options: HashMap<String, OwnedValue> = HashMap::new();
    options.insert("handle_token".to_string(), ov_str(&token));
    options
}

fn get_object_path(results: &HashMap<String, OwnedValue>, key: &str) -> Option<String> {
    let value = results.get(key)?;
    if let Some(path) = value
        .try_clone()
        .ok()
        .and_then(|value| OwnedObjectPath::try_from(value).ok())
    {
        return Some(path.as_str().to_string());
    }
    value
        .try_clone()
        .ok()
        .and_then(|value| String::try_from(value).ok())
}

fn listen(conn: Connection, handler: Arc<dyn Fn(ShortcutAction) + Send + Sync>) -> Result<()> {
    use zbus::message::Type;
    let rule = zbus::MatchRule::builder()
        .msg_type(Type::Signal)
        .interface(SHORTCUTS)?
        .member("Activated")?
        .build();
    let mut signals = MessageIterator::for_match_rule(rule, &conn, Some(64))
        .context("escuchando los atajos del portal")?;
    for message in signals.by_ref() {
        let Ok(message) = message else {
            continue;
        };
        let Ok((_, id, _, _)) =
            message
                .body()
                .deserialize::<(OwnedObjectPath, String, u64, HashMap<String, OwnedValue>)>()
        else {
            continue;
        };
        if let Some(action) = ShortcutAction::from_id(&id) {
            handler(action);
        }
    }
    Ok(())
}

fn run_portal(
    hotkeys: Hotkeys,
    status: Arc<Mutex<ShortcutStatus>>,
    control: Arc<Mutex<Option<Sender<Hotkeys>>>>,
    desired: Arc<Mutex<Hotkeys>>,
    handler: Arc<dyn Fn(ShortcutAction) + Send + Sync>,
) -> Result<()> {
    let conn = Connection::session().context("conectando con el bus de sesión")?;
    let registry = Proxy::new(&conn, DEST, PATH, REGISTRY)
        .context("el registro de aplicaciones del portal no está disponible")?;
    let empty: HashMap<String, OwnedValue> = HashMap::new();
    registry
        .call::<_, _, ()>("Register", &(paths::APP_ID, empty))
        .with_context(|| {
            format!(
                "registrando {} como aplicación del portal (¿falta clutchbox.desktop?)",
                paths::APP_ID
            )
        })?;
    let proxy = Proxy::new(&conn, DEST, PATH, SHORTCUTS)
        .context("el portal GlobalShortcuts no está disponible")?;
    let version = proxy.get_property::<u32>("version").unwrap_or(1);
    let token = unique_token("create");
    let mut create_options = option(token.clone());
    create_options.insert(
        "session_handle_token".to_string(),
        ov_str(&unique_token("session")),
    );
    let created = call_request(&conn, &proxy, "CreateSession", (&create_options,), &token)?;
    let session = get_object_path(&created, "session_handle")
        .context("el portal no devolvió la sesión de atajos")?;
    let session = OwnedObjectPath::from(
        ObjectPath::try_from(session.as_str())
            .with_context(|| format!("sesión inválida: {session}"))?,
    );
    let mut shortcuts: Vec<(&str, HashMap<String, OwnedValue>)> = Vec::new();
    for action in ACTIONS {
        let trigger = action.trigger(&hotkeys).trim();
        let mut props: HashMap<String, OwnedValue> = HashMap::new();
        props.insert("description".to_string(), ov_str(action.description()));
        if !trigger.is_empty() {
            props.insert("preferred_trigger".to_string(), ov_str(trigger));
        }
        shortcuts.push((action.id(), props));
    }
    let token = unique_token("bind");
    let options = option(token.clone());
    let bound = call_request(
        &conn,
        &proxy,
        "BindShortcuts",
        (&session, &shortcuts, "", &options),
        &token,
    )?;
    let count = bound
        .get("shortcuts")
        .and_then(|value| value.try_clone().ok())
        .and_then(|value| Vec::<(String, HashMap<String, OwnedValue>)>::try_from(value).ok())
        .map(|items| items.len())
        .unwrap_or(0);
    {
        let mut guard = lock(&status);
        guard.portal = true;
        guard.backend = if is_hyprland() {
            "hyprland".into()
        } else {
            "portal".into()
        };
        guard.detail = if count == 0 {
            "el portal no concedió ningún atajo".into()
        } else {
            format!("{count} atajo(s) registrados en el portal")
        };
    }
    if is_hyprland() {
        let wanted = lock(&desired).clone();
        if let Err(error) = apply_hyprland(&wanted) {
            let mut guard = lock(&status);
            guard.detail = format!("{error:#}");
        }
    }
    let (tx, rx) = mpsc::channel::<Hotkeys>();
    *lock(&control) = Some(tx);
    {
        let conn = conn.clone();
        let handler = Arc::clone(&handler);
        thread::spawn(move || {
            let _ = listen(conn, handler);
        });
    }
    loop {
        match rx.recv_timeout(Duration::from_secs(10)) {
            Ok(_) => {
                if !is_hyprland() && version >= 2 {
                    let options: HashMap<String, OwnedValue> = HashMap::new();
                    if let Err(error) =
                        proxy.call::<_, _, ()>("ConfigureShortcuts", &(&session, "", options))
                    {
                        let mut guard = lock(&status);
                        guard.detail = format!("no se pudo abrir la configuración: {error}");
                    }
                }
            }
            Err(RecvTimeoutError::Timeout) => {
                if is_hyprland() {
                    let wanted = lock(&desired).clone();
                    if !hyprland_ready(&wanted) {
                        let _ = apply_hyprland(&wanted);
                    }
                }
            }
            Err(RecvTimeoutError::Disconnected) => return Ok(()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_hyprland_triggers() {
        assert_eq!(parse_trigger("SUPER + ALT + F8"), Some((72, "F8".into())));
        assert_eq!(parse_trigger("Ctrl+Shift+A"), Some((5, "A".into())));
        assert_eq!(parse_trigger("F10"), Some((0, "F10".into())));
        assert_eq!(parse_trigger("SUPER"), None);
    }

    #[test]
    fn escapes_lua_strings() {
        assert_eq!(lua_string("SUPER + ALT + F8"), "\"SUPER + ALT + F8\"");
        assert_eq!(lua_string("a\"b\\c"), "\"a\\\"b\\\\c\"");
    }
}
