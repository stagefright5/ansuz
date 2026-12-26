#![allow(non_camel_case_types, dead_code)]

use std::ffi::{c_char, c_double, c_float, c_int, c_uint, c_void};

pub type libvlc_instance_t = c_void;
pub type libvlc_media_t = c_void;
pub type libvlc_media_player_t = c_void;
pub type libvlc_media_tracklist_t = c_void;
pub type libvlc_equalizer_t = c_void;
pub type libvlc_picture_list_t = c_void;
pub type libvlc_title_description_t = c_void;
pub type libvlc_chapter_description_t = c_void;

/// VLC 4.0 time value in microseconds (commit 0c9a92bed3).
pub type libvlc_time_t = i64;
pub type libvlc_capability_t = u32;
pub type libvlc_list_action_t = c_int;
pub type libvlc_track_type_t = c_int;
pub type libvlc_state_t = c_int;
pub type libvlc_stopping_reason_t = c_int;
pub type libvlc_media_slave_type_t = c_int;
pub type libvlc_meta_t = c_int;

pub const LIBVLC_TRACK_UNKNOWN: libvlc_track_type_t = -1;
pub const LIBVLC_TRACK_AUDIO: libvlc_track_type_t = 0;
pub const LIBVLC_TRACK_VIDEO: libvlc_track_type_t = 1;
pub const LIBVLC_TRACK_TEXT: libvlc_track_type_t = 2;

pub const LIBVLC_STATE_NOTHING_SPECIAL: libvlc_state_t = 0;
pub const LIBVLC_STATE_OPENING: libvlc_state_t = 1;
pub const LIBVLC_STATE_PLAYING: libvlc_state_t = 2;
pub const LIBVLC_STATE_PAUSED: libvlc_state_t = 3;
pub const LIBVLC_STATE_STOPPED: libvlc_state_t = 4;
pub const LIBVLC_STATE_STOPPING: libvlc_state_t = 5;
pub const LIBVLC_STATE_ERROR: libvlc_state_t = 6;

pub const LIBVLC_STOPPING_REASON_ERROR: libvlc_stopping_reason_t = 0;
pub const LIBVLC_STOPPING_REASON_EOS: libvlc_stopping_reason_t = 1;
pub const LIBVLC_STOPPING_REASON_USER: libvlc_stopping_reason_t = 2;

pub const LIBVLC_MEDIA_SLAVE_TYPE_SUBTITLE: libvlc_media_slave_type_t = 0;
pub const LIBVLC_MEDIA_SLAVE_TYPE_AUDIO: libvlc_media_slave_type_t = 1;

pub const LIBVLC_META_TITLE: libvlc_meta_t = 0;
pub const LIBVLC_META_ARTIST: libvlc_meta_t = 1;
pub const LIBVLC_META_GENRE: libvlc_meta_t = 2;
pub const LIBVLC_META_ALBUM: libvlc_meta_t = 4;

pub const LIBVLC_ADJUST_ENABLE: c_uint = 0;
pub const LIBVLC_ADJUST_CONTRAST: c_uint = 1;
pub const LIBVLC_ADJUST_BRIGHTNESS: c_uint = 2;
pub const LIBVLC_ADJUST_HUE: c_uint = 3;
pub const LIBVLC_ADJUST_SATURATION: c_uint = 4;
pub const LIBVLC_ADJUST_GAMMA: c_uint = 5;

#[repr(C)]
pub struct libvlc_audio_track_t {
    pub i_channels: c_uint,
    pub i_rate: c_uint,
}

#[repr(C)]
pub struct libvlc_video_viewpoint_t {
    pub f_yaw: c_float,
    pub f_pitch: c_float,
    pub f_roll: c_float,
    pub f_field_of_view: c_float,
}

