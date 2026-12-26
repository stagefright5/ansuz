use std::ffi::{c_char, c_double, c_float, c_void, CStr, CString};
use std::path::Path;
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use rune::{NativeSurface, Waker};

use super::ffi::*;
use super::loader::LibVlcApi;
use super::surface_bridge::{
    vlc_video_cleanup_cb, vlc_video_display_cb, vlc_video_format_cb, vlc_video_lock_cb,
    vlc_video_unlock_cb, SurfaceBridge,
};
use super::{
    AudioDevice, EngineCommand, EngineEvent, MediaMeta, MediaSource, PlaybackHandle,
    PlaybackStatus, SubtitleStyle, TrackInfo, TrackKind,
};

enum WorkerMsg {
    Cmd(EngineCommand),
    RefreshTracks,
    RefreshAudioDevices,
}

struct CallbackCtx {
    event_tx: Sender<EngineEvent>,
    worker_tx: Sender<WorkerMsg>,
    waker: Option<Waker>,
    last_time_emit_ms: AtomicI64,
    start_instant: Instant,
}

impl CallbackCtx {
    fn emit(&self, ev: EngineEvent) {
        let _ = self.event_tx.send(ev);
        if let Some(w) = &self.waker {
            w();
        }
    }
}

unsafe extern "C" fn cb_state_changed(opaque: *mut c_void, state: libvlc_state_t) {
    if opaque.is_null() {
        return;
    }
    let ctx = unsafe { &*(opaque as *const CallbackCtx) };
    let status = match state {
        LIBVLC_STATE_OPENING => PlaybackStatus::Opening,
        LIBVLC_STATE_PLAYING => PlaybackStatus::Playing,
        LIBVLC_STATE_PAUSED => PlaybackStatus::Paused,
        LIBVLC_STATE_STOPPED | LIBVLC_STATE_STOPPING | LIBVLC_STATE_NOTHING_SPECIAL => {
            PlaybackStatus::Stopped
        }
        LIBVLC_STATE_ERROR => PlaybackStatus::Error,
        _ => PlaybackStatus::Stopped,
    };
    ctx.emit(EngineEvent::StatusChanged(status));
    if matches!(status, PlaybackStatus::Playing) {
        let _ = ctx.worker_tx.send(WorkerMsg::RefreshTracks);
        let _ = ctx.worker_tx.send(WorkerMsg::RefreshAudioDevices);
    }
}

unsafe extern "C" fn cb_media_stopping(
    opaque: *mut c_void,
    _media: *mut libvlc_media_t,
    reason: libvlc_stopping_reason_t,
) {
    if opaque.is_null() {
        return;
    }
    let ctx = unsafe { &*(opaque as *const CallbackCtx) };
    if reason == LIBVLC_STOPPING_REASON_EOS {
        ctx.emit(EngineEvent::MediaEnded);
    } else if reason == LIBVLC_STOPPING_REASON_ERROR {
        ctx.emit(EngineEvent::Error("Playback stopped due to a decoder or I/O error.".into()));
    }
}

unsafe extern "C" fn cb_buffering_changed(opaque: *mut c_void, buffering: c_float) {
    if opaque.is_null() {
        return;
    }
    let ctx = unsafe { &*(opaque as *const CallbackCtx) };
    if buffering < 99.5 {
        ctx.emit(EngineEvent::StatusChanged(PlaybackStatus::Buffering));
    }
}

unsafe extern "C" fn cb_rate_changed(opaque: *mut c_void, rate: c_float) {
    if opaque.is_null() {
        return;
    }
    let ctx = unsafe { &*(opaque as *const CallbackCtx) };
    ctx.emit(EngineEvent::RateChanged(rate));
}

unsafe extern "C" fn cb_position_changed(
    opaque: *mut c_void,
    time_us: libvlc_time_t,
    pos: c_double,
) {
    if opaque.is_null() {
        return;
    }
    let ctx = unsafe { &*(opaque as *const CallbackCtx) };
    let now_ms = ctx.start_instant.elapsed().as_millis() as i64;
    let prev = ctx.last_time_emit_ms.load(Ordering::Relaxed);
    if now_ms.saturating_sub(prev) >= 120 {
        ctx.last_time_emit_ms.store(now_ms, Ordering::Relaxed);
        ctx.emit(EngineEvent::TimeChanged {
            time_ms: (time_us / 1_000).max(0),
            position: pos.clamp(0.0, 1.0),
        });
    }
}

