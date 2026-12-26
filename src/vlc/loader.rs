use std::ffi::CStr;
use std::path::{Path, PathBuf};

use libloading::os::unix::Library as UnixLibrary;
use libloading::Library;

use super::ffi::*;

/// Loaded dynamic libVLC 4.0 runtime and resolved function table.
pub struct LibVlcApi {
    _core_lib: Library,
    _vlc_lib: Library,
    pub runtime_dir: PathBuf,
    pub version: String,

    pub libvlc_new: FnNew,
    pub libvlc_release: FnRelease,
    pub libvlc_get_version: FnGetVersion,
    pub libvlc_free: FnFree,
    pub config_put_int: Option<FnConfigPutInt>,

    pub libvlc_media_new_path: FnMediaNewPath,
    pub libvlc_media_new_location: FnMediaNewLocation,
    pub libvlc_media_add_option: FnMediaAddOption,
    pub libvlc_media_release: FnMediaRelease,
    pub libvlc_media_get_duration: FnMediaGetDuration,
    pub libvlc_media_get_meta: FnMediaGetMeta,

    pub libvlc_media_player_new: FnPlayerNew,
    pub libvlc_media_player_release: FnPlayerRelease,
    pub libvlc_media_player_set_media: FnPlayerSetMedia,
    pub libvlc_media_player_play: FnPlayerPlay,
    pub libvlc_media_player_set_pause: FnPlayerSetPause,
    pub libvlc_media_player_stop_async: FnPlayerStopAsync,
    pub libvlc_media_player_set_time: FnPlayerSetTime,
    pub libvlc_media_player_set_position: FnPlayerSetPosition,
    pub libvlc_media_player_get_time: FnPlayerGetTime,
    pub libvlc_media_player_get_length: FnPlayerGetLength,
    pub libvlc_media_player_set_rate: FnPlayerSetRate,
    pub libvlc_media_player_next_frame: FnPlayerNextFrame,
    pub libvlc_media_player_previous_frame: FnPlayerPrevFrame,
    pub libvlc_media_player_set_abloop_time: FnPlayerSetAbLoopTime,
    pub libvlc_media_player_reset_abloop: FnPlayerResetAbLoop,
    pub libvlc_media_player_get_tracklist: FnPlayerGetTracklist,
    pub libvlc_media_player_get_track_from_id: FnPlayerGetTrackFromId,
    pub libvlc_media_player_select_track: FnPlayerSelectTrack,
    pub libvlc_media_player_unselect_track_type: FnPlayerUnselectTrackType,
    pub libvlc_media_player_add_slave: FnPlayerAddSlave,

    pub libvlc_media_tracklist_count: FnTracklistCount,
    pub libvlc_media_tracklist_at: FnTracklistAt,
    pub libvlc_media_tracklist_delete: FnTracklistDelete,
    pub libvlc_media_track_release: FnTrackRelease,

    pub libvlc_media_player_set_nsobject: FnPlayerSetNsObject,
    pub libvlc_video_set_mouse_input: FnVideoSetMouseInput,
    pub libvlc_video_set_key_input: FnVideoSetKeyInput,
    pub libvlc_video_set_format_callbacks: FnVideoSetFormatCallbacks,
    pub libvlc_video_set_callbacks: FnVideoSetCallbacks,
    pub libvlc_video_set_spu_delay: FnVideoSetSpuDelay,
    pub libvlc_video_set_spu_text_scale: FnVideoSetSpuTextScale,
    pub libvlc_video_set_adjust_int: FnVideoSetAdjustInt,
    pub libvlc_video_set_adjust_float: FnVideoSetAdjustFloat,
    pub libvlc_video_set_aspect_ratio: FnVideoSetAspectRatio,
    pub libvlc_video_set_crop_ratio: FnVideoSetCropRatio,
    pub libvlc_video_set_scale: FnVideoSetScale,

    pub libvlc_audio_set_volume: FnAudioSetVolume,
    pub libvlc_audio_set_mute: FnAudioSetMute,
    pub libvlc_audio_set_delay: FnAudioSetDelay,
    pub libvlc_audio_output_set: FnAudioOutputSet,
    pub libvlc_audio_output_device_enum: FnAudioOutputDeviceEnum,
    pub libvlc_audio_output_device_set: FnAudioOutputDeviceSet,
    pub libvlc_audio_output_device_get: FnAudioOutputDeviceGet,
    pub libvlc_audio_output_device_list_release: FnAudioOutputDeviceListRelease,

