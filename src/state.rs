#![allow(dead_code)]

use std::path::PathBuf;
use std::time::{Duration, Instant};

use rune::{AppHandle, ColorScheme, NativeView, SurfaceFit, TextEdit, Tx, Waker};

use crate::library::{
    item_from_path, natural_cmp, parse_m3u_playlist, sample_demo_library, scan_folders,
    sibling_media_files, LibraryItem, MediaKind, SortOrder,
};
use crate::persistence::{
    is_audio_file, is_subtitle_file, load_library_store, load_settings, now_epoch_secs,
    save_library_store, save_settings, AppSettings, PersistedLibrary, ResumeEntry, SavedPlaylist,
    SavedStream,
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
                "audio output module avsamplebuffer auhal coreaudio spatial airpods volume boost 200% cone time stretch pitch startup"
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
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum VideoFlip {
    #[default]
    None,
    Horizontal,
    Vertical,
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
    pub always_on_top: bool,
    pub drop_hover_active: bool,

    // Auto-hide chrome tracking
    pub last_pointer_move: Instant,
    pub pointer_in_chrome: bool,
    pub controls_pinned_visible: bool,
    pub last_chrome_visible: bool,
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
    pub store: PersistedLibrary,
    pub custom_accent_input: TextEdit,

    // Transient UX
    pub osd: Option<OsdMessage>,
    pub resume_prompt: Option<ResumePrompt>,
    pub last_resume_save: Instant,
    pub select_open_key: Option<String>,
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
            always_on_top: false,
            drop_hover_active: false,

            last_pointer_move: Instant::now(),
            pointer_in_chrome: false,
            controls_pinned_visible: headless,
            last_chrome_visible: true,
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
            sub_scale: 1.0,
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
            shuffle: false,
            repeat: RepeatMode::Off,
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
            store,
            custom_accent_input: TextEdit::new(&accent_init),

            osd: None,
            resume_prompt: None,
            last_resume_save: Instant::now(),
            select_open_key: None,
        };

        if headless {
            s.seed_demo_playback_state();
        } else {
            s.sync_subtitle_style();
        }
        s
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

    pub fn toggle_ui_hidden(&mut self) {
        self.ui_hidden = !self.ui_hidden;
        if self.ui_hidden {
            self.active_popover = None;
            self.context_menu = None;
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
            || self.pointer_in_chrome
            || self.active_popover.is_some()
            || self.context_menu.is_some()
            || self.command_palette.open
            || self.inspector_tab.is_some()
            || self.queue_open
            || self.compact_library_open
            || self.current_is_audio
        {
            return true;
        }
        self.last_pointer_move.elapsed().as_secs_f32() < self.settings.auto_hide_delay_sec
    }

    pub fn poll_engine(&mut self) -> bool {
        let mut changed = false;

        // Trigger redraw the moment auto-hide chrome flips between visible and hidden
        let chrome_now = self.should_show_chrome();
        if chrome_now != self.last_chrome_visible {
            self.last_chrome_visible = chrome_now;
            changed = true;
        }

        // Clear expired OSD (1.6s) and resume prompt (8.5s) in live mode
        if !self.headless {
            if let Some(osd) = &self.osd {
                if osd.shown_at.elapsed() >= Duration::from_millis(1600) {
                    self.osd = None;
                    changed = true;
                }
            }
            if let Some(rp) = &self.resume_prompt {
                if rp.shown_at.elapsed() >= Duration::from_millis(8500) {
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
                    self.vlc_version = vlc_version;
                    self.vlc_runtime_dir = runtime_dir;
                }
                EngineEvent::StatusChanged(status) => {
                    self.status = status;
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
                    self.video_tracks = video;
                    self.audio_tracks = audio;
                    self.subtitle_tracks = subtitles;
                    if !meta.title.is_empty() && self.current_title.is_empty() {
                        self.current_title = meta.title.clone();
                    }
                    self.media_meta = meta;
                }
                EngineEvent::AudioDevicesUpdated { devices, active_id } => {
                    self.audio_devices = devices;
                    self.active_audio_device = active_id;
                }
                EngineEvent::VideoDimensionsChanged { width, height } => {
                    self.video_width = width;
                    self.video_height = height;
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
        let Some(path) = &self.current_path else { return };
        let entry = ResumeEntry {
            path: path.clone(),
            title: self.current_title.clone(),
            folder_name: self.current_folder.clone(),
            position_ms: self.time_ms,
            duration_ms: self.duration_ms,
            is_audio: self.current_is_audio,
            last_played_epoch: now_epoch_secs(),
        };
        if self.settings.save_resume_positions {
            self.store.resume_map.insert(path.clone(), entry.clone());
        }
        if self.settings.save_recent_history {
            self.store.recent.retain(|r| &r.path != path);
            self.store.recent.insert(0, entry);
            self.store.recent.truncate(40);
        }
        self.persist_library();
    }

    pub fn open_paths(&mut self, paths: &[PathBuf]) {
        if paths.is_empty() {
            return;
        }
        // If all dropped/picked files are subtitles while playing, attach them immediately!
        if paths.iter().all(|p| is_subtitle_file(p)) && self.current_path.is_some() {
            for p in paths {
                self.engine.send(EngineCommand::AddSubtitleFile(p.clone()));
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
            self.engine.send(EngineCommand::AddSubtitleFile(sub));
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
        self.ab_loop_a = None;
        self.ab_loop_b = None;
        self.last_error = None;
        self.last_pointer_move = Instant::now();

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

        self.engine.send(EngineCommand::Open {
            source: item.source,
            start_time_ms: None,
        });
        if self.volume != 100 {
            self.engine.send(EngineCommand::SetVolume(self.volume));
        }
        if self.muted {
            self.engine.send(EngineCommand::SetMute(true));
        }
        if (self.rate - 1.0).abs() > 0.01 {
            self.engine.send(EngineCommand::SetRate(self.rate));
        }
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
        self.show_osd(format!("Volume {}%", self.volume), shortcut);
    }

    pub fn toggle_mute(&mut self, shortcut: Option<&str>) {
        self.muted = !self.muted;
        self.engine.send(EngineCommand::SetMute(self.muted));
        self.show_osd(
            if self.muted { "Muted" } else { "Unmuted" },
            shortcut,
        );
    }

    pub fn set_rate(&mut self, rate: f32, shortcut: Option<&str>) {
        self.rate = (rate * 20.0).round() / 20.0;
        self.rate = self.rate.clamp(0.25, 4.0);
        self.engine.send(EngineCommand::SetRate(self.rate));
        self.show_osd(format!("Speed {:.2}×", self.rate), shortcut);
    }

    pub fn set_sub_delay_ms(&mut self, ms: i64, shortcut: Option<&str>) {
        self.sub_delay_ms = ms.clamp(-10_000, 10_000);
        self.engine
            .send(EngineCommand::SetSubDelayMs(self.sub_delay_ms));
        self.show_osd(format!("Subtitle Delay {} ms", self.sub_delay_ms), shortcut);
    }

    pub fn set_sub_scale(&mut self, scale: f32) {
        self.sub_scale = scale.clamp(0.4, 3.0);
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
        self.persist_settings();
        self.sync_subtitle_style();
        self.show_osd(format!("Subtitle Color: {color}"), None);
    }

    pub fn set_subtitle_outline_thickness(&mut self, thickness: &str) {
        self.settings.subtitle_outline_thickness = thickness.to_string();
        self.settings.subtitle_outline = thickness != "None";
        self.persist_settings();
        self.sync_subtitle_style();
        self.show_osd(format!("Subtitle Outline: {thickness}"), None);
    }

    pub fn set_subtitle_bg_opacity(&mut self, opacity_pct: i32) {
        self.settings.subtitle_bg_opacity = opacity_pct.clamp(0, 100);
        self.persist_settings();
        self.sync_subtitle_style();
        self.show_osd(format!("Subtitle Background: {}%", self.settings.subtitle_bg_opacity), None);
    }

    pub fn set_subtitle_bold(&mut self, bold: bool) {
        self.settings.subtitle_bold = bold;
        self.persist_settings();
        self.sync_subtitle_style();
        self.show_osd(
            if bold { "Subtitle Bold: On" } else { "Subtitle Bold: Off" },
            None,
        );
    }

    pub fn select_audio_track(&mut self, track_id: Option<String>) {
        let mut chosen = "Off".to_string();
        for at in &mut self.audio_tracks {
            at.selected = track_id.as_deref() == Some(at.id.as_str());
            if at.selected {
                chosen = at.name.clone();
            }
        }
        self.engine.send(EngineCommand::SelectTrack {
            kind: TrackKind::Audio,
            track_id,
        });
        self.show_osd(format!("Audio Track: {chosen}"), None);
    }

    pub fn select_subtitle_track(&mut self, track_id: Option<String>) {
        let mut chosen = "Off".to_string();
        for st in &mut self.subtitle_tracks {
            st.selected = track_id.as_deref() == Some(st.id.as_str());
            if st.selected {
                chosen = st.name.clone();
            }
        }
        self.engine.send(EngineCommand::SelectTrack {
            kind: TrackKind::Subtitle,
            track_id,
        });
        self.show_osd(format!("Subtitle Track: {chosen}"), None);
    }

    pub fn select_video_track(&mut self, track_id: Option<String>) {
        let mut chosen = "Off".to_string();
        for vt in &mut self.video_tracks {
            vt.selected = track_id.as_deref() == Some(vt.id.as_str());
            if vt.selected {
                chosen = vt.name.clone();
            }
        }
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
        self.engine.send(EngineCommand::SetAudioDevice(dev_id));
        self.show_osd(format!("Audio Device: {label}"), None);
    }

    pub fn set_audio_delay_ms(&mut self, ms: i64, shortcut: Option<&str>) {
        self.audio_delay_ms = ms.clamp(-5_000, 5_000);
        self.engine
            .send(EngineCommand::SetAudioDelayMs(self.audio_delay_ms));
        self.show_osd(format!("Audio Delay {} ms", self.audio_delay_ms), shortcut);
    }

    pub fn apply_eq_preset(&mut self, name: &str) {
        if let Some(p) = FRIENDLY_EQ_PRESETS.iter().find(|p| p.name == name) {
            self.eq_enabled = name != "Flat";
            self.eq_preset = p.name.into();
            self.eq_preamp = p.preamp;
            self.eq_bands = p.bands;
            self.sync_equalizer();
        }
    }

    pub fn sync_equalizer(&self) {
        self.engine.send(EngineCommand::SetEqualizer {
            enabled: self.eq_enabled,
            preamp: self.eq_preamp,
            bands: self.eq_bands,
        });
    }

    pub fn sync_video_adjust(&self) {
        self.engine
            .send(EngineCommand::SetVideoAdjust(self.video_adjust.clone()));
    }

    pub fn set_aspect_ratio(&mut self, label: &str) {
        self.aspect_ratio = label.to_string();
        let arg = match label {
            "Default" => None,
            other => Some(other.to_string()),
        };
        self.engine.send(EngineCommand::SetAspectRatio(arg));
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