unsafe extern "C" fn cb_length_changed(opaque: *mut c_void, length_us: libvlc_time_t) {
    if opaque.is_null() {
        return;
    }
    let ctx = unsafe { &*(opaque as *const CallbackCtx) };
    ctx.emit(EngineEvent::DurationChanged((length_us / 1_000).max(0)));
}

unsafe extern "C" fn cb_track_list_changed(
    opaque: *mut c_void,
    _action: libvlc_list_action_t,
    _kind: libvlc_track_type_t,
    _id: *const c_char,
) {
    if opaque.is_null() {
        return;
    }
    let ctx = unsafe { &*(opaque as *const CallbackCtx) };
    let _ = ctx.worker_tx.send(WorkerMsg::RefreshTracks);
}

unsafe extern "C" fn cb_track_selection_changed(
    opaque: *mut c_void,
    _kind: libvlc_track_type_t,
    _unselected_id: *const c_char,
    _selected_id: *const c_char,
) {
    if opaque.is_null() {
        return;
    }
    let ctx = unsafe { &*(opaque as *const CallbackCtx) };
    let _ = ctx.worker_tx.send(WorkerMsg::RefreshTracks);
}

unsafe extern "C" fn cb_audio_volume_changed(opaque: *mut c_void, volume: c_float) {
    if opaque.is_null() {
        return;
    }
    let ctx = unsafe { &*(opaque as *const CallbackCtx) };
    if volume >= 0.0 {
        let pct = (volume * 100.0).round().clamp(0.0, 200.0) as i32;
        ctx.emit(EngineEvent::VolumeChanged {
            volume: pct,
            muted: false,
        });
    }
}

unsafe extern "C" fn cb_audio_mute_changed(opaque: *mut c_void, muted: bool) {
    if opaque.is_null() {
        return;
    }
    let ctx = unsafe { &*(opaque as *const CallbackCtx) };
    ctx.emit(EngineEvent::VolumeChanged { volume: -1, muted });
}

unsafe extern "C" fn cb_audio_device_changed(opaque: *mut c_void, _device: *const c_char) {
    if opaque.is_null() {
        return;
    }
    let ctx = unsafe { &*(opaque as *const CallbackCtx) };
    let _ = ctx.worker_tx.send(WorkerMsg::RefreshAudioDevices);
}

pub fn spawn_libvlc_engine(
    aout: &str,
    native_nsview: Option<usize>,
    waker: Option<Waker>,
) -> Result<PlaybackHandle, String> {
    let surface = NativeSurface::new();
    if let Some(w) = &waker {
        surface.set_waker(w.clone());
    }

    let (cmd_tx, cmd_rx) = mpsc::channel::<EngineCommand>();
    let (event_tx, event_rx) = mpsc::channel::<EngineEvent>();
    let (init_tx, init_rx) = mpsc::sync_channel::<Result<(), String>>(1);

    let worker_surface = surface.clone();
    let worker_event_tx = event_tx.clone();
    let aout_owned = aout.to_string();

    thread::Builder::new()
        .name("vlc-worker".into())
        .spawn(move || {
            run_vlc_worker(
                &aout_owned,
                native_nsview,
                cmd_rx,
                worker_event_tx,
                worker_surface,
                waker,
                init_tx,
            );
        })
        .map_err(|e| format!("failed to spawn vlc-worker thread: {e}"))?;

    match init_rx.recv_timeout(Duration::from_secs(30)) {
        Ok(Ok(())) => Ok(PlaybackHandle {
            tx: cmd_tx,
            rx: event_rx,
            surface,
            is_stub: false,
        }),
        Ok(Err(err)) => Err(err),
        Err(_) => Err("timed out initializing bundled libVLC 4.0 engine".into()),
    }
}

