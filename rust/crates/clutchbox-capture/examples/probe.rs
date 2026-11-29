use anyhow::{Context, Result};
use clutchbox_capture::portal::PortalSession;
use gstreamer as gst;
use gstreamer::prelude::*;
use std::os::fd::AsRawFd;
fn main() -> Result<()> {
    gst::init().context("inicializando GStreamer")?;
    let out = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "/tmp/clutchbox-probe.mp4".into());
    let _ = std::fs::remove_file(&out);
    let session = PortalSession::open(true, None, None, None, None)?;
    let node = session.stream().node_id;
    println!(
        "portal: nodo PipeWire {node}, restore_token={:?}",
        session.stream().restore_token
    );
    let fd = session.pipewire_fd()?;
    let pipeline = gst::Pipeline::new();
    let src = gst::ElementFactory::make("pipewiresrc")
        .property("path", node as i32)
        .property("fd", fd.as_raw_fd())
        .property("do-timestamp", true)
        .build()
        .context("creando pipewiresrc")?;
    let convert = gst::ElementFactory::make("videoconvert").build()?;
    let caps = gst::Caps::builder("video/x-raw")
        .field("format", "NV12")
        .build();
    let capsfilter = gst::ElementFactory::make("capsfilter")
        .property("caps", &caps)
        .build()?;
    let enc = gst::ElementFactory::make("vah264enc")
        .property("bitrate", 25000u32)
        .build()
        .context("creando vah264enc (¿gst-plugin-va?)")?;
    let parse = gst::ElementFactory::make("h264parse").build()?;
    let mux = gst::ElementFactory::make("mp4mux").build()?;
    let sink = gst::ElementFactory::make("filesink")
        .property("location", &out)
        .build()?;
    pipeline.add_many([&src, &convert, &capsfilter, &enc, &parse, &mux, &sink])?;
    gst::Element::link_many([&src, &convert, &capsfilter, &enc, &parse, &mux, &sink])?;
    pipeline.set_state(gst::State::Playing)?;
    let bus = pipeline.bus().context("bus del pipeline")?;
    println!("capturando 5 s…");
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    while std::time::Instant::now() < deadline {
        if let Some(msg) = bus.timed_pop_filtered(
            gst::ClockTime::from_mseconds(250),
            &[gst::MessageType::Error, gst::MessageType::Eos],
        ) {
            eprintln!("mensaje inesperado: {msg:?}");
            pipeline.set_state(gst::State::Null)?;
            anyhow::bail!("el pipeline terminó antes de tiempo");
        }
    }
    pipeline.send_event(gst::event::Eos::new());
    let msg = bus.timed_pop_filtered(
        gst::ClockTime::from_seconds(10),
        &[gst::MessageType::Eos, gst::MessageType::Error],
    );
    pipeline.set_state(gst::State::Null)?;
    session.close();
    match msg {
        Some(msg) if msg.type_() == gst::MessageType::Eos => {
            let size = std::fs::metadata(&out)?.len();
            println!("OK: {out} ({size} bytes)");
            Ok(())
        }
        Some(msg) => anyhow::bail!("error de GStreamer: {:?}", msg),
        None => anyhow::bail!("sin EOS del pipeline"),
    }
}