#[repr(C)]
pub struct libvlc_video_track_t {
    pub i_height: c_uint,
    pub i_width: c_uint,
    pub i_sar_num: c_uint,
    pub i_sar_den: c_uint,
    pub i_frame_rate_num: c_uint,
    pub i_frame_rate_den: c_uint,
    pub i_orientation: c_int,
    pub i_projection: c_int,
    pub pose: libvlc_video_viewpoint_t,
    pub i_multiview: c_int,
}

#[repr(C)]
pub struct libvlc_subtitle_track_t {
    pub psz_encoding: *mut c_char,
}

#[repr(C)]
pub union libvlc_media_track_data {
    pub audio: *mut libvlc_audio_track_t,
    pub video: *mut libvlc_video_track_t,
    pub subtitle: *mut libvlc_subtitle_track_t,
}

#[repr(C)]
pub struct libvlc_media_track_t {
    pub i_codec: u32,
    pub i_original_fourcc: u32,
    pub i_id: c_int,
    pub i_type: libvlc_track_type_t,
    pub i_profile: c_int,
    pub i_level: c_int,
    pub u: libvlc_media_track_data,
    pub i_bitrate: c_uint,
    pub psz_language: *mut c_char,
    pub psz_description: *mut c_char,
    pub psz_id: *const c_char,
    pub id_stable: bool,
    pub psz_name: *mut c_char,
    pub selected: bool,
}

#[repr(C)]
pub struct libvlc_audio_output_device_t {
    pub p_next: *mut libvlc_audio_output_device_t,
    pub psz_device: *mut c_char,
    pub psz_description: *mut c_char,
}

/// Exact callback struct for VLC 4.0 (commit 0c9a92bed3, version = 0).
#[repr(C)]
pub struct libvlc_media_player_cbs {
    pub version: u32,
    pub on_media_changed: Option<unsafe extern "C" fn(*mut c_void, *mut libvlc_media_t)>,
    pub on_media_stopping: Option<
        unsafe extern "C" fn(*mut c_void, *mut libvlc_media_t, libvlc_stopping_reason_t),
    >,
    pub on_state_changed: Option<unsafe extern "C" fn(*mut c_void, libvlc_state_t)>,
    pub on_buffering_changed: Option<unsafe extern "C" fn(*mut c_void, c_float)>,
    pub on_rate_changed: Option<unsafe extern "C" fn(*mut c_void, c_float)>,
    pub on_capabilities_changed:
        Option<unsafe extern "C" fn(*mut c_void, libvlc_capability_t, libvlc_capability_t)>,
    pub on_position_changed: Option<unsafe extern "C" fn(*mut c_void, libvlc_time_t, c_double)>,
    pub on_length_changed: Option<unsafe extern "C" fn(*mut c_void, libvlc_time_t)>,
    pub on_track_list_changed: Option<
        unsafe extern "C" fn(*mut c_void, libvlc_list_action_t, libvlc_track_type_t, *const c_char),
    >,
    pub on_track_selection_changed: Option<
        unsafe extern "C" fn(*mut c_void, libvlc_track_type_t, *const c_char, *const c_char),
    >,
    pub on_program_list_changed:
        Option<unsafe extern "C" fn(*mut c_void, libvlc_list_action_t, c_int)>,
    pub on_program_selection_changed: Option<unsafe extern "C" fn(*mut c_void, c_int, c_int)>,
    pub on_titles_changed: Option<unsafe extern "C" fn(*mut c_void)>,
    pub on_title_selection_changed:
        Option<unsafe extern "C" fn(*mut c_void, *const libvlc_title_description_t, c_uint)>,
    pub on_chapter_selection_changed: Option<
        unsafe extern "C" fn(
            *mut c_void,
            *const libvlc_title_description_t,
            c_uint,
            *const libvlc_chapter_description_t,
            c_uint,
        ),
    >,
    pub on_recording_changed: Option<unsafe extern "C" fn(*mut c_void, bool, *const c_char)>,
    pub on_screenshot_taken: Option<unsafe extern "C" fn(*mut c_void, *const c_char)>,
    pub on_media_parsed: Option<unsafe extern "C" fn(*mut c_void, *mut libvlc_media_t)>,
    pub on_media_meta_changed: Option<unsafe extern "C" fn(*mut c_void, *mut libvlc_media_t)>,
    pub on_media_subitems_changed: Option<unsafe extern "C" fn(*mut c_void, *mut libvlc_media_t)>,
    pub on_media_attachments_added:
        Option<unsafe extern "C" fn(*mut c_void, *mut libvlc_media_t, *mut libvlc_picture_list_t)>,
    pub on_next_frame_status: Option<unsafe extern "C" fn(*mut c_void, c_int)>,
    pub on_prev_frame_status: Option<unsafe extern "C" fn(*mut c_void, c_int)>,
    pub on_vout_changed: Option<unsafe extern "C" fn(*mut c_void, c_uint)>,
    pub on_cork_changed: Option<unsafe extern "C" fn(*mut c_void, bool)>,
    pub on_audio_volume_changed: Option<unsafe extern "C" fn(*mut c_void, c_float)>,
    pub on_audio_mute_changed: Option<unsafe extern "C" fn(*mut c_void, bool)>,
    pub on_audio_device_changed: Option<unsafe extern "C" fn(*mut c_void, *const c_char)>,
}

