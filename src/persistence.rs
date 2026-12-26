#![allow(dead_code)]

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::theme::ThemeMode;
use crate::vlc::VideoAdjust;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum SubtitleAutoDetect {
    Disabled,
    AnyInFolder,
    #[default]
    ContainsMovieName,
    MovieNamePlusExtra,
    ExactMatch,
}

impl SubtitleAutoDetect {
    pub const ALL: &'static [Self] = &[
        Self::Disabled,
        Self::AnyInFolder,
        Self::ContainsMovieName,
        Self::MovieNamePlusExtra,
        Self::ExactMatch,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Disabled => "Disabled",
            Self::AnyInFolder => "Any subtitle file in folder",
            Self::ContainsMovieName => "Contains movie name",
            Self::MovieNamePlusExtra => "Movie name with extra tags",
            Self::ExactMatch => "Exact filename match only",
        }
    }

    pub fn from_label(s: &str) -> Self {
        Self::ALL
            .iter()
            .copied()
            .find(|v| v.label() == s)
            .unwrap_or_default()
    }
}

#[derive(Clone, Copy, Debug)]
pub struct SubtitleColorPreset {
    pub name: &'static str,
    pub hex: &'static str,
    pub rgb: u32,
}

pub const SUBTITLE_COLOR_PRESETS: &[SubtitleColorPreset] = &[
    SubtitleColorPreset {
        name: "White",
        hex: "#FFFFFF",
        rgb: 0xFFFFFF,
    },
    SubtitleColorPreset {
        name: "Silver",
        hex: "#C0C0C0",
        rgb: 0xC0C0C0,
    },
    SubtitleColorPreset {
        name: "Yellow",
        hex: "#FFFF00",
        rgb: 0xFFFF00,
    },
    SubtitleColorPreset {
        name: "Gold",
        hex: "#FFD700",
        rgb: 0xFFD700,
    },
    SubtitleColorPreset {
        name: "Cyan",
        hex: "#00FFFF",
        rgb: 0x00FFFF,
    },
    SubtitleColorPreset {
        name: "Lime",
        hex: "#00FF00",
        rgb: 0x00FF00,
    },
    SubtitleColorPreset {
        name: "Amber",
        hex: "#FF8800",
        rgb: 0xFF8800,
    },
    SubtitleColorPreset {
        name: "Gray",
        hex: "#888888",
        rgb: 0x888888,
    },
    SubtitleColorPreset {
        name: "Black",
        hex: "#000000",
        rgb: 0x000000,
    },
];

pub fn subtitle_color_rgb(name: &str) -> u32 {
    if let Some(p) = SUBTITLE_COLOR_PRESETS
        .iter()
        .find(|p| p.name.eq_ignore_ascii_case(name) || p.hex.eq_ignore_ascii_case(name))
    {
        return p.rgb;
    }
    let hex = name.trim().trim_start_matches('#');
    if hex.len() == 6 {
        if let Ok(v) = u32::from_str_radix(hex, 16) {
            return v & 0xFFFFFF;
        }
    }
    0xFFFFFF
}