fn run_vlc_worker(
    aout: &str,
    native_nsview: Option<usize>,
    cmd_rx: Receiver<EngineCommand>,
    event_tx: Sender<EngineEvent>,
    surface: NativeSurface,
    waker: Option<Waker>,
    init_tx: mpsc::SyncSender<Result<(), String>>,
) {
    let api = match LibVlcApi::load() {
        Ok(api) => Arc::new(api),
        Err(err) => {
            let _ = init_tx.send(Err(err));
            return;
        }
    };

    let use_native_gpu = native_nsview.is_some();
    let aout_arg = match aout {
        "auhal" | "avsamplebuffer" => format!("--aout={aout}"),
        _ => "--aout=avsamplebuffer".to_string(),
    };
    let verbose_env =
        std::env::var_os("ANSUZ_VERBOSE").is_some() || std::env::var_os("VLC_RUNE_VERBOSE").is_some();

    // When a native macOS NSView is provided (all interactive runs), run VLC 4's exact
    // hardware pipeline: VideoToolbox hardware decoding + AVSampleBufferDisplayLayer
    // (HDR10/HLG/Dolby Vision/EDR) + AVSampleBufferAudioRenderer (Spatial Audio) with
    // zero CPU pixel copies. Fall back to vmem only in headless/unit-test environments.
    let mut raw_args: Vec<&str> = vec![
        "--ignore-config",
        "--no-video-title-show",
        "--no-stats",
        aout_arg.as_str(),
    ];
    if !use_native_gpu {
        raw_args.push("--dec-dev=none");
    }
    if verbose_env {
        raw_args.push("-vv");
    } else {
        raw_args.push("--quiet");
    }

    let args_c: Vec<CString> = raw_args
        .iter()
        .filter_map(|s| CString::new(*s).ok())
        .collect();
    let arg_ptrs: Vec<*const c_char> = args_c.iter().map(|s| s.as_ptr()).collect();

    let instance = unsafe { (api.libvlc_new)(arg_ptrs.len() as i32, arg_ptrs.as_ptr()) };
    if instance.is_null() {
        let _ = init_tx.send(Err(format!(
            "libvlc_new() returned NULL (runtime dir: {})",
            api.runtime_dir.display()
        )));
        return;
    }

    let (worker_tx, worker_rx) = mpsc::channel::<WorkerMsg>();

    // Bridge user EngineCommand channel into unified WorkerMsg channel
    let forward_tx = worker_tx.clone();
    thread::Builder::new()
        .name("vlc-cmd-relay".into())
        .spawn(move || {
            while let Ok(cmd) = cmd_rx.recv() {
                let is_shutdown = matches!(cmd, EngineCommand::Shutdown);
                if forward_tx.send(WorkerMsg::Cmd(cmd)).is_err() || is_shutdown {
                    break;
                }
            }
        })
        .ok();

    let cb_ctx = Box::new(CallbackCtx {
        event_tx: event_tx.clone(),
        worker_tx: worker_tx.clone(),
        waker: waker.clone(),
        last_time_emit_ms: AtomicI64::new(0),
        start_instant: Instant::now(),
    });
    let cb_ctx_ptr = Box::into_raw(cb_ctx);

    let cbs = libvlc_media_player_cbs {
        version: 0,
        on_media_stopping: Some(cb_media_stopping),
        on_state_changed: Some(cb_state_changed),
        on_buffering_changed: Some(cb_buffering_changed),
        on_rate_changed: Some(cb_rate_changed),
        on_position_changed: Some(cb_position_changed),
        on_length_changed: Some(cb_length_changed),
        on_track_list_changed: Some(cb_track_list_changed),
        on_track_selection_changed: Some(cb_track_selection_changed),
        on_audio_volume_changed: Some(cb_audio_volume_changed),
        on_audio_mute_changed: Some(cb_audio_mute_changed),
        on_audio_device_changed: Some(cb_audio_device_changed),
        ..Default::default()
    };

    let mp = unsafe { (api.libvlc_media_player_new)(instance, &cbs, cb_ctx_ptr as *mut c_void) };
    if mp.is_null() {
        unsafe {
            let _ = Box::from_raw(cb_ctx_ptr);
            (api.libvlc_release)(instance);
        }
        let _ = init_tx.send(Err("libvlc_media_player_new() returned NULL".into()));
        return;
    }

    let bridge_ptr: *mut SurfaceBridge = if let Some(ns_view_addr) = native_nsview {
        unsafe {
            (api.libvlc_media_player_set_nsobject)(mp, ns_view_addr as *mut c_void);
            (api.libvlc_video_set_mouse_input)(mp, 0);
            (api.libvlc_video_set_key_input)(mp, 0);
        }
        std::ptr::null_mut()
    } else {
        let bridge = SurfaceBridge::new(surface, event_tx.clone());
        let ptr = Box::into_raw(bridge);
        unsafe {
            (api.libvlc_video_set_format_callbacks)(
                mp,
                Some(vlc_video_format_cb),
                Some(vlc_video_cleanup_cb),
            );
            (api.libvlc_video_set_callbacks)(
                mp,
                Some(vlc_video_lock_cb),
                Some(vlc_video_unlock_cb),
                Some(vlc_video_display_cb),
                ptr as *mut c_void,
            );
        }
        ptr
    };

    // Read VLC built-in equalizer presets & frequencies
    let (eq_presets, eq_frequencies) = unsafe { read_eq_info(&api) };
    let _ = event_tx.send(EngineEvent::Ready {
        vlc_version: api.version.clone(),
        runtime_dir: api.runtime_dir.display().to_string(),
        eq_presets,
        eq_frequencies,
    });
    let _ = init_tx.send(Ok(()));

    // Initial audio devices snapshot
    emit_audio_devices(&api, mp, &event_tx, &waker);

    let mut current_media: *mut libvlc_media_t = std::ptr::null_mut();
    let mut current_source: Option<MediaSource> = None;
    let mut current_sub_style = SubtitleStyle::default();
    let mut current_eq: *mut libvlc_equalizer_t = std::ptr::null_mut();
    let mut is_paused = false;

    let apply_freetype_style = |api: &LibVlcApi, style: &SubtitleStyle| unsafe {
        if let Some(put_int) = api.config_put_int {
            let bg_alpha =
                ((style.bg_opacity.clamp(0, 100) as f32 / 100.0) * 255.0).round() as i64;
            (put_int)(c"freetype-color".as_ptr(), (style.color_rgb & 0xFFFFFF) as i64);
            (put_int)(
                c"freetype-outline-thickness".as_ptr(),
                style.outline_thickness.clamp(0, 6) as i64,
            );
            (put_int)(c"freetype-background-opacity".as_ptr(), bg_alpha);
            (put_int)(
                c"freetype-bold".as_ptr(),
                if style.bold { 1 } else { 0 },
            );
        }
    };

    let open_media_with_style = |api: &LibVlcApi,
                                 source: &MediaSource,
                                 style: &SubtitleStyle|
     -> *mut libvlc_media_t {
        apply_freetype_style(api, style);
        unsafe {
            match source {
                MediaSource::File(path) => {
                    if let Ok(cpath) = CString::new(path.to_string_lossy().as_bytes()) {
                        (api.libvlc_media_new_path)(cpath.as_ptr())
                    } else {
                        std::ptr::null_mut()
                    }
                }
                MediaSource::Url(url) => {
                    if let Ok(curl) = CString::new(url.as_str()) {
                        (api.libvlc_media_new_location)(curl.as_ptr())
                    } else {
                        std::ptr::null_mut()
                    }
                }
            }
        }
    };

    while let Ok(msg) = worker_rx.recv() {
        match msg {
            WorkerMsg::RefreshTracks => {
                emit_tracks(&api, mp, current_media, &event_tx, &waker);
            }
            WorkerMsg::RefreshAudioDevices => {
                emit_audio_devices(&api, mp, &event_tx, &waker);
            }
            WorkerMsg::Cmd(cmd) => match cmd {
                EngineCommand::Shutdown => break,
                EngineCommand::Open {
                    source,
                    start_time_ms,
                } => unsafe {
                    let media = open_media_with_style(&api, &source, &current_sub_style);
                    if media.is_null() {
                        let _ = event_tx.send(EngineEvent::Error("Failed to open media source.".into()));
                        continue;
                    }
                    if !current_media.is_null() {
                        (api.libvlc_media_release)(current_media);
                    }
                    current_media = media;
                    current_source = Some(source);
                    (api.libvlc_media_player_set_media)(mp, current_media);
                    (api.libvlc_media_player_play)(mp);
                    is_paused = false;
                    if let Some(ms) = start_time_ms {
                        if ms > 0 {
                            (api.libvlc_media_player_set_time)(mp, ms.saturating_mul(1_000), false);
                        }
                    }
                    emit_tracks(&api, mp, current_media, &event_tx, &waker);
                },
                EngineCommand::Play => unsafe {
                    (api.libvlc_media_player_play)(mp);
                    is_paused = false;
                },
                EngineCommand::Pause => unsafe {
                    (api.libvlc_media_player_set_pause)(mp, 1);
                    is_paused = true;
                },
                EngineCommand::TogglePause => unsafe {
                    is_paused = !is_paused;
                    (api.libvlc_media_player_set_pause)(mp, if is_paused { 1 } else { 0 });
                },
                EngineCommand::Stop => unsafe {
                    (api.libvlc_media_player_stop_async)(mp);
                    is_paused = false;
                },
                EngineCommand::SeekMs(ms) => unsafe {
                    let us = ms.max(0).saturating_mul(1_000);
                    (api.libvlc_media_player_set_time)(mp, us, false);
                },
                EngineCommand::SeekPos(pos) => unsafe {
                    (api.libvlc_media_player_set_position)(mp, pos.clamp(0.0, 1.0), true);
                },
                EngineCommand::JumpMs(delta_ms) => unsafe {
                    let cur_us = (api.libvlc_media_player_get_time)(mp);
                    let target_us = (cur_us + delta_ms.saturating_mul(1_000)).max(0);
                    (api.libvlc_media_player_set_time)(mp, target_us, false);
                },
                EngineCommand::SetVolume(vol) => unsafe {
                    (api.libvlc_audio_set_volume)(mp, vol.clamp(0, 200));
                },
                EngineCommand::SetMute(muted) => unsafe {
                    (api.libvlc_audio_set_mute)(mp, if muted { 1 } else { 0 });
                },
                EngineCommand::SetRate(rate) => unsafe {
                    (api.libvlc_media_player_set_rate)(mp, rate.clamp(0.25, 4.0));
                },
                EngineCommand::NextFrame => unsafe {
                    (api.libvlc_media_player_next_frame)(mp);
                    is_paused = true;
                },
                EngineCommand::PrevFrame => unsafe {
                    (api.libvlc_media_player_previous_frame)(mp);
                    is_paused = true;
                },
                EngineCommand::SelectTrack { kind, track_id } => unsafe {
                    let vlc_type = match kind {
                        TrackKind::Video => LIBVLC_TRACK_VIDEO,
                        TrackKind::Audio => LIBVLC_TRACK_AUDIO,
                        TrackKind::Subtitle => LIBVLC_TRACK_TEXT,
                    };
                    match track_id {
                        None => {
                            (api.libvlc_media_player_unselect_track_type)(mp, vlc_type);
                        }
                        Some(id) => {
                            if let Ok(cid) = CString::new(id) {
                                let track =
                                    (api.libvlc_media_player_get_track_from_id)(mp, cid.as_ptr());
                                if !track.is_null() {
                                    (api.libvlc_media_player_select_track)(mp, track);
                                    (api.libvlc_media_track_release)(track);
                                }
                            }
                        }
                    }
                    emit_tracks(&api, mp, current_media, &event_tx, &waker);
                },
                EngineCommand::AddSubtitleFile(path) => unsafe {
                    let uri = path_to_file_uri(&path);
                    if let Ok(curi) = CString::new(uri) {
                        (api.libvlc_media_player_add_slave)(
                            mp,
                            LIBVLC_MEDIA_SLAVE_TYPE_SUBTITLE,
                            curi.as_ptr(),
                            true,
                        );
                    }
                    emit_tracks(&api, mp, current_media, &event_tx, &waker);
                },
                EngineCommand::SetSubDelayMs(ms) => unsafe {
                    (api.libvlc_video_set_spu_delay)(mp, ms.saturating_mul(1_000));
                },
                EngineCommand::SetSubScale(scale) => unsafe {
                    (api.libvlc_video_set_spu_text_scale)(mp, scale.clamp(0.1, 5.0));
                },
                EngineCommand::SetSubtitleStyle(style) => unsafe {
                    let changed = current_sub_style != style;
                    let bold_changed = current_sub_style.bold != style.bold;
                    current_sub_style = style;
                    apply_freetype_style(&api, &current_sub_style);
                    if changed && !current_media.is_null() {
                        if bold_changed {
                            // `freetype-bold` is read during text-renderer creation; reopen
                            // seamlessly at the current timestamp (AppState re-arms track/delay restore).
                            if let Some(src) = current_source.clone() {
                                let cur_us = (api.libvlc_media_player_get_time)(mp);
                                let was_paused = is_paused;
                                let media = open_media_with_style(&api, &src, &current_sub_style);
                                if !media.is_null() {
                                    (api.libvlc_media_release)(current_media);
                                    current_media = media;
                                    (api.libvlc_media_player_set_media)(mp, current_media);
                                    (api.libvlc_media_player_play)(mp);
                                    if cur_us > 0 {
                                        (api.libvlc_media_player_set_time)(mp, cur_us, false);
                                    }
                                    if was_paused {
                                        (api.libvlc_media_player_set_pause)(mp, 1);
                                    }
                                    emit_tracks(&api, mp, current_media, &event_tx, &waker);
                                }
                            }
                        } else {
                            // Color, outline thickness, and background opacity are read live in
                            // libfreetype's UpdateDefaultLiveStyles — flush active SPU in-place
                            // without reloading media or resetting Audio/Subtitle tracks!
                            let cur_us = (api.libvlc_media_player_get_time)(mp);
                            if cur_us >= 0 {
                                (api.libvlc_media_player_set_time)(mp, cur_us, false);
                            }
                        }
                    }
                },
                EngineCommand::SetAudioDelayMs(ms) => unsafe {
                    (api.libvlc_audio_set_delay)(mp, ms.saturating_mul(1_000));
                },
                EngineCommand::SetAudioOutputModule(module) => unsafe {
                    let m = if module == "any" { "any" } else { module.as_str() };
                    if let Ok(cmod) = CString::new(m) {
                        (api.libvlc_audio_output_set)(mp, cmod.as_ptr());
                    }
                    emit_audio_devices(&api, mp, &event_tx, &waker);
                },
                EngineCommand::SetAudioDevice(dev_id) => unsafe {
                    if let Ok(cdev) = CString::new(dev_id) {
                        (api.libvlc_audio_output_device_set)(mp, cdev.as_ptr());
                    }
                    emit_audio_devices(&api, mp, &event_tx, &waker);
                },
                EngineCommand::RefreshAudioDevices => {
                    emit_audio_devices(&api, mp, &event_tx, &waker);
                }
                EngineCommand::SetEqualizer {
                    enabled,
                    preamp,
                    bands,
                } => unsafe {
                    if !current_eq.is_null() {
                        (api.libvlc_audio_equalizer_release)(current_eq);
                        current_eq = std::ptr::null_mut();
                    }
                    if enabled {
                        let eq = (api.libvlc_audio_equalizer_new)();
                        if !eq.is_null() {
                            (api.libvlc_audio_equalizer_set_preamp)(eq, preamp.clamp(-20.0, 20.0));
                            let count = (api.libvlc_audio_equalizer_get_band_count)() as usize;
                            for (i, &amp) in bands.iter().take(count).enumerate() {
                                (api.libvlc_audio_equalizer_set_amp_at_index)(
                                    eq,
                                    amp.clamp(-20.0, 20.0),
                                    i as u32,
                                );
                            }
                            (api.libvlc_media_player_set_equalizer)(mp, eq);
                            current_eq = eq;
                        }
                    } else {
                        (api.libvlc_media_player_set_equalizer)(mp, std::ptr::null_mut());
                    }
                },
                EngineCommand::SetVideoAdjust(adj) => unsafe {
                    (api.libvlc_video_set_adjust_int)(
                        mp,
                        LIBVLC_ADJUST_ENABLE,
                        if adj.enabled { 1 } else { 0 },
                    );
                    if adj.enabled {
                        (api.libvlc_video_set_adjust_float)(mp, LIBVLC_ADJUST_CONTRAST, adj.contrast);
                        (api.libvlc_video_set_adjust_float)(
                            mp,
                            LIBVLC_ADJUST_BRIGHTNESS,
                            adj.brightness,
                        );
                        (api.libvlc_video_set_adjust_float)(mp, LIBVLC_ADJUST_HUE, adj.hue);
                        (api.libvlc_video_set_adjust_float)(
                            mp,
                            LIBVLC_ADJUST_SATURATION,
                            adj.saturation,
                        );
                        (api.libvlc_video_set_adjust_float)(mp, LIBVLC_ADJUST_GAMMA, adj.gamma);
                    }
                },
                EngineCommand::SetAspectRatio(aspect) => unsafe {
                    match aspect {
                        None => (api.libvlc_video_set_aspect_ratio)(mp, std::ptr::null()),
                        Some(s) => {
                            if let Ok(cs) = CString::new(s) {
                                (api.libvlc_video_set_aspect_ratio)(mp, cs.as_ptr());
                            }
                        }
                    }
                },
                EngineCommand::SetCropRatio(num, den) => unsafe {
                    (api.libvlc_video_set_crop_ratio)(mp, num, den);
                },
                EngineCommand::SetVideoScale(scale) => unsafe {
                    (api.libvlc_video_set_scale)(mp, scale);
                },
                EngineCommand::SetAbLoop(bounds) => unsafe {
                    match bounds {
                        Some((a_ms, b_ms)) if b_ms > a_ms => {
                            (api.libvlc_media_player_set_abloop_time)(
                                mp,
                                a_ms.saturating_mul(1_000),
                                b_ms.saturating_mul(1_000),
                            );
                        }
                        _ => {
                            (api.libvlc_media_player_reset_abloop)(mp);
                        }
                    }
                },
            },
        }
    }

    // Clean teardown in strict reverse order
    unsafe {
        (api.libvlc_media_player_stop_async)(mp);
        if native_nsview.is_some() {
            (api.libvlc_media_player_set_nsobject)(mp, std::ptr::null_mut());
        }
        if !current_eq.is_null() {
            (api.libvlc_media_player_set_equalizer)(mp, std::ptr::null_mut());
            (api.libvlc_audio_equalizer_release)(current_eq);
        }
        if !current_media.is_null() {
            (api.libvlc_media_release)(current_media);
        }
        (api.libvlc_media_player_release)(mp);
        (api.libvlc_release)(instance);
        if !bridge_ptr.is_null() {
            let _ = Box::from_raw(bridge_ptr);
        }
        let _ = Box::from_raw(cb_ctx_ptr);
        if let Some(ns_view_addr) = native_nsview {
            crate::macos_icon::release_nsview_on_main(ns_view_addr);
        }
    }
}