impl Default for libvlc_media_player_cbs {
    fn default() -> Self {
        Self {
            version: 0,
            on_media_changed: None,
            on_media_stopping: None,
            on_state_changed: None,
            on_buffering_changed: None,
            on_rate_changed: None,
            on_capabilities_changed: None,
            on_position_changed: None,
            on_length_changed: None,
            on_track_list_changed: None,
            on_track_selection_changed: None,
            on_program_list_changed: None,
            on_program_selection_changed: None,
            on_titles_changed: None,
            on_title_selection_changed: None,
            on_chapter_selection_changed: None,
            on_recording_changed: None,
            on_screenshot_taken: None,
            on_media_parsed: None,
            on_media_meta_changed: None,
            on_media_subitems_changed: None,
            on_media_attachments_added: None,
            on_next_frame_status: None,
            on_prev_frame_status: None,
            on_vout_changed: None,
            on_cork_changed: None,
            on_audio_volume_changed: None,
            on_audio_mute_changed: None,
            on_audio_device_changed: None,
        }
    }
}

pub type libvlc_video_format_cb = unsafe extern "C" fn(
    opaque: *mut *mut c_void,
    chroma: *mut c_char,
    width: *mut c_uint,
    height: *mut c_uint,
    pitches: *mut c_uint,
    lines: *mut c_uint,
) -> c_uint;

pub type libvlc_video_cleanup_cb = unsafe extern "C" fn(opaque: *mut c_void);

pub type libvlc_video_lock_cb =
    unsafe extern "C" fn(opaque: *mut c_void, planes: *mut *mut c_void) -> *mut c_void;

pub type libvlc_video_unlock_cb =
    unsafe extern "C" fn(opaque: *mut c_void, picture: *mut c_void, planes: *const *mut c_void);

pub type libvlc_video_display_cb =
    unsafe extern "C" fn(opaque: *mut c_void, picture: *mut c_void);

// Function pointer typedefs
pub type FnNew = unsafe extern "C" fn(c_int, *const *const c_char) -> *mut libvlc_instance_t;
pub type FnRelease = unsafe extern "C" fn(*mut libvlc_instance_t);
pub type FnGetVersion = unsafe extern "C" fn() -> *const c_char;
pub type FnFree = unsafe extern "C" fn(*mut c_void);
pub type FnConfigPutInt = unsafe extern "C" fn(*const c_char, i64);