    pub libvlc_audio_equalizer_new: FnEqNew,
    pub libvlc_audio_equalizer_new_from_preset: FnEqNewFromPreset,
    pub libvlc_audio_equalizer_release: FnEqRelease,
    pub libvlc_audio_equalizer_get_preset_count: FnEqGetPresetCount,
    pub libvlc_audio_equalizer_get_preset_name: FnEqGetPresetName,
    pub libvlc_audio_equalizer_get_band_count: FnEqGetBandCount,
    pub libvlc_audio_equalizer_get_band_frequency: FnEqGetBandFrequency,
    pub libvlc_audio_equalizer_set_preamp: FnEqSetPreamp,
    pub libvlc_audio_equalizer_set_amp_at_index: FnEqSetAmpAtIndex,
    pub libvlc_media_player_set_equalizer: FnPlayerSetEq,
}

/// Candidate search order prioritizes bundled self-contained `.app` resources first.
pub fn discover_vlc_runtime_dir() -> Result<PathBuf, String> {
    let mut candidates: Vec<PathBuf> = Vec::new();

    if let Ok(explicit) = std::env::var("VLC_RUNTIME_DIR") {
        if !explicit.is_empty() {
            candidates.push(PathBuf::from(explicit));
        }
    }

    if let Ok(exe) = std::env::current_exe() {
        if let Some(exe_dir) = exe.parent() {
            // Self-contained macOS .app bundle staged via `rune bundle`
            candidates.push(exe_dir.join("../Resources/vlc"));
            candidates.push(exe_dir.join("../Frameworks"));
            // Dev builds in target/debug or target/release
            candidates.push(exe_dir.join("../../vendor/vlc"));
            candidates.push(exe_dir.join("../../../vendor/vlc"));
        }
    }

    if let Ok(cwd) = std::env::current_dir() {
        candidates.push(cwd.join("vendor/vlc"));
    }

    // Fallback during local dev if scripts/stage-vlc.sh hasn't been run yet
    candidates.push(PathBuf::from("/Applications/VLC.app/Contents/Frameworks"));

    for dir in &candidates {
        if has_vlc_dylibs(dir) {
            return Ok(dir.canonicalize().unwrap_or_else(|_| dir.clone()));
        }
    }

    let tried = candidates
        .iter()
        .map(|p| p.display().to_string())
        .collect::<Vec<_>>()
        .join(", ");
    Err(format!(
        "Could not locate bundled libvlc.dylib + plugins. Run `./scripts/stage-vlc.sh` first. Checked: {tried}"
    ))
}

fn has_vlc_dylibs(dir: &Path) -> bool {
    dir.join("libvlc.dylib").exists()
        && dir.join("libvlccore.dylib").exists()
        && dir.join("plugins").is_dir()
}

unsafe fn load_sym<T: Copy>(lib: &Library, name: &[u8]) -> Result<T, String> {
    unsafe {
        lib.get::<T>(name)
            .map(|s| *s)
            .map_err(|e| format!("missing symbol {}: {e}", String::from_utf8_lossy(name)))
    }
}

impl LibVlcApi {
    pub fn load() -> Result<Self, String> {
        let dir = discover_vlc_runtime_dir()?;
        Self::load_from_dir(&dir)
    }