unsafe fn read_eq_info(api: &LibVlcApi) -> (Vec<String>, Vec<f32>) {
    unsafe {
        let preset_count = (api.libvlc_audio_equalizer_get_preset_count)();
        let mut presets = Vec::with_capacity(preset_count as usize);
        for i in 0..preset_count {
            let p = (api.libvlc_audio_equalizer_get_preset_name)(i);
            if !p.is_null() {
                presets.push(CStr::from_ptr(p).to_string_lossy().into_owned());
            }
        }
        let band_count = (api.libvlc_audio_equalizer_get_band_count)();
        let mut freqs = Vec::with_capacity(band_count as usize);
        for i in 0..band_count {
            freqs.push((api.libvlc_audio_equalizer_get_band_frequency)(i));
        }
        (presets, freqs)
    }
}

fn emit_audio_devices(
    api: &LibVlcApi,
    mp: *mut libvlc_media_player_t,
    event_tx: &Sender<EngineEvent>,
    waker: &Option<Waker>,
) {
    unsafe {
        let mut devices = Vec::new();
        let head = (api.libvlc_audio_output_device_enum)(mp);
        let mut cur = head;
        while !cur.is_null() {
            let dev = &*cur;
            let id = if dev.psz_device.is_null() {
                String::new()
            } else {
                CStr::from_ptr(dev.psz_device).to_string_lossy().into_owned()
            };
            let description = if dev.psz_description.is_null() {
                id.clone()
            } else {
                CStr::from_ptr(dev.psz_description)
                    .to_string_lossy()
                    .into_owned()
            };
            if !id.is_empty() {
                devices.push(AudioDevice { id, description });
            }
            cur = dev.p_next;
        }
        if !head.is_null() {
            (api.libvlc_audio_output_device_list_release)(head);
        }

        let active_ptr = (api.libvlc_audio_output_device_get)(mp);
        let active_id = if active_ptr.is_null() {
            None
        } else {
            let s = CStr::from_ptr(active_ptr).to_string_lossy().into_owned();
            (api.libvlc_free)(active_ptr as *mut c_void);
            Some(s)
        };

        let _ = event_tx.send(EngineEvent::AudioDevicesUpdated { devices, active_id });
        if let Some(w) = waker {
            w();
        }
    }
}