pub fn subtitle_outline_px(label: &str) -> i32 {
    match label {
        "None" => 0,
        "Thin" => 2,
        "Thick" => 6,
        _ => 4,
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum AppIconStyle {
    #[default]
    Auto,
    Dark,
    Light,
}

impl AppIconStyle {
    pub fn resolve_dark(self, ui_dark: bool) -> bool {
        match self {
            Self::Auto => ui_dark,
            Self::Dark => true,
            Self::Light => false,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct AppSettings {
    // App -> General
    pub theme_mode: ThemeMode,
    pub app_icon_style: AppIconStyle,
    pub accent_hex: String,
    pub open_on_home: bool,
    pub remember_window_size: bool,

    // App -> Interface
    pub auto_hide_controls: bool,
    pub auto_hide_delay_sec: f32,
    pub show_osd_shortcuts: bool,
    pub show_top_bar_in_fullscreen: bool,

    // App -> Privacy
    pub save_recent_history: bool,
    pub save_resume_positions: bool,
    pub allow_metadata_network: bool,

    // App -> Controls
    pub short_jump_sec: i32,
    pub long_jump_sec: i32,
    pub scroll_wheel_volume: bool,
    pub double_click_fullscreen: bool,

    // Media -> Playback
    pub auto_queue_folder_episodes: bool,
    pub default_playback_speed: f32,
    pub resume_prompt_enabled: bool,
    pub pause_on_minimize: bool,
    pub repeat_mode: String,
    pub shuffle: bool,

    // Media -> Video
    pub hardware_decoding: String,
    pub deinterlace: String,
    pub default_fit_mode: String,
    pub drop_late_frames: bool,

    // Media -> Audio
    pub audio_output_module: String,
    pub default_volume: i32,
    pub allow_volume_boost_200: bool,
    pub audio_time_stretch: bool,

    // Media -> Subtitles
    pub subtitle_auto_detect: SubtitleAutoDetect,
    pub default_subtitle_lang: String,
    pub subtitle_font_size: String,
    pub subtitle_scale: f32,
    pub subtitle_color: String,
    pub subtitle_outline: bool,
    pub subtitle_outline_thickness: String,
    pub subtitle_bg_opacity: i32,
    pub subtitle_bold: bool,

    // Media -> Library
    pub auto_scan_folders: bool,
    pub hide_watched_by_default: bool,

    // System -> Network
    pub network_cache_ms: i32,
    pub prefer_ipv4: bool,

    // System -> Performance
    pub decoding_threads: i32,
    pub skip_h264_loop_filter: String,
    pub realtime_priority: bool,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            theme_mode: ThemeMode::Dark,
            app_icon_style: AppIconStyle::Auto,
            accent_hex: "#FF8800".into(),
            open_on_home: true,
            remember_window_size: true,

            auto_hide_controls: true,
            auto_hide_delay_sec: 2.5,
            show_osd_shortcuts: true,
            show_top_bar_in_fullscreen: true,

            save_recent_history: true,
            save_resume_positions: true,
            allow_metadata_network: false,

            short_jump_sec: 5,
            long_jump_sec: 30,
            scroll_wheel_volume: true,
            double_click_fullscreen: true,

            auto_queue_folder_episodes: true,
            default_playback_speed: 1.0,
            resume_prompt_enabled: true,
            pause_on_minimize: false,
            repeat_mode: "Off".into(),
            shuffle: false,

            hardware_decoding: "Automatic (VideoToolbox)".into(),
            deinterlace: "Auto".into(),
            default_fit_mode: "Fit".into(),
            drop_late_frames: true,

            audio_output_module: "avsamplebuffer".into(),
            default_volume: 100,
            allow_volume_boost_200: true,
            audio_time_stretch: true,

            subtitle_auto_detect: SubtitleAutoDetect::ContainsMovieName,
            default_subtitle_lang: "English".into(),
            subtitle_font_size: "Medium (100%)".into(),
            subtitle_scale: 1.0,
            subtitle_color: "White".into(),
            subtitle_outline: true,
            subtitle_outline_thickness: "Normal".into(),
            subtitle_bg_opacity: 0,
            subtitle_bold: false,

            auto_scan_folders: true,
            hide_watched_by_default: false,

            network_cache_ms: 1000,
            prefer_ipv4: false,

            decoding_threads: 0,
            skip_h264_loop_filter: "Never".into(),
            realtime_priority: false,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ResumeEntry {
    pub path: String,
    pub title: String,
    pub folder_name: String,
    pub position_ms: i64,
    pub duration_ms: i64,
    pub is_audio: bool,
    pub last_played_epoch: u64,
}

impl ResumeEntry {
    pub fn progress(&self) -> f32 {
        if self.duration_ms <= 0 {
            return 0.0;
        }
        (self.position_ms as f32 / self.duration_ms as f32).clamp(0.0, 1.0)
    }

    pub fn is_watched(&self) -> bool {
        self.duration_ms > 0 && self.progress() >= 0.92
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SavedPlaylist {
    pub id: String,
    pub name: String,
    pub items: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct SavedStream {
    pub id: String,
    pub name: String,
    pub url: String,
    pub group: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SubtitleAppearance {
    pub scale: f32,
    pub color: String,
    pub outline: bool,
    pub outline_thickness: String,
    pub bg_opacity: i32,
    pub bold: bool,
}

impl Default for SubtitleAppearance {
    fn default() -> Self {
        Self {
            scale: 1.0,
            color: "White".into(),
            outline: true,
            outline_thickness: "Normal".into(),
            bg_opacity: 0,
            bold: false,
        }
    }
}

impl SubtitleAppearance {
    pub fn from_settings(s: &AppSettings) -> Self {
        Self {
            scale: s.subtitle_scale.clamp(0.4, 3.0),
            color: s.subtitle_color.clone(),
            outline: s.subtitle_outline,
            outline_thickness: s.subtitle_outline_thickness.clone(),
            bg_opacity: s.subtitle_bg_opacity.clamp(0, 100),
            bold: s.subtitle_bold,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct EqualizerPrefs {
    pub enabled: bool,
    pub preset: String,
    pub preamp: f32,
    pub bands: [f32; 10],
}

impl Default for EqualizerPrefs {
    fn default() -> Self {
        Self {
            enabled: false,
            preset: "Flat".into(),
            preamp: 0.0,
            bands: [0.0; 10],
        }
    }
}

/// Per-video persisted playback preferences (every track, audio, subtitle, EQ, loop & video setting).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct MediaPrefs {
    pub video_pref_set: bool,
    pub video_disabled: bool,
    pub video_track_id: Option<String>,
    pub video_track_name: Option<String>,
    pub video_track_index: Option<usize>,

    pub audio_pref_set: bool,
    pub audio_disabled: bool,
    pub audio_track_id: Option<String>,
    pub audio_track_name: Option<String>,
    pub audio_track_index: Option<usize>,
    pub audio_device_id: Option<String>,
    pub volume: Option<i32>,
    pub muted: Option<bool>,
    pub equalizer: Option<EqualizerPrefs>,

    pub subtitle_pref_set: bool,
    pub subtitle_disabled: bool,
    pub subtitle_track_id: Option<String>,
    pub subtitle_track_name: Option<String>,
    pub subtitle_track_index: Option<usize>,
    pub external_subtitles: Vec<String>,

    pub sub_scale: Option<f32>,
    pub sub_delay_ms: i64,
    pub sub_color: Option<String>,
    pub sub_outline_thickness: Option<String>,
    pub sub_bg_opacity: Option<i32>,
    pub sub_bold: Option<bool>,

    pub audio_delay_ms: i64,

    pub rate: Option<f32>,
    pub ab_loop_a: Option<i64>,
    pub ab_loop_b: Option<i64>,
    pub aspect_ratio: Option<String>,
    pub crop_ratio: Option<String>,
    pub video_fit: Option<String>,
    pub video_flip: Option<String>,
    pub video_rotate_deg: Option<i32>,
    pub video_adjust: Option<VideoAdjust>,
}

/// Canonical lookup key for local media paths (falls back cleanly for streams / non-existent demo paths).
pub fn canonical_media_key(path: &str) -> String {
    if path.contains("://") {
        return path.to_string();
    }
    Path::new(path)
        .canonicalize()
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_else(|_| path.to_string())
}

pub fn format_subtitle_size_label(scale: f32) -> String {
    let pct = (scale * 100.0).round() as i32;
    match pct {
        ..=82 => format!("Small ({pct}%)"),
        83..=115 => format!("Medium ({pct}%)"),
        116..=155 => format!("Large ({pct}%)"),
        _ => format!("XL ({pct}%)"),
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct PersistedLibrary {
    pub folders: Vec<PathBuf>,
    pub pinned_folders: Vec<PathBuf>,
    pub playlists: Vec<SavedPlaylist>,
    pub network_streams: Vec<SavedStream>,
    pub recent: Vec<ResumeEntry>,
    pub resume_map: HashMap<String, ResumeEntry>,
    pub media_prefs: HashMap<String, MediaPrefs>,
}

pub fn app_support_dir() -> PathBuf {
    let base = std::env::var("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("."));
    base.join("Library/Application Support/ansuz")
}

fn legacy_app_support_dir() -> PathBuf {
    let base = std::env::var("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("."));
    base.join("Library/Application Support/vlc-rune")
}

fn read_support_file(filename: &str) -> Option<String> {
    let primary = app_support_dir().join(filename);
    if let Ok(s) = fs::read_to_string(&primary) {
        return Some(s);
    }
    fs::read_to_string(legacy_app_support_dir().join(filename)).ok()
}

pub fn load_settings() -> AppSettings {
    read_support_file("config.json")
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

pub fn save_settings(settings: &AppSettings) {
    let dir = app_support_dir();
    if fs::create_dir_all(&dir).is_ok() {
        if let Ok(json) = serde_json::to_string_pretty(settings) {
            let tmp = dir.join("config.json.tmp");
            let dst = dir.join("config.json");
            if fs::write(&tmp, json).is_ok() {
                let _ = fs::rename(&tmp, &dst);
            }
        }
    }
}

pub fn load_library_store() -> PersistedLibrary {
    let mut store: PersistedLibrary = read_support_file("library.json")
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default();

    if store.network_streams.is_empty() {
        store.network_streams = default_sample_streams();
    }
    store
}

pub fn save_library_store(store: &PersistedLibrary) {
    let dir = app_support_dir();
    if fs::create_dir_all(&dir).is_ok() {
        if let Ok(json) = serde_json::to_string_pretty(store) {
            let tmp = dir.join("library.json.tmp");
            let dst = dir.join("library.json");
            if fs::write(&tmp, json).is_ok() {
                let _ = fs::rename(&tmp, &dst);
            }
        }
    }
}

pub fn default_sample_streams() -> Vec<SavedStream> {
    vec![
        SavedStream {
            id: "soma-groove".into(),
            name: "SomaFM — Groove Salad".into(),
            url: "https://ice1.somafm.com/groovesalad-128-mp3".into(),
            group: "Internet Radio".into(),
        },
        SavedStream {
            id: "soma-drone".into(),
            name: "SomaFM — Drone Zone".into(),
            url: "https://ice1.somafm.com/dronezone-128-mp3".into(),
            group: "Internet Radio".into(),
        },
        SavedStream {
            id: "hls-bipbop".into(),
            name: "Apple HLS Test Stream (4×3)".into(),
            url: "https://devstreaming-cdn.apple.com/videos/streaming/examples/img_bipbop_adv_example_fmp4/master.m3u8".into(),
            group: "Test Streams".into(),
        },
    ]
}

pub fn now_epoch_secs() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

pub fn is_subtitle_file(path: &Path) -> bool {
    matches!(
        path.extension()
            .and_then(|e| e.to_str())
            .map(|e| e.to_ascii_lowercase())
            .as_deref(),
        Some("srt" | "ass" | "ssa" | "vtt" | "sub" | "idx")
    )
}

pub fn is_video_file(path: &Path) -> bool {
    matches!(
        path.extension()
            .and_then(|e| e.to_str())
            .map(|e| e.to_ascii_lowercase())
            .as_deref(),
        Some("mp4" | "mkv" | "mov" | "avi" | "webm" | "m4v" | "ts" | "m2ts" | "flv" | "wmv" | "mpg" | "mpeg")
    )
}

pub fn is_audio_file(path: &Path) -> bool {
    matches!(
        path.extension()
            .and_then(|e| e.to_str())
            .map(|e| e.to_ascii_lowercase())
            .as_deref(),
        Some("mp3" | "flac" | "m4a" | "aac" | "wav" | "ogg" | "opus" | "aiff" | "alac")
    )
}

pub fn is_media_file(path: &Path) -> bool {
    is_video_file(path) || is_audio_file(path)
}