pub type FnMediaNewPath = unsafe extern "C" fn(*const c_char) -> *mut libvlc_media_t;
pub type FnMediaNewLocation = unsafe extern "C" fn(*const c_char) -> *mut libvlc_media_t;
pub type FnMediaAddOption = unsafe extern "C" fn(*mut libvlc_media_t, *const c_char);
pub type FnMediaRelease = unsafe extern "C" fn(*mut libvlc_media_t);
pub type FnMediaGetDuration = unsafe extern "C" fn(*mut libvlc_media_t) -> libvlc_time_t;
pub type FnMediaGetMeta = unsafe extern "C" fn(*mut libvlc_media_t, libvlc_meta_t) -> *mut c_char;

pub type FnPlayerNew = unsafe extern "C" fn(
    *mut libvlc_instance_t,
    *const libvlc_media_player_cbs,
    *mut c_void,
) -> *mut libvlc_media_player_t;
pub type FnPlayerRelease = unsafe extern "C" fn(*mut libvlc_media_player_t);
pub type FnPlayerSetMedia = unsafe extern "C" fn(*mut libvlc_media_player_t, *mut libvlc_media_t);
pub type FnPlayerPlay = unsafe extern "C" fn(*mut libvlc_media_player_t) -> c_int;
pub type FnPlayerSetPause = unsafe extern "C" fn(*mut libvlc_media_player_t, c_int);
pub type FnPlayerStopAsync = unsafe extern "C" fn(*mut libvlc_media_player_t) -> c_int;
pub type FnPlayerSetTime =
    unsafe extern "C" fn(*mut libvlc_media_player_t, libvlc_time_t, bool) -> c_int;
pub type FnPlayerSetPosition =
    unsafe extern "C" fn(*mut libvlc_media_player_t, c_double, bool) -> c_int;
pub type FnPlayerGetTime = unsafe extern "C" fn(*mut libvlc_media_player_t) -> libvlc_time_t;
pub type FnPlayerGetLength = unsafe extern "C" fn(*mut libvlc_media_player_t) -> libvlc_time_t;
pub type FnPlayerSetRate = unsafe extern "C" fn(*mut libvlc_media_player_t, c_float) -> c_int;
pub type FnPlayerNextFrame = unsafe extern "C" fn(*mut libvlc_media_player_t);
pub type FnPlayerPrevFrame = unsafe extern "C" fn(*mut libvlc_media_player_t);
pub type FnPlayerSetAbLoopTime =
    unsafe extern "C" fn(*mut libvlc_media_player_t, libvlc_time_t, libvlc_time_t) -> c_int;
pub type FnPlayerResetAbLoop = unsafe extern "C" fn(*mut libvlc_media_player_t) -> c_int;
pub type FnPlayerGetTracklist = unsafe extern "C" fn(
    *mut libvlc_media_player_t,
    libvlc_track_type_t,
    bool,
) -> *mut libvlc_media_tracklist_t;
pub type FnPlayerGetTrackFromId =
    unsafe extern "C" fn(*mut libvlc_media_player_t, *const c_char) -> *mut libvlc_media_track_t;
pub type FnPlayerSelectTrack =
    unsafe extern "C" fn(*mut libvlc_media_player_t, *const libvlc_media_track_t);
pub type FnPlayerUnselectTrackType =
    unsafe extern "C" fn(*mut libvlc_media_player_t, libvlc_track_type_t);
pub type FnPlayerAddSlave = unsafe extern "C" fn(
    *mut libvlc_media_player_t,
    libvlc_media_slave_type_t,
    *const c_char,
    bool,
) -> c_int;

pub type FnTracklistCount = unsafe extern "C" fn(*const libvlc_media_tracklist_t) -> usize;
pub type FnTracklistAt =
    unsafe extern "C" fn(*mut libvlc_media_tracklist_t, usize) -> *mut libvlc_media_track_t;
pub type FnTracklistDelete = unsafe extern "C" fn(*mut libvlc_media_tracklist_t);
pub type FnTrackRelease = unsafe extern "C" fn(*mut libvlc_media_track_t);