fn emit_tracks(
    api: &LibVlcApi,
    mp: *mut libvlc_media_player_t,
    media: *mut libvlc_media_t,
    event_tx: &Sender<EngineEvent>,
    waker: &Option<Waker>,
) {
    unsafe {
        let video = read_tracks_of_type(api, mp, LIBVLC_TRACK_VIDEO, TrackKind::Video);
        let audio = read_tracks_of_type(api, mp, LIBVLC_TRACK_AUDIO, TrackKind::Audio);
        let subtitles = read_tracks_of_type(api, mp, LIBVLC_TRACK_TEXT, TrackKind::Subtitle);

        let mut meta = MediaMeta::default();
        if !media.is_null() {
            meta.title = read_meta(api, media, LIBVLC_META_TITLE);
            meta.artist = read_meta(api, media, LIBVLC_META_ARTIST);
            meta.album = read_meta(api, media, LIBVLC_META_ALBUM);
        }
        if let Some(vt) = video.iter().find(|t| t.selected).or_else(|| video.first()) {
            meta.video_codec = vt.codec.clone();
            if vt.width > 0 && vt.height > 0 {
                meta.resolution = format!("{}×{}", vt.width, vt.height);
            }
        }
        if let Some(at) = audio.iter().find(|t| t.selected).or_else(|| audio.first()) {
            meta.audio_codec = at.codec.clone();
            if at.sample_rate > 0 {
                meta.sample_rate = format!("{:.1} kHz · {} ch", at.sample_rate as f32 / 1000.0, at.channels);
            }
        }

        let _ = event_tx.send(EngineEvent::TracksUpdated {
            video,
            audio,
            subtitles,
            meta,
        });
        if let Some(w) = waker {
            w();
        }
    }
}

