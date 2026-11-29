use anyhow::{anyhow, bail, Result};
use serde_json::Value;
use std::collections::HashSet;
use std::env;
use std::process::Command;
use std::sync::Mutex;
use wayland_client::{
    event_created_child,
    globals::{registry_queue_init, GlobalListContents},
    protocol::wl_registry,
    Connection, Dispatch, Proxy, QueueHandle,
};
use wayland_protocols_plasma::plasma_window_management::client::{
    org_kde_plasma_window::{self, OrgKdePlasmaWindow},
    org_kde_plasma_window_management::{
        self, OrgKdePlasmaWindowManagement, State as PlasmaStateFlag,
    },
};
use wayland_protocols_wlr::foreign_toplevel::v1::client::{
    zwlr_foreign_toplevel_handle_v1::{self, State as WlrStateFlag, ZwlrForeignToplevelHandleV1},
    zwlr_foreign_toplevel_manager_v1::{self, ZwlrForeignToplevelManagerV1},
};
#[derive(Debug, Clone, serde::Serialize)]
pub struct ActiveWindow {
    pub class: String,
    pub title: String,
    pub pid: Option<u32>,
    pub fullscreen: Option<bool>,
    pub backend: &'static str,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Backend {
    Hyprland,
    WlrToplevel,
    Plasma,
    Kdotool,
    Sway,
    X11,
    GnomeExtension,
    GnomeEval,
}
impl Backend {
    fn label(self) -> &'static str {
        match self {
            Backend::Hyprland => "hyprland",
            Backend::WlrToplevel => "wayland",
            Backend::Plasma => "kwin",
            Backend::Kdotool => "kdotool",
            Backend::Sway => "sway",
            Backend::X11 => "x11",
            Backend::GnomeExtension => "gnome",
            Backend::GnomeEval => "gnome-eval",
        }
    }
    fn query(self) -> Result<Option<ActiveWindow>> {
        match self {
            Backend::Hyprland => hyprland(),
            Backend::WlrToplevel => wlr_toplevel(),
            Backend::Plasma => plasma_window(),
            Backend::Kdotool => kdotool(),
            Backend::Sway => sway(),
            Backend::X11 => x11(),
            Backend::GnomeExtension => gnome_extension(),
            Backend::GnomeEval => gnome_eval(),
        }
    }
}
static BACKEND: Mutex<Option<Backend>> = Mutex::new(None);
fn run(program: &str, args: &[&str]) -> Result<String> {
    let output = match Command::new("timeout")
        .arg("3")
        .arg(program)
        .args(args)
        .output()
    {
        Ok(output) => output,
        Err(_) => Command::new(program)
            .args(args)
            .output()
            .map_err(|error| anyhow!("no se pudo ejecutar {program}: {error}"))?,
    };
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        bail!("{program} falló: {}", stderr.trim());
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}
fn forced_backends(forced: &str) -> Option<Vec<Backend>> {
    let list = match forced {
        "none" | "off" | "disabled" => vec![],
        "hyprland" | "hyprctl" => vec![Backend::Hyprland],
        "wayland" | "wlr" | "foreign-toplevel" => vec![Backend::WlrToplevel],
        "kwin" | "kde" | "plasma" => vec![Backend::Plasma, Backend::Kdotool],
        "kdotool" => vec![Backend::Kdotool],
        "sway" | "i3" => vec![Backend::Sway],
        "x11" => vec![Backend::X11],
        "gnome" => vec![Backend::GnomeExtension, Backend::GnomeEval],
        _ => return None,
    };
    Some(list)
}
fn push(list: &mut Vec<Backend>, backend: Backend) {
    if !list.contains(&backend) {
        list.push(backend);
    }
}
fn candidates() -> Vec<Backend> {
    let desktop = env::var("XDG_CURRENT_DESKTOP")
        .unwrap_or_default()
        .to_lowercase();
    let wayland = env::var_os("WAYLAND_DISPLAY").is_some();
    let mut list = Vec::new();
    if desktop.contains("hyprland") || env::var_os("HYPRLAND_INSTANCE_SIGNATURE").is_some() {
        push(&mut list, Backend::Hyprland);
    }
    if wayland {
        if desktop.contains("kde") || desktop.contains("plasma") {
            push(&mut list, Backend::Plasma);
            push(&mut list, Backend::Kdotool);
        } else if desktop.contains("gnome") || desktop.contains("unity") {
            push(&mut list, Backend::GnomeExtension);
            push(&mut list, Backend::GnomeEval);
        }
        push(&mut list, Backend::WlrToplevel);
        if desktop.contains("sway") || env::var_os("SWAYSOCK").is_some() {
            push(&mut list, Backend::Sway);
        }
    }
    if env::var_os("DISPLAY").is_some() {
        push(&mut list, Backend::X11);
    }
    if list.is_empty() {
        push(&mut list, Backend::X11);
    }
    list
}
pub fn active_window(forced: &str) -> Option<ActiveWindow> {
    if let Some(list) = forced_backends(forced) {
        for backend in list {
            if let Ok(window) = backend.query() {
                return window;
            }
        }
        return None;
    }
    let list = candidates();
    let mut cached = BACKEND
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    if let Some(backend) = *cached {
        match backend.query() {
            Ok(window) => return window,
            Err(_) => *cached = None,
        }
    }
    for backend in list {
        match backend.query() {
            Ok(window) => {
                *cached = Some(backend);
                return window;
            }
            Err(_) => continue,
        }
    }
    None
}
pub fn backend_label(forced: &str) -> String {
    if let Some(list) = forced_backends(forced) {
        return list
            .first()
            .map(|backend| backend.label().to_string())
            .unwrap_or_else(|| "ninguno".into());
    }
    let cached = *BACKEND
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner());
    if let Some(backend) = cached {
        return backend.label().to_string();
    }
    let _ = active_window(forced);
    BACKEND
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .map(|backend| backend.label().to_string())
        .unwrap_or_else(|| "ninguno".into())
}
fn hyprland() -> Result<Option<ActiveWindow>> {
    let output = run("hyprctl", &["-j", "activewindow"])?;
    let window: Value = serde_json::from_str(&output)?;
    let Some(object) = window.as_object() else {
        return Ok(None);
    };
    if object.is_empty() {
        return Ok(None);
    }
    let class = object
        .get("class")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_string();
    let title = object
        .get("title")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_string();
    if class.is_empty() && title.is_empty() {
        return Ok(None);
    }
    let pid = object
        .get("pid")
        .and_then(Value::as_u64)
        .map(|pid| pid as u32);
    let fullscreen = match object.get("fullscreen").and_then(Value::as_i64) {
        Some(level) if level >= 2 => Some(true),
        Some(1) => Some(false),
        Some(_) => Some(hypr_covers_monitor(&window)),
        None => Some(hypr_covers_monitor(&window)),
    };
    Ok(Some(ActiveWindow {
        class,
        title,
        pid,
        fullscreen,
        backend: "hyprland",
    }))
}
fn hypr_covers_monitor(window: &Value) -> bool {
    let monitor_id = window.get("monitor").and_then(Value::as_i64);
    let size = window.get("size").and_then(Value::as_array);
    let at = window.get("at").and_then(Value::as_array);
    let (Some(monitor_id), Some(size), Some(at)) = (monitor_id, size, at) else {
        return false;
    };
    if size.len() != 2 || at.len() != 2 {
        return false;
    }
    let Ok(monitors) = run("hyprctl", &["-j", "monitors"]) else {
        return false;
    };
    let Ok(monitors) = serde_json::from_str::<Value>(&monitors) else {
        return false;
    };
    let Some(monitors) = monitors.as_array() else {
        return false;
    };
    let Some(monitor) = monitors
        .iter()
        .find(|monitor| monitor.get("id").and_then(Value::as_i64) == Some(monitor_id))
    else {
        return false;
    };
    let width = size[0].as_i64().unwrap_or(0);
    let height = size[1].as_i64().unwrap_or(0);
    let x = at[0].as_i64().unwrap_or(0);
    let y = at[1].as_i64().unwrap_or(0);
    let monitor_width = monitor.get("width").and_then(Value::as_i64).unwrap_or(0);
    let monitor_height = monitor.get("height").and_then(Value::as_i64).unwrap_or(0);
    let monitor_x = monitor.get("x").and_then(Value::as_i64).unwrap_or(0);
    let monitor_y = monitor.get("y").and_then(Value::as_i64).unwrap_or(0);
    width >= (monitor_width as f64 * 0.97) as i64
        && height >= (monitor_height as f64 * 0.97) as i64
        && (x - monitor_x).abs() <= 8
        && (y - monitor_y).abs() <= 8
}
#[derive(Default)]
struct WlrToplevelData {
    title: String,
    app_id: String,
    activated: bool,
    fullscreen: bool,
    minimized: bool,
    closed: bool,
}
type WlrToplevelSlot = std::sync::Arc<Mutex<WlrToplevelData>>;
#[derive(Default)]
struct WlrState {
    toplevels: Vec<ZwlrForeignToplevelHandleV1>,
}
impl Dispatch<wl_registry::WlRegistry, GlobalListContents> for WlrState {
    fn event(
        _: &mut Self,
        _: &wl_registry::WlRegistry,
        _: wl_registry::Event,
        _: &GlobalListContents,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}
impl Dispatch<ZwlrForeignToplevelManagerV1, ()> for WlrState {
    fn event(
        state: &mut Self,
        _: &ZwlrForeignToplevelManagerV1,
        event: zwlr_foreign_toplevel_manager_v1::Event,
        _: &(),
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        if let zwlr_foreign_toplevel_manager_v1::Event::Toplevel { toplevel } = event {
            state.toplevels.push(toplevel);
        }
    }
    event_created_child!(
        WlrState, ZwlrForeignToplevelManagerV1,
        [zwlr_foreign_toplevel_manager_v1::EVT_TOPLEVEL_OPCODE =>
        (ZwlrForeignToplevelHandleV1, WlrToplevelSlot::default()),]
    );
}
impl Dispatch<ZwlrForeignToplevelHandleV1, WlrToplevelSlot> for WlrState {
    fn event(
        _: &mut Self,
        _: &ZwlrForeignToplevelHandleV1,
        event: zwlr_foreign_toplevel_handle_v1::Event,
        data: &WlrToplevelSlot,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        use zwlr_foreign_toplevel_handle_v1::Event;
        let mut data = data.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        match event {
            Event::Title { title } => data.title = title,
            Event::AppId { app_id } => data.app_id = app_id,
            Event::State { state } => {
                let has = |flag: WlrStateFlag| state.contains(&(flag as u8));
                data.activated = has(WlrStateFlag::Activated);
                data.fullscreen = has(WlrStateFlag::Fullscreen);
                data.minimized = has(WlrStateFlag::Minimized);
            }
            Event::Closed => data.closed = true,
            _ => {}
        }
    }
}
fn wlr_toplevel() -> Result<Option<ActiveWindow>> {
    let connection =
        Connection::connect_to_env().map_err(|error| anyhow!("sin conexión Wayland: {error}"))?;
    let (globals, mut queue) = registry_queue_init::<WlrState>(&connection)?;
    let qh = queue.handle();
    let manager: ZwlrForeignToplevelManagerV1 = globals
        .bind(&qh, 1..=3, ())
        .map_err(|error| anyhow!("sin zwlr_foreign_toplevel_manager_v1: {error}"))?;
    let version = manager.version();
    let mut state = WlrState::default();
    queue.roundtrip(&mut state)?;
    queue.roundtrip(&mut state)?;
    let mut best: Option<(String, String, bool)> = None;
    for handle in &state.toplevels {
        let Some(slot) = handle.data::<WlrToplevelSlot>() else {
            continue;
        };
        let data = slot.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        if data.closed || data.minimized || !data.activated {
            continue;
        }
        let candidate = (data.title.clone(), data.app_id.clone(), data.fullscreen);
        if candidate.2 || best.is_none() {
            best = Some(candidate);
        }
    }
    drop(manager);
    match best {
        Some((title, class, fullscreen)) => Ok(Some(ActiveWindow {
            class,
            title,
            pid: None,
            fullscreen: if version >= 3 { Some(fullscreen) } else { None },
            backend: "wayland",
        })),
        None => Ok(None),
    }
}
#[derive(Default)]
struct PlasmaWindowData {
    title: String,
    app_id: String,
    flags: u32,
    pid: Option<u32>,
    unmapped: bool,
}
type PlasmaWindowSlot = std::sync::Arc<Mutex<PlasmaWindowData>>;
#[derive(Default)]
struct PlasmaState {
    windows: Vec<OrgKdePlasmaWindow>,
    seen: HashSet<u32>,
}
impl Dispatch<wl_registry::WlRegistry, GlobalListContents> for PlasmaState {
    fn event(
        _: &mut Self,
        _: &wl_registry::WlRegistry,
        _: wl_registry::Event,
        _: &GlobalListContents,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
    }
}
impl Dispatch<OrgKdePlasmaWindowManagement, ()> for PlasmaState {
    fn event(
        state: &mut Self,
        manager: &OrgKdePlasmaWindowManagement,
        event: org_kde_plasma_window_management::Event,
        _: &(),
        _: &Connection,
        qh: &QueueHandle<Self>,
    ) {
        use org_kde_plasma_window_management::Event;
        let window = match event {
            Event::WindowWithUuid { id, uuid } => {
                if !state.seen.insert(id) {
                    return;
                }
                if manager.version() >= 13 {
                    manager.get_window_by_uuid(uuid, qh, PlasmaWindowSlot::default())
                } else {
                    manager.get_window(id, qh, PlasmaWindowSlot::default())
                }
            }
            Event::Window { id } => {
                if !state.seen.insert(id) {
                    return;
                }
                manager.get_window(id, qh, PlasmaWindowSlot::default())
            }
            _ => return,
        };
        state.windows.push(window);
    }
}
impl Dispatch<OrgKdePlasmaWindow, PlasmaWindowSlot> for PlasmaState {
    fn event(
        _: &mut Self,
        _: &OrgKdePlasmaWindow,
        event: org_kde_plasma_window::Event,
        data: &PlasmaWindowSlot,
        _: &Connection,
        _: &QueueHandle<Self>,
    ) {
        use org_kde_plasma_window::Event;
        let mut data = data.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        match event {
            Event::TitleChanged { title } => data.title = title,
            Event::AppIdChanged { app_id } => data.app_id = app_id,
            Event::StateChanged { flags } => data.flags = flags,
            Event::PidChanged { pid } => data.pid = Some(pid),
            Event::Unmapped => data.unmapped = true,
            _ => {}
        }
    }
}
fn plasma_window() -> Result<Option<ActiveWindow>> {
    let connection =
        Connection::connect_to_env().map_err(|error| anyhow!("sin conexión Wayland: {error}"))?;
    let (globals, mut queue) = registry_queue_init::<PlasmaState>(&connection)?;
    let qh = queue.handle();
    let manager: OrgKdePlasmaWindowManagement = globals
        .bind(&qh, 1..=18, ())
        .map_err(|error| anyhow!("sin org_kde_plasma_window_management: {error}"))?;
    let mut state = PlasmaState::default();
    queue.roundtrip(&mut state)?;
    queue.roundtrip(&mut state)?;
    queue.roundtrip(&mut state)?;
    let active = PlasmaStateFlag::Active as u32;
    let fullscreen = PlasmaStateFlag::Fullscreen as u32;
    let mut best: Option<ActiveWindow> = None;
    for window in &state.windows {
        let Some(slot) = window.data::<PlasmaWindowSlot>() else {
            continue;
        };
        let data = slot.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
        if data.unmapped || data.flags & active == 0 {
            continue;
        }
        let candidate = ActiveWindow {
            class: data.app_id.clone(),
            title: data.title.clone(),
            pid: data.pid,
            fullscreen: Some(data.flags & fullscreen != 0),
            backend: "kwin",
        };
        if candidate.fullscreen == Some(true) || best.is_none() {
            best = Some(candidate);
        }
    }
    drop(manager);
    Ok(best)
}
fn kdotool() -> Result<Option<ActiveWindow>> {
    run("kdotool", &["--version"])?;
    let class = run("kdotool", &["getactivewindow", "getwindowclassname"]).unwrap_or_default();
    let title = run("kdotool", &["getactivewindow", "getwindowname"]).unwrap_or_default();
    let class = class.trim().to_string();
    let title = title.trim().to_string();
    if class.is_empty() && title.is_empty() {
        return Ok(None);
    }
    let pid = run("kdotool", &["getactivewindow", "getwindowpid"])
        .ok()
        .and_then(|pid| pid.trim().parse().ok());
    Ok(Some(ActiveWindow {
        class,
        title,
        pid,
        fullscreen: None,
        backend: "kdotool",
    }))
}
fn sway() -> Result<Option<ActiveWindow>> {
    let output =
        run("swaymsg", &["-t", "get_tree"]).or_else(|_| run("i3-msg", &["-t", "get_tree"]))?;
    let tree: Value = serde_json::from_str(&output)?;
    let Some(node) = find_focused(&tree) else {
        return Ok(None);
    };
    let class = node
        .get("app_id")
        .and_then(Value::as_str)
        .filter(|value| !value.is_empty())
        .or_else(|| {
            node.get("window_properties")
                .and_then(|props| props.get("class"))
                .and_then(Value::as_str)
        })
        .unwrap_or("")
        .to_string();
    let title = node
        .get("name")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    if class.is_empty() && title.is_empty() {
        return Ok(None);
    }
    let pid = node
        .get("pid")
        .and_then(Value::as_u64)
        .map(|pid| pid as u32);
    let fullscreen = node
        .get("fullscreen_mode")
        .and_then(Value::as_i64)
        .map(|mode| mode > 0);
    Ok(Some(ActiveWindow {
        class,
        title,
        pid,
        fullscreen,
        backend: "sway",
    }))
}
fn find_focused(node: &Value) -> Option<&Value> {
    if node.get("focused").and_then(Value::as_bool) == Some(true) {
        return Some(node);
    }
    for key in ["nodes", "floating_nodes"] {
        if let Some(children) = node.get(key).and_then(Value::as_array) {
            for child in children {
                if let Some(found) = find_focused(child) {
                    return Some(found);
                }
            }
        }
    }
    None
}
fn x11() -> Result<Option<ActiveWindow>> {
    if env::var_os("DISPLAY").is_none() {
        bail!("sin DISPLAY");
    }
    let root = run("xprop", &["-root", "_NET_ACTIVE_WINDOW"])?;
    let Some(id) = parse_active_window_id(&root) else {
        return Ok(None);
    };
    let props = run(
        "xprop",
        &[
            "-id",
            &id,
            "WM_CLASS",
            "_NET_WM_NAME",
            "WM_NAME",
            "_NET_WM_STATE",
            "_NET_WM_PID",
        ],
    )?;
    let class = xprop_string(&props, "WM_CLASS").unwrap_or_default();
    let title = xprop_string(&props, "_NET_WM_NAME")
        .or_else(|| xprop_string(&props, "WM_NAME"))
        .unwrap_or_default();
    if class.is_empty() && title.is_empty() {
        return Ok(None);
    }
    let fullscreen =
        xprop_prop(&props, "_NET_WM_STATE").map(|value| value.contains("_NET_WM_STATE_FULLSCREEN"));
    let pid = xprop_prop(&props, "_NET_WM_PID").and_then(|value| {
        value
            .split_whitespace()
            .last()
            .and_then(|pid| pid.parse().ok())
    });
    Ok(Some(ActiveWindow {
        class,
        title,
        pid,
        fullscreen,
        backend: "x11",
    }))
}
fn parse_active_window_id(text: &str) -> Option<String> {
    let marker = "window id #";
    let index = text.find(marker)?;
    let id = text[index + marker.len()..].split_whitespace().next()?;
    if id == "0x0" || id == "0" {
        None
    } else {
        Some(id.to_string())
    }
}
fn xprop_prop<'a>(text: &'a str, name: &str) -> Option<&'a str> {
    text.lines()
        .find(|line| line.starts_with(name))
        .and_then(|line| line.split_once('='))
        .map(|(_, value)| value.trim())
        .filter(|value| !value.starts_with("not found"))
}
fn xprop_string(text: &str, name: &str) -> Option<String> {
    let value = xprop_prop(text, name)?;
    parse_quoted_strings(value)
        .into_iter()
        .find(|value| !value.is_empty())
}
fn parse_quoted_strings(text: &str) -> Vec<String> {
    let mut result = Vec::new();
    let mut chars = text.chars();
    while let Some(character) = chars.next() {
        if character != '"' {
            continue;
        }
        let mut value = String::new();
        while let Some(character) = chars.next() {
            match character {
                '\\' => {
                    if let Some(next) = chars.next() {
                        value.push(next);
                    }
                }
                '"' => break,
                _ => value.push(character),
            }
        }
        result.push(value);
    }
    result
}
fn gdbus(method: &str, extra: &[&str]) -> Result<String> {
    let mut args = vec![
        "call",
        "--session",
        "--dest",
        "org.gnome.Shell",
        "--method",
        method,
    ];
    args.extend_from_slice(extra);
    run("gdbus", &args)
}
fn gvariant_string(text: &str) -> Option<String> {
    let start = text.find('\'')?;
    let end = text.rfind('\'')?;
    if end <= start {
        return None;
    }
    Some(unescape_gvariant(&text[start + 1..end]))
}
fn unescape_gvariant(text: &str) -> String {
    let mut result = String::with_capacity(text.len());
    let mut chars = text.chars();
    while let Some(character) = chars.next() {
        if character == '\\' {
            match chars.next() {
                Some('n') => result.push('\n'),
                Some('t') => result.push('\t'),
                Some(other) => result.push(other),
                None => break,
            }
        } else {
            result.push(character);
        }
    }
    result
}
fn parse_json_maybe_string(text: &str) -> Option<Value> {
    let value: Value = serde_json::from_str(text).ok()?;
    match value {
        Value::String(inner) => serde_json::from_str(&inner).ok(),
        other => Some(other),
    }
}
fn gnome_window(value: &Value, backend: &'static str) -> Option<ActiveWindow> {
    let class = value
        .get("wm_class")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    let title = value
        .get("title")
        .or_else(|| value.get("focused_window_title"))
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    if class.is_empty() && title.is_empty() {
        return None;
    }
    let pid = value
        .get("pid")
        .and_then(Value::as_u64)
        .map(|pid| pid as u32);
    let fullscreen = value
        .get("fullscreen")
        .and_then(Value::as_bool)
        .or_else(|| {
            value
                .get("is_any_window_fullscreen")
                .and_then(Value::as_bool)
        });
    Some(ActiveWindow {
        class,
        title,
        pid,
        fullscreen,
        backend,
    })
}
fn gnome_extension() -> Result<Option<ActiveWindow>> {
    if let Ok(output) = gdbus(
        "org.gnome.shell.extensions.FocusedWindow.Get",
        &["--object-path", "/org/gnome/shell/extensions/FocusedWindow"],
    ) {
        if let Some(text) = gvariant_string(&output) {
            if let Some(value) = parse_json_maybe_string(&text) {
                if let Some(window) = gnome_window(&value, "gnome") {
                    return Ok(Some(window));
                }
            }
        }
    }
    let ext = |name: &str| {
        gdbus(
            &format!("org.gnome.Shell.Extensions.WindowsExt.{name}"),
            &["--object-path", "/org/gnome/Shell/Extensions/WindowsExt"],
        )
        .ok()
        .and_then(|output| gvariant_string(&output))
        .unwrap_or_default()
    };
    let class = ext("FocusClass").trim().to_string();
    let title = ext("FocusTitle").trim().to_string();
    if !class.is_empty() || !title.is_empty() {
        let pid = ext("FocusPID").trim().parse().ok();
        return Ok(Some(ActiveWindow {
            class,
            title,
            pid,
            fullscreen: None,
            backend: "gnome",
        }));
    }
    if let Ok(output) = gdbus(
        "org.gnome.Shell.Extensions.WindowQueryTool.GetWindowInfo",
        &[
            "--object-path",
            "/org/gnome/Shell/Extensions/WindowQueryTool",
        ],
    ) {
        if let Some(text) = gvariant_string(&output) {
            if let Some(value) = parse_json_maybe_string(&text) {
                if let Some(window) = gnome_window(&value, "gnome") {
                    return Ok(Some(window));
                }
            }
        }
    }
    bail!("no hay ninguna extensión de GNOME que exponga la ventana activa")
}
fn gnome_eval() -> Result<Option<ActiveWindow>> {
    let expression = "JSON.stringify((() => { const w = global.display.focus_window; \
        if (!w) return null; return { class: w.get_wm_class() || '', title: w.get_title() || '', \
        pid: w.get_pid(), fullscreen: w.is_fullscreen() }; })())";
    let output = gdbus(
        "org.gnome.Shell.Eval",
        &["--object-path", "/org/gnome/Shell", expression],
    )?;
    if output.trim_start().starts_with("(false") {
        bail!("org.gnome.Shell.Eval está deshabilitado");
    }
    let text = gvariant_string(&output)
        .ok_or_else(|| anyhow!("respuesta inesperada de org.gnome.Shell.Eval"))?;
    let value = parse_json_maybe_string(&text)
        .ok_or_else(|| anyhow!("JSON inválido de org.gnome.Shell.Eval"))?;
    if value.is_null() {
        return Ok(None);
    }
    Ok(gnome_window(&value, "gnome-eval"))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn x11_active_window_id() {
        let text = "_NET_ACTIVE_WINDOW(WINDOW): window id # 0x3a00007\n";
        assert_eq!(parse_active_window_id(text).as_deref(), Some("0x3a00007"));
        let none = "_NET_ACTIVE_WINDOW(WINDOW): window id # 0x0\n";
        assert_eq!(parse_active_window_id(none), None);
    }
    #[test]
    fn x11_properties() {
        let props = r#"
WM_CLASS(STRING) = "steam_app_123", "Game"
_NET_WM_NAME(UTF8_STRING) = "Juego de prueba"
_NET_WM_STATE(ATOM) = _NET_WM_STATE_FULLSCREEN, _NET_WM_STATE_FOCUSED
_NET_WM_PID(CARDINAL) = 4242
"#;
        assert_eq!(
            xprop_string(props, "WM_CLASS").as_deref(),
            Some("steam_app_123")
        );
        assert_eq!(
            xprop_string(props, "_NET_WM_NAME").as_deref(),
            Some("Juego de prueba")
        );
        assert_eq!(
            xprop_prop(props, "_NET_WM_STATE").map(|v| v.contains("FULLSCREEN")),
            Some(true)
        );
        assert_eq!(
            xprop_prop(props, "_NET_WM_PID")
                .and_then(|value| value.split_whitespace().last())
                .and_then(|pid| pid.parse::<u32>().ok()),
            Some(4242)
        );
    }
    #[test]
    fn quoted_strings_escape() {
        assert_eq!(
            parse_quoted_strings(r#""a \"b\"", "c""#),
            vec!["a \"b\"".to_string(), "c".to_string()]
        );
    }
    #[test]
    fn sway_focused_node() {
        let tree: Value = serde_json::from_str(
            r#"{
                "focused": false,
                "nodes": [
                    {"focused": false, "nodes": []},
                    {"focused": true, "app_id": "steam_app_1", "name": "Juego", "pid": 99,
                     "fullscreen_mode": 1, "nodes": []}
                ],
                "floating_nodes": []
            }"#,
        )
        .unwrap();
        let node = find_focused(&tree).unwrap();
        assert_eq!(
            node.get("app_id").and_then(Value::as_str),
            Some("steam_app_1")
        );
        assert_eq!(node.get("fullscreen_mode").and_then(Value::as_i64), Some(1));
    }
    #[test]
    fn gvariant_json() {
        let output =
            "('{\"wm_class\":\"org.gnome.Calculator\",\"title\":\"Calculadora\",\"pid\":123}',)\n";
        let text = gvariant_string(output).unwrap();
        let value = parse_json_maybe_string(&text).unwrap();
        assert_eq!(
            value.get("wm_class").and_then(Value::as_str),
            Some("org.gnome.Calculator")
        );
    }
    #[test]
    fn gvariant_eval_nested_string() {
        let output = r#"(true, '"{\\"class\\":\\"steam_app_9\\",\\"title\\":\\"Juego\\",\\"pid\\":7,\\"fullscreen\\":true}"')"#;
        let text = gvariant_string(output).unwrap();
        let value = parse_json_maybe_string(&text).unwrap();
        assert_eq!(
            value.get("class").and_then(Value::as_str),
            Some("steam_app_9")
        );
        assert_eq!(value.get("fullscreen").and_then(Value::as_bool), Some(true));
    }
}