pub type FnPlayerSetNsObject = unsafe extern "C" fn(*mut libvlc_media_player_t, *mut c_void);
pub type FnVideoSetMouseInput = unsafe extern "C" fn(*mut libvlc_media_player_t, c_uint);
pub type FnVideoSetKeyInput = unsafe extern "C" fn(*mut libvlc_media_player_t, c_uint);
pub type FnVideoSetFormatCallbacks = unsafe extern "C" fn(
    *mut libvlc_media_player_t,
    Option<libvlc_video_format_cb>,
    Option<libvlc_video_cleanup_cb>,
);
pub type FnVideoSetCallbacks = unsafe extern "C" fn(
    *mut libvlc_media_player_t,
    Option<libvlc_video_lock_cb>,
    Option<libvlc_video_unlock_cb>,
    Option<libvlc_video_display_cb>,
    *mut c_void,
);
pub type FnVideoSetSpuDelay =
    unsafe extern "C" fn(*mut libvlc_media_player_t, libvlc_time_t) -> c_int;
pub type FnVideoSetSpuTextScale = unsafe extern "C" fn(*mut libvlc_media_player_t, c_float);
pub type FnVideoSetAdjustInt = unsafe extern "C" fn(*mut libvlc_media_player_t, c_uint, c_int);
pub type FnVideoSetAdjustFloat = unsafe extern "C" fn(*mut libvlc_media_player_t, c_uint, c_float);
pub type FnVideoSetAspectRatio =
    unsafe extern "C" fn(*mut libvlc_media_player_t, *const c_char);
pub type FnVideoSetCropRatio = unsafe extern "C" fn(*mut libvlc_media_player_t, c_uint, c_uint);
pub type FnVideoSetScale = unsafe extern "C" fn(*mut libvlc_media_player_t, c_float);

pub type FnAudioSetVolume = unsafe extern "C" fn(*mut libvlc_media_player_t, c_int) -> c_int;
pub type FnAudioSetMute = unsafe extern "C" fn(*mut libvlc_media_player_t, c_int);
pub type FnAudioSetDelay =
    unsafe extern "C" fn(*mut libvlc_media_player_t, libvlc_time_t) -> c_int;
pub type FnAudioOutputSet =
    unsafe extern "C" fn(*mut libvlc_media_player_t, *const c_char) -> c_int;
pub type FnAudioOutputDeviceEnum =
    unsafe extern "C" fn(*mut libvlc_media_player_t) -> *mut libvlc_audio_output_device_t;
pub type FnAudioOutputDeviceSet =
    unsafe extern "C" fn(*mut libvlc_media_player_t, *const c_char) -> c_int;
pub type FnAudioOutputDeviceGet = unsafe extern "C" fn(*mut libvlc_media_player_t) -> *mut c_char;
pub type FnAudioOutputDeviceListRelease = unsafe extern "C" fn(*mut libvlc_audio_output_device_t);

pub type FnEqNew = unsafe extern "C" fn() -> *mut libvlc_equalizer_t;
pub type FnEqNewFromPreset = unsafe extern "C" fn(c_uint) -> *mut libvlc_equalizer_t;
pub type FnEqRelease = unsafe extern "C" fn(*mut libvlc_equalizer_t);
pub type FnEqGetPresetCount = unsafe extern "C" fn() -> c_uint;
pub type FnEqGetPresetName = unsafe extern "C" fn(c_uint) -> *const c_char;
pub type FnEqGetBandCount = unsafe extern "C" fn() -> c_uint;
pub type FnEqGetBandFrequency = unsafe extern "C" fn(c_uint) -> c_float;
pub type FnEqSetPreamp = unsafe extern "C" fn(*mut libvlc_equalizer_t, c_float) -> c_int;
pub type FnEqSetAmpAtIndex =
    unsafe extern "C" fn(*mut libvlc_equalizer_t, c_float, c_uint) -> c_int;
pub type FnPlayerSetEq =
    unsafe extern "C" fn(*mut libvlc_media_player_t, *mut libvlc_equalizer_t) -> c_int;
