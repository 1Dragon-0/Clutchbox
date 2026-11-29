use crate::ring::Packet;
use anyhow::{Context, Result};
use gstreamer as gst;
use gstreamer::prelude::*;
use gstreamer_app::AppSrc;
use std::path::{Path, PathBuf};
pub struct ClipWriter {
    pipeline: gst::Pipeline,
    video: AppSrc,
    audio: Option<AppSrc>,
    bus: gst::Bus,
    path: PathBuf,
    offset: Option<gst::ClockTime>,
    video_pushed: usize,
    waiting_keyframe: bool,
}
impl ClipWriter {
    pub fn open(
        path: &Path,
        video_caps: &gst::Caps,
        audio_caps: Option<&gst::Caps>,
    ) -> Result<Self> {
        let pipeline = gst::Pipeline::new();
        let video = gst::ElementFactory::make("appsrc")
            .property("format", gst::Format::Time)
            .property("is-live", false)
            .build()
            .context("creando appsrc de vídeo")?;
        let video = video
            .downcast::<AppSrc>()
            .map_err(|_| anyhow::anyhow!("appsrc de vídeo inesperado"))?;
        video.set_caps(Some(video_caps));
        let vparse = gst::ElementFactory::make("h264parse").build()?;
        let mux = gst::ElementFactory::make("mp4mux").build()?;
        let sink = gst::ElementFactory::make("filesink")
            .property("location", path.to_string_lossy().as_ref())
            .build()?;
        pipeline.add_many([video.upcast_ref(), &vparse, &mux, &sink])?;
        gst::Element::link_many([video.upcast_ref(), &vparse, &mux])?;
        gst::Element::link_many([&mux, &sink])?;
        let audio = match audio_caps {
            Some(caps) => {
                let audio = gst::ElementFactory::make("appsrc")
                    .property("format", gst::Format::Time)
                    .property("is-live", false)
                    .build()
                    .context("creando appsrc de audio")?;
                let audio = audio
                    .downcast::<AppSrc>()
                    .map_err(|_| anyhow::anyhow!("appsrc de audio inesperado"))?;
                audio.set_caps(Some(caps));
                let aparse = gst::ElementFactory::make("aacparse").build()?;
                let queue = gst::ElementFactory::make("queue").build()?;
                pipeline.add_many([audio.upcast_ref(), &aparse, &queue])?;
                gst::Element::link_many([audio.upcast_ref(), &aparse, &queue, &mux])?;
                Some(audio)
            }
            None => None,
        };
        pipeline.set_state(gst::State::Playing)?;
        let bus = pipeline.bus().context("bus del muxer")?;
        Ok(Self {
            pipeline,
            video,
            audio,
            bus,
            path: path.to_path_buf(),
            offset: None,
            video_pushed: 0,
            waiting_keyframe: true,
        })
    }
    fn shift(&mut self, pts: gst::ClockTime) -> gst::ClockTime {
        let offset = *self.offset.get_or_insert(pts);
        pts.saturating_sub(offset)
    }
    pub fn needs_keyframe(&self) -> bool {
        self.waiting_keyframe
    }
    pub fn push_video(&mut self, packet: &Packet) -> Result<()> {
        if self.waiting_keyframe {
            if !packet.keyframe {
                return Ok(());
            }
            self.waiting_keyframe = false;
        }
        let pts = self.shift(packet.pts);
        let mut buffer = packet.buffer.clone();
        let offset = self.offset.unwrap_or(gst::ClockTime::ZERO);
        {
            let buffer = buffer.make_mut();
            buffer.set_pts(Some(pts));
            if let Some(dts) = packet.dts {
                buffer.set_dts(Some(dts.saturating_sub(offset)));
            }
        }
        self.video
            .push_buffer(buffer)
            .map_err(|error| anyhow::anyhow!("empujando vídeo al muxer: {error}"))?;
        self.video_pushed += 1;
        Ok(())
    }
    pub fn push_audio(&mut self, packet: &Packet) -> Result<()> {
        let Some(audio) = &self.audio else {
            return Ok(());
        };
        if self.waiting_keyframe {
            return Ok(());
        }
        let Some(offset) = self.offset else {
            return Ok(());
        };
        if packet.pts < offset {
            return Ok(());
        }
        let mut buffer = packet.buffer.clone();
        {
            let buffer = buffer.make_mut();
            buffer.set_pts(Some(packet.pts.saturating_sub(offset)));
            if let Some(dts) = packet.dts {
                buffer.set_dts(Some(dts.saturating_sub(offset)));
            }
        }
        audio
            .push_buffer(buffer)
            .map_err(|error| anyhow::anyhow!("empujando audio al muxer: {error}"))?;
        Ok(())
    }
    pub fn finish(self) -> Result<PathBuf> {
        if self.video_pushed == 0 {
            self.pipeline.set_state(gst::State::Null)?;
            anyhow::bail!("no hay fotogramas que guardar");
        }
        let _ = self.video.end_of_stream();
        if let Some(audio) = &self.audio {
            let _ = audio.end_of_stream();
        }
        let message = self.bus.timed_pop_filtered(
            gst::ClockTime::from_seconds(20),
            &[gst::MessageType::Eos, gst::MessageType::Error],
        );
        self.pipeline.set_state(gst::State::Null)?;
        match message {
            Some(message) if message.type_() == gst::MessageType::Eos => Ok(self.path),
            Some(message) => {
                if let gst::MessageView::Error(error) = message.view() {
                    anyhow::bail!(
                        "el muxer falló: {} ({})",
                        error.error(),
                        error.debug().unwrap_or_default()
                    );
                }
                anyhow::bail!("el muxer terminó con un mensaje inesperado")
            }
            None => anyhow::bail!("el muxer no terminó a tiempo"),
        }
    }
}
