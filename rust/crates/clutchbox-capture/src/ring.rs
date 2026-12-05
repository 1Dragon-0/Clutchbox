use anyhow::{Context, Result};
use gstreamer as gst;
use std::collections::VecDeque;
use std::fs::{File, OpenOptions};
use std::os::unix::fs::FileExt;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
static RING_COUNTER: AtomicU64 = AtomicU64::new(0);
#[derive(Clone)]
pub struct Packet {
    pub pts: gst::ClockTime,
    pub dts: Option<gst::ClockTime>,
    pub buffer: gst::Buffer,
    pub keyframe: bool,
}
impl Packet {
    pub fn new(buffer: gst::Buffer, pts: gst::ClockTime, dts: Option<gst::ClockTime>) -> Self {
        let keyframe = !buffer.flags().contains(gst::BufferFlags::DELTA_UNIT);
        Self {
            pts,
            dts,
            buffer,
            keyframe,
        }
    }
    pub fn from_parts(
        buffer: gst::Buffer,
        pts: gst::ClockTime,
        dts: Option<gst::ClockTime>,
        keyframe: bool,
    ) -> Self {
        Self {
            pts,
            dts,
            buffer,
            keyframe,
        }
    }
}
#[derive(Clone)]
pub struct DiskPacket {
    pts: gst::ClockTime,
    dts: Option<gst::ClockTime>,
    keyframe: bool,
    offset: u64,
    size: u32,
    segment: Arc<Segment>,
}
struct Segment {
    id: u64,
    path: PathBuf,
    file: File,
}
impl Segment {
    fn read(&self, offset: u64, size: u32) -> std::io::Result<Vec<u8>> {
        let mut data = vec![0u8; size as usize];
        self.file.read_exact_at(&mut data, offset)?;
        Ok(data)
    }
}
pub enum PacketSource {
    Ram(Packet),
    Disk(DiskPacket),
}
impl PacketSource {
    pub fn pts(&self) -> gst::ClockTime {
        match self {
            PacketSource::Ram(packet) => packet.pts,
            PacketSource::Disk(packet) => packet.pts,
        }
    }
    pub fn size(&self) -> u32 {
        match self {
            PacketSource::Ram(packet) => packet.buffer.size() as u32,
            PacketSource::Disk(packet) => packet.size,
        }
    }
    pub fn load(&self) -> Result<Packet> {
        match self {
            PacketSource::Ram(packet) => Ok(packet.clone()),
            PacketSource::Disk(packet) => {
                let data = packet
                    .segment
                    .read(packet.offset, packet.size)
                    .context("leyendo paquete del anillo en disco")?;
                let buffer = gst::Buffer::from_mut_slice(data);
                Ok(Packet::from_parts(
                    buffer,
                    packet.pts,
                    packet.dts,
                    packet.keyframe,
                ))
            }
        }
    }
}
enum Track {
    Ram(RamTrack),
    Disk(DiskTrack),
}
struct RamTrack {
    packets: VecDeque<Packet>,
}
struct DiskTrack {
    packets: VecDeque<DiskPacket>,
    segments: VecDeque<Arc<Segment>>,
    current: Option<Arc<Segment>>,
    current_start: gst::ClockTime,
    current_len: u64,
    next_id: u64,
    dir: PathBuf,
    prefix: &'static str,
    span: gst::ClockTime,
    max_bytes: u64,
    bytes: u64,
}
impl RamTrack {
    fn trim(&mut self, limit: gst::ClockTime) {
        let Some(last) = self.packets.back().map(|packet| packet.pts) else {
            return;
        };
        while let Some(front) = self.packets.front() {
            if last.saturating_sub(front.pts) > limit {
                self.packets.pop_front();
            } else {
                break;
            }
        }
    }
}
impl DiskTrack {
    fn new(dir: PathBuf, prefix: &'static str, max_bytes: u64) -> Result<Self> {
        std::fs::create_dir_all(&dir)
            .with_context(|| format!("creando el directorio del anillo {}", dir.display()))?;
        Ok(Self {
            packets: VecDeque::new(),
            segments: VecDeque::new(),
            current: None,
            current_start: gst::ClockTime::ZERO,
            current_len: 0,
            next_id: 0,
            dir,
            prefix,
            span: gst::ClockTime::from_seconds(5),
            max_bytes,
            bytes: 0,
        })
    }
    fn push(&mut self, packet: Packet, limit: gst::ClockTime) -> Result<()> {
        if self.current.is_none() || packet.pts.saturating_sub(self.current_start) >= self.span {
            self.rotate(packet.pts)?;
        }
        let segment = Arc::clone(
            self.current
                .as_ref()
                .context("sin segmento actual para el anillo")?,
        );
        let map = packet
            .buffer
            .map_readable()
            .context("mapeando paquete para el anillo en disco")?;
        let data = map.as_slice();
        let offset = self.current_len;
        segment
            .file
            .write_all_at(data, offset)
            .with_context(|| format!("escribiendo en {}", segment.path.display()))?;
        let size = data.len() as u32;
        self.current_len += u64::from(size);
        self.bytes += u64::from(size);
        self.packets.push_back(DiskPacket {
            pts: packet.pts,
            dts: packet.dts,
            keyframe: packet.keyframe,
            offset,
            size,
            segment,
        });
        self.trim(limit);
        Ok(())
    }
    fn rotate(&mut self, start: gst::ClockTime) -> Result<()> {
        let id = self.next_id;
        self.next_id += 1;
        let path = self.dir.join(format!("{}-{:06}.bin", self.prefix, id));
        let file = OpenOptions::new()
            .create(true)
            .truncate(true)
            .read(true)
            .write(true)
            .open(&path)
            .with_context(|| format!("creando el segmento {}", path.display()))?;
        let segment = Arc::new(Segment { id, path, file });
        self.segments.push_back(Arc::clone(&segment));
        self.current = Some(segment);
        self.current_start = start;
        self.current_len = 0;
        Ok(())
    }
    fn trim(&mut self, limit: gst::ClockTime) {
        let Some(last) = self.packets.back().map(|packet| packet.pts) else {
            self.evict_segments(u64::MAX);
            return;
        };
        while let Some(front) = self.packets.front() {
            if last.saturating_sub(front.pts) > limit || self.bytes > self.max_bytes {
                self.bytes = self.bytes.saturating_sub(u64::from(front.size));
                self.packets.pop_front();
            } else {
                break;
            }
        }
        let min_id = self
            .packets
            .front()
            .map(|packet| packet.segment.id)
            .unwrap_or(u64::MAX);
        self.evict_segments(min_id);
    }
    fn evict_segments(&mut self, min_id: u64) {
        while let Some(segment) = self.segments.front() {
            if segment.id >= min_id {
                break;
            }
            let segment = self.segments.pop_front().expect("segmento frontal");
            if self.current.as_ref().map(|current| current.id) == Some(segment.id) {
                self.current = None;
                self.current_len = 0;
            }
            let _ = std::fs::remove_file(&segment.path);
        }
        if self.packets.is_empty() {
            while let Some(segment) = self.segments.pop_front() {
                let _ = std::fs::remove_file(&segment.path);
            }
            self.current = None;
            self.current_len = 0;
            self.bytes = 0;
        }
    }
    fn clear(&mut self) {
        self.packets.clear();
        self.segments.clear();
        self.current = None;
        self.current_len = 0;
        self.bytes = 0;
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}
impl Track {
    fn ram() -> Self {
        Track::Ram(RamTrack {
            packets: VecDeque::new(),
        })
    }
    fn disk(dir: PathBuf, prefix: &'static str, max_bytes: u64) -> Result<Self> {
        Ok(Track::Disk(DiskTrack::new(dir, prefix, max_bytes)?))
    }
    fn push(&mut self, packet: Packet, limit: gst::ClockTime) -> Result<()> {
        match self {
            Track::Ram(track) => {
                track.packets.push_back(packet);
                track.trim(limit);
                Ok(())
            }
            Track::Disk(track) => track.push(packet, limit),
        }
    }
    fn front_pts(&self) -> Option<gst::ClockTime> {
        match self {
            Track::Ram(track) => track.packets.front().map(|packet| packet.pts),
            Track::Disk(track) => track.packets.front().map(|packet| packet.pts),
        }
    }
    fn back_pts(&self) -> Option<gst::ClockTime> {
        match self {
            Track::Ram(track) => track.packets.back().map(|packet| packet.pts),
            Track::Disk(track) => track.packets.back().map(|packet| packet.pts),
        }
    }
    fn is_empty(&self) -> bool {
        match self {
            Track::Ram(track) => track.packets.is_empty(),
            Track::Disk(track) => track.packets.is_empty(),
        }
    }
    fn keyframe_start(&self, start: gst::ClockTime) -> Option<gst::ClockTime> {
        match self {
            Track::Ram(track) => track
                .packets
                .iter()
                .rev()
                .filter(|packet| packet.pts <= start)
                .find(|packet| packet.keyframe)
                .or_else(|| track.packets.iter().find(|packet| packet.keyframe))
                .map(|packet| packet.pts),
            Track::Disk(track) => track
                .packets
                .iter()
                .rev()
                .filter(|packet| packet.pts <= start)
                .find(|packet| packet.keyframe)
                .or_else(|| track.packets.iter().find(|packet| packet.keyframe))
                .map(|packet| packet.pts),
        }
    }
    fn collect(&self, start: gst::ClockTime, end: Option<gst::ClockTime>) -> Vec<PacketSource> {
        match self {
            Track::Ram(track) => track
                .packets
                .iter()
                .filter(|packet| packet.pts >= start && end.is_none_or(|end| packet.pts <= end))
                .map(|packet| PacketSource::Ram(packet.clone()))
                .collect(),
            Track::Disk(track) => track
                .packets
                .iter()
                .filter(|packet| packet.pts >= start && end.is_none_or(|end| packet.pts <= end))
                .map(|packet| PacketSource::Disk(packet.clone()))
                .collect(),
        }
    }
    fn clear(&mut self) {
        match self {
            Track::Ram(track) => track.packets.clear(),
            Track::Disk(track) => track.clear(),
        }
    }
}
pub struct Ring {
    pub video_caps: Option<gst::Caps>,
    pub audio_caps: Option<gst::Caps>,
    video: Track,
    audio: Track,
    limit: gst::ClockTime,
    window: gst::ClockTime,
    disk_dir: Option<PathBuf>,
}
const RING_MARGIN_SECONDS: u64 = 5;
impl Ring {
    pub fn new(
        limit_seconds: u32,
        storage: &str,
        buffer_dir: &Path,
        bitrate_kbps: u32,
    ) -> Result<Self> {
        let seconds = u64::from(limit_seconds.max(5));
        let window = gst::ClockTime::from_seconds(seconds);
        let retention = seconds + RING_MARGIN_SECONDS;
        let limit = gst::ClockTime::from_seconds(retention);
        let mut disk_dir = None;
        let (video, audio) = if storage == "disk" {
            std::fs::create_dir_all(buffer_dir).with_context(|| {
                format!("creando el directorio del anillo {}", buffer_dir.display())
            })?;
            if let Ok(entries) = std::fs::read_dir(buffer_dir) {
                for entry in entries.flatten() {
                    let path = entry.path();
                    if path.is_dir() {
                        let _ = std::fs::remove_dir_all(&path);
                    }
                }
            }
            let unique = buffer_dir.join(format!(
                "ring-{}-{}",
                std::process::id(),
                RING_COUNTER.fetch_add(1, Ordering::Relaxed)
            ));
            let expected = u64::from(bitrate_kbps) * 1000 / 8 * retention;
            let video_max = expected.saturating_mul(2).saturating_add(64 * 1024 * 1024);
            let audio_max = 64 * 1024 * 1024;
            let video = Track::disk(unique.join("video"), "video", video_max)?;
            let audio = Track::disk(unique.join("audio"), "audio", audio_max)?;
            disk_dir = Some(unique);
            (video, audio)
        } else {
            (Track::ram(), Track::ram())
        };
        Ok(Self {
            video_caps: None,
            audio_caps: None,
            video,
            audio,
            limit,
            window,
            disk_dir,
        })
    }
    pub fn push_video(&mut self, packet: Packet, caps: Option<gst::Caps>) -> Result<()> {
        if self.video_caps.is_none() {
            self.video_caps = caps;
        }
        self.video.push(packet, self.limit)
    }
    pub fn push_audio(&mut self, packet: Packet, caps: Option<gst::Caps>) -> Result<()> {
        if self.audio_caps.is_none() {
            self.audio_caps = caps;
        }
        self.audio.push(packet, self.limit)
    }
    pub fn has_video(&self) -> bool {
        !self.video.is_empty()
    }
    pub fn snapshot(&self, seconds: Option<u32>) -> Snapshot {
        let Some(mut last) = self.video.back_pts() else {
            return Snapshot::default();
        };
        if let Some(audio_last) = self.audio.back_pts() {
            last = last.min(audio_last);
        }
        let window = seconds
            .map(|seconds| gst::ClockTime::from_seconds(u64::from(seconds)))
            .unwrap_or(self.window)
            .min(self.limit);
        let start = last.saturating_sub(window);
        let start = self.video.keyframe_start(start).unwrap_or(start);
        if std::env::var_os("CLUTCHBOX_DEBUG_AV").is_some() {
            let fmt = |time: Option<gst::ClockTime>| {
                time.map(|time| format!("{:.3}", time.seconds_f64()))
                    .unwrap_or_else(|| "—".to_string())
            };
            eprintln!(
                "clutchbox-capture: av snapshot v=[{}..{}] a=[{}..{}] kf={:.3} last={:.3}",
                fmt(self.video.front_pts()),
                fmt(self.video.back_pts()),
                fmt(self.audio.front_pts()),
                fmt(self.audio.back_pts()),
                start.seconds_f64(),
                last.seconds_f64()
            );
        }
        Snapshot {
            video: self.video.collect(start, None),
            audio: self.audio.collect(start, Some(last)),
            video_caps: self.video_caps.clone(),
            audio_caps: self.audio_caps.clone(),
        }
    }
    pub fn window_seconds(&self) -> f64 {
        self.window.seconds_f64()
    }
    pub fn buffered_seconds(&self) -> f64 {
        match (self.video.front_pts(), self.video.back_pts()) {
            (Some(first), Some(last)) => last.saturating_sub(first).min(self.window).seconds_f64(),
            _ => 0.0,
        }
    }
}
impl Drop for Ring {
    fn drop(&mut self) {
        self.video.clear();
        self.audio.clear();
        if let Some(dir) = &self.disk_dir {
            let _ = std::fs::remove_dir_all(dir);
        }
    }
}
#[derive(Default)]
pub struct Snapshot {
    pub video: Vec<PacketSource>,
    pub audio: Vec<PacketSource>,
    pub video_caps: Option<gst::Caps>,
    pub audio_caps: Option<gst::Caps>,
}
impl Snapshot {
    pub fn is_empty(&self) -> bool {
        self.video.is_empty()
    }
    pub fn duration_seconds(&self) -> f64 {
        match (self.video.first(), self.video.last()) {
            (Some(first), Some(last)) => last.pts().saturating_sub(first.pts()).seconds_f64(),
            _ => 0.0,
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn packet(second: u64, keyframe: bool) -> Packet {
        let mut buffer = gst::Buffer::from_slice(vec![0u8; 4]);
        if !keyframe {
            buffer
                .get_mut()
                .unwrap()
                .set_flags(gst::BufferFlags::DELTA_UNIT);
        }
        Packet::new(buffer, gst::ClockTime::from_seconds(second), None)
    }
    #[test]
    fn clip_window_starts_at_zero_with_a_lagging_video_branch() {
        let _ = gst::init();
        let mut ring = Ring::new(5, "ram", Path::new("/tmp"), 1000).unwrap();
        for second in 0..=70 {
            ring.push_video(packet(second, true), None).unwrap();
        }
        for second in 0..=71 {
            ring.push_audio(packet(second, true), None).unwrap();
        }
        let snapshot = ring.snapshot(None);
        let first_video = snapshot.video.first().unwrap().pts();
        let first_audio = snapshot.audio.first().unwrap().pts();
        assert_eq!(
            first_audio, first_video,
            "el audio debe empezar donde el vídeo, no un segundo después"
        );
        assert!(
            (ring.buffered_seconds() - 5.0).abs() < 1e-6,
            "la UI sigue mostrando la ventana configurada, no la retención"
        );
    }
}
