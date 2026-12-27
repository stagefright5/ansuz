#![allow(dead_code)]

pub mod engine;
pub mod ffi;
pub mod loader;
pub mod stub;
pub mod surface_bridge;

use std::path::PathBuf;
use std::sync::mpsc::{Receiver, Sender};
use std::sync::{Arc, Mutex};

use rune::{NativeSurface, Waker};
use serde::{Deserialize, Serialize};

/// Thread-safe late-bound waker shared between the UI thread (`setup`) and the
/// background playback worker / libVLC C callbacks.
#[derive(Clone, Default)]
pub(crate) struct SharedWaker(Arc<Mutex<Option<Waker>>>);

impl SharedWaker {
    pub fn new(initial: Option<Waker>) -> Self {
        Self(Arc::new(Mutex::new(initial)))
    }

    pub fn set(&self, wake: Waker) {
        if let Ok(mut slot) = self.0.lock() {
            *slot = Some(wake);
        }
    }

    pub fn wake(&self) {
        let maybe = self.0.lock().ok().and_then(|slot| slot.clone());
        if let Some(w) = maybe {
            w();
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum TrackKind {
    Video,
    Audio,
    Subtitle,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TrackInfo {
    pub id: String,
    pub name: String,
    pub language: Option<String>,
    pub codec: String,
    pub selected: bool,
    pub kind: TrackKind,
    pub width: u32,
    pub height: u32,
    pub channels: u32,
    pub sample_rate: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AudioDevice {
    pub id: String,
    pub description: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlaybackStatus {
    Stopped,
    Opening,
    Playing,
    Paused,
    Buffering,
    Error,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct VideoAdjust {
    pub enabled: bool,
    pub contrast: f32,   // 0.0..=2.0 (default 1.0)
    pub brightness: f32, // 0.0..=2.0 (default 1.0)
    pub hue: f32,        // -180.0..=180.0 (default 0.0)
    pub saturation: f32, // 0.0..=3.0 (default 1.0)
    pub gamma: f32,      // 0.01..=10.0 (default 1.0)
}

impl VideoAdjust {
    pub fn neutral() -> Self {
        Self {
            enabled: false,
            contrast: 1.0,
            brightness: 1.0,
            hue: 0.0,
            saturation: 1.0,
            gamma: 1.0,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SubtitleStyle {
    pub color_rgb: u32,
    pub outline_thickness: i32,
    pub bg_opacity: i32,
    pub bold: bool,
}

impl Default for SubtitleStyle {
    fn default() -> Self {
        Self {
            color_rgb: 0xFFFFFF,
            outline_thickness: 4,
            bg_opacity: 0,
            bold: false,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct MediaMeta {
    pub title: String,
    pub artist: String,
    pub album: String,
    pub video_codec: String,
    pub audio_codec: String,
    pub resolution: String,
    pub sample_rate: String,
}

#[derive(Clone, Debug)]
pub enum MediaSource {
    File(PathBuf),
    Url(String),
}

#[derive(Clone, Debug)]
pub enum EngineCommand {
    Open {
        source: MediaSource,
        start_time_ms: Option<i64>,
    },
    Play,
    Pause,
    TogglePause,
    Stop,
    SeekMs(i64),
    SeekPos(f64),
    JumpMs(i64),
    SetVolume(i32),
    SetMute(bool),
    SetRate(f32),
    NextFrame,
    PrevFrame,
    SelectTrack {
        kind: TrackKind,
        track_id: Option<String>,
    },
    AddSubtitleFile(PathBuf),
    SetSubDelayMs(i64),
    SetSubScale(f32),
    SetSubtitleStyle(SubtitleStyle),
    SetAudioDelayMs(i64),
    SetAudioOutputModule(String),
    SetAudioDevice(String),
    RefreshAudioDevices,
    SetEqualizer {
        enabled: bool,
        preamp: f32,
        bands: [f32; 10],
    },
    SetVideoAdjust(VideoAdjust),
    SetAspectRatio(Option<String>),
    SetCropRatio(u32, u32),
    SetVideoScale(f32),
    SetAbLoop(Option<(i64, i64)>),
    Shutdown,
}

#[derive(Clone, Debug)]
pub enum EngineEvent {
    Ready {
        vlc_version: String,
        runtime_dir: String,
        eq_presets: Vec<String>,
        eq_frequencies: Vec<f32>,
    },
    StatusChanged(PlaybackStatus),
    TimeChanged {
        time_ms: i64,
        position: f64,
    },
    DurationChanged(i64),
    RateChanged(f32),
    VolumeChanged {
        volume: i32,
        muted: bool,
    },
    TracksUpdated {
        video: Vec<TrackInfo>,
        audio: Vec<TrackInfo>,
        subtitles: Vec<TrackInfo>,
        meta: MediaMeta,
    },
    AudioDevicesUpdated {
        devices: Vec<AudioDevice>,
        active_id: Option<String>,
    },
    VideoDimensionsChanged {
        width: u32,
        height: u32,
    },
    MediaEnded,
    Error(String),
}

/// Handle owned by the UI state to control playback without blocking the render thread.
pub struct PlaybackHandle {
    tx: Sender<EngineCommand>,
    rx: Receiver<EngineEvent>,
    pub surface: NativeSurface,
    pub(crate) waker: SharedWaker,
    pub is_stub: bool,
}

impl PlaybackHandle {
    pub fn send(&self, cmd: EngineCommand) {
        let _ = self.tx.send(cmd);
    }

    pub fn drain_events(&self) -> Vec<EngineEvent> {
        let mut out = Vec::new();
        while let Ok(ev) = self.rx.try_recv() {
            out.push(ev);
        }
        out
    }

    pub fn set_waker(&self, wake: Waker) {
        self.surface.set_waker(wake.clone());
        self.waker.set(wake);
    }
}

impl Drop for PlaybackHandle {
    fn drop(&mut self) {
        let _ = self.tx.send(EngineCommand::Shutdown);
    }
}

pub fn create_engine(
    headless: bool,
    aout: &str,
    native_nsview: Option<usize>,
    waker: Option<Waker>,
) -> PlaybackHandle {
    let shared_waker = SharedWaker::new(waker);
    if headless {
        stub::spawn_stub_engine(shared_waker)
    } else {
        match engine::spawn_libvlc_engine(aout, native_nsview, shared_waker.clone()) {
            Ok(handle) => handle,
            Err(err) => {
                eprintln!("[ansuz] falling back to stub engine: {err}");
                stub::spawn_stub_engine_with_error(shared_waker, Some(err))
            }
        }
    }
}
