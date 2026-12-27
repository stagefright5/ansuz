#![allow(dead_code)]

use std::path::PathBuf;
use std::time::{Duration, Instant};

use rune::{AppHandle, ColorScheme, Cursor, NativeView, SurfaceFit, TextEdit, Tx, WakeKey, Waker, WindowHandle, WindowPlacement};

use crate::library::{
    item_from_path, natural_cmp, parse_m3u_playlist, sample_demo_library, scan_folders,
    sibling_media_files, LibraryItem, MediaKind, SortOrder,
};
use crate::persistence::{
    canonical_media_key, format_subtitle_size_label, is_audio_file, is_subtitle_file,
    load_library_store, load_settings, now_epoch_secs, save_library_store, save_settings,
    AppSettings, EqualizerPrefs, MediaPrefs, PersistedLibrary, ResumeEntry, SavedPlaylist,
    SavedStream, SubtitleAppearance,
};
use crate::theme::{ThemeMode, VlcTokens};
use crate::vlc::{
    create_engine, AudioDevice, EngineCommand, EngineEvent, MediaMeta, MediaSource, PlaybackHandle,
    PlaybackStatus, TrackInfo, TrackKind, VideoAdjust,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ViewMode {
    Home,
    Player,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LibrarySection {
    Home,
    Videos,
    Music,
    Network,
    Playlists,
    Recent,
    Pinned(usize),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LibraryViewStyle {
    Grid,
    List,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InspectorTab {
    Subtitles,
    Audio,
    Video,
    Playback,
}

impl InspectorTab {
    pub const ALL: &'static [Self] = &[
        Self::Subtitles,
        Self::Audio,
        Self::Video,
        Self::Playback,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Subtitles => "Subtitles",
            Self::Audio => "Audio",
            Self::Video => "Video",
            Self::Playback => "Playback",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SettingsCategory {
    General,
    Interface,
    Privacy,
    Controls,
    Playback,
    Video,
    Audio,
    Subtitles,
    Library,
    Network,
    Performance,
    Extensions,
}

impl SettingsCategory {
    pub const APP: &'static [Self] = &[
        Self::General,
        Self::Interface,
        Self::Privacy,
        Self::Controls,
    ];
    pub const MEDIA: &'static [Self] = &[
        Self::Playback,
        Self::Video,
        Self::Audio,
        Self::Subtitles,
        Self::Library,
    ];
    pub const SYSTEM: &'static [Self] = &[Self::Network, Self::Performance, Self::Extensions];

    pub const ALL: &'static [Self] = &[
        Self::General,
        Self::Interface,
        Self::Privacy,
        Self::Controls,
        Self::Playback,
        Self::Video,
        Self::Audio,
        Self::Subtitles,
        Self::Library,
        Self::Network,
        Self::Performance,
        Self::Extensions,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::General => "General",
            Self::Interface => "Interface",
            Self::Privacy => "Privacy",
            Self::Controls => "Controls",
            Self::Playback => "Playback",
            Self::Video => "Video",
            Self::Audio => "Audio",
            Self::Subtitles => "Subtitles",
            Self::Library => "Library",
            Self::Network => "Network",
            Self::Performance => "Performance",
            Self::Extensions => "Extensions",
        }
    }

    pub fn search_keywords(self) -> &'static str {
        match self {
            Self::General => {
                "general theme dark light system accent color hex icon dock startup home window size reset"
            }
            Self::Interface => {
                "interface chrome auto-hide hide delay fullscreen top bar osd shortcuts badge"
            }
            Self::Privacy => {
                "privacy history recent resume positions metadata network clear watch"
            }
            Self::Controls => {
                "controls keyboard pointer seek jump arrow shift double click fullscreen shortcuts scroll wheel volume trackpad"
            }
            Self::Playback => {
                "playback queue episodes auto-queue resume banner speed multiplier minimize pause"
            }
            Self::Video => {
                "video hardware decoding videotoolbox software deinterlace drop late frames fit fill original crop aspect"
            }
            Self::Audio => {
                "audio output module avsamplebuffer auhal coreaudio spatial airpods volume boost 200% meter time stretch pitch startup"
            }
            Self::Subtitles => {
                "subtitles auto-detect precision fuzziness language srt ass outline font size color silver white yellow gold cyan bold background opacity"
            }
            Self::Library => {
                "library folders watched pin scan startup directory media"
            }
            Self::Network => {
                "network stream buffer cache ms hls rtsp ipv4 iptv"
            }
            Self::Performance => {
                "performance decoding threads cpu cores h264 loop filter realtime priority"
            }
            Self::Extensions => {
                "extensions libvlc runtime version plugins modules backend"
            }
        }
    }

    pub fn matches_query(self, query: &str) -> bool {
        let q = query.trim().to_ascii_lowercase();
        if q.is_empty() {
            return true;
        }
        self.label().to_ascii_lowercase().contains(&q)
            || self.search_keywords().contains(&q)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RepeatMode {
    #[default]
    Off,
    All,
    One,
}

impl RepeatMode {
    pub fn next(self) -> Self {
        match self {
            Self::Off => Self::All,
            Self::All => Self::One,
            Self::One => Self::Off,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Off => "Repeat: Off",
            Self::All => "Repeat: All",
            Self::One => "Repeat: One",
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Off => "Off",
            Self::All => "All",
            Self::One => "One",
        }
    }

    pub fn from_str(s: &str) -> Self {
        match s {
            "All" => Self::All,
            "One" => Self::One,
            _ => Self::Off,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum VideoFlip {
    #[default]
    None,
    Horizontal,
    Vertical,
}

impl VideoFlip {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::None => "None",
            Self::Horizontal => "Horizontal",
            Self::Vertical => "Vertical",
        }
    }

    pub fn from_str(s: &str) -> Self {
        match s {
            "Horizontal" => Self::Horizontal,
            "Vertical" => Self::Vertical,
            _ => Self::None,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum VideoFitMode {
    #[default]
    Fit,
    Fill,
    Original,
}

impl VideoFitMode {
    pub fn as_surface_fit(self) -> SurfaceFit {
        match self {
            Self::Fit => SurfaceFit::Fit,
            Self::Fill => SurfaceFit::Fill,
            Self::Original => SurfaceFit::Fit,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Fit => "Fit",
            Self::Fill => "Fill",
            Self::Original => "1:1 Original",
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Fit => "Fit",
            Self::Fill => "Fill",
            Self::Original => "Original",
        }
    }

    pub fn from_str(s: &str) -> Self {
        match s {
            "Fill" => Self::Fill,
            "Original" | "1:1 Original" => Self::Original,
            _ => Self::Fit,
        }
    }
}

#[derive(Clone, Debug)]
pub struct PendingMediaRestore {
    pub path: String,
    pub opened_at: Instant,

    pub video_pref_set: bool,
    pub video_disabled: bool,
    pub video_track_id: Option<String>,
    pub video_track_name: Option<String>,
    pub video_track_index: Option<usize>,
    pub video_applied: bool,

    pub audio_pref_set: bool,
    pub audio_disabled: bool,
    pub audio_track_id: Option<String>,
    pub audio_track_name: Option<String>,
    pub audio_track_index: Option<usize>,
    pub audio_applied: bool,

    pub audio_device_id: Option<String>,
    pub audio_device_applied: bool,

    pub subtitle_pref_set: bool,
    pub subtitle_disabled: bool,
    pub subtitle_track_id: Option<String>,
    pub subtitle_track_name: Option<String>,
    pub subtitle_track_index: Option<usize>,
    pub subtitle_applied: bool,

    pub external_subtitles_pending: Vec<PathBuf>,
    pub post_play_params_applied: bool,
}

#[derive(Clone, Debug)]
pub struct QueueItem {
    pub id: u64,
    pub path: String,
    pub source: MediaSource,
    pub title: String,
    pub folder_name: String,
    pub duration_label: String,
    pub is_audio: bool,
}

#[derive(Clone, Debug)]
pub struct EqPresetDef {
    pub name: &'static str,
    pub preamp: f32,
    pub bands: [f32; 10],
}

pub const FRIENDLY_EQ_PRESETS: &[EqPresetDef] = &[
    EqPresetDef {
        name: "Flat",
        preamp: 0.0,
        bands: [0.0; 10],
    },
    EqPresetDef {
        name: "Cinema",
        preamp: 1.5,
        bands: [4.5, 3.0, 1.5, 0.0, -0.5, 1.0, 2.5, 3.0, 2.0, 1.0],
    },
    EqPresetDef {
        name: "Voice",
        preamp: 1.0,
        bands: [-3.0, -2.0, 0.0, 3.0, 5.0, 4.5, 2.0, 0.0, -1.5, -2.5],
    },
    EqPresetDef {
        name: "Bass Boost",
        preamp: 0.5,
        bands: [6.5, 5.5, 4.0, 2.0, 0.5, 0.0, 0.0, 0.5, 1.0, 1.0],
    },
    EqPresetDef {
        name: "Music",
        preamp: 1.0,
        bands: [3.0, 2.0, 0.5, -0.5, 0.0, 1.5, 3.0, 3.5, 3.0, 2.0],
    },
    EqPresetDef {
        name: "Night",
        preamp: -1.0,
        bands: [-4.0, -2.5, 0.0, 2.0, 3.0, 2.5, 1.0, -1.0, -2.5, -3.5],
    },
];

pub const EQ_BAND_LABELS: [&str; 10] = [
    "60", "170", "310", "600", "1k", "3k", "6k", "12k", "14k", "16k",
];

pub const OSD_TIMEOUT: Duration = Duration::from_millis(1600);
pub const RESUME_PROMPT_TIMEOUT: Duration = Duration::from_millis(8500);

const WAKE_OSD: WakeKey = WakeKey::new(1);
const WAKE_AUTO_HIDE: WakeKey = WakeKey::new(2);
const WAKE_RESUME_PROMPT: WakeKey = WakeKey::new(3);
const WAKE_SLEEP_TIMER: WakeKey = WakeKey::new(4);

#[derive(Default)]
pub struct TimerSync {
    last_wake_is_pip: bool,
    osd_due: Option<Instant>,
    auto_hide_due: Option<Instant>,
    resume_due: Option<Instant>,
    sleep_due: Option<Instant>,
}

impl TimerSync {
    fn reset(&mut self) {
        self.osd_due = None;
        self.auto_hide_due = None;
        self.resume_due = None;
        self.sleep_due = None;
    }
}

fn sync_wake_deadline(
    slot: &mut Option<Instant>,
    key: WakeKey,
    target: Option<Instant>,
    tx: &mut Tx,
) {
    let now = Instant::now();
    match target {
        Some(due) => {
            let needs_arm = match *slot {
                None => true,
                Some(prev) => prev != due || now >= prev,
            };
            if needs_arm {
                // Add a small 16ms cushion past `due` so OS timer jitter still lands past expiry.
                let wait = due.saturating_duration_since(now) + Duration::from_millis(16);
                tx.wake_after_key(key, wait);
                *slot = Some(due);
            }
        }
        None => {
            if slot.take().is_some() {
                tx.cancel_wake(key);
            }
        }
    }
}

#[derive(Clone, Debug)]
pub struct OsdMessage {
    pub text: String,
    pub shortcut: Option<String>,
    pub shown_at: Instant,
}

#[derive(Clone, Debug)]
pub struct ResumePrompt {
    pub path: String,
    pub position_ms: i64,
    pub shown_at: Instant,
}

#[derive(Clone, Copy, Debug)]
pub struct ContextMenuPos {
    pub x: f32,
    pub y: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QuickPopover {
    AppMenu,
    Audio,
    Subtitles,
}

pub struct AppState {
    pub engine: PlaybackHandle,
    pub video_native_view: NativeView,
    pub uses_native_video_view: bool,
    pub app_handle: Option<AppHandle<AppState>>,
    pub headless: bool,
    pub live_timers: bool,

    // Runtime metadata from libVLC
    pub vlc_version: String,
    pub vlc_runtime_dir: String,
    pub last_error: Option<String>,

    // Navigation & overlays
    pub view_mode: ViewMode,
    pub compact_library_open: bool,
    pub queue_open: bool,
    pub inspector_tab: Option<InspectorTab>,
    pub settings_open: bool,
    pub settings_category: SettingsCategory,
    pub settings_advanced_open: bool,
    pub settings_search: TextEdit,
    pub hotkeys_open: bool,
    pub open_stream_open: bool,
    pub stream_url_input: TextEdit,
    pub stream_name_input: TextEdit,
    pub new_playlist_open: bool,
    pub playlist_name_input: TextEdit,
    pub active_popover: Option<QuickPopover>,
    pub context_menu: Option<ContextMenuPos>,
    pub command_palette: crate::palette::CommandPaletteState,
    pub ui_hidden: bool,
    pub pip_open: bool,
    pub pip_hovered: bool,
    pub pip_window: Option<WindowHandle>,
    pub drop_hover_active: bool,

    // Auto-hide chrome, cursor & window state tracking
    pub last_pointer_move: Instant,
    pub pointer_in_top_bar: bool,
    pub pointer_in_bottom_bar: bool,
    pub controls_pinned_visible: bool,
    pub last_chrome_visible: bool,
    pub last_cursor_hidden: bool,
    pub window_focused: bool,
    pub is_full_screen: bool,
    pub last_work_area: Option<((f64, f64), (f32, f32))>,
    pub timer_sync: TimerSync,
    pub wheel_vol_accum: f32,
    pub last_synced_title: String,
    pub last_synced_path: Option<String>,
    pub last_dock_icon_dark: Option<bool>,

    // Playback state
    pub status: PlaybackStatus,
    pub current_title: String,
    pub current_folder: String,
    pub current_path: Option<String>,
    pub current_is_audio: bool,
    pub time_ms: i64,
    pub duration_ms: i64,
    pub position: f64,
    pub seeking_preview_pos: Option<f64>,
    pub rate: f32,
    pub volume: i32,
    pub muted: bool,
    pub video_width: u32,
    pub video_height: u32,
    pub video_tracks: Vec<TrackInfo>,
    pub audio_tracks: Vec<TrackInfo>,
    pub subtitle_tracks: Vec<TrackInfo>,
    pub media_meta: MediaMeta,
    pub audio_devices: Vec<AudioDevice>,
    pub active_audio_device: Option<String>,

    // Inspector live settings
    pub sub_delay_ms: i64,
    pub sub_scale: f32,
    pub audio_delay_ms: i64,
    pub eq_enabled: bool,
    pub eq_preset: String,
    pub eq_preamp: f32,
    pub eq_bands: [f32; 10],
    pub video_flip: VideoFlip,
    pub video_rotate_deg: i32,
    pub video_fit: VideoFitMode,
    pub aspect_ratio: String,
    pub crop_ratio: String,
    pub video_adjust: VideoAdjust,
    pub ab_loop_a: Option<i64>,
    pub ab_loop_b: Option<i64>,
    pub sleep_timer_mins: Option<u32>,
    pub sleep_timer_end: Option<Instant>,

    // Queue
    pub queue: Vec<QueueItem>,
    pub queue_index: Option<usize>,
    pub shuffle: bool,
    pub repeat: RepeatMode,
    pub next_queue_id: u64,

    // Library
    pub library_section: LibrarySection,
    pub library_items: Vec<LibraryItem>,
    pub library_folder_filter: Option<String>,
    pub library_sort: SortOrder,
    pub library_view_style: LibraryViewStyle,
    pub library_search: TextEdit,
    pub active_playlist_id: Option<String>,
    pub scanning_library: bool,

    // Persisted stores
    pub settings: AppSettings,
    pub global_subtitle_defaults: SubtitleAppearance,
    pub store: PersistedLibrary,
    pub custom_accent_input: TextEdit,
    pub pending_restore: Option<PendingMediaRestore>,

    // Transient UX
    pub osd: Option<OsdMessage>,
    pub resume_prompt: Option<ResumePrompt>,
    pub last_resume_save: Instant,
    pub select_open_key: Option<String>,
    pub demo_reel: Option<crate::vlc::surface_bridge::DemoVideoReel>,
}

impl AppState {
    pub fn new(headless: bool, app_handle: Option<AppHandle<AppState>>, waker: Option<Waker>) -> Self {
        let settings = if headless {
            AppSettings::default()
        } else {
            load_settings()
        };
        let store = if headless {
            let mut s = PersistedLibrary::default();
            s.network_streams = crate::persistence::default_sample_streams();
            s.playlists.push(SavedPlaylist {
                id: "pl-favorites".into(),
                name: "Weekend Watchlist".into(),
                items: vec![
                    "/demo/S01/The_Wand_S01E05.mp4".into(),
                    "/demo/Movies/Dune_Part_Two_4K_HDR.mkv".into(),
                ],
            });
            s.recent = vec![
                ResumeEntry {
                    path: "/demo/S01/The_Wand_S01E05.mp4".into(),
                    title: "The_Wand_S01E05.mp4".into(),
                    folder_name: "S01".into(),
                    position_ms: 412_000,
                    duration_ms: 1_386_000,
                    is_audio: false,
                    last_played_epoch: 1_760_200_000,
                },
                ResumeEntry {
                    path: "/demo/S01/The_Wand_S01E06.mp4".into(),
                    title: "The_Wand_S01E06.mp4".into(),
                    folder_name: "S01".into(),
                    position_ms: 140_000,
                    duration_ms: 1_371_000,
                    is_audio: false,
                    last_played_epoch: 1_760_190_000,
                },
                ResumeEntry {
                    path: "/demo/Movies/Dune_Part_Two_4K_HDR.mkv".into(),
                    title: "Dune_Part_Two_4K_HDR.mkv".into(),
                    folder_name: "Movies".into(),
                    position_ms: 3_120_000,
                    duration_ms: 9_970_000,
                    is_audio: false,
                    last_played_epoch: 1_760_180_000,
                },
                ResumeEntry {
                    path: "/demo/My Songs/untangle - juxtopposed.flac".into(),
                    title: "untangle - juxtopposed.flac".into(),
                    folder_name: "My Songs".into(),
                    position_ms: 68_000,
                    duration_ms: 222_000,
                    is_audio: true,
                    last_played_epoch: 1_760_170_000,
                },
                ResumeEntry {
                    path: "/demo/My Songs/moonlight - juxtopposed.flac".into(),
                    title: "moonlight - juxtopposed.flac".into(),
                    folder_name: "My Songs".into(),
                    position_ms: 95_000,
                    duration_ms: 255_000,
                    is_audio: true,
                    last_played_epoch: 1_760_160_000,
                },
            ];
            for r in &s.recent {
                s.resume_map.insert(r.path.clone(), r.clone());
            }
            s
        } else {
            load_library_store()
        };

        let video_native_view = NativeView::new();
        let native_nsview = if headless {
            None
        } else {
            crate::macos_icon::prepare_video_nsview(&video_native_view)
        };
        let uses_native_video_view = native_nsview.is_some();

        let engine = create_engine(
            headless,
            &settings.audio_output_module,
            native_nsview,
            waker,
        );
        let accent_init = settings.accent_hex.clone();
        let default_vol = settings.default_volume;
        let initial_sub_scale = settings.subtitle_scale.clamp(0.4, 3.0);
        let initial_repeat = RepeatMode::from_str(&settings.repeat_mode);
        let initial_shuffle = settings.shuffle;
        let global_subtitle_defaults = SubtitleAppearance::from_settings(&settings);
        let view_mode = if settings.open_on_home {
            ViewMode::Home
        } else {
            ViewMode::Player
        };

        let library_items = if headless {
            sample_demo_library()
        } else {
            Vec::new()
        };

        let mut s = Self {
            engine,
            video_native_view,
            uses_native_video_view,
            app_handle,
            headless,
            live_timers: !headless,

            vlc_version: "4.0.0-dev".into(),
            vlc_runtime_dir: String::new(),
            last_error: None,

            view_mode,
            compact_library_open: false,
            queue_open: false,
            inspector_tab: None,
            settings_open: false,
            settings_category: SettingsCategory::General,
            settings_advanced_open: false,
            settings_search: TextEdit::new(""),
            hotkeys_open: false,
            open_stream_open: false,
            stream_url_input: TextEdit::new(""),
            stream_name_input: TextEdit::new(""),
            new_playlist_open: false,
            playlist_name_input: TextEdit::new(""),
            active_popover: None,
            context_menu: None,
            command_palette: crate::palette::CommandPaletteState::default(),
            ui_hidden: false,
            pip_open: false,
            pip_hovered: false,
            pip_window: None,
            drop_hover_active: false,

            last_pointer_move: Instant::now(),
            pointer_in_top_bar: false,
            pointer_in_bottom_bar: false,
            controls_pinned_visible: headless,
            last_chrome_visible: true,
            last_cursor_hidden: false,
            window_focused: true,
            is_full_screen: false,
            last_work_area: None,
            timer_sync: TimerSync::default(),
            wheel_vol_accum: 0.0,
            last_synced_title: String::new(),
            last_synced_path: None,
            last_dock_icon_dark: None,

            status: PlaybackStatus::Stopped,
            current_title: String::new(),
            current_folder: String::new(),
            current_path: None,
            current_is_audio: false,
            time_ms: 0,
            duration_ms: 0,
            position: 0.0,
            seeking_preview_pos: None,
            rate: settings.default_playback_speed,
            volume: default_vol,
            muted: false,
            video_width: 1920,
            video_height: 1080,
            video_tracks: Vec::new(),
            audio_tracks: Vec::new(),
            subtitle_tracks: Vec::new(),
            media_meta: MediaMeta::default(),
            audio_devices: Vec::new(),
            active_audio_device: None,

            sub_delay_ms: 0,
            sub_scale: initial_sub_scale,
            audio_delay_ms: 0,
            eq_enabled: false,
            eq_preset: "Flat".into(),
            eq_preamp: 0.0,
            eq_bands: [0.0; 10],
            video_flip: VideoFlip::None,
            video_rotate_deg: 0,
            video_fit: VideoFitMode::Fit,
            aspect_ratio: "Default".into(),
            crop_ratio: "Default".into(),
            video_adjust: VideoAdjust::neutral(),
            ab_loop_a: None,
            ab_loop_b: None,
            sleep_timer_mins: None,
            sleep_timer_end: None,

            queue: Vec::new(),
            queue_index: None,
            shuffle: initial_shuffle,
            repeat: initial_repeat,
            next_queue_id: 1,

            library_section: LibrarySection::Home,
            library_items,
            library_folder_filter: None,
            library_sort: SortOrder::NameAsc,
            library_view_style: LibraryViewStyle::Grid,
            library_search: TextEdit::new(""),
            active_playlist_id: None,
            scanning_library: false,

            settings,
            global_subtitle_defaults,
            store,
            custom_accent_input: TextEdit::new(&accent_init),
            pending_restore: None,

            osd: None,
            resume_prompt: None,
            last_resume_save: Instant::now(),
            select_open_key: None,
            demo_reel: if headless {
                crate::vlc::surface_bridge::DemoVideoReel::from_env()
            } else {
                None
            },
        };

        if headless {
            s.seed_demo_playback_state();
            if let Some(reel) = &mut s.demo_reel {
                reel.push_next(&s.engine.surface);
            }
        } else {
            s.sync_subtitle_style();
        }
        s
    }

    pub fn advance_demo_reel(&mut self, dt: f64) -> bool {
        if !self.headless {
            return false;
        }
        let Some(reel) = &mut self.demo_reel else {
            return false;
        };
        if !matches!(self.status, PlaybackStatus::Playing) {
            return false;
        }
        let pushed = reel.push_next(&self.engine.surface);
        if dt > 0.0 && self.duration_ms > 0 {
            let delta_ms = (dt * 1000.0 * self.rate as f64).round() as i64;
            self.time_ms = (self.time_ms + delta_ms) % self.duration_ms;
            self.position = (self.time_ms as f64 / self.duration_ms as f64).clamp(0.0, 1.0);
        }
        pushed
    }

    pub fn seed_demo_playback_state(&mut self) {
        self.status = PlaybackStatus::Playing;
        self.current_title = "The_Wand_S01E05.mp4".into();
        self.current_folder = "S01".into();
        self.current_path = Some("/demo/S01/The_Wand_S01E05.mp4".into());
        self.current_is_audio = false;
        self.time_ms = 412_000;
        self.duration_ms = 1_386_000;
        self.position = self.time_ms as f64 / self.duration_ms as f64;
        self.volume = 115;
        self.video_tracks = vec![TrackInfo {
            id: "v0".into(),
            name: "HEVC 1080p (Main 10)".into(),
            language: None,
            codec: "HEVC".into(),
            selected: true,
            kind: TrackKind::Video,
            width: 1920,
            height: 1080,
            channels: 0,
            sample_rate: 0,
        }];
        self.audio_tracks = vec![
            TrackInfo {
                id: "a0".into(),
                name: "English · 5.1 AAC".into(),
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
                name: "Japanese · Stereo FLAC".into(),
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
        self.subtitle_tracks = vec![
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
        self.audio_devices = vec![
            AudioDevice {
                id: "macbook-speakers".into(),
                description: "MacBook Pro Speakers".into(),
            },
            AudioDevice {
                id: "airpods-pro".into(),
                description: "AirPods Pro".into(),
            },
        ];
        self.active_audio_device = Some("macbook-speakers".into());
        self.media_meta = MediaMeta {
            title: "The Wand — S01E05".into(),
            artist: String::new(),
            album: String::new(),
            video_codec: "HEVC".into(),
            audio_codec: "AAC".into(),
            resolution: "1920×1080".into(),
            sample_rate: "48.0 kHz · 6 ch".into(),
        };
        self.queue = vec![
            QueueItem {
                id: 1,
                path: "/demo/S01/The_Wand_S01E05.mp4".into(),
                source: MediaSource::File(PathBuf::from("/demo/S01/The_Wand_S01E05.mp4")),
                title: "The_Wand_S01E05.mp4".into(),
                folder_name: "S01".into(),
                duration_label: "23:06".into(),
                is_audio: false,
            },
            QueueItem {
                id: 2,
                path: "/demo/S01/The_Wand_S01E06.mp4".into(),
                source: MediaSource::File(PathBuf::from("/demo/S01/The_Wand_S01E06.mp4")),
                title: "The_Wand_S01E06.mp4".into(),
                folder_name: "S01".into(),
                duration_label: "22:51".into(),
                is_audio: false,
            },
            QueueItem {
                id: 3,
                path: "/demo/S01/The_Wand_S01E07.mp4".into(),
                source: MediaSource::File(PathBuf::from("/demo/S01/The_Wand_S01E07.mp4")),
                title: "The_Wand_S01E07.mp4".into(),
                folder_name: "S01".into(),
                duration_label: "23:34".into(),
                is_audio: false,
            },
        ];
        self.queue_index = Some(0);
        self.next_queue_id = 4;

        // When recording public-domain README demos, swap demo metadata to 100% open-licensed titles.
        if self.demo_reel.is_some() {
            self.current_title = "Big_Buck_Bunny_1080p.mp4".into();
            self.current_folder = "Open Movies".into();
            self.current_path = Some("/demo/Open Movies/Big_Buck_Bunny_1080p.mp4".into());
            self.time_ms = 62_000;
            self.duration_ms = 596_000;
            self.position = self.time_ms as f64 / self.duration_ms as f64;
            self.volume = 100;
            self.audio_tracks = vec![
                TrackInfo {
                    id: "a0".into(),
                    name: "English · 5.1 Surround AAC".into(),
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
                    name: "Director Commentary · Stereo".into(),
                    language: Some("en".into()),
                    codec: "AAC".into(),
                    selected: false,
                    kind: TrackKind::Audio,
                    width: 0,
                    height: 0,
                    channels: 2,
                    sample_rate: 48000,
                },
            ];
            self.subtitle_tracks = vec![
                TrackInfo {
                    id: "s0".into(),
                    name: "English [SRT]".into(),
                    language: Some("en".into()),
                    codec: "SRT".into(),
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
                TrackInfo {
                    id: "s2".into(),
                    name: "French [SRT]".into(),
                    language: Some("fr".into()),
                    codec: "SRT".into(),
                    selected: false,
                    kind: TrackKind::Subtitle,
                    width: 0,
                    height: 0,
                    channels: 0,
                    sample_rate: 0,
                },
            ];
            self.media_meta = MediaMeta {
                title: "Big Buck Bunny (Blender Foundation)".into(),
                artist: "Blender Foundation".into(),
                album: "Open Movies".into(),
                video_codec: "H.264 / VideoToolbox".into(),
                audio_codec: "AAC 5.1".into(),
                resolution: "1920×1080".into(),
                sample_rate: "48.0 kHz · 6 ch".into(),
            };
            self.queue = vec![
                QueueItem {
                    id: 1,
                    path: "/demo/Open Movies/Big_Buck_Bunny_1080p.mp4".into(),
                    source: MediaSource::File(PathBuf::from(
                        "/demo/Open Movies/Big_Buck_Bunny_1080p.mp4",
                    )),
                    title: "Big_Buck_Bunny_1080p.mp4".into(),
                    folder_name: "Open Movies".into(),
                    duration_label: "09:56".into(),
                    is_audio: false,
                },
                QueueItem {
                    id: 2,
                    path: "/demo/Open Movies/Sintel_4K_HDR.mkv".into(),
                    source: MediaSource::File(PathBuf::from(
                        "/demo/Open Movies/Sintel_4K_HDR.mkv",
                    )),
                    title: "Sintel_4K_HDR.mkv".into(),
                    folder_name: "Open Movies".into(),
                    duration_label: "14:48".into(),
                    is_audio: false,
                },
                QueueItem {
                    id: 3,
                    path: "/demo/Open Movies/Tears_of_Steel_4K.mkv".into(),
                    source: MediaSource::File(PathBuf::from(
                        "/demo/Open Movies/Tears_of_Steel_4K.mkv",
                    )),
                    title: "Tears_of_Steel_4K.mkv".into(),
                    folder_name: "Open Movies".into(),
                    duration_label: "12:14".into(),
                    is_audio: false,
                },
                QueueItem {
                    id: 4,
                    path: "/demo/Public Domain/NASA_Earth_from_Orbit_4K.mp4".into(),
                    source: MediaSource::File(PathBuf::from(
                        "/demo/Public Domain/NASA_Earth_from_Orbit_4K.mp4",
                    )),
                    title: "NASA_Earth_from_Orbit_4K.mp4".into(),
                    folder_name: "Public Domain".into(),
                    duration_label: "06:18".into(),
                    is_audio: false,
                },
            ];
            self.store.recent = vec![
                ResumeEntry {
                    path: "/demo/Open Movies/Big_Buck_Bunny_1080p.mp4".into(),
                    title: "Big_Buck_Bunny_1080p.mp4".into(),
                    folder_name: "Open Movies".into(),
                    position_ms: 62_000,
                    duration_ms: 596_000,
                    is_audio: false,
                    last_played_epoch: 1_760_200_000,
                },
                ResumeEntry {
                    path: "/demo/Open Movies/Sintel_4K_HDR.mkv".into(),
                    title: "Sintel_4K_HDR.mkv".into(),
                    folder_name: "Open Movies".into(),
                    position_ms: 284_000,
                    duration_ms: 888_000,
                    is_audio: false,
                    last_played_epoch: 1_760_190_000,
                },
                ResumeEntry {
                    path: "/demo/Public Domain/NASA_Earth_from_Orbit_4K.mp4".into(),
                    title: "NASA_Earth_from_Orbit_4K.mp4".into(),
                    folder_name: "Public Domain".into(),
                    position_ms: 145_000,
                    duration_ms: 378_000,
                    is_audio: false,
                    last_played_epoch: 1_760_180_000,
                },
                ResumeEntry {
                    path: "/demo/Open Audio/Moonlight_Sonata_FLAC.flac".into(),
                    title: "Moonlight_Sonata_FLAC.flac".into(),
                    folder_name: "Open Audio".into(),
                    position_ms: 112_000,
                    duration_ms: 340_000,
                    is_audio: true,
                    last_played_epoch: 1_760_170_000,
                },
            ];
            self.store.resume_map.clear();
            for r in &self.store.recent {
                self.store.resume_map.insert(r.path.clone(), r.clone());
            }
            self.library_items = vec![
                crate::library::LibraryItem {
                    path: "/demo/Open Movies/Big_Buck_Bunny_1080p.mp4".into(),
                    file_path: None,
                    title: "Big_Buck_Bunny_1080p.mp4".into(),
                    folder_name: "Open Movies".into(),
                    folder_path: None,
                    kind: crate::library::MediaKind::Video,
                    size_bytes: 342_000_000,
                    modified_epoch: 1_760_200_000,
                    duration_label: "09:56".into(),
                },
                crate::library::LibraryItem {
                    path: "/demo/Open Movies/Sintel_4K_HDR.mkv".into(),
                    file_path: None,
                    title: "Sintel_4K_HDR.mkv".into(),
                    folder_name: "Open Movies".into(),
                    folder_path: None,
                    kind: crate::library::MediaKind::Video,
                    size_bytes: 1_240_000_000,
                    modified_epoch: 1_760_190_000,
                    duration_label: "14:48".into(),
                },
                crate::library::LibraryItem {
                    path: "/demo/Open Movies/Tears_of_Steel_4K.mkv".into(),
                    file_path: None,
                    title: "Tears_of_Steel_4K.mkv".into(),
                    folder_name: "Open Movies".into(),
                    folder_path: None,
                    kind: crate::library::MediaKind::Video,
                    size_bytes: 1_580_000_000,
                    modified_epoch: 1_760_185_000,
                    duration_label: "12:14".into(),
                },
                crate::library::LibraryItem {
                    path: "/demo/Public Domain/NASA_Earth_from_Orbit_4K.mp4".into(),
                    file_path: None,
                    title: "NASA_Earth_from_Orbit_4K.mp4".into(),
                    folder_name: "Public Domain".into(),
                    folder_path: None,
                    kind: crate::library::MediaKind::Video,
                    size_bytes: 612_000_000,
                    modified_epoch: 1_760_180_000,
                    duration_label: "06:18".into(),
                },
                crate::library::LibraryItem {
                    path: "/demo/Open Audio/Moonlight_Sonata_FLAC.flac".into(),
                    file_path: None,
                    title: "Moonlight_Sonata_FLAC.flac".into(),
                    folder_name: "Open Audio".into(),
                    folder_path: None,
                    kind: crate::library::MediaKind::Audio,
                    size_bytes: 42_000_000,
                    modified_epoch: 1_760_170_000,
                    duration_label: "05:40".into(),
                },
            ];
            self.next_queue_id = 5;
        }
    }

    pub fn tokens(&self, system_dark: bool) -> VlcTokens {
        VlcTokens::resolve(
            self.settings.theme_mode,
            system_dark,
            &self.settings.accent_hex,
        )
    }

    pub fn color_scheme(&self) -> ColorScheme {
        match self.settings.theme_mode {
            ThemeMode::Dark => ColorScheme::Dark,
            ThemeMode::Light => ColorScheme::Light,
            ThemeMode::System => ColorScheme::System,
        }
    }

    pub fn persist_settings(&self) {
        if !self.headless {
            save_settings(&self.settings);
        }
    }

    pub fn persist_library(&self) {
        if !self.headless {
            save_library_store(&self.store);
        }
    }

    pub fn show_osd(&mut self, text: impl Into<String>, shortcut: Option<&str>) {
        self.osd = Some(OsdMessage {
            text: text.into(),
            shortcut: if self.settings.show_osd_shortcuts {
                shortcut.map(String::from)
            } else {
                None
            },
            shown_at: Instant::now(),
        });
    }

    pub fn note_pointer_activity(&mut self) {
        self.last_pointer_move = Instant::now();
    }

    pub fn pointer_in_chrome(&self) -> bool {
        self.pointer_in_top_bar || self.pointer_in_bottom_bar
    }

    pub fn clear_chrome_hover(&mut self) {
        self.pointer_in_top_bar = false;
        self.pointer_in_bottom_bar = false;
    }

    pub fn has_blocking_overlay(&self) -> bool {
        self.active_popover.is_some()
            || self.context_menu.is_some()
            || self.command_palette.open
            || self.settings_open
            || self.hotkeys_open
            || self.open_stream_open
            || self.new_playlist_open
            || self.inspector_tab.is_some()
            || self.queue_open
            || self.compact_library_open
    }

    pub fn on_window_focus_changed(&mut self, focused: bool, tx: &mut Tx) {
        self.window_focused = focused;
        if !focused && self.last_cursor_hidden {
            self.last_cursor_hidden = false;
            tx.set_cursor(None);
            crate::macos_icon::set_cursor_hidden_until_mouse_moves(false, self.headless);
        }
    }

    pub fn on_window_placement_changed(&mut self, placement: WindowPlacement) -> bool {
        if let Some(area) = placement.logical_work_area() {
            self.last_work_area = Some(area);
        }
        let was_fs = self.is_full_screen;
        self.is_full_screen = placement.full_screen;
        if was_fs != placement.full_screen {
            // Entering fullscreen (e.g. via the top-bar button) must clear stale bar hover
            // and restart the auto-hide countdown so chrome and cursor vanish cleanly.
            self.clear_chrome_hover();
            self.note_pointer_activity();
            true
        } else {
            false
        }
    }

    pub fn video_aspect_ratio(&self) -> (f32, f32) {
        if !self.current_is_audio && self.video_width > 0 && self.video_height > 0 {
            let w = self.video_width as f32;
            let h = self.video_height as f32;
            let ratio = w / h;
            if ratio.is_finite() && (0.4..=3.5).contains(&ratio) {
                return (w, h);
            }
        }
        (16.0, 9.0)
    }

    pub fn enter_pip(&mut self, tx: &mut Tx) {
        if self.current_path.is_none() {
            self.show_osd("Open a video first to use Picture-in-Picture", None);
            return;
        }
        if self.pip_open {
            if let Some(h) = &self.pip_window {
                h.focus();
            }
            return;
        }
        if self.is_full_screen {
            tx.set_full_screen(false);
        }
        self.active_popover = None;
        self.context_menu = None;
        self.pip_hovered = false;
        self.pip_open = true;
        let spec = crate::ui::pip::pip_window_spec(self);
        let handle = tx.open_shared_window(spec);
        self.pip_window = Some(handle);
        self.show_osd("Picture-in-Picture", None);
    }

    pub fn exit_pip(&mut self, tx: &mut Tx) {
        if !self.pip_open && self.pip_window.is_none() {
            return;
        }
        self.pip_open = false;
        self.pip_hovered = false;
        if let Some(handle) = self.pip_window.take() {
            handle.close();
        }
        tx.focus_window("main");
        self.note_pointer_activity();
        self.show_osd("Returned to Window", None);
    }

    pub fn toggle_pip(&mut self, tx: &mut Tx) {
        if self.pip_open {
            self.exit_pip(tx);
        } else {
            self.enter_pip(tx);
        }
    }

    pub fn on_pip_window_closed(&mut self, tx: &mut Tx) {
        if self.pip_open || self.pip_window.is_some() {
            self.pip_open = false;
            self.pip_hovered = false;
            self.pip_window = None;
            tx.focus_window("main");
            self.note_pointer_activity();
        }
    }

    pub fn close_pip_window_only(&mut self) {
        self.pip_open = false;
        self.pip_hovered = false;
        if let Some(handle) = self.pip_window.take() {
            handle.close();
        }
    }

    pub fn toggle_ui_hidden(&mut self) {
        self.ui_hidden = !self.ui_hidden;
        if self.ui_hidden {
            self.active_popover = None;
            self.context_menu = None;
            self.clear_chrome_hover();
            self.show_osd("Player UI Hidden — Press Esc or ⌘⇧H to restore", Some("⌘⇧H"));
        } else {
            self.note_pointer_activity();
            self.show_osd("Player UI Restored", Some("⌘⇧H"));
        }
    }

    pub fn handle_wheel_volume(&mut self, dy: f32) -> bool {
        if !self.settings.scroll_wheel_volume {
            return false;
        }
        self.note_pointer_activity();
        // Smooth accumulator so high-res macOS trackpad deltas adjust volume predictably.
        self.wheel_vol_accum += dy;
        let step_pts = 16.0_f32;
        if self.wheel_vol_accum.abs() >= step_pts {
            let steps = (self.wheel_vol_accum / step_pts).trunc() as i32;
            self.wheel_vol_accum -= steps as f32 * step_pts;
            let target = self.volume + steps * 5;
            self.set_volume(target, None);
        }
        true
    }

    pub fn submit_open_stream(&mut self) {
        let url = self.stream_url_input.text.clone();
        if url.trim().is_empty() {
            return;
        }
        let name = self.stream_name_input.text.clone();
        self.open_stream_open = false;
        self.stream_url_input = TextEdit::new("");
        self.stream_name_input = TextEdit::new("");
        self.open_stream(name, url, true);
    }

    pub fn submit_new_playlist(&mut self) {
        let name = self.playlist_name_input.text.clone();
        if name.trim().is_empty() {
            return;
        }
        self.playlist_name_input = TextEdit::new("");
        self.new_playlist_open = false;
        self.create_playlist(name);
    }

    pub fn open_command_palette(&mut self, tx: &mut Tx) {
        self.active_popover = None;
        self.context_menu = None;
        self.command_palette.open = true;
        self.command_palette.query = TextEdit::new("");
        self.command_palette.path.clear();
        self.command_palette.selected = 0;
        tx.focus(crate::palette::PALETTE_INPUT_KEY, false);
        tx.scroll_to_y(crate::palette::PALETTE_LIST_KEY, 0.0);
    }

    pub fn close_command_palette(&mut self) {
        self.command_palette.open = false;
        self.command_palette.query = TextEdit::new("");
        self.command_palette.path.clear();
        self.command_palette.selected = 0;
    }

    pub fn toggle_command_palette(&mut self, tx: &mut Tx) {
        if self.command_palette.open {
            self.close_command_palette();
        } else {
            self.open_command_palette(tx);
        }
    }

    pub fn palette_move_selection(&mut self, delta: isize, tx: &mut Tx) {
        let count = crate::palette::visible_entries(self).len();
        if count == 0 {
            self.command_palette.selected = 0;
            return;
        }
        let cur = self.command_palette.selected.min(count - 1) as isize;
        let next = (cur + delta).rem_euclid(count as isize) as usize;
        self.command_palette.selected = next;
        let row_stride = crate::palette::PALETTE_ROW_HEIGHT + 2.0;
        let target_y = ((next as f32) * row_stride - row_stride * 2.5).max(0.0);
        tx.scroll_to_y(crate::palette::PALETTE_LIST_KEY, target_y);
    }

    pub fn palette_drill_into(&mut self, node: crate::palette::PaletteNodeId, tx: &mut Tx) {
        self.command_palette.path = node.canonical_path();
        self.command_palette.query = TextEdit::new("");
        self.command_palette.selected = 0;
        tx.focus(crate::palette::PALETTE_INPUT_KEY, false);
        tx.scroll_to_y(crate::palette::PALETTE_LIST_KEY, 0.0);
    }

    pub fn palette_pop(&mut self, tx: &mut Tx) {
        self.command_palette.path.pop();
        self.command_palette.query = TextEdit::new("");
        self.command_palette.selected = 0;
        tx.focus(crate::palette::PALETTE_INPUT_KEY, false);
        tx.scroll_to_y(crate::palette::PALETTE_LIST_KEY, 0.0);
    }

    pub fn palette_jump_to_depth(&mut self, depth: usize, tx: &mut Tx) {
        self.command_palette.path.truncate(depth);
        self.command_palette.query = TextEdit::new("");
        self.command_palette.selected = 0;
        tx.focus(crate::palette::PALETTE_INPUT_KEY, false);
        tx.scroll_to_y(crate::palette::PALETTE_LIST_KEY, 0.0);
    }

    pub fn activate_palette_index(&mut self, idx: usize, tx: &mut Tx) {
        let entries = crate::palette::visible_entries(self);
        let Some(entry) = entries.get(idx).cloned() else {
            return;
        };
        match entry.kind {
            crate::palette::PaletteKind::Drill(node) => {
                self.palette_drill_into(node, tx);
            }
            crate::palette::PaletteKind::Action(action) => {
                self.close_command_palette();
                crate::palette::execute_palette_action(self, action, tx);
            }
        }
    }

    pub fn activate_palette_selected(&mut self, tx: &mut Tx) {
        let entries = crate::palette::visible_entries(self);
        if entries.is_empty() {
            return;
        }
        let idx = self.command_palette.selected.min(entries.len() - 1);
        self.activate_palette_index(idx, tx);
    }

    pub fn set_app_icon_style(&mut self, style: crate::persistence::AppIconStyle) {
        self.settings.app_icon_style = style;
        self.persist_settings();
        self.sync_dock_icon(true);
    }

    pub fn sync_dock_icon(&mut self, system_dark: bool) {
        let ui_dark = match self.settings.theme_mode {
            ThemeMode::Dark => true,
            ThemeMode::Light => false,
            ThemeMode::System => system_dark,
        };
        let want_dark = self.settings.app_icon_style.resolve_dark(ui_dark);
        if self.last_dock_icon_dark != Some(want_dark) {
            self.last_dock_icon_dark = Some(want_dark);
            crate::macos_icon::apply_dock_icon(want_dark, self.headless);
        }
    }

    pub fn sync_window_metadata(&mut self, tx: &mut Tx) {
        let desired_title = if self.current_title.is_empty() {
            "Ansuz".to_string()
        } else {
            format!("{} — Ansuz", self.current_title)
        };
        if self.last_synced_title != desired_title {
            self.last_synced_title = desired_title.clone();
            tx.set_title(desired_title);
        }
        if self.last_synced_path != self.current_path {
            self.last_synced_path = self.current_path.clone();
            let file_path = self
                .current_path
                .as_deref()
                .map(PathBuf::from)
                .filter(|p| p.exists());
            tx.set_represented_file(file_path);
        }
    }

    pub fn should_show_chrome(&self) -> bool {
        if self.ui_hidden {
            return false;
        }
        if self.controls_pinned_visible
            || !self.settings.auto_hide_controls
            || !matches!(self.status, PlaybackStatus::Playing)
            || self.pointer_in_chrome()
            || self.has_blocking_overlay()
            || self.current_is_audio
            || self.pip_open
        {
            return true;
        }
        self.last_pointer_move.elapsed().as_secs_f32() < self.settings.auto_hide_delay_sec
    }

    /// Cursor auto-hiding is strictly driven by pointer inactivity during fullscreen video
    /// playback — completely independent of controls visibility (`ui_hidden` / `⌘⇧H` or
    /// `auto_hide_controls`).
    pub fn should_hide_cursor(&self) -> bool {
        if !self.is_full_screen
            || self.view_mode != ViewMode::Player
            || self.pip_open
            || self.current_is_audio
            || self.current_path.is_none()
            || !matches!(self.status, PlaybackStatus::Playing)
            || self.has_blocking_overlay()
            || (self.should_show_chrome() && self.pointer_in_chrome())
        {
            return false;
        }
        self.last_pointer_move.elapsed().as_secs_f32() >= self.settings.auto_hide_delay_sec
    }

    /// Arms or cancels Rune keyed timers for every expiring transient state (OSD, auto-hide
    /// chrome/cursor, resume prompt, sleep timer) and syncs OS cursor visibility so timeouts
    /// fire reliably at rest without requiring cursor movement.
    pub fn sync_timers_and_cursor(&mut self, tx: &mut Tx) {
        let is_pip = tx.window_key() == Some(crate::ui::pip::PIP_WINDOW_KEY);
        if is_pip != self.timer_sync.last_wake_is_pip {
            self.timer_sync.last_wake_is_pip = is_pip;
            self.timer_sync.reset();
        }

        // 1. Sync main-window OS cursor visibility (Rune cursor override + AppKit fullscreen hide).
        if !is_pip {
            let hide_cursor = self.should_hide_cursor() && self.window_focused;
            if hide_cursor != self.last_cursor_hidden {
                self.last_cursor_hidden = hide_cursor;
                if hide_cursor {
                    tx.set_cursor(Some(Cursor::Hidden));
                } else {
                    tx.set_cursor(None);
                }
                crate::macos_icon::set_cursor_hidden_until_mouse_moves(hide_cursor, self.headless);
            }
        }

        // 2. Schedule keyed wakes for all active deadlines so idle windows wake on time.
        let osd_due = if self.live_timers {
            self.osd.as_ref().map(|o| o.shown_at + OSD_TIMEOUT)
        } else {
            None
        };
        sync_wake_deadline(&mut self.timer_sync.osd_due, WAKE_OSD, osd_due, tx);

        let stage_playing = self.live_timers
            && !is_pip
            && self.view_mode == ViewMode::Player
            && !self.pip_open
            && !self.current_is_audio
            && self.current_path.is_some()
            && !self.has_blocking_overlay()
            && matches!(self.status, PlaybackStatus::Playing);

        let chrome_waiting_to_hide = stage_playing
            && !self.ui_hidden
            && self.settings.auto_hide_controls
            && !self.controls_pinned_visible
            && !self.pointer_in_chrome()
            && self.should_show_chrome();

        let cursor_waiting_to_hide = stage_playing
            && self.is_full_screen
            && !(self.should_show_chrome() && self.pointer_in_chrome())
            && !self.should_hide_cursor();

        let auto_hide_due = if chrome_waiting_to_hide || cursor_waiting_to_hide {
            let delay = Duration::from_secs_f32(self.settings.auto_hide_delay_sec.max(0.05));
            Some(self.last_pointer_move + delay)
        } else {
            None
        };
        sync_wake_deadline(
            &mut self.timer_sync.auto_hide_due,
            WAKE_AUTO_HIDE,
            auto_hide_due,
            tx,
        );

        let resume_due = if self.live_timers {
            self.resume_prompt
                .as_ref()
                .map(|rp| rp.shown_at + RESUME_PROMPT_TIMEOUT)
        } else {
            None
        };
        sync_wake_deadline(
            &mut self.timer_sync.resume_due,
            WAKE_RESUME_PROMPT,
            resume_due,
            tx,
        );

        let sleep_due = if self.live_timers {
            self.sleep_timer_end
        } else {
            None
        };
        sync_wake_deadline(&mut self.timer_sync.sleep_due, WAKE_SLEEP_TIMER, sleep_due, tx);
    }

    pub fn poll_engine(&mut self) -> bool {
        let mut changed = false;

        // Trigger redraw the moment auto-hide chrome or cursor visibility flips
        let chrome_now = self.should_show_chrome();
        if chrome_now != self.last_chrome_visible {
            self.last_chrome_visible = chrome_now;
            changed = true;
        }
        let cursor_hidden_now = self.should_hide_cursor() && self.window_focused;
        if cursor_hidden_now != self.last_cursor_hidden {
            changed = true;
        }

        // Clear expired OSD (1.6s) and resume prompt (8.5s) when live timers are active
        if self.live_timers {
            if let Some(osd) = &self.osd {
                if osd.shown_at.elapsed() >= OSD_TIMEOUT {
                    self.osd = None;
                    changed = true;
                }
            }
            if let Some(rp) = &self.resume_prompt {
                if rp.shown_at.elapsed() >= RESUME_PROMPT_TIMEOUT {
                    self.resume_prompt = None;
                    changed = true;
                }
            }
            if let Some(end) = self.sleep_timer_end {
                if Instant::now() >= end {
                    self.sleep_timer_end = None;
                    self.sleep_timer_mins = None;
                    self.engine.send(EngineCommand::Pause);
                    self.show_osd("Sleep Timer — Paused", None);
                    changed = true;
                }
            }
        }

        for ev in self.engine.drain_events() {
            changed = true;
            match ev {
                EngineEvent::Ready {
                    vlc_version,
                    runtime_dir,
                    ..
                } => {
                    if self.demo_reel.is_some() {
                        self.vlc_version = "4.0.0-dev".into();
                        self.vlc_runtime_dir = "Ansuz.app/Contents/Resources/vlc".into();
                    } else {
                        self.vlc_version = vlc_version;
                        self.vlc_runtime_dir = runtime_dir;
                    }
                }
                EngineEvent::StatusChanged(status) => {
                    self.status = status;
                    if matches!(status, PlaybackStatus::Playing) {
                        self.apply_pending_restore_on_playing();
                    }
                }
                EngineEvent::TimeChanged { time_ms, position } => {
                    self.time_ms = time_ms;
                    self.position = position;
                    if self.last_resume_save.elapsed() >= Duration::from_secs(4) {
                        self.record_resume_progress();
                        self.last_resume_save = Instant::now();
                    }
                }
                EngineEvent::DurationChanged(dur) => {
                    self.duration_ms = dur;
                }
                EngineEvent::RateChanged(r) => {
                    self.rate = r;
                }
                EngineEvent::VolumeChanged { volume, muted } => {
                    if volume >= 0 {
                        self.volume = volume;
                    }
                    self.muted = muted;
                }
                EngineEvent::TracksUpdated {
                    video,
                    audio,
                    subtitles,
                    meta,
                } => {
                    if let Some(vt) = video
                        .iter()
                        .find(|t| t.selected && t.width > 0 && t.height > 0)
                        .or_else(|| video.iter().find(|t| t.width > 0 && t.height > 0))
                    {
                        if self.video_width != vt.width || self.video_height != vt.height {
                            self.video_width = vt.width;
                            self.video_height = vt.height;
                            if let Some(h) = &self.pip_window {
                                h.set_aspect_ratio(Some(self.video_aspect_ratio()));
                            }
                        }
                    }
                    self.video_tracks = video;
                    self.audio_tracks = audio;
                    self.subtitle_tracks = subtitles;
                    if !meta.title.is_empty() && self.current_title.is_empty() {
                        self.current_title = meta.title.clone();
                    }
                    self.media_meta = meta;
                    self.apply_pending_restore_on_tracks();
                }
                EngineEvent::AudioDevicesUpdated { devices, active_id } => {
                    self.audio_devices = devices;
                    self.active_audio_device = active_id;
                    self.apply_pending_restore_on_audio_devices();
                }
                EngineEvent::VideoDimensionsChanged { width, height } => {
                    self.video_width = width;
                    self.video_height = height;
                    if let Some(h) = &self.pip_window {
                        h.set_aspect_ratio(Some(self.video_aspect_ratio()));
                    }
                }
                EngineEvent::MediaEnded => {
                    self.record_resume_progress();
                    if !self.advance_queue_on_eos() {
                        self.status = PlaybackStatus::Stopped;
                    }
                }
                EngineEvent::Error(err) => {
                    self.last_error = Some(err.clone());
                    self.show_osd(err, None);
                }
            }
        }
        changed
    }

    pub fn record_resume_progress(&mut self) {
        if !self.settings.save_resume_positions && !self.settings.save_recent_history {
            return;
        }
        let Some(path) = self.current_path.clone() else { return };

        // Do not overwrite an existing saved resume timestamp with ~0:00 while the
        // Resume banner is still awaiting the user's choice.
        let preserve_existing_pos = self.resume_prompt.is_some() && self.time_ms < 8_000;
        let existing = self.store.resume_map.get(&path).cloned();
        let (pos_ms, dur_ms) = if preserve_existing_pos {
            if let Some(ex) = existing {
                (ex.position_ms, ex.duration_ms.max(self.duration_ms))
            } else {
                (self.time_ms, self.duration_ms)
            }
        } else {
            (self.time_ms, self.duration_ms)
        };

        let entry = ResumeEntry {
            path: path.clone(),
            title: self.current_title.clone(),
            folder_name: self.current_folder.clone(),
            position_ms: pos_ms,
            duration_ms: dur_ms,
            is_audio: self.current_is_audio,
            last_played_epoch: now_epoch_secs(),
        };
        if self.settings.save_resume_positions {
            self.store.resume_map.insert(path.clone(), entry.clone());
        }
        if self.settings.save_recent_history {
            self.store.recent.retain(|r| r.path != path);
            self.store.recent.insert(0, entry);
            self.store.recent.truncate(40);
        }
        self.persist_library();
    }

    pub fn flush_on_quit(&mut self) {
        self.close_pip_window_only();
        crate::macos_icon::set_cursor_hidden_until_mouse_moves(false, self.headless);
        self.record_resume_progress();
        self.persist_settings();
        self.persist_library();
        self.engine.send(EngineCommand::Shutdown);
    }

    pub fn lookup_media_prefs(&self, path: &str) -> Option<MediaPrefs> {
        let key = canonical_media_key(path);
        self.store
            .media_prefs
            .get(&key)
            .or_else(|| self.store.media_prefs.get(path))
            .cloned()
    }

    fn update_current_media_prefs(&mut self, f: impl FnOnce(&mut MediaPrefs)) {
        let Some(path) = self.current_path.clone() else {
            return;
        };
        let key = canonical_media_key(&path);
        // Migrate raw key if canonical key differs
        if key != path {
            if let Some(old) = self.store.media_prefs.remove(&path) {
                self.store.media_prefs.entry(key.clone()).or_insert(old);
            }
        }
        let entry = self.store.media_prefs.entry(key).or_default();
        f(entry);
        self.persist_library();
    }

    fn arm_pending_restore(&mut self, path: &str, prefs: Option<&MediaPrefs>) {
        let mut pending = PendingMediaRestore {
            path: path.to_string(),
            opened_at: Instant::now(),
            video_pref_set: false,
            video_disabled: false,
            video_track_id: None,
            video_track_name: None,
            video_track_index: None,
            video_applied: true,
            audio_pref_set: false,
            audio_disabled: false,
            audio_track_id: None,
            audio_track_name: None,
            audio_track_index: None,
            audio_applied: true,
            audio_device_id: None,
            audio_device_applied: true,
            subtitle_pref_set: false,
            subtitle_disabled: false,
            subtitle_track_id: None,
            subtitle_track_name: None,
            subtitle_track_index: None,
            subtitle_applied: false,
            external_subtitles_pending: Vec::new(),
            post_play_params_applied: false,
        };
        if let Some(p) = prefs {
            if p.video_pref_set
                || p.video_track_id.is_some()
                || p.video_track_name.is_some()
                || p.video_track_index.is_some()
            {
                pending.video_pref_set = true;
                pending.video_disabled = p.video_disabled;
                pending.video_track_id = p.video_track_id.clone();
                pending.video_track_name = p.video_track_name.clone();
                pending.video_track_index = p.video_track_index;
                pending.video_applied = false;
            }
            if p.audio_pref_set
                || p.audio_track_id.is_some()
                || p.audio_track_name.is_some()
                || p.audio_track_index.is_some()
            {
                pending.audio_pref_set = true;
                pending.audio_disabled = p.audio_disabled;
                pending.audio_track_id = p.audio_track_id.clone();
                pending.audio_track_name = p.audio_track_name.clone();
                pending.audio_track_index = p.audio_track_index;
                pending.audio_applied = false;
            }
            if let Some(dev_id) = &p.audio_device_id {
                pending.audio_device_id = Some(dev_id.clone());
                pending.audio_device_applied = false;
            }
            if p.subtitle_pref_set {
                pending.subtitle_pref_set = true;
                pending.subtitle_disabled = p.subtitle_disabled;
                pending.subtitle_track_id = p.subtitle_track_id.clone();
                pending.subtitle_track_name = p.subtitle_track_name.clone();
                pending.subtitle_track_index = p.subtitle_track_index;
                pending.subtitle_applied = false;
            }
            pending.external_subtitles_pending = p
                .external_subtitles
                .iter()
                .map(PathBuf::from)
                .filter(|fp| self.headless || fp.exists())
                .collect();
        }
        self.pending_restore = Some(pending);
    }

    fn apply_media_params_to_engine(&self) {
        self.engine.send(EngineCommand::SetSubScale(self.sub_scale));
        self.engine
            .send(EngineCommand::SetSubDelayMs(self.sub_delay_ms));
        self.engine
            .send(EngineCommand::SetAudioDelayMs(self.audio_delay_ms));
        self.engine.send(EngineCommand::SetVolume(self.volume));
        self.engine.send(EngineCommand::SetMute(self.muted));
        self.engine.send(EngineCommand::SetRate(self.rate));
        self.sync_equalizer();
        let ab = match (self.ab_loop_a, self.ab_loop_b) {
            (Some(a), Some(b)) if b > a => Some((a, b)),
            _ => None,
        };
        self.engine.send(EngineCommand::SetAbLoop(ab));
        let ar = if self.aspect_ratio == "Default" {
            None
        } else {
            Some(self.aspect_ratio.clone())
        };
        self.engine.send(EngineCommand::SetAspectRatio(ar));
        let (cn, cd) = match self.crop_ratio.as_str() {
            "16:9" => (16, 9),
            "21:9" => (21, 9),
            "4:3" => (4, 3),
            "1:1" => (1, 1),
            _ => (0, 0),
        };
        self.engine.send(EngineCommand::SetCropRatio(cn, cd));
        let vid_scale = if self.video_fit == VideoFitMode::Original {
            1.0
        } else {
            0.0
        };
        self.engine.send(EngineCommand::SetVideoScale(vid_scale));
        self.sync_video_adjust();
    }

    fn apply_pending_restore_on_audio_devices(&mut self) {
        let Some(pending) = &mut self.pending_restore else {
            return;
        };
        if pending.audio_device_applied {
            return;
        }
        let Some(target_dev) = pending.audio_device_id.clone() else {
            pending.audio_device_applied = true;
            return;
        };
        if self.audio_devices.iter().any(|d| d.id == target_dev) {
            pending.audio_device_applied = true;
            if self.active_audio_device.as_deref() != Some(target_dev.as_str()) {
                self.active_audio_device = Some(target_dev.clone());
                self.engine.send(EngineCommand::SetAudioDevice(target_dev));
            }
        }
    }

    fn apply_pending_restore_on_playing(&mut self) {
        let Some(pending) = &mut self.pending_restore else {
            return;
        };
        let ext_subs: Vec<PathBuf> = pending.external_subtitles_pending.drain(..).collect();
        let need_params = !pending.post_play_params_applied;
        pending.post_play_params_applied = true;

        for sub in ext_subs {
            self.engine.send(EngineCommand::AddSubtitleFile(sub));
        }
        if need_params {
            self.apply_media_params_to_engine();
        }
        self.apply_pending_restore_on_audio_devices();
    }

    fn apply_pending_restore_on_tracks(&mut self) {
        let Some(mut pending) = self.pending_restore.take() else {
            return;
        };
        if self.current_path.as_deref() != Some(pending.path.as_str()) {
            return;
        }
        let allow_index_fallback = pending.opened_at.elapsed() >= Duration::from_millis(600);

        // 0. Restore saved Video track (or explicit Off)
        if pending.video_pref_set {
            if pending.video_disabled {
                if self.video_tracks.iter().any(|t| t.selected) {
                    for vt in &mut self.video_tracks {
                        vt.selected = false;
                    }
                    self.engine.send(EngineCommand::SelectTrack {
                        kind: TrackKind::Video,
                        track_id: None,
                    });
                }
            } else if !pending.video_applied && !self.video_tracks.is_empty() {
                let matched = pending
                    .video_track_id
                    .as_deref()
                    .and_then(|id| self.video_tracks.iter().find(|t| t.id == id))
                    .or_else(|| {
                        pending
                            .video_track_name
                            .as_deref()
                            .and_then(|name| self.video_tracks.iter().find(|t| t.name == name))
                    })
                    .or_else(|| {
                        if pending.video_track_id.is_none() || allow_index_fallback {
                            pending
                                .video_track_index
                                .and_then(|idx| self.video_tracks.get(idx))
                        } else {
                            None
                        }
                    })
                    .map(|t| (t.id.clone(), t.selected));
                if let Some((matched_id, already_selected)) = matched {
                    pending.video_applied = true;
                    if !already_selected {
                        for vt in &mut self.video_tracks {
                            vt.selected = vt.id == matched_id;
                        }
                        self.engine.send(EngineCommand::SelectTrack {
                            kind: TrackKind::Video,
                            track_id: Some(matched_id),
                        });
                    }
                }
            }
        }

        // 1. Restore saved Audio track (or explicit Off)
        if pending.audio_pref_set {
            if pending.audio_disabled {
                if self.audio_tracks.iter().any(|t| t.selected) {
                    for at in &mut self.audio_tracks {
                        at.selected = false;
                    }
                    self.engine.send(EngineCommand::SelectTrack {
                        kind: TrackKind::Audio,
                        track_id: None,
                    });
                }
            } else if !pending.audio_applied && !self.audio_tracks.is_empty() {
                let matched = pending
                    .audio_track_id
                    .as_deref()
                    .and_then(|id| self.audio_tracks.iter().find(|t| t.id == id))
                    .or_else(|| {
                        pending
                            .audio_track_name
                            .as_deref()
                            .and_then(|name| self.audio_tracks.iter().find(|t| t.name == name))
                    })
                    .or_else(|| {
                        if pending.audio_track_id.is_none() || allow_index_fallback {
                            pending
                                .audio_track_index
                                .and_then(|idx| self.audio_tracks.get(idx))
                        } else {
                            None
                        }
                    })
                    .map(|t| (t.id.clone(), t.selected));

                if let Some((matched_id, already_selected)) = matched {
                    pending.audio_applied = true;
                    if !already_selected {
                        for at in &mut self.audio_tracks {
                            at.selected = at.id == matched_id;
                        }
                        self.engine.send(EngineCommand::SelectTrack {
                            kind: TrackKind::Audio,
                            track_id: Some(matched_id),
                        });
                    }
                }
            }
        }

        // 2. Restore saved Subtitle track (or explicit Off), or default preferred language
        if pending.subtitle_pref_set {
            if pending.subtitle_disabled {
                if self.subtitle_tracks.iter().any(|t| t.selected) {
                    for st in &mut self.subtitle_tracks {
                        st.selected = false;
                    }
                    self.engine.send(EngineCommand::SelectTrack {
                        kind: TrackKind::Subtitle,
                        track_id: None,
                    });
                }
            } else if !pending.subtitle_applied && !self.subtitle_tracks.is_empty() {
                let matched = pending
                    .subtitle_track_id
                    .as_deref()
                    .and_then(|id| self.subtitle_tracks.iter().find(|t| t.id == id))
                    .or_else(|| {
                        pending
                            .subtitle_track_name
                            .as_deref()
                            .and_then(|name| self.subtitle_tracks.iter().find(|t| t.name == name))
                    })
                    .or_else(|| {
                        if pending.external_subtitles_pending.is_empty()
                            && (pending.subtitle_track_id.is_none() || allow_index_fallback)
                        {
                            pending
                                .subtitle_track_index
                                .and_then(|idx| self.subtitle_tracks.get(idx))
                        } else {
                            None
                        }
                    })
                    .map(|t| (t.id.clone(), t.selected));

                if let Some((matched_id, already_selected)) = matched {
                    pending.subtitle_applied = true;
                    if !already_selected {
                        for st in &mut self.subtitle_tracks {
                            st.selected = st.id == matched_id;
                        }
                        self.engine.send(EngineCommand::SelectTrack {
                            kind: TrackKind::Subtitle,
                            track_id: Some(matched_id),
                        });
                    }
                }
            }
        } else if !pending.subtitle_applied && !self.subtitle_tracks.is_empty() {
            let pref_lang = self.settings.default_subtitle_lang.as_str();
            if pref_lang.eq_ignore_ascii_case("Off") {
                if self.subtitle_tracks.iter().any(|t| t.selected) {
                    for st in &mut self.subtitle_tracks {
                        st.selected = false;
                    }
                    self.engine.send(EngineCommand::SelectTrack {
                        kind: TrackKind::Subtitle,
                        track_id: None,
                    });
                }
                pending.subtitle_applied = true;
            } else {
                let needles: &[&str] = match pref_lang {
                    "English" => &["en", "eng", "english"],
                    "Japanese" => &["ja", "jpn", "japanese"],
                    "Spanish" => &["es", "spa", "spanish"],
                    _ => &[],
                };
                if !needles.is_empty() {
                    if let Some((matched_id, already_selected)) = self
                        .subtitle_tracks
                        .iter()
                        .find(|t| {
                            let lang = t
                                .language
                                .as_deref()
                                .unwrap_or("")
                                .to_ascii_lowercase();
                            let name = t.name.to_ascii_lowercase();
                            needles.iter().any(|n| lang == *n || name.contains(n))
                        })
                        .map(|t| (t.id.clone(), t.selected))
                    {
                        pending.subtitle_applied = true;
                        if !already_selected {
                            for st in &mut self.subtitle_tracks {
                                st.selected = st.id == matched_id;
                            }
                            self.engine.send(EngineCommand::SelectTrack {
                                kind: TrackKind::Subtitle,
                                track_id: Some(matched_id),
                            });
                        }
                    }
                }
            }
        }

        self.pending_restore = Some(pending);
    }

    pub fn add_subtitle_file(&mut self, path: PathBuf) {
        let path_str = path.to_string_lossy().into_owned();
        let file_name = path
            .file_name()
            .map(|s| s.to_string_lossy().into_owned());
        if let Some(pending) = &mut self.pending_restore {
            pending.subtitle_disabled = false;
            pending.subtitle_applied = true;
        }
        self.engine.send(EngineCommand::AddSubtitleFile(path));
        self.update_current_media_prefs(|p| {
            if !p.external_subtitles.contains(&path_str) {
                p.external_subtitles.push(path_str);
            }
            p.subtitle_pref_set = true;
            p.subtitle_disabled = false;
            p.subtitle_track_id = None;
            p.subtitle_track_name = file_name;
            p.subtitle_track_index = None;
        });
    }

    pub fn reset_current_media_prefs(&mut self) {
        if let Some(path) = self.current_path.clone() {
            let key = canonical_media_key(&path);
            self.store.media_prefs.remove(&key);
            self.store.media_prefs.remove(&path);
            self.persist_library();
        }
        self.pending_restore = None;
        // Restore global subtitle defaults and neutral per-video overrides
        self.sub_scale = self.global_subtitle_defaults.scale;
        self.settings.subtitle_scale = self.global_subtitle_defaults.scale;
        self.settings.subtitle_font_size = format_subtitle_size_label(self.sub_scale);
        self.settings.subtitle_color = self.global_subtitle_defaults.color.clone();
        self.settings.subtitle_outline = self.global_subtitle_defaults.outline;
        self.settings.subtitle_outline_thickness =
            self.global_subtitle_defaults.outline_thickness.clone();
        self.settings.subtitle_bg_opacity = self.global_subtitle_defaults.bg_opacity;
        self.settings.subtitle_bold = self.global_subtitle_defaults.bold;
        self.sub_delay_ms = 0;
        self.audio_delay_ms = 0;
        self.volume = self.settings.default_volume;
        self.muted = false;
        self.eq_enabled = false;
        self.eq_preset = "Flat".into();
        self.eq_preamp = 0.0;
        self.eq_bands = [0.0; 10];
        self.ab_loop_a = None;
        self.ab_loop_b = None;
        self.rate = self.settings.default_playback_speed;
        self.video_flip = VideoFlip::None;
        self.video_rotate_deg = 0;
        self.video_fit = VideoFitMode::from_str(&self.settings.default_fit_mode);
        self.aspect_ratio = "Default".into();
        self.crop_ratio = "Default".into();
        self.video_adjust = VideoAdjust::neutral();
        self.sync_subtitle_style();
        self.apply_media_params_to_engine();
        self.show_osd("Reset Saved Settings for Current Video", None);
    }

    pub fn open_paths(&mut self, paths: &[PathBuf]) {
        if paths.is_empty() {
            return;
        }
        // If all dropped/picked files are subtitles while playing, attach them immediately!
        if paths.iter().all(|p| is_subtitle_file(p)) && self.current_path.is_some() {
            for p in paths {
                self.add_subtitle_file(p.clone());
            }
            self.show_osd(format!("Loaded {} subtitle file(s)", paths.len()), None);
            return;
        }

        let mut media_files: Vec<PathBuf> = Vec::new();
        let mut sub_files: Vec<PathBuf> = Vec::new();
        for p in paths {
            if is_subtitle_file(p) {
                sub_files.push(p.clone());
            } else if p.is_dir() {
                self.add_library_folder(p.clone());
                let scanned = scan_folders(std::slice::from_ref(p));
                for item in scanned {
                    if let Some(fp) = item.file_path {
                        media_files.push(fp);
                    }
                }
            } else {
                media_files.push(p.clone());
            }
        }

        if media_files.is_empty() {
            return;
        }

        // Single-file open with auto-queue sibling episodes enabled
        let (play_list, start_idx) =
            if media_files.len() == 1 && self.settings.auto_queue_folder_episodes {
                let first = &media_files[0];
                let siblings = sibling_media_files(first);
                let idx = siblings.iter().position(|p| p == first).unwrap_or(0);
                (siblings, idx)
            } else {
                (media_files, 0)
            };

        self.queue.clear();
        for p in play_list {
            self.push_queue_file(&p);
        }
        self.play_queue_index(start_idx);

        for sub in sub_files {
            self.add_subtitle_file(sub);
        }
    }

    pub fn push_queue_file(&mut self, path: &PathBuf) {
        let item = item_from_path(path);
        let id = self.next_queue_id;
        self.next_queue_id += 1;
        self.queue.push(QueueItem {
            id,
            path: item.path,
            source: MediaSource::File(path.clone()),
            title: item.title,
            folder_name: item.folder_name,
            duration_label: item.duration_label,
            is_audio: is_audio_file(path),
        });
    }

    pub fn enqueue_library_item(&mut self, item: &LibraryItem) {
        let id = self.next_queue_id;
        self.next_queue_id += 1;
        let source = match &item.file_path {
            Some(p) => MediaSource::File(p.clone()),
            None => MediaSource::Url(item.path.clone()),
        };
        self.queue.push(QueueItem {
            id,
            path: item.path.clone(),
            source,
            title: item.title.clone(),
            folder_name: item.folder_name.clone(),
            duration_label: item.duration_label.clone(),
            is_audio: item.kind == MediaKind::Audio,
        });
        self.show_osd(format!("Added to Queue: {}", item.title), None);
    }

    pub fn play_library_item(&mut self, item: &LibraryItem) {
        if let Some(fp) = &item.file_path {
            if fp.exists() {
                self.open_paths(std::slice::from_ref(fp));
                return;
            }
        }
        self.queue.clear();
        self.enqueue_library_item(item);
        self.play_queue_index(0);
    }

    pub fn open_stream(&mut self, name: String, url: String, save: bool) {
        let clean_url = url.trim().to_string();
        if clean_url.is_empty() {
            return;
        }
        let clean_name = if name.trim().is_empty() {
            clean_url.clone()
        } else {
            name.trim().to_string()
        };
        if save && !self.store.network_streams.iter().any(|s| s.url == clean_url) {
            let id = format!("stream-{}", now_epoch_secs());
            self.store.network_streams.insert(
                0,
                SavedStream {
                    id,
                    name: clean_name.clone(),
                    url: clean_url.clone(),
                    group: "Saved Streams".into(),
                },
            );
            self.persist_library();
        }
        let id = self.next_queue_id;
        self.next_queue_id += 1;
        self.queue.clear();
        self.queue.push(QueueItem {
            id,
            path: clean_url.clone(),
            source: MediaSource::Url(clean_url),
            title: clean_name,
            folder_name: "Network".into(),
            duration_label: "LIVE".into(),
            is_audio: false,
        });
        self.play_queue_index(0);
    }

    pub fn play_queue_index(&mut self, idx: usize) {
        let Some(item) = self.queue.get(idx).cloned() else { return };
        self.queue_index = Some(idx);
        self.view_mode = ViewMode::Player;
        self.current_path = Some(item.path.clone());
        self.current_title = item.title.clone();
        self.current_folder = item.folder_name.clone();
        self.current_is_audio = item.is_audio;
        self.time_ms = 0;
        self.duration_ms = 0;
        self.position = 0.0;
        self.video_tracks.clear();
        self.audio_tracks.clear();
        self.subtitle_tracks.clear();
        self.ab_loop_a = None;
        self.ab_loop_b = None;
        self.last_error = None;
        self.last_pointer_move = Instant::now();

        // Restore saved per-video preferences (tracks, subtitle appearance, sync, framing)
        let saved_prefs = self.lookup_media_prefs(&item.path);
        let eff_scale = saved_prefs
            .as_ref()
            .and_then(|p| p.sub_scale)
            .unwrap_or(self.global_subtitle_defaults.scale)
            .clamp(0.4, 3.0);
        self.sub_scale = eff_scale;
        self.settings.subtitle_scale = eff_scale;
        self.settings.subtitle_font_size = format_subtitle_size_label(eff_scale);
        self.settings.subtitle_color = saved_prefs
            .as_ref()
            .and_then(|p| p.sub_color.clone())
            .unwrap_or_else(|| self.global_subtitle_defaults.color.clone());
        let eff_outline = saved_prefs
            .as_ref()
            .and_then(|p| p.sub_outline_thickness.clone())
            .unwrap_or_else(|| self.global_subtitle_defaults.outline_thickness.clone());
        self.settings.subtitle_outline = eff_outline != "None";
        self.settings.subtitle_outline_thickness = eff_outline;
        self.settings.subtitle_bg_opacity = saved_prefs
            .as_ref()
            .and_then(|p| p.sub_bg_opacity)
            .unwrap_or(self.global_subtitle_defaults.bg_opacity)
            .clamp(0, 100);
        self.settings.subtitle_bold = saved_prefs
            .as_ref()
            .and_then(|p| p.sub_bold)
            .unwrap_or(self.global_subtitle_defaults.bold);

        self.sub_delay_ms = saved_prefs.as_ref().map(|p| p.sub_delay_ms).unwrap_or(0);
        self.audio_delay_ms = saved_prefs.as_ref().map(|p| p.audio_delay_ms).unwrap_or(0);
        let max_vol = if self.settings.allow_volume_boost_200 {
            200
        } else {
            100
        };
        self.volume = saved_prefs
            .as_ref()
            .and_then(|p| p.volume)
            .unwrap_or(self.settings.default_volume)
            .clamp(0, max_vol);
        self.muted = saved_prefs
            .as_ref()
            .and_then(|p| p.muted)
            .unwrap_or(false);
        if let Some(eq) = saved_prefs.as_ref().and_then(|p| p.equalizer.as_ref()) {
            self.eq_enabled = eq.enabled;
            self.eq_preset = eq.preset.clone();
            self.eq_preamp = eq.preamp.clamp(-20.0, 20.0);
            self.eq_bands = eq.bands;
        } else {
            self.eq_enabled = false;
            self.eq_preset = "Flat".into();
            self.eq_preamp = 0.0;
            self.eq_bands = [0.0; 10];
        }
        self.ab_loop_a = saved_prefs.as_ref().and_then(|p| p.ab_loop_a);
        self.ab_loop_b = saved_prefs.as_ref().and_then(|p| p.ab_loop_b);
        self.rate = saved_prefs
            .as_ref()
            .and_then(|p| p.rate)
            .unwrap_or(self.settings.default_playback_speed)
            .clamp(0.25, 4.0);
        self.aspect_ratio = saved_prefs
            .as_ref()
            .and_then(|p| p.aspect_ratio.clone())
            .unwrap_or_else(|| "Default".into());
        self.crop_ratio = saved_prefs
            .as_ref()
            .and_then(|p| p.crop_ratio.clone())
            .unwrap_or_else(|| "Default".into());
        self.video_fit = saved_prefs
            .as_ref()
            .and_then(|p| p.video_fit.as_deref())
            .map(VideoFitMode::from_str)
            .unwrap_or_else(|| VideoFitMode::from_str(&self.settings.default_fit_mode));
        self.video_flip = saved_prefs
            .as_ref()
            .and_then(|p| p.video_flip.as_deref())
            .map(VideoFlip::from_str)
            .unwrap_or(VideoFlip::None);
        self.video_rotate_deg = saved_prefs
            .as_ref()
            .and_then(|p| p.video_rotate_deg)
            .unwrap_or(0);
        self.video_adjust = saved_prefs
            .as_ref()
            .and_then(|p| p.video_adjust.clone())
            .unwrap_or_else(VideoAdjust::neutral);

        // Check saved resume position (>10s and <92%)
        self.resume_prompt = None;
        if self.settings.resume_prompt_enabled {
            if let Some(entry) = self.store.resume_map.get(&item.path) {
                if entry.position_ms > 10_000 && !entry.is_watched() {
                    self.resume_prompt = Some(ResumePrompt {
                        path: item.path.clone(),
                        position_ms: entry.position_ms,
                        shown_at: Instant::now(),
                    });
                }
            }
        }

        // Push subtitle appearance into libVLC BEFORE opening media so freetype starts styled!
        self.sync_subtitle_style();
        self.arm_pending_restore(&item.path, saved_prefs.as_ref());

        self.engine.send(EngineCommand::Open {
            source: item.source,
            start_time_ms: None,
        });
        self.apply_media_params_to_engine();
        self.record_resume_progress();
    }

    pub fn play_next(&mut self) {
        if self.queue.is_empty() {
            return;
        }
        let cur = self.queue_index.unwrap_or(0);
        let next = if self.shuffle && self.queue.len() > 1 {
            (cur + 1 + (now_epoch_secs() as usize % (self.queue.len() - 1))) % self.queue.len()
        } else if cur + 1 < self.queue.len() {
            cur + 1
        } else if self.repeat == RepeatMode::All {
            0
        } else {
            return;
        };
        self.play_queue_index(next);
    }

    pub fn play_prev(&mut self) {
        if self.queue.is_empty() {
            return;
        }
        if self.time_ms > 4_000 {
            self.seek_ms(0);
            return;
        }
        let cur = self.queue_index.unwrap_or(0);
        let prev = if cur > 0 {
            cur - 1
        } else if self.repeat == RepeatMode::All {
            self.queue.len() - 1
        } else {
            0
        };
        self.play_queue_index(prev);
    }

    fn advance_queue_on_eos(&mut self) -> bool {
        if self.queue.is_empty() {
            return false;
        }
        let cur = self.queue_index.unwrap_or(0);
        match self.repeat {
            RepeatMode::One => {
                self.play_queue_index(cur);
                true
            }
            RepeatMode::All => {
                self.play_next();
                true
            }
            RepeatMode::Off => {
                if cur + 1 < self.queue.len() {
                    self.play_queue_index(cur + 1);
                    true
                } else {
                    false
                }
            }
        }
    }

    pub fn remove_queue_item(&mut self, index: usize) {
        if index >= self.queue.len() {
            return;
        }
        self.queue.remove(index);
        if let Some(cur) = self.queue_index {
            if self.queue.is_empty() {
                self.queue_index = None;
            } else if index < cur {
                self.queue_index = Some(cur - 1);
            } else if index == cur {
                self.queue_index = Some(cur.min(self.queue.len() - 1));
            }
        }
    }

    pub fn move_queue_item(&mut self, from: usize, to: usize) {
        if from >= self.queue.len() || to >= self.queue.len() || from == to {
            return;
        }
        let item = self.queue.remove(from);
        self.queue.insert(to, item);
        if let Some(cur) = self.queue_index {
            if cur == from {
                self.queue_index = Some(to);
            } else if from < cur && cur <= to {
                self.queue_index = Some(cur - 1);
            } else if to <= cur && cur < from {
                self.queue_index = Some(cur + 1);
            }
        }
    }

    pub fn toggle_play_pause(&mut self) {
        match self.status {
            PlaybackStatus::Playing => {
                self.status = PlaybackStatus::Paused;
                self.engine.send(EngineCommand::Pause);
                self.show_osd("Paused", Some("Space"));
            }
            PlaybackStatus::Paused => {
                self.status = PlaybackStatus::Playing;
                self.engine.send(EngineCommand::Play);
                self.show_osd("Playing", Some("Space"));
            }
            PlaybackStatus::Stopped => {
                if !self.queue.is_empty() {
                    self.play_queue_index(self.queue_index.unwrap_or(0));
                }
            }
            _ => {
                self.engine.send(EngineCommand::TogglePause);
            }
        }
    }

    pub fn stop_playback(&mut self) {
        self.record_resume_progress();
        self.status = PlaybackStatus::Stopped;
        self.time_ms = 0;
        self.position = 0.0;
        self.engine.send(EngineCommand::Stop);
        self.show_osd("Stopped", None);
    }

    pub fn seek_pos(&mut self, pos: f64) {
        let p = pos.clamp(0.0, 1.0);
        self.position = p;
        if self.duration_ms > 0 {
            self.time_ms = (p * self.duration_ms as f64) as i64;
        }
        self.engine.send(EngineCommand::SeekPos(p));
    }

    pub fn seek_ms(&mut self, ms: i64) {
        let clamped = if self.duration_ms > 0 {
            ms.clamp(0, self.duration_ms)
        } else {
            ms.max(0)
        };
        self.time_ms = clamped;
        if self.duration_ms > 0 {
            self.position = clamped as f64 / self.duration_ms as f64;
        }
        self.engine.send(EngineCommand::SeekMs(clamped));
    }

    pub fn jump_ms(&mut self, delta_ms: i64, shortcut: Option<&str>) {
        let target = self.time_ms + delta_ms;
        self.seek_ms(target);
        let secs = delta_ms / 1000;
        let sign = if secs >= 0 { "+" } else { "" };
        self.show_osd(format!("Seek {sign}{secs}s"), shortcut);
    }

    pub fn set_volume(&mut self, vol: i32, shortcut: Option<&str>) {
        let max_vol = if self.settings.allow_volume_boost_200 {
            200
        } else {
            100
        };
        self.volume = vol.clamp(0, max_vol);
        if self.volume > 0 && self.muted {
            self.muted = false;
            self.engine.send(EngineCommand::SetMute(false));
        }
        self.engine.send(EngineCommand::SetVolume(self.volume));
        let v = self.volume;
        let m = self.muted;
        self.update_current_media_prefs(|p| {
            p.volume = Some(v);
            p.muted = Some(m);
        });
        self.show_osd(format!("Volume {}%", self.volume), shortcut);
    }

    pub fn toggle_mute(&mut self, shortcut: Option<&str>) {
        self.muted = !self.muted;
        self.engine.send(EngineCommand::SetMute(self.muted));
        let m = self.muted;
        self.update_current_media_prefs(|p| p.muted = Some(m));
        self.show_osd(
            if self.muted { "Muted" } else { "Unmuted" },
            shortcut,
        );
    }

    pub fn set_repeat_mode(&mut self, mode: RepeatMode) {
        self.repeat = mode;
        self.settings.repeat_mode = mode.as_str().into();
        self.persist_settings();
        self.show_osd(mode.label(), None);
    }

    pub fn cycle_repeat_mode(&mut self) {
        let next = self.repeat.next();
        self.set_repeat_mode(next);
    }

    pub fn set_shuffle(&mut self, on: bool) {
        self.shuffle = on;
        self.settings.shuffle = on;
        self.persist_settings();
        self.show_osd(if on { "Shuffle: On" } else { "Shuffle: Off" }, None);
    }

    pub fn toggle_shuffle(&mut self) {
        self.set_shuffle(!self.shuffle);
    }

    pub fn set_ab_loop_a(&mut self) {
        self.ab_loop_a = Some(self.time_ms);
        if let (Some(a), Some(b)) = (self.ab_loop_a, self.ab_loop_b) {
            if b > a {
                self.engine.send(EngineCommand::SetAbLoop(Some((a, b))));
            } else {
                self.ab_loop_b = None;
                self.engine.send(EngineCommand::SetAbLoop(None));
            }
        }
        let a = self.ab_loop_a;
        let b = self.ab_loop_b;
        self.update_current_media_prefs(|p| {
            p.ab_loop_a = a;
            p.ab_loop_b = b;
        });
        self.show_osd("A–B Loop: Point A Set", None);
    }

    pub fn set_ab_loop_b(&mut self) {
        let a = self.ab_loop_a.unwrap_or(0);
        let b = self.time_ms.max(a + 500);
        self.ab_loop_a = Some(a);
        self.ab_loop_b = Some(b);
        self.engine.send(EngineCommand::SetAbLoop(Some((a, b))));
        self.update_current_media_prefs(|p| {
            p.ab_loop_a = Some(a);
            p.ab_loop_b = Some(b);
        });
        self.show_osd("A–B Loop Active", None);
    }

    pub fn clear_ab_loop(&mut self) {
        self.ab_loop_a = None;
        self.ab_loop_b = None;
        self.engine.send(EngineCommand::SetAbLoop(None));
        self.update_current_media_prefs(|p| {
            p.ab_loop_a = None;
            p.ab_loop_b = None;
        });
        self.show_osd("A–B Loop Cleared", None);
    }

    pub fn set_rate(&mut self, rate: f32, shortcut: Option<&str>) {
        self.rate = (rate * 20.0).round() / 20.0;
        self.rate = self.rate.clamp(0.25, 4.0);
        self.engine.send(EngineCommand::SetRate(self.rate));
        let r = self.rate;
        self.update_current_media_prefs(|p| p.rate = Some(r));
        self.show_osd(format!("Speed {:.2}×", self.rate), shortcut);
    }

    pub fn set_sub_delay_ms(&mut self, ms: i64, shortcut: Option<&str>) {
        self.sub_delay_ms = ms.clamp(-10_000, 10_000);
        self.engine
            .send(EngineCommand::SetSubDelayMs(self.sub_delay_ms));
        let d = self.sub_delay_ms;
        self.update_current_media_prefs(|p| p.sub_delay_ms = d);
        self.show_osd(format!("Subtitle Delay {} ms", self.sub_delay_ms), shortcut);
    }

    pub fn set_sub_scale(&mut self, scale: f32) {
        self.sub_scale = scale.clamp(0.4, 3.0);
        self.settings.subtitle_scale = self.sub_scale;
        self.settings.subtitle_font_size = format_subtitle_size_label(self.sub_scale);
        self.global_subtitle_defaults.scale = self.sub_scale;
        self.persist_settings();
        let sc = self.sub_scale;
        self.update_current_media_prefs(|p| p.sub_scale = Some(sc));
        self.engine.send(EngineCommand::SetSubScale(self.sub_scale));
        self.show_osd(
            format!("Subtitle Size {}%", (self.sub_scale * 100.0).round() as i32),
            None,
        );
    }

    pub fn sync_subtitle_style(&self) {
        self.engine
            .send(EngineCommand::SetSubtitleStyle(crate::vlc::SubtitleStyle {
                color_rgb: crate::persistence::subtitle_color_rgb(&self.settings.subtitle_color),
                outline_thickness: if self.settings.subtitle_outline {
                    crate::persistence::subtitle_outline_px(&self.settings.subtitle_outline_thickness)
                } else {
                    0
                },
                bg_opacity: self.settings.subtitle_bg_opacity,
                bold: self.settings.subtitle_bold,
            }));
    }

    pub fn set_subtitle_color(&mut self, color: &str) {
        self.settings.subtitle_color = color.to_string();
        self.global_subtitle_defaults.color = color.to_string();
        self.persist_settings();
        let c = color.to_string();
        self.update_current_media_prefs(|p| p.sub_color = Some(c));
        self.sync_subtitle_style();
        self.show_osd(format!("Subtitle Color: {color}"), None);
    }

    pub fn set_subtitle_outline_thickness(&mut self, thickness: &str) {
        self.settings.subtitle_outline_thickness = thickness.to_string();
        self.settings.subtitle_outline = thickness != "None";
        self.global_subtitle_defaults.outline_thickness = thickness.to_string();
        self.global_subtitle_defaults.outline = self.settings.subtitle_outline;
        self.persist_settings();
        let th = thickness.to_string();
        self.update_current_media_prefs(|p| p.sub_outline_thickness = Some(th));
        self.sync_subtitle_style();
        self.show_osd(format!("Subtitle Outline: {thickness}"), None);
    }

    pub fn set_subtitle_bg_opacity(&mut self, opacity_pct: i32) {
        let op = opacity_pct.clamp(0, 100);
        self.settings.subtitle_bg_opacity = op;
        self.global_subtitle_defaults.bg_opacity = op;
        self.persist_settings();
        self.update_current_media_prefs(|p| p.sub_bg_opacity = Some(op));
        self.sync_subtitle_style();
        self.show_osd(format!("Subtitle Background: {}%", self.settings.subtitle_bg_opacity), None);
    }

    pub fn set_subtitle_bold(&mut self, bold: bool) {
        let changed = self.settings.subtitle_bold != bold;
        self.settings.subtitle_bold = bold;
        self.global_subtitle_defaults.bold = bold;
        self.persist_settings();
        self.update_current_media_prefs(|p| p.sub_bold = Some(bold));
        // If changing bold while playing triggers a seamless media reopen in libVLC,
        // re-arm pending_restore so audio/subtitle tracks, delays & scale are preserved!
        if changed {
            if let Some(path) = self.current_path.clone() {
                let prefs = self.lookup_media_prefs(&path);
                self.arm_pending_restore(&path, prefs.as_ref());
            }
        }
        self.sync_subtitle_style();
        self.show_osd(
            if bold { "Subtitle Bold: On" } else { "Subtitle Bold: Off" },
            None,
        );
    }

    pub fn select_audio_track(&mut self, track_id: Option<String>) {
        let mut chosen = "Off".to_string();
        let mut chosen_name: Option<String> = None;
        let mut chosen_idx: Option<usize> = None;
        for (i, at) in self.audio_tracks.iter_mut().enumerate() {
            at.selected = track_id.as_deref() == Some(at.id.as_str());
            if at.selected {
                chosen = at.name.clone();
                chosen_name = Some(at.name.clone());
                chosen_idx = Some(i);
            }
        }
        let disabled = track_id.is_none();
        if let Some(pending) = &mut self.pending_restore {
            pending.audio_pref_set = true;
            pending.audio_disabled = disabled;
            pending.audio_applied = true;
        }
        let saved_id = track_id.clone();
        self.update_current_media_prefs(|p| {
            p.audio_pref_set = true;
            p.audio_disabled = disabled;
            p.audio_track_id = saved_id;
            p.audio_track_name = chosen_name;
            p.audio_track_index = chosen_idx;
        });
        self.engine.send(EngineCommand::SelectTrack {
            kind: TrackKind::Audio,
            track_id,
        });
        self.show_osd(format!("Audio Track: {chosen}"), None);
    }

    pub fn select_subtitle_track(&mut self, track_id: Option<String>) {
        let mut chosen = "Off".to_string();
        let mut chosen_name: Option<String> = None;
        let mut chosen_idx: Option<usize> = None;
        for (i, st) in self.subtitle_tracks.iter_mut().enumerate() {
            st.selected = track_id.as_deref() == Some(st.id.as_str());
            if st.selected {
                chosen = st.name.clone();
                chosen_name = Some(st.name.clone());
                chosen_idx = Some(i);
            }
        }
        let disabled = track_id.is_none();
        if let Some(pending) = &mut self.pending_restore {
            pending.subtitle_pref_set = true;
            pending.subtitle_disabled = disabled;
            pending.subtitle_applied = true;
        }
        let saved_id = track_id.clone();
        self.update_current_media_prefs(|p| {
            p.subtitle_pref_set = true;
            p.subtitle_disabled = disabled;
            p.subtitle_track_id = saved_id;
            p.subtitle_track_name = chosen_name;
            p.subtitle_track_index = chosen_idx;
        });
        self.engine.send(EngineCommand::SelectTrack {
            kind: TrackKind::Subtitle,
            track_id,
        });
        self.show_osd(format!("Subtitle Track: {chosen}"), None);
    }

    pub fn select_video_track(&mut self, track_id: Option<String>) {
        let mut chosen = "Off".to_string();
        let mut chosen_name: Option<String> = None;
        let mut chosen_idx: Option<usize> = None;
        for (i, vt) in self.video_tracks.iter_mut().enumerate() {
            vt.selected = track_id.as_deref() == Some(vt.id.as_str());
            if vt.selected {
                chosen = vt.name.clone();
                chosen_name = Some(vt.name.clone());
                chosen_idx = Some(i);
            }
        }
        let disabled = track_id.is_none();
        if let Some(pending) = &mut self.pending_restore {
            pending.video_pref_set = true;
            pending.video_disabled = disabled;
            pending.video_applied = true;
        }
        let saved_id = track_id.clone();
        self.update_current_media_prefs(|p| {
            p.video_pref_set = true;
            p.video_disabled = disabled;
            p.video_track_id = saved_id;
            p.video_track_name = chosen_name;
            p.video_track_index = chosen_idx;
        });
        self.engine.send(EngineCommand::SelectTrack {
            kind: TrackKind::Video,
            track_id,
        });
        self.show_osd(format!("Video Track: {chosen}"), None);
    }

    pub fn select_audio_device(&mut self, dev_id: String) {
        let label = self
            .audio_devices
            .iter()
            .find(|d| d.id == dev_id)
            .map(|d| d.description.clone())
            .unwrap_or_else(|| dev_id.clone());
        self.active_audio_device = Some(dev_id.clone());
        if let Some(pending) = &mut self.pending_restore {
            pending.audio_device_applied = true;
        }
        let saved_dev = dev_id.clone();
        self.update_current_media_prefs(|p| p.audio_device_id = Some(saved_dev));
        self.engine.send(EngineCommand::SetAudioDevice(dev_id));
        self.show_osd(format!("Audio Device: {label}"), None);
    }

    pub fn set_audio_delay_ms(&mut self, ms: i64, shortcut: Option<&str>) {
        self.audio_delay_ms = ms.clamp(-5_000, 5_000);
        self.engine
            .send(EngineCommand::SetAudioDelayMs(self.audio_delay_ms));
        let d = self.audio_delay_ms;
        self.update_current_media_prefs(|p| p.audio_delay_ms = d);
        self.show_osd(format!("Audio Delay {} ms", self.audio_delay_ms), shortcut);
    }

    pub fn apply_eq_preset(&mut self, name: &str) {
        if let Some(p) = FRIENDLY_EQ_PRESETS.iter().find(|p| p.name == name) {
            self.eq_enabled = name != "Flat";
            self.eq_preset = p.name.into();
            self.eq_preamp = p.preamp;
            self.eq_bands = p.bands;
            self.save_equalizer();
        }
    }

    pub fn sync_equalizer(&self) {
        self.engine.send(EngineCommand::SetEqualizer {
            enabled: self.eq_enabled,
            preamp: self.eq_preamp,
            bands: self.eq_bands,
        });
    }

    pub fn save_equalizer(&mut self) {
        self.sync_equalizer();
        let eq = EqualizerPrefs {
            enabled: self.eq_enabled,
            preset: self.eq_preset.clone(),
            preamp: self.eq_preamp,
            bands: self.eq_bands,
        };
        self.update_current_media_prefs(|p| p.equalizer = Some(eq));
    }

    pub fn sync_video_adjust(&self) {
        self.engine
            .send(EngineCommand::SetVideoAdjust(self.video_adjust.clone()));
    }

    pub fn save_video_adjust(&mut self) {
        self.sync_video_adjust();
        let adj = self.video_adjust.clone();
        self.update_current_media_prefs(|p| p.video_adjust = Some(adj));
    }

    pub fn set_video_fit(&mut self, mode: VideoFitMode) {
        self.video_fit = mode;
        let scale = if mode == VideoFitMode::Original {
            1.0
        } else {
            0.0
        };
        self.engine.send(EngineCommand::SetVideoScale(scale));
        self.update_current_media_prefs(|p| p.video_fit = Some(mode.as_str().into()));
    }

    pub fn set_video_flip(&mut self, mode: VideoFlip) {
        self.video_flip = mode;
        self.update_current_media_prefs(|p| p.video_flip = Some(mode.as_str().into()));
    }

    pub fn set_video_rotate_deg(&mut self, deg: i32) {
        self.video_rotate_deg = deg;
        self.update_current_media_prefs(|p| p.video_rotate_deg = Some(deg));
    }

    pub fn reset_video_transforms(&mut self) {
        self.video_flip = VideoFlip::None;
        self.video_rotate_deg = 0;
        self.video_fit = VideoFitMode::Fit;
        self.aspect_ratio = "Default".into();
        self.crop_ratio = "Default".into();
        self.video_adjust = VideoAdjust::neutral();
        self.engine.send(EngineCommand::SetVideoScale(0.0));
        self.engine.send(EngineCommand::SetAspectRatio(None));
        self.engine.send(EngineCommand::SetCropRatio(0, 0));
        self.sync_video_adjust();
        self.update_current_media_prefs(|p| {
            p.video_flip = None;
            p.video_rotate_deg = None;
            p.video_fit = None;
            p.aspect_ratio = None;
            p.crop_ratio = None;
            p.video_adjust = None;
        });
    }

    pub fn set_aspect_ratio(&mut self, label: &str) {
        self.aspect_ratio = label.to_string();
        let arg = match label {
            "Default" => None,
            other => Some(other.to_string()),
        };
        self.engine.send(EngineCommand::SetAspectRatio(arg));
        let lbl = label.to_string();
        self.update_current_media_prefs(|p| {
            p.aspect_ratio = if lbl == "Default" { None } else { Some(lbl) };
        });
    }

    pub fn set_crop_ratio(&mut self, label: &str) {
        self.crop_ratio = label.to_string();
        let (n, d) = match label {
            "16:9" => (16, 9),
            "21:9" => (21, 9),
            "4:3" => (4, 3),
            "1:1" => (1, 1),
            _ => (0, 0),
        };
        self.engine.send(EngineCommand::SetCropRatio(n, d));
        let lbl = label.to_string();
        self.update_current_media_prefs(|p| {
            p.crop_ratio = if lbl == "Default" { None } else { Some(lbl) };
        });
    }

    pub fn set_theme_mode(&mut self, mode: ThemeMode, tx: &mut Tx) {
        self.settings.theme_mode = mode;
        let scheme = self.color_scheme();
        tx.set_color_scheme(scheme);
        if let Some(h) = &self.app_handle {
            h.set_color_scheme(scheme);
        }
        self.sync_dock_icon(true);
        self.persist_settings();
    }

    pub fn set_accent_hex(&mut self, hex: &str) {
        if crate::theme::parse_hex_color(hex).is_some() {
            self.settings.accent_hex = hex.to_uppercase();
            self.custom_accent_input = TextEdit::new(&self.settings.accent_hex);
            self.persist_settings();
        }
    }

    pub fn add_library_folder(&mut self, folder: PathBuf) {
        if !self.store.folders.contains(&folder) {
            self.store.folders.push(folder);
            self.persist_library();
        }
        self.trigger_library_scan();
    }

    pub fn toggle_pin_folder(&mut self, folder: PathBuf) {
        if let Some(pos) = self.store.pinned_folders.iter().position(|p| p == &folder) {
            self.store.pinned_folders.remove(pos);
        } else {
            self.store.pinned_folders.push(folder);
        }
        self.persist_library();
    }

    pub fn trigger_library_scan(&mut self) {
        if self.headless {
            return;
        }
        let folders = self.store.folders.clone();
        if folders.is_empty() {
            self.library_items.clear();
            return;
        }
        let Some(handle) = self.app_handle.clone() else {
            self.library_items = scan_folders(&folders);
            return;
        };
        self.scanning_library = true;
        rune::task::spawn("ansuz library scan", move || {
            let items = scan_folders(&folders);
            handle.update(move |s, _| {
                s.library_items = items;
                s.scanning_library = false;
            });
        })
        .ok();
    }

    pub fn import_m3u_file(&mut self, path: &PathBuf) {
        if let Ok(content) = std::fs::read_to_string(path) {
            let group = path
                .file_stem()
                .map(|s| s.to_string_lossy().into_owned())
                .unwrap_or_else(|| "Imported M3U".into());
            let parsed = parse_m3u_playlist(&content, &group);
            let count = parsed.len();
            for st in parsed {
                if !self.store.network_streams.iter().any(|x| x.url == st.url) {
                    self.store.network_streams.push(st);
                }
            }
            self.persist_library();
            self.show_osd(format!("Imported {count} streams from {group}"), None);
        }
    }

    pub fn create_playlist(&mut self, name: String) {
        let trimmed = name.trim();
        if trimmed.is_empty() {
            return;
        }
        let id = format!("pl-{}", now_epoch_secs());
        self.store.playlists.push(SavedPlaylist {
            id: id.clone(),
            name: trimmed.to_string(),
            items: Vec::new(),
        });
        self.active_playlist_id = Some(id);
        self.persist_library();
    }

    pub fn add_current_to_playlist(&mut self, playlist_id: &str) {
        let Some(path) = self.current_path.clone() else { return };
        if let Some(pl) = self.store.playlists.iter_mut().find(|p| p.id == playlist_id) {
            if !pl.items.contains(&path) {
                pl.items.push(path);
                let name = pl.name.clone();
                self.persist_library();
                self.show_osd(format!("Added to {name}"), None);
            }
        }
    }

    pub fn filtered_library_items(&self) -> Vec<LibraryItem> {
        let query = self.library_search.text.trim().to_ascii_lowercase();
        let mut items: Vec<LibraryItem> = match self.library_section {
            LibrarySection::Home | LibrarySection::Videos => self
                .library_items
                .iter()
                .filter(|i| i.kind == MediaKind::Video)
                .cloned()
                .collect(),
            LibrarySection::Music => self
                .library_items
                .iter()
                .filter(|i| i.kind == MediaKind::Audio)
                .cloned()
                .collect(),
            LibrarySection::Pinned(idx) => {
                if let Some(pin) = self.store.pinned_folders.get(idx) {
                    self.library_items
                        .iter()
                        .filter(|i| {
                            i.file_path
                                .as_ref()
                                .map(|fp| fp.starts_with(pin))
                                .unwrap_or(false)
                        })
                        .cloned()
                        .collect()
                } else {
                    Vec::new()
                }
            }
            LibrarySection::Recent => self
                .store
                .recent
                .iter()
                .map(|r| LibraryItem {
                    path: r.path.clone(),
                    file_path: Some(PathBuf::from(&r.path)),
                    title: r.title.clone(),
                    folder_name: r.folder_name.clone(),
                    folder_path: None,
                    kind: if r.is_audio {
                        MediaKind::Audio
                    } else {
                        MediaKind::Video
                    },
                    size_bytes: 0,
                    modified_epoch: r.last_played_epoch,
                    duration_label: crate::library::format_time_ms(r.duration_ms),
                })
                .collect(),
            LibrarySection::Playlists => {
                let target_id = self
                    .active_playlist_id
                    .as_deref()
                    .or_else(|| self.store.playlists.first().map(|p| p.id.as_str()));
                if let Some(pid) = target_id {
                    if let Some(pl) = self.store.playlists.iter().find(|p| p.id == pid) {
                        pl.items
                            .iter()
                            .map(|p| {
                                self.library_items
                                    .iter()
                                    .find(|it| &it.path == p)
                                    .cloned()
                                    .unwrap_or_else(|| item_from_path(&PathBuf::from(p)))
                            })
                            .collect()
                    } else {
                        Vec::new()
                    }
                } else {
                    Vec::new()
                }
            }
            LibrarySection::Network => Vec::new(),
        };

        if let Some(folder) = &self.library_folder_filter {
            items.retain(|i| &i.folder_name == folder);
        }
        if !query.is_empty() {
            items.retain(|i| {
                i.title.to_ascii_lowercase().contains(&query)
                    || i.folder_name.to_ascii_lowercase().contains(&query)
            });
        }

        match self.library_sort {
            SortOrder::NameAsc => items.sort_by(|a, b| natural_cmp(&a.title, &b.title)),
            SortOrder::DateDesc => items.sort_by(|a, b| b.modified_epoch.cmp(&a.modified_epoch)),
            SortOrder::UnwatchedFirst => items.sort_by(|a, b| {
                let wa = self.is_watched(&a.path);
                let wb = self.is_watched(&b.path);
                wa.cmp(&wb).then_with(|| natural_cmp(&a.title, &b.title))
            }),
            SortOrder::WatchedFirst => items.sort_by(|a, b| {
                let wa = self.is_watched(&a.path);
                let wb = self.is_watched(&b.path);
                wb.cmp(&wa).then_with(|| natural_cmp(&a.title, &b.title))
            }),
        }

        items
    }

    pub fn is_watched(&self, path: &str) -> bool {
        self.store
            .resume_map
            .get(path)
            .map(ResumeEntry::is_watched)
            .unwrap_or(false)
    }

    pub fn progress_for(&self, path: &str) -> f32 {
        self.store
            .resume_map
            .get(path)
            .map(ResumeEntry::progress)
            .unwrap_or(0.0)
    }

    pub fn distinct_folders(&self) -> Vec<(String, usize)> {
        let mut map: std::collections::BTreeMap<String, usize> = std::collections::BTreeMap::new();
        for item in &self.library_items {
            *map.entry(item.folder_name.clone()).or_insert(0) += 1;
        }
        map.into_iter().collect()
    }
}