unsafe fn read_meta(api: &LibVlcApi, media: *mut libvlc_media_t, key: libvlc_meta_t) -> String {
    unsafe {
        let p = (api.libvlc_media_get_meta)(media, key);
        if p.is_null() {
            return String::new();
        }
        let s = CStr::from_ptr(p).to_string_lossy().into_owned();
        (api.libvlc_free)(p as *mut c_void);
        s
    }
}

unsafe fn read_tracks_of_type(
    api: &LibVlcApi,
    mp: *mut libvlc_media_player_t,
    vlc_type: libvlc_track_type_t,
    kind: TrackKind,
) -> Vec<TrackInfo> {
    unsafe {
        let list = (api.libvlc_media_player_get_tracklist)(mp, vlc_type, false);
        if list.is_null() {
            return Vec::new();
        }
        let count = (api.libvlc_media_tracklist_count)(list);
        let mut out = Vec::with_capacity(count);
        for i in 0..count {
            let t_ptr = (api.libvlc_media_tracklist_at)(list, i);
            if t_ptr.is_null() {
                continue;
            }
            let t = &*t_ptr;
            let id = if t.psz_id.is_null() {
                format!("{i}")
            } else {
                CStr::from_ptr(t.psz_id).to_string_lossy().into_owned()
            };
            let lang = if t.psz_language.is_null() {
                None
            } else {
                let s = CStr::from_ptr(t.psz_language).to_string_lossy().into_owned();
                if s.is_empty() { None } else { Some(s) }
            };
            let raw_name = if !t.psz_name.is_null() {
                CStr::from_ptr(t.psz_name).to_string_lossy().into_owned()
            } else if !t.psz_description.is_null() {
                CStr::from_ptr(t.psz_description)
                    .to_string_lossy()
                    .into_owned()
            } else {
                String::new()
            };
            let name = if !raw_name.is_empty() {
                raw_name
            } else if let Some(l) = &lang {
                format!("Track {} ({l})", i + 1)
            } else {
                format!("Track {}", i + 1)
            };
            let codec = fourcc_to_string(t.i_codec);
            let (mut width, mut height, mut channels, mut sample_rate) = (0, 0, 0, 0);
            match kind {
                TrackKind::Video if !t.u.video.is_null() => {
                    let v = &*t.u.video;
                    width = v.i_width;
                    height = v.i_height;
                }
                TrackKind::Audio if !t.u.audio.is_null() => {
                    let a = &*t.u.audio;
                    channels = a.i_channels;
                    sample_rate = a.i_rate;
                }
                _ => {}
            }
            out.push(TrackInfo {
                id,
                name,
                language: lang,
                codec,
                selected: t.selected,
                kind,
                width,
                height,
                channels,
                sample_rate,
            });
        }
        (api.libvlc_media_tracklist_delete)(list);
        out
    }
}

fn fourcc_to_string(code: u32) -> String {
    let bytes = code.to_le_bytes();
    let s: String = bytes
        .iter()
        .filter(|&&b| (0x20..=0x7e).contains(&b))
        .map(|&b| b as char)
        .collect();
    if s.trim().is_empty() {
        format!("0x{code:08x}")
    } else {
        s.trim().to_uppercase()
    }
}

pub fn path_to_file_uri(path: &Path) -> String {
    let raw = path.to_string_lossy();
    let mut out = String::from("file://");
    for b in raw.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' | b'/' => {
                out.push(b as char);
            }
            _ => {
                out.push_str(&format!("%{b:02X}"));
            }
        }
    }
    out
}
