use serde_json::Value;
use std::process::Command;
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Monitor {
    pub name: String,
    pub width: u32,
    pub height: u32,
    pub x: i32,
    pub y: i32,
    pub primary: bool,
    pub active: bool,
}
impl Monitor {
    pub fn size(&self) -> (u32, u32) {
        (self.width, self.height)
    }
    pub fn position(&self) -> (i32, i32) {
        (self.x, self.y)
    }
}
fn run(program: &str, args: &[&str]) -> Option<String> {
    let output = Command::new("timeout")
        .arg("3")
        .arg(program)
        .args(args)
        .output()
        .ok()
        .or_else(|| Command::new(program).args(args).output().ok())?;
    if !output.status.success() {
        return None;
    }
    Some(String::from_utf8_lossy(&output.stdout).into_owned())
}
pub fn list() -> Vec<Monitor> {
    hyprland()
        .or_else(sway)
        .or_else(kde)
        .or_else(wlr_randr)
        .or_else(x11)
        .unwrap_or_default()
}
pub fn find(name: &str) -> Option<Monitor> {
    let monitors = list();
    if monitors.is_empty() {
        return None;
    }
    let name = name.trim();
    if name.is_empty() || name.eq_ignore_ascii_case("auto") {
        return monitors
            .iter()
            .find(|monitor| monitor.primary && monitor.active)
            .or_else(|| monitors.iter().find(|monitor| monitor.active))
            .or_else(|| monitors.first())
            .cloned();
    }
    monitors
        .into_iter()
        .find(|monitor| monitor.name.eq_ignore_ascii_case(name))
}
pub fn focused_name() -> Option<String> {
    find("auto").map(|monitor| monitor.name)
}
pub fn match_geometry(position: Option<(i32, i32)>, size: Option<(u32, u32)>) -> Option<Monitor> {
    match_geometry_in(&list(), position, size)
}
pub fn match_geometry_in(
    monitors: &[Monitor],
    position: Option<(i32, i32)>,
    size: Option<(u32, u32)>,
) -> Option<Monitor> {
    if let Some(position) = position {
        let by_position: Vec<&Monitor> = monitors
            .iter()
            .filter(|monitor| {
                (monitor.x - position.0).abs() <= 1 && (monitor.y - position.1).abs() <= 1
            })
            .collect();
        if by_position.len() == 1 {
            return Some(by_position[0].clone());
        }
        if let Some(size) = size {
            if let Some(found) = by_position
                .into_iter()
                .find(|monitor| size_matches(monitor, size))
            {
                return Some(found.clone());
            }
        } else if let Some(found) = by_position.first() {
            return Some((*found).clone());
        }
    }
    if let Some(size) = size {
        return monitors
            .iter()
            .find(|monitor| size_matches(monitor, size))
            .cloned();
    }
    None
}
fn size_matches(monitor: &Monitor, size: (u32, u32)) -> bool {
    (monitor.width as i64 - size.0 as i64).abs() <= 2
        && (monitor.height as i64 - size.1 as i64).abs() <= 2
}
fn hyprland() -> Option<Vec<Monitor>> {
    let output = run("hyprctl", &["-j", "monitors"])?;
    let value: Value = serde_json::from_str(&output).ok()?;
    let list = value.as_array()?;
    let mut monitors = Vec::new();
    for item in list {
        let name = item.get("name").and_then(Value::as_str)?.to_string();
        let width = item.get("width").and_then(Value::as_u64).unwrap_or(0) as u32;
        let height = item.get("height").and_then(Value::as_u64).unwrap_or(0) as u32;
        if width == 0 || height == 0 {
            continue;
        }
        let x = item.get("x").and_then(Value::as_i64).unwrap_or(0) as i32;
        let y = item.get("y").and_then(Value::as_i64).unwrap_or(0) as i32;
        let focused = item
            .get("focused")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        monitors.push(Monitor {
            name,
            width,
            height,
            x,
            y,
            primary: focused,
            active: true,
        });
    }
    if monitors.is_empty() {
        None
    } else {
        Some(monitors)
    }
}
fn sway() -> Option<Vec<Monitor>> {
    let output =
        run("swaymsg", &["-t", "get_outputs"]).or_else(|| run("i3-msg", &["-t", "get_outputs"]))?;
    let value: Value = serde_json::from_str(&output).ok()?;
    parse_sway(&value)
}
fn parse_sway(value: &Value) -> Option<Vec<Monitor>> {
    let list = value.as_array()?;
    let mut monitors = Vec::new();
    for item in list {
        let Some(name) = item.get("name").and_then(Value::as_str) else {
            continue;
        };
        let active = item.get("active").and_then(Value::as_bool).unwrap_or(true);
        let rect = item.get("rect")?;
        let width = rect.get("width").and_then(Value::as_u64).unwrap_or(0) as u32;
        let height = rect.get("height").and_then(Value::as_u64).unwrap_or(0) as u32;
        if width == 0 || height == 0 {
            continue;
        }
        monitors.push(Monitor {
            name: name.to_string(),
            width,
            height,
            x: rect.get("x").and_then(Value::as_i64).unwrap_or(0) as i32,
            y: rect.get("y").and_then(Value::as_i64).unwrap_or(0) as i32,
            primary: item
                .get("primary")
                .and_then(Value::as_bool)
                .unwrap_or(false),
            active,
        });
    }
    if monitors.is_empty() {
        None
    } else {
        Some(monitors)
    }
}
fn kde() -> Option<Vec<Monitor>> {
    let output = run("kscreen-doctor", &["-j"]).or_else(|| run("kscreen-doctor", &["--json"]))?;
    let value: Value = serde_json::from_str(&output).ok()?;
    let list = value.get("outputs")?.as_array()?;
    let mut monitors = Vec::new();
    for item in list {
        let Some(name) = item.get("name").and_then(Value::as_str) else {
            continue;
        };
        let enabled = item.get("enabled").and_then(Value::as_bool).unwrap_or(true);
        let Some(geometry) = item.get("geometry") else {
            continue;
        };
        let width = geometry.get("width").and_then(Value::as_u64).unwrap_or(0) as u32;
        let height = geometry.get("height").and_then(Value::as_u64).unwrap_or(0) as u32;
        if width == 0 || height == 0 {
            continue;
        }
        monitors.push(Monitor {
            name: name.to_string(),
            width,
            height,
            x: geometry.get("x").and_then(Value::as_i64).unwrap_or(0) as i32,
            y: geometry.get("y").and_then(Value::as_i64).unwrap_or(0) as i32,
            primary: item.get("priority").and_then(Value::as_i64) == Some(1),
            active: enabled,
        });
    }
    if monitors.is_empty() {
        None
    } else {
        Some(monitors)
    }
}
fn wlr_randr() -> Option<Vec<Monitor>> {
    let output = run("wlr-randr", &["--json"])?;
    let value: Value = serde_json::from_str(&output).ok()?;
    let list = value.as_array()?;
    let mut monitors = Vec::new();
    for item in list {
        let Some(name) = item.get("name").and_then(Value::as_str) else {
            continue;
        };
        let enabled = item.get("enabled").and_then(Value::as_bool).unwrap_or(true);
        let Some(mode) = item.get("current_mode") else {
            continue;
        };
        let width = mode.get("width").and_then(Value::as_u64).unwrap_or(0) as u32;
        let height = mode.get("height").and_then(Value::as_u64).unwrap_or(0) as u32;
        if width == 0 || height == 0 {
            continue;
        }
        let position = item.get("position");
        monitors.push(Monitor {
            name: name.to_string(),
            width,
            height,
            x: position
                .and_then(|value| value.get("x"))
                .and_then(Value::as_i64)
                .unwrap_or(0) as i32,
            y: position
                .and_then(|value| value.get("y"))
                .and_then(Value::as_i64)
                .unwrap_or(0) as i32,
            primary: false,
            active: enabled,
        });
    }
    if monitors.is_empty() {
        None
    } else {
        Some(monitors)
    }
}
fn x11() -> Option<Vec<Monitor>> {
    std::env::var_os("DISPLAY")?;
    let output = run("xrandr", &["--listmonitors"])?;
    parse_xrandr(&output)
}
fn parse_xrandr(text: &str) -> Option<Vec<Monitor>> {
    let mut monitors = Vec::new();
    for line in text.lines().skip(1) {
        let line = line.trim();
        let Some((_, rest)) = line.split_once(": ") else {
            continue;
        };
        let mut parts = rest.split_whitespace();
        let Some(flags) = parts.next() else {
            continue;
        };
        let Some(geometry) = parts.next() else {
            continue;
        };
        let name = parts.next().unwrap_or(flags.trim_start_matches(['+', '*']));
        let Some(monitor) = parse_xrandr_geometry(geometry) else {
            continue;
        };
        monitors.push(Monitor {
            name: name.to_string(),
            width: monitor.0,
            height: monitor.1,
            x: monitor.2,
            y: monitor.3,
            primary: flags.contains('*'),
            active: true,
        });
    }
    if monitors.is_empty() {
        None
    } else {
        Some(monitors)
    }
}
fn parse_xrandr_geometry(text: &str) -> Option<(u32, u32, i32, i32)> {
    let split = text
        .char_indices()
        .skip_while(|(_, character)| *character != 'x')
        .skip(1)
        .find(|(_, character)| *character == '+' || *character == '-')
        .map(|(index, _)| index)?;
    let (size, offset) = text.split_at(split);
    let (width, height) = size.split_once('x')?;
    let width = width.split('/').next()?.trim().parse().ok()?;
    let height = height.split('/').next()?.trim().parse().ok()?;
    let (x, y) = split_offset(offset)?;
    Some((width, height, x, y))
}
fn split_offset(text: &str) -> Option<(i32, i32)> {
    let mut values = Vec::new();
    let mut rest = text;
    while !rest.is_empty() {
        let bytes = rest.as_bytes();
        let sign = bytes.first()?;
        if *sign != b'+' && *sign != b'-' {
            return None;
        }
        let mut index = 1;
        let mut negative = *sign == b'-';
        if let Some(next) = bytes.get(index) {
            if *next == b'+' || *next == b'-' {
                if *next == b'-' {
                    negative = true;
                }
                index += 1;
            }
        }
        let start = index;
        while index < bytes.len() && bytes[index].is_ascii_digit() {
            index += 1;
        }
        if index == start {
            return None;
        }
        let value: i32 = rest[start..index].parse().ok()?;
        values.push(if negative { -value } else { value });
        rest = &rest[index..];
    }
    match values.as_slice() {
        [x, y] => Some((*x, *y)),
        _ => None,
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn xrandr_geometry() {
        assert_eq!(
            parse_xrandr_geometry("1920/597x1080/336+0+0"),
            Some((1920, 1080, 0, 0))
        );
        assert_eq!(
            parse_xrandr_geometry("2560/600x1440/340+1920+0"),
            Some((2560, 1440, 1920, 0))
        );
        assert_eq!(
            parse_xrandr_geometry("1920/597x1080/336+-1920+0"),
            Some((1920, 1080, -1920, 0))
        );
    }
    #[test]
    fn xrandr_list() {
        let text = "Monitors: 2\n \
                    0: +*DP-3 1920/597x1080/336+0+0  DP-3\n \
                    1: +HDMI-1 1920/597x1080/336+1920+0  HDMI-1\n";
        let monitors = parse_xrandr(text).unwrap();
        assert_eq!(monitors.len(), 2);
        assert_eq!(monitors[0].name, "DP-3");
        assert!(monitors[0].primary);
        assert_eq!(monitors[1].x, 1920);
    }
    #[test]
    fn sway_outputs() {
        let value: Value = serde_json::from_str(
            r#"[{"name":"DP-1","active":true,"primary":true,
                 "rect":{"x":0,"y":0,"width":1920,"height":1080}},
                {"name":"HDMI-A-1","active":true,"primary":false,
                 "rect":{"x":1920,"y":0,"width":2560,"height":1440}}]"#,
        )
        .unwrap();
        let monitors = parse_sway(&value).unwrap();
        assert_eq!(monitors.len(), 2);
        assert_eq!(monitors[1].name, "HDMI-A-1");
        assert_eq!(monitors[1].size(), (2560, 1440));
    }
    #[test]
    fn hyprland_json() {
        let value: Value = serde_json::from_str(
            r#"[{"name":"DP-3","x":0,"y":0,"width":1920,"height":1080,"focused":true}]"#,
        )
        .unwrap();
        let item = &value.as_array().unwrap()[0];
        let monitor = Monitor {
            name: item["name"].as_str().unwrap().into(),
            width: item["width"].as_u64().unwrap() as u32,
            height: item["height"].as_u64().unwrap() as u32,
            x: item["x"].as_i64().unwrap() as i32,
            y: item["y"].as_i64().unwrap() as i32,
            primary: item["focused"].as_bool().unwrap(),
            active: true,
        };
        assert_eq!(monitor.size(), (1920, 1080));
        assert!(monitor.primary);
    }
}
