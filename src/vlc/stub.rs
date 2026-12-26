use std::sync::mpsc;
use std::thread;

use rune::native_surface::macos::PixelBuffer;
use rune::{NativeSurface, Waker};

use super::surface_bridge::make_demo_cinema_frame;
use super::{
    AudioDevice, EngineCommand, EngineEvent, MediaMeta, MediaSource, PlaybackHandle,
    PlaybackStatus, TrackInfo, TrackKind,
};

pub fn spawn_stub_engine(waker: Option<Waker>) -> PlaybackHandle {
    spawn_stub_engine_with_error(waker, None)
}

pub fn spawn_stub_engine_with_error(
    waker: Option<Waker>,
    startup_err: Option<String>,
) -> PlaybackHandle {
    let surface = NativeSurface::new();
    if let Some(w) = &waker {
        surface.set_waker(w.clone());
    }
    // Push a deterministic initial 16:9 cinema frame so headless snapshots look crisp.
    let demo = make_demo_cinema_frame(960, 540);
    let pb = PixelBuffer::from_bytes(&demo).expect("demo BGRA frame converts to macOS PixelBuffer");
    surface.push(pb, 1).expect("push demo frame to NativeSurface");

    let (cmd_tx, cmd_rx) = mpsc::channel::<EngineCommand>();
    let (event_tx, event_rx) = mpsc::channel::<EngineEvent>();

    let _ = event_tx.send(EngineEvent::Ready {
        vlc_version: "4.0.0-dev (stub)".into(),
        runtime_dir: "stub".into(),
        eq_presets: vec![
            "Flat".into(),
            "Cinema".into(),
            "Voice".into(),
            "Bass Boost".into(),
            "Music".into(),
            "Night".into(),
        ],
        eq_frequencies: vec![
            60.0, 170.0, 310.0, 600.0, 1000.0, 3000.0, 6000.0, 12000.0, 14000.0, 16000.0,
        ],
    });
    if let Some(err) = startup_err {
        let _ = event_tx.send(EngineEvent::Error(err));
    }

    thread::Builder::new()
        .name("vlc-stub".into())
        .spawn(move || {
            let mut duration_ms: i64 = 1_386_000; // 23:06
            let mut time_ms: i64 = 412_000; // 06:52
            let mut playing = true;
            let mut volume = 100;
            let mut muted = false;
            let mut current_title = "Untitled".to_string();
            let mut video_tracks: Vec<TrackInfo> = Vec::new();
            let mut audio_tracks: Vec<TrackInfo> = Vec::new();
            let mut subtitle_tracks: Vec<TrackInfo> = Vec::new();

            let emit_stub_tracks = |event_tx: &mpsc::Sender<EngineEvent>,
                                    title: &str,
                                    video: &[TrackInfo],
                                    audio: &[TrackInfo],
                                    subtitles: &[TrackInfo]| {
                let _ = event_tx.send(EngineEvent::TracksUpdated {
                    video: video.to_vec(),
                    audio: audio.to_vec(),
                    subtitles: subtitles.to_vec(),
                    meta: MediaMeta {
                        title: title.to_string(),
                        artist: String::new(),
                        album: String::new(),
                        video_codec: "HEVC".into(),
                        audio_codec: "AAC".into(),
                        resolution: "1920×1080".into(),
                        sample_rate: "48.0 kHz · 6 ch".into(),
                    },
                });
            };

            while let Ok(cmd) = cmd_rx.recv() {
                match cmd {
                    EngineCommand::Shutdown => break,
                    EngineCommand::Open {
                        source,
                        start_time_ms,
                    } => {
                        current_title = match source {
                            MediaSource::File(p) => p
                                .file_stem()
                                .map(|s| s.to_string_lossy().into_owned())
                                .unwrap_or_else(|| "Untitled".into()),
                            MediaSource::Url(u) => u,
                        };
                        time_ms = start_time_ms.unwrap_or(0);
                        duration_ms = 1_386_000;
                        playing = true;
                        video_tracks = vec![TrackInfo {
                            id: "v0".into(),
                            name: "HEVC 1080p".into(),
                            language: None,
                            codec: "HEVC".into(),
                            selected: true,
                            kind: TrackKind::Video,
                            width: 1920,
                            height: 1080,
                            channels: 0,
                            sample_rate: 0,
                        }];
                        audio_tracks = vec![
                            TrackInfo {
                                id: "a0".into(),
                                name: "English (5.1 AAC)".into(),
                                language: Some("en".into()),
                                codec: "AAC".into(),
                                selected: true,
                                kind: TrackKind::Audio,
                                width: 0,
                                height: 0,
                                channels: 6,
                                sample_rate: 48000,
                            },
                            TrackInfo {
                                id: "a1".into(),
                                name: "Japanese (Stereo)".into(),
                                language: Some("ja".into()),
                                codec: "FLAC".into(),
                                selected: false,
                                kind: TrackKind::Audio,
                                width: 0,
                                height: 0,
                                channels: 2,
                                sample_rate: 48000,
                            },
                        ];
                        subtitle_tracks = vec![
                            TrackInfo {
                                id: "s0".into(),
                                name: "English [ASS]".into(),
                                language: Some("en".into()),
                                codec: "ASS".into(),
                                selected: true,
                                kind: TrackKind::Subtitle,
                                width: 0,
                                height: 0,
                                channels: 0,
                                sample_rate: 0,
                            },
                            TrackInfo {
                                id: "s1".into(),
                                name: "Spanish [SRT]".into(),
                                language: Some("es".into()),
                                codec: "SRT".into(),
                                selected: false,
                                kind: TrackKind::Subtitle,
                                width: 0,
                                height: 0,
                                channels: 0,
                                sample_rate: 0,
                            },
                        ];
                        let _ = event_tx.send(EngineEvent::StatusChanged(PlaybackStatus::Playing));
                        let _ = event_tx.send(EngineEvent::DurationChanged(duration_ms));
                        let _ = event_tx.send(EngineEvent::TimeChanged {
                            time_ms,
                            position: time_ms as f64 / duration_ms as f64,
                        });
                        emit_stub_tracks(
                            &event_tx,
                            &current_title,
                            &video_tracks,
                            &audio_tracks,
                            &subtitle_tracks,
                        );
                        let _ = event_tx.send(EngineEvent::AudioDevicesUpdated {
                            devices: vec![
                                AudioDevice {
                                    id: "macbook-speakers".into(),
                                    description: "MacBook Pro Speakers".into(),
                                },
                                AudioDevice {
                                    id: "airpods-pro".into(),
                                    description: "AirPods Pro".into(),
                                },
                            ],
                            active_id: Some("macbook-speakers".into()),
                        });
                    }
                    EngineCommand::SelectTrack { kind, track_id } => {
                        let list = match kind {
                            TrackKind::Video => &mut video_tracks,
                            TrackKind::Audio => &mut audio_tracks,
                            TrackKind::Subtitle => &mut subtitle_tracks,
                        };
                        for tr in list.iter_mut() {
                            tr.selected = track_id.as_deref() == Some(tr.id.as_str());
                        }
                        emit_stub_tracks(
                            &event_tx,
                            &current_title,
                            &video_tracks,
                            &audio_tracks,
                            &subtitle_tracks,
                        );
                    }
                    EngineCommand::AddSubtitleFile(path) => {
                        let name = path
                            .file_name()
                            .map(|s| s.to_string_lossy().into_owned())
                            .unwrap_or_else(|| "External.srt".into());
                        let id = format!("ext:{}", path.display());
                        for st in &mut subtitle_tracks {
                            st.selected = false;
                        }
                        if let Some(existing) = subtitle_tracks.iter_mut().find(|t| t.id == id) {
                            existing.selected = true;
                        } else {
                            subtitle_tracks.push(TrackInfo {
                                id,
                                name,
                                language: None,
                                codec: "SRT".into(),
                                selected: true,
                                kind: TrackKind::Subtitle,
                                width: 0,
                                height: 0,
                                channels: 0,
                                sample_rate: 0,
                            });
                        }
                        emit_stub_tracks(
                            &event_tx,
                            &current_title,
                            &video_tracks,
                            &audio_tracks,
                            &subtitle_tracks,
                        );
                    }
                    EngineCommand::Play => {
                        playing = true;
                        let _ = event_tx.send(EngineEvent::StatusChanged(PlaybackStatus::Playing));
                    }
                    EngineCommand::Pause => {
                        playing = false;
                        let _ = event_tx.send(EngineEvent::StatusChanged(PlaybackStatus::Paused));
                    }
                    EngineCommand::TogglePause => {
                        playing = !playing;
                        let _ = event_tx.send(EngineEvent::StatusChanged(if playing {
                            PlaybackStatus::Playing
                        } else {
                            PlaybackStatus::Paused
                        }));
                    }
                    EngineCommand::Stop => {
                        playing = false;
                        time_ms = 0;
                        let _ = event_tx.send(EngineEvent::StatusChanged(PlaybackStatus::Stopped));
                    }
                    EngineCommand::SeekMs(ms) => {
                        time_ms = ms.clamp(0, duration_ms);
                        let _ = event_tx.send(EngineEvent::TimeChanged {
                            time_ms,
                            position: time_ms as f64 / duration_ms.max(1) as f64,
                        });
                    }
                    EngineCommand::SeekPos(pos) => {
                        let p = pos.clamp(0.0, 1.0);
                        time_ms = (p * duration_ms as f64) as i64;
                        let _ = event_tx.send(EngineEvent::TimeChanged {
                            time_ms,
                            position: p,
                        });
                    }
                    EngineCommand::JumpMs(delta) => {
                        time_ms = (time_ms + delta).clamp(0, duration_ms);
                        let _ = event_tx.send(EngineEvent::TimeChanged {
                            time_ms,
                            position: time_ms as f64 / duration_ms.max(1) as f64,
                        });
                    }
                    EngineCommand::SetVolume(v) => {
                        volume = v.clamp(0, 200);
                        let _ = event_tx.send(EngineEvent::VolumeChanged { volume, muted });
                    }
                    EngineCommand::SetMute(m) => {
                        muted = m;
                        let _ = event_tx.send(EngineEvent::VolumeChanged { volume, muted });
                    }
                    EngineCommand::SetRate(r) => {
                        let _ = event_tx.send(EngineEvent::RateChanged(r.clamp(0.25, 4.0)));
                    }
                    EngineCommand::SetAudioDevice(dev_id) => {
                        let _ = event_tx.send(EngineEvent::AudioDevicesUpdated {
                            devices: vec![
                                AudioDevice {
                                    id: "macbook-speakers".into(),
                                    description: "MacBook Pro Speakers".into(),
                                },
                                AudioDevice {
                                    id: "airpods-pro".into(),
                                    description: "AirPods Pro".into(),
                                },
                            ],
                            active_id: Some(dev_id),
                        });
                    }
                    _ => {}
                }
                if let Some(w) = &waker {
                    w();
                }
            }
        })
        .ok();

    PlaybackHandle {
        tx: cmd_tx,
        rx: event_rx,
        surface,
        is_stub: true,
    }
}
