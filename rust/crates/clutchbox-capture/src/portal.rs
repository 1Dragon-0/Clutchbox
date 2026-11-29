use anyhow::{bail, Context, Result};
use std::collections::HashMap;
use zbus::blocking::{Connection, Proxy};
use zbus::zvariant::{DynamicType, ObjectPath, OwnedFd, OwnedObjectPath, OwnedValue};
use zbus::Message;
const DEST: &str = "org.freedesktop.portal.Desktop";
const PATH: &str = "/org/freedesktop/portal/desktop";
const SCREENCAST: &str = "org.freedesktop.portal.ScreenCast";
const REQUEST: &str = "org.freedesktop.portal.Request";
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct StreamGeometry {
    pub position: Option<(i32, i32)>,
    pub size: Option<(u32, u32)>,
    pub id: Option<String>,
}
#[derive(Debug, Clone)]
pub struct StreamInfo {
    pub node_id: u32,
    pub restore_token: Option<String>,
    pub streams: Vec<StreamGeometry>,
}
pub struct PortalSession {
    conn: Connection,
    session: OwnedObjectPath,
    stream: StreamInfo,
    geometry: Option<StreamGeometry>,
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
fn wait_response(
    mut signals: zbus::blocking::MessageIterator,
    timeout: std::time::Duration,
) -> Result<Message> {
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let message = signals.next();
        let _ = tx.send(message);
    });
    match rx.recv_timeout(timeout) {
        Ok(Some(Ok(message))) => Ok(message),
        Ok(Some(Err(error))) => Err(error).context("leyendo la respuesta del portal"),
        Ok(None) => bail!("el portal cerró sin responder"),
        Err(_) => {
            bail!("el portal no respondió a tiempo (¿diálogo de captura abierto?)")
        }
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
    let signals =
        zbus::blocking::MessageIterator::for_match_rule(response_rule(&expected)?, conn, Some(8))
            .with_context(|| format!("escuchando la respuesta de {method}"))?;
    let returned: OwnedObjectPath = proxy
        .call(method, &body)
        .with_context(|| format!("llamando a ScreenCast.{method}"))?;
    let signals = if returned.as_str() != expected {
        zbus::blocking::MessageIterator::for_match_rule(
            response_rule(returned.as_str())?,
            conn,
            Some(8),
        )?
    } else {
        signals
    };
    let message = wait_response(signals, std::time::Duration::from_secs(300))?;
    let (code, results): (u32, HashMap<String, OwnedValue>) = message
        .body()
        .deserialize()
        .context("respuesta del portal inválida")?;
    match code {
        0 => Ok(results),
        1 => bail!("permiso de captura cancelado en el portal"),
        2 => bail!("el portal rechazó la petición de captura"),
        other => bail!("el portal devolvió un error (código {other})"),
    }
}
fn get_string(results: &HashMap<String, OwnedValue>, key: &str) -> Option<String> {
    let value = results.get(key)?;
    value
        .try_clone()
        .ok()
        .and_then(|value| String::try_from(value).ok())
}
fn get_u32(results: &HashMap<String, OwnedValue>, key: &str) -> Option<u32> {
    let value = results.get(key)?.try_clone().ok()?;
    u32::try_from(value).ok()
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
    get_string(results, key)
}
fn ov_str(text: &str) -> OwnedValue {
    zbus::zvariant::Str::from(text).into()
}
fn option(token: String) -> HashMap<String, OwnedValue> {
    let mut options: HashMap<String, OwnedValue> = HashMap::new();
    options.insert("handle_token".to_string(), ov_str(&token));
    options
}
fn stream_pair(props: &HashMap<String, OwnedValue>, key: &str) -> Option<(i32, i32)> {
    let value = props.get(key)?.try_clone().ok()?;
    <(i32, i32)>::try_from(value).ok()
}
fn pick_stream(
    streams: &[StreamGeometry],
    wanted_name: Option<&str>,
    wanted_position: Option<(i32, i32)>,
    wanted_size: Option<(u32, u32)>,
) -> usize {
    if streams.len() <= 1 {
        return 0;
    }
    if let Some(name) = wanted_name {
        if let Some(index) = streams.iter().position(|stream| {
            stream
                .id
                .as_deref()
                .map(|id| id.eq_ignore_ascii_case(name))
                .unwrap_or(false)
        }) {
            return index;
        }
    }
    if let Some(position) = wanted_position {
        if let Some(index) = streams.iter().position(|stream| {
            stream
                .position
                .map(|(x, y)| (x - position.0).abs() <= 1 && (y - position.1).abs() <= 1)
                .unwrap_or(false)
        }) {
            return index;
        }
    }
    if let Some(size) = wanted_size {
        if let Some(index) = streams.iter().position(|stream| {
            stream
                .size
                .map(|(width, height)| {
                    (width as i64 - size.0 as i64).abs() <= 2
                        && (height as i64 - size.1 as i64).abs() <= 2
                })
                .unwrap_or(false)
        }) {
            return index;
        }
    }
    0
}
impl PortalSession {
    pub fn open(
        cursor: bool,
        restore_token: Option<&str>,
        wanted_name: Option<&str>,
        wanted_position: Option<(i32, i32)>,
        wanted_size: Option<(u32, u32)>,
    ) -> Result<Self> {
        let conn = Connection::session().context("conectando con el bus de sesión")?;
        let proxy = Proxy::new(&conn, DEST, PATH, SCREENCAST)
            .context("el portal ScreenCast no está disponible (¿xdg-desktop-portal?)")?;
        let token = unique_token("create");
        let mut create_options = option(token.clone());
        create_options.insert(
            "session_handle_token".to_string(),
            ov_str(&unique_token("session")),
        );
        let create = call_request(&conn, &proxy, "CreateSession", (&create_options,), &token)?;
        let session = get_object_path(&create, "session_handle")
            .context("el portal no devolvió la sesión de captura")?;
        let session = OwnedObjectPath::from(
            ObjectPath::try_from(session.as_str())
                .with_context(|| format!("sesión inválida: {session}"))?,
        );
        let token = unique_token("select");
        let mut select_options = option(token.clone());
        select_options.insert("types".to_string(), 1u32.into());
        select_options.insert("multiple".to_string(), true.into());
        select_options.insert(
            "cursor_mode".to_string(),
            if cursor { 2u32 } else { 1u32 }.into(),
        );
        select_options.insert("persist_mode".to_string(), 2u32.into());
        if let Some(token) = restore_token.filter(|token| !token.is_empty()) {
            select_options.insert("restore_token".to_string(), ov_str(token));
        }
        call_request(
            &conn,
            &proxy,
            "SelectSources",
            (&session, &select_options),
            &token,
        )?;
        let token = unique_token("start");
        let start_options = option(token.clone());
        let start = call_request(
            &conn,
            &proxy,
            "Start",
            (&session, "", &start_options),
            &token,
        )?;
        let streams: Vec<(u32, HashMap<String, OwnedValue>)> = start
            .get("streams")
            .context("el portal no devolvió ningún stream (¿cancelaste el diálogo?)")?
            .try_clone()
            .ok()
            .and_then(|value| Vec::try_from(value).ok())
            .context("lista de streams del portal inválida")?;
        if streams.is_empty() {
            bail!("el portal devolvió una lista de streams vacía");
        }
        let mut geometries = Vec::with_capacity(streams.len());
        for (_, props) in &streams {
            geometries.push(StreamGeometry {
                position: stream_pair(props, "position"),
                size: stream_pair(props, "size")
                    .map(|(width, height)| (width.max(0) as u32, height.max(0) as u32)),
                id: get_string(props, "id"),
            });
        }
        eprintln!(
            "clutchbox-capture: portal devolvió {} flujo(s): {:?}",
            geometries.len(),
            streams
                .iter()
                .map(|(_, props)| (
                    get_string(props, "id"),
                    get_u32(props, "source_type"),
                    stream_pair(props, "position"),
                    stream_pair(props, "size"),
                ))
                .collect::<Vec<_>>()
        );
        let index = pick_stream(&geometries, wanted_name, wanted_position, wanted_size);
        let (node_id, _props) = &streams[index];
        let node_id = *node_id;
        let geometry = geometries.get(index).cloned();
        Ok(Self {
            conn,
            session,
            stream: StreamInfo {
                node_id,
                restore_token: get_string(&start, "restore_token"),
                streams: geometries,
            },
            geometry,
        })
    }
    pub fn stream(&self) -> &StreamInfo {
        &self.stream
    }
    pub fn geometry(&self) -> Option<StreamGeometry> {
        self.geometry.clone()
    }
    pub fn pipewire_fd(&self) -> Result<OwnedFd> {
        let proxy = Proxy::new(&self.conn, DEST, PATH, SCREENCAST)?;
        let options: HashMap<String, OwnedValue> = HashMap::new();
        let fd: OwnedFd = proxy
            .call("OpenPipeWireRemote", &(&self.session, options))
            .context("abriendo el PipeWire remoto del portal")?;
        Ok(fd)
    }
    pub fn close(&self) {
        if let Ok(proxy) = Proxy::new(
            &self.conn,
            DEST,
            self.session.as_str(),
            "org.freedesktop.portal.Session",
        ) {
            let _ = proxy.call::<_, _, ()>("Close", &());
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn geometry(position: Option<(i32, i32)>, size: Option<(u32, u32)>) -> StreamGeometry {
        StreamGeometry {
            position,
            size,
            id: None,
        }
    }
    fn named(id: &str, position: Option<(i32, i32)>, size: Option<(u32, u32)>) -> StreamGeometry {
        StreamGeometry {
            position,
            size,
            id: Some(id.into()),
        }
    }
    #[test]
    fn picks_by_id() {
        let streams = [
            named("DP-3", Some((0, 0)), Some((1920, 1080))),
            named("VIRTUAL-1", Some((0, 0)), Some((1920, 1080))),
        ];
        assert_eq!(
            pick_stream(&streams, Some("VIRTUAL-1"), Some((1920, 0)), None),
            1
        );
        assert_eq!(
            pick_stream(&streams, Some("dp-3"), Some((1920, 0)), None),
            0
        );
    }
    #[test]
    fn picks_by_position() {
        let streams = [
            geometry(Some((0, 0)), Some((1920, 1080))),
            geometry(Some((1920, 0)), Some((2560, 1440))),
        ];
        assert_eq!(pick_stream(&streams, None, Some((1920, 0)), None), 1);
        assert_eq!(pick_stream(&streams, None, Some((0, 0)), None), 0);
    }
    #[test]
    fn picks_by_size_when_position_is_zero() {
        let streams = [
            geometry(Some((0, 0)), Some((1920, 1080))),
            geometry(Some((0, 0)), Some((2560, 1440))),
        ];
        assert_eq!(
            pick_stream(&streams, None, Some((1920, 0)), Some((2560, 1440))),
            1
        );
    }
    #[test]
    fn single_stream_wins() {
        let streams = [geometry(Some((0, 0)), Some((1920, 1080)))];
        assert_eq!(
            pick_stream(
                &streams,
                Some("VIRTUAL-1"),
                Some((1920, 0)),
                Some((2560, 1440))
            ),
            0
        );
    }
    #[test]
    fn missing_geometry_falls_back_to_first() {
        let streams = [
            geometry(None, None),
            geometry(Some((1920, 0)), Some((2560, 1440))),
        ];
        assert_eq!(pick_stream(&streams, None, Some((3840, 0)), None), 0);
    }
}