    pub fn load_from_dir(dir: &Path) -> Result<Self, String> {
        let plugins_dir = dir.join("plugins");
        if !plugins_dir.is_dir() {
            return Err(format!("VLC plugins directory missing at {}", plugins_dir.display()));
        }

        // Must be set before `libvlc_new` so VLC discovers its bundled plugins.
        // SAFETY: Called once during single-threaded worker bootstrap before VLC spawns threads.
        unsafe {
            std::env::set_var("VLC_PLUGIN_PATH", &plugins_dir);
            std::env::set_var("VLC_DATA_PATH", dir);
        }

        let core_path = dir.join("libvlccore.dylib");
        let vlc_path = dir.join("libvlc.dylib");

        // Load libvlccore globally first so plugins resolving @rpath/libvlccore.dylib bind cleanly.
        const RTLD_NOW: i32 = 0x2;
        const RTLD_GLOBAL: i32 = 0x8;
        let core_lib: Library = unsafe {
            UnixLibrary::open(Some(&core_path), RTLD_NOW | RTLD_GLOBAL)
                .map(Library::from)
                .map_err(|e| format!("failed to load {}: {e}", core_path.display()))?
        };
        let vlc_lib: Library = unsafe {
            UnixLibrary::open(Some(&vlc_path), RTLD_NOW | RTLD_GLOBAL)
                .map(Library::from)
                .map_err(|e| format!("failed to load {}: {e}", vlc_path.display()))?
        };

        if std::env::var_os("ANSUZ_LOG_LOADED_PATH").is_some()
            || std::env::var_os("VLC_LOG_LOADED_PATH").is_some()
        {
            eprintln!("[ansuz] loaded libvlc from {}", vlc_path.display());
        }

        unsafe {
            let libvlc_get_version: FnGetVersion = load_sym(&vlc_lib, b"libvlc_get_version\0")?;
            let ver_ptr = (libvlc_get_version)();
            let version = if ver_ptr.is_null() {
                "unknown".to_string()
            } else {
                CStr::from_ptr(ver_ptr).to_string_lossy().into_owned()
            };

            Ok(Self {
                libvlc_new: load_sym(&vlc_lib, b"libvlc_new\0")?,
                libvlc_release: load_sym(&vlc_lib, b"libvlc_release\0")?,
                libvlc_get_version,
                libvlc_free: load_sym(&vlc_lib, b"libvlc_free\0")?,
                config_put_int: load_sym(&core_lib, b"config_PutInt\0").ok(),

                libvlc_media_new_path: load_sym(&vlc_lib, b"libvlc_media_new_path\0")?,
                libvlc_media_new_location: load_sym(&vlc_lib, b"libvlc_media_new_location\0")?,
                libvlc_media_add_option: load_sym(&vlc_lib, b"libvlc_media_add_option\0")?,
                libvlc_media_release: load_sym(&vlc_lib, b"libvlc_media_release\0")?,
                libvlc_media_get_duration: load_sym(&vlc_lib, b"libvlc_media_get_duration\0")?,
                libvlc_media_get_meta: load_sym(&vlc_lib, b"libvlc_media_get_meta\0")?,

                libvlc_media_player_new: load_sym(&vlc_lib, b"libvlc_media_player_new\0")?,
                libvlc_media_player_release: load_sym(&vlc_lib, b"libvlc_media_player_release\0")?,
                libvlc_media_player_set_media: load_sym(
                    &vlc_lib,
                    b"libvlc_media_player_set_media\0",
                )?,
                libvlc_media_player_play: load_sym(&vlc_lib, b"libvlc_media_player_play\0")?,
                libvlc_media_player_set_pause: load_sym(
                    &vlc_lib,
                    b"libvlc_media_player_set_pause\0",
                )?,
                libvlc_media_player_stop_async: load_sym(
                    &vlc_lib,
                    b"libvlc_media_player_stop_async\0",
                )?,
                libvlc_media_player_set_time: load_sym(
                    &vlc_lib,
                    b"libvlc_media_player_set_time\0",
                )?,
                libvlc_media_player_set_position: load_sym(
                    &vlc_lib,
                    b"libvlc_media_player_set_position\0",
                )?,
                libvlc_media_player_get_time: load_sym(
                    &vlc_lib,
                    b"libvlc_media_player_get_time\0",
                )?,
                libvlc_media_player_get_length: load_sym(
                    &vlc_lib,
                    b"libvlc_media_player_get_length\0",
                )?,
                libvlc_media_player_set_rate: load_sym(
                    &vlc_lib,
                    b"libvlc_media_player_set_rate\0",
                )?,
                libvlc_media_player_next_frame: load_sym(
                    &vlc_lib,
                    b"libvlc_media_player_next_frame\0",
                )?,
                libvlc_media_player_previous_frame: load_sym(
                    &vlc_lib,
                    b"libvlc_media_player_previous_frame\0",
                )?,
                libvlc_media_player_set_abloop_time: load_sym(
                    &vlc_lib,
                    b"libvlc_media_player_set_abloop_time\0",
                )?,
                libvlc_media_player_reset_abloop: load_sym(
                    &vlc_lib,
                    b"libvlc_media_player_reset_abloop\0",
                )?,
                libvlc_media_player_get_tracklist: load_sym(
                    &vlc_lib,
                    b"libvlc_media_player_get_tracklist\0",
                )?,
                libvlc_media_player_get_track_from_id: load_sym(
                    &vlc_lib,
                    b"libvlc_media_player_get_track_from_id\0",
                )?,
                libvlc_media_player_select_track: load_sym(
                    &vlc_lib,
                    b"libvlc_media_player_select_track\0",
                )?,
                libvlc_media_player_unselect_track_type: load_sym(
                    &vlc_lib,
                    b"libvlc_media_player_unselect_track_type\0",
                )?,
                libvlc_media_player_add_slave: load_sym(
                    &vlc_lib,
                    b"libvlc_media_player_add_slave\0",
                )?,

                libvlc_media_tracklist_count: load_sym(
                    &vlc_lib,
                    b"libvlc_media_tracklist_count\0",
                )?,
                libvlc_media_tracklist_at: load_sym(&vlc_lib, b"libvlc_media_tracklist_at\0")?,
                libvlc_media_tracklist_delete: load_sym(
                    &vlc_lib,
                    b"libvlc_media_tracklist_delete\0",
                )?,
                libvlc_media_track_release: load_sym(&vlc_lib, b"libvlc_media_track_release\0")?,

                libvlc_media_player_set_nsobject: load_sym(
                    &vlc_lib,
                    b"libvlc_media_player_set_nsobject\0",
                )?,
                libvlc_video_set_mouse_input: load_sym(
                    &vlc_lib,
                    b"libvlc_video_set_mouse_input\0",
                )?,
                libvlc_video_set_key_input: load_sym(
                    &vlc_lib,
                    b"libvlc_video_set_key_input\0",
                )?,
                libvlc_video_set_format_callbacks: load_sym(
                    &vlc_lib,
                    b"libvlc_video_set_format_callbacks\0",
                )?,
                libvlc_video_set_callbacks: load_sym(&vlc_lib, b"libvlc_video_set_callbacks\0")?,
                libvlc_video_set_spu_delay: load_sym(&vlc_lib, b"libvlc_video_set_spu_delay\0")?,
                libvlc_video_set_spu_text_scale: load_sym(
                    &vlc_lib,
                    b"libvlc_video_set_spu_text_scale\0",
                )?,
                libvlc_video_set_adjust_int: load_sym(&vlc_lib, b"libvlc_video_set_adjust_int\0")?,
                libvlc_video_set_adjust_float: load_sym(
                    &vlc_lib,
                    b"libvlc_video_set_adjust_float\0",
                )?,
                libvlc_video_set_aspect_ratio: load_sym(
                    &vlc_lib,
                    b"libvlc_video_set_aspect_ratio\0",
                )?,
                libvlc_video_set_crop_ratio: load_sym(&vlc_lib, b"libvlc_video_set_crop_ratio\0")?,
                libvlc_video_set_scale: load_sym(&vlc_lib, b"libvlc_video_set_scale\0")?,

                libvlc_audio_set_volume: load_sym(&vlc_lib, b"libvlc_audio_set_volume\0")?,
                libvlc_audio_set_mute: load_sym(&vlc_lib, b"libvlc_audio_set_mute\0")?,
                libvlc_audio_set_delay: load_sym(&vlc_lib, b"libvlc_audio_set_delay\0")?,
                libvlc_audio_output_set: load_sym(&vlc_lib, b"libvlc_audio_output_set\0")?,
                libvlc_audio_output_device_enum: load_sym(
                    &vlc_lib,
                    b"libvlc_audio_output_device_enum\0",
                )?,
                libvlc_audio_output_device_set: load_sym(
                    &vlc_lib,
                    b"libvlc_audio_output_device_set\0",
                )?,
                libvlc_audio_output_device_get: load_sym(
                    &vlc_lib,
                    b"libvlc_audio_output_device_get\0",
                )?,
                libvlc_audio_output_device_list_release: load_sym(
                    &vlc_lib,
                    b"libvlc_audio_output_device_list_release\0",
                )?,

                libvlc_audio_equalizer_new: load_sym(&vlc_lib, b"libvlc_audio_equalizer_new\0")?,
                libvlc_audio_equalizer_new_from_preset: load_sym(
                    &vlc_lib,
                    b"libvlc_audio_equalizer_new_from_preset\0",
                )?,
                libvlc_audio_equalizer_release: load_sym(
                    &vlc_lib,
                    b"libvlc_audio_equalizer_release\0",
                )?,
                libvlc_audio_equalizer_get_preset_count: load_sym(
                    &vlc_lib,
                    b"libvlc_audio_equalizer_get_preset_count\0",
                )?,
                libvlc_audio_equalizer_get_preset_name: load_sym(
                    &vlc_lib,
                    b"libvlc_audio_equalizer_get_preset_name\0",
                )?,
                libvlc_audio_equalizer_get_band_count: load_sym(
                    &vlc_lib,
                    b"libvlc_audio_equalizer_get_band_count\0",
                )?,
                libvlc_audio_equalizer_get_band_frequency: load_sym(
                    &vlc_lib,
                    b"libvlc_audio_equalizer_get_band_frequency\0",
                )?,
                libvlc_audio_equalizer_set_preamp: load_sym(
                    &vlc_lib,
                    b"libvlc_audio_equalizer_set_preamp\0",
                )?,
                libvlc_audio_equalizer_set_amp_at_index: load_sym(
                    &vlc_lib,
                    b"libvlc_audio_equalizer_set_amp_at_index\0",
                )?,
                libvlc_media_player_set_equalizer: load_sym(
                    &vlc_lib,
                    b"libvlc_media_player_set_equalizer\0",
                )?,

                _core_lib: core_lib,
                _vlc_lib: vlc_lib,
                runtime_dir: dir.to_path_buf(),
                version,
            })
        }
    }
}
