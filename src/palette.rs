use std::path::PathBuf;
use std::time::{Duration, Instant};

use rune::{TextEdit, Tx};

use crate::library::{format_time_ms, LibraryItem, MediaKind, SortOrder};
use crate::persistence::{
    subtitle_color_rgb, AppIconStyle, SubtitleAutoDetect, SUBTITLE_COLOR_PRESETS,
};
use crate::state::{
    AppState, InspectorTab, LibrarySection, LibraryViewStyle, QuickPopover, RepeatMode,
    SettingsCategory, VideoFitMode, VideoFlip, ViewMode, FRIENDLY_EQ_PRESETS,
};
use crate::theme::{ThemeMode, ACCENT_PRESETS};
use crate::ui::player::{
    open_folder_dialog, open_m3u_file_dialog, open_media_file_dialog, open_subtitle_file_dialog,
};
use crate::vlc::EngineCommand;

pub const PALETTE_INPUT_KEY: &str = "cmd-palette-input";
pub const PALETTE_LIST_KEY: &str = "cmd-palette-list";
pub const PALETTE_ROW_HEIGHT: f32 = 46.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PaletteNodeId {
    // Top-level domains
    Subtitle,
    Audio,
    Video,
    Playback,
    Library,
    Appearance,
    ControlsPrivacy,
    NetworkPerformance,
    Navigation,

    // Subtitle submenus
    SubtitleTrack,
    SubtitleColor,
    SubtitleSize,
    SubtitleDelay,
    SubtitleOutline,
    SubtitleBgOpacity,
    SubtitleBold,
    SubtitleLanguage,
    SubtitleAutoDetect,

    // Audio submenus
    AudioTrack,
    AudioDevice,
    AudioOutputModule,
    AudioVolume,
    AudioDelay,
    AudioEqualizer,
    AudioEqPreamp,
    AudioStartupVolume,
    AudioBoost200,
    AudioTimeStretch,

    // Video submenus
    VideoTrack,
    VideoFit,
    VideoAspect,
    VideoCrop,
    VideoRotate,
    VideoFlip,
    VideoAdjust,
    VideoBrightness,
    VideoContrast,
    VideoSaturation,
    VideoGamma,
    VideoHue,
    VideoHwDecode,
    VideoDeinterlace,
    VideoDropLateFrames,
    VideoDefaultFit,

    // Playback submenus
    PlaybackSpeed,
    PlaybackJump,
    PlaybackRepeat,
    PlaybackShuffle,
    PlaybackAbLoop,
    PlaybackSleepTimer,
    PlaybackDefaultSpeed,
    PlaybackAutoQueue,
    PlaybackResumePrompt,
    PlaybackPauseMinimize,

    // Appearance & Interface submenus
    ThemeMode,
    AppIcon,
    AccentColor,
    AutoHideControls,
    AutoHideDelay,
    ShowTopBarFullscreen,
    ShowOsdShortcuts,
    OpenOnHome,
    RememberWindowSize,

    // Controls & Privacy submenus
    ShortSeekJump,
    LongSeekJump,
    DoubleClickFullscreen,
    ScrollWheelVolume,
    SaveRecentHistory,
    SaveResumePositions,
    AllowMetadataNetwork,

    // Network & Performance submenus
    NetworkCache,
    PreferIpv4,
    DecodingThreads,
    SkipH264LoopFilter,
    RealtimePriority,
    AutoScanFolders,
    HideWatched,

    // Library & Queue submenus
    LibraryMedia,
    LibraryEnqueue,
    RecentMedia,
    LibrarySort,
    LibraryViewStyle,
    WatchedFolders,
    Playlists,
    RemoveSavedStream,
    QueueActions,
    QueueRemove,

    // Navigation & panels submenus
    LibrarySection,
    InspectorPanel,
    QueueJump,
    SavedStreams,
    SettingsCategory,
    QuickPopovers,
}

impl PaletteNodeId {
    pub fn title(self) -> &'static str {
        match self {
            Self::Subtitle => "Subtitle",
            Self::Audio => "Audio",
            Self::Video => "Video",
            Self::Playback => "Playback",
            Self::Library => "Library & Playlists",
            Self::Appearance => "Appearance & Interface",
            Self::ControlsPrivacy => "Controls & Privacy",
            Self::NetworkPerformance => "Network & Performance",
            Self::Navigation => "Navigation & Window",

            Self::SubtitleTrack => "Subtitle Track",
            Self::SubtitleColor => "Color",
            Self::SubtitleSize => "Size / Scale",
            Self::SubtitleDelay => "Delay",
            Self::SubtitleOutline => "Outline Thickness",
            Self::SubtitleBgOpacity => "Background Opacity",
            Self::SubtitleBold => "Bold Text",
            Self::SubtitleLanguage => "Default Language",
            Self::SubtitleAutoDetect => "Auto-Detection Precision",

            Self::AudioTrack => "Audio Track",
            Self::AudioDevice => "Output Device",
            Self::AudioOutputModule => "Output Module",
            Self::AudioVolume => "Volume",
            Self::AudioDelay => "Audio Delay",
            Self::AudioEqualizer => "Equalizer Preset",
            Self::AudioEqPreamp => "Equalizer Preamp",
            Self::AudioStartupVolume => "Startup Volume",
            Self::AudioBoost200 => "200% Volume Boost",
            Self::AudioTimeStretch => "Pitch-Preserving Time Stretch",

            Self::VideoTrack => "Video Track",
            Self::VideoFit => "Fit Mode",
            Self::VideoAspect => "Aspect Ratio",
            Self::VideoCrop => "Crop Ratio",
            Self::VideoRotate => "Rotation",
            Self::VideoFlip => "Flip",
            Self::VideoAdjust => "Color Adjustments",
            Self::VideoBrightness => "Brightness",
            Self::VideoContrast => "Contrast",
            Self::VideoSaturation => "Saturation",
            Self::VideoGamma => "Gamma",
            Self::VideoHue => "Hue",
            Self::VideoHwDecode => "Hardware Decoding",
            Self::VideoDeinterlace => "Deinterlacing",
            Self::VideoDropLateFrames => "Drop Late Frames",
            Self::VideoDefaultFit => "Default Video Fit",

            Self::PlaybackSpeed => "Playback Speed",
            Self::PlaybackJump => "Seek / Jump",
            Self::PlaybackRepeat => "Repeat Mode",
            Self::PlaybackShuffle => "Shuffle Queue",
            Self::PlaybackAbLoop => "A–B Loop",
            Self::PlaybackSleepTimer => "Sleep Timer",
            Self::PlaybackDefaultSpeed => "Default Playback Speed",
            Self::PlaybackAutoQueue => "Auto-Queue Folder Episodes",
            Self::PlaybackResumePrompt => "Resume Prompt Banner",
            Self::PlaybackPauseMinimize => "Pause When Minimized",

            Self::ThemeMode => "Theme Mode",
            Self::AppIcon => "App Icon (Ansuz ᚨ)",
            Self::AccentColor => "Accent Color",
            Self::AutoHideControls => "Auto-Hide Player Controls",
            Self::AutoHideDelay => "Auto-Hide Delay",
            Self::ShowTopBarFullscreen => "Show Top Bar in Fullscreen",
            Self::ShowOsdShortcuts => "Show Shortcuts in OSD",
            Self::OpenOnHome => "Open on Home Library",
            Self::RememberWindowSize => "Remember Window Size",

            Self::ShortSeekJump => "Short Seek Jump (← / →)",
            Self::LongSeekJump => "Long Seek Jump (Shift + ← / →)",
            Self::DoubleClickFullscreen => "Double-Click Video for Fullscreen",
            Self::ScrollWheelVolume => "Scroll Wheel Controls Volume",
            Self::SaveRecentHistory => "Save Recent History",
            Self::SaveResumePositions => "Remember Resume Positions",
            Self::AllowMetadataNetwork => "Allow Metadata Network Access",

            Self::NetworkCache => "Network Cache Buffer",
            Self::PreferIpv4 => "Prefer IPv4 Streams",
            Self::DecodingThreads => "Decoding Threads",
            Self::SkipH264LoopFilter => "Skip H.264 Loop Filter",
            Self::RealtimePriority => "Real-Time Decoder Priority",
            Self::AutoScanFolders => "Auto-Scan Folders on Startup",
            Self::HideWatched => "Hide Watched by Default",

            Self::LibraryMedia => "Play Media from Library",
            Self::LibraryEnqueue => "Add Library Media to Queue",
            Self::RecentMedia => "Continue Watching / Recent",
            Self::LibrarySort => "Library Sort Order",
            Self::LibraryViewStyle => "Library View Style",
            Self::WatchedFolders => "Watched Folders",
            Self::Playlists => "Playlists",
            Self::RemoveSavedStream => "Remove Saved Stream",
            Self::QueueActions => "Queue Controls",
            Self::QueueRemove => "Remove Item from Queue",

            Self::LibrarySection => "Library Section",
            Self::InspectorPanel => "Inspector Tab",
            Self::QueueJump => "Jump to Queue Item",
            Self::SavedStreams => "Play Saved Stream",
            Self::SettingsCategory => "Open Settings Category",
            Self::QuickPopovers => "Quick Popovers",
        }
    }

    pub fn parent(self) -> Option<Self> {
        match self {
            Self::Subtitle
            | Self::Audio
            | Self::Video
            | Self::Playback
            | Self::Library
            | Self::Appearance
            | Self::ControlsPrivacy
            | Self::NetworkPerformance
            | Self::Navigation => None,

            Self::SubtitleTrack
            | Self::SubtitleColor
            | Self::SubtitleSize
            | Self::SubtitleDelay
            | Self::SubtitleOutline
            | Self::SubtitleBgOpacity
            | Self::SubtitleBold
            | Self::SubtitleLanguage
            | Self::SubtitleAutoDetect => Some(Self::Subtitle),

            Self::AudioTrack
            | Self::AudioDevice
            | Self::AudioOutputModule
            | Self::AudioVolume
            | Self::AudioDelay
            | Self::AudioEqualizer
            | Self::AudioStartupVolume
            | Self::AudioBoost200
            | Self::AudioTimeStretch => Some(Self::Audio),

            Self::AudioEqPreamp => Some(Self::AudioEqualizer),

            Self::VideoTrack
            | Self::VideoFit
            | Self::VideoAspect
            | Self::VideoCrop
            | Self::VideoRotate
            | Self::VideoFlip
            | Self::VideoAdjust
            | Self::VideoHwDecode
            | Self::VideoDeinterlace
            | Self::VideoDropLateFrames
            | Self::VideoDefaultFit => Some(Self::Video),

            Self::VideoBrightness
            | Self::VideoContrast
            | Self::VideoSaturation
            | Self::VideoGamma
            | Self::VideoHue => Some(Self::VideoAdjust),

            Self::PlaybackSpeed
            | Self::PlaybackJump
            | Self::PlaybackRepeat
            | Self::PlaybackShuffle
            | Self::PlaybackAbLoop
            | Self::PlaybackSleepTimer
            | Self::PlaybackDefaultSpeed
            | Self::PlaybackAutoQueue
            | Self::PlaybackResumePrompt
            | Self::PlaybackPauseMinimize
            | Self::QueueActions => Some(Self::Playback),

            Self::QueueJump | Self::QueueRemove => Some(Self::QueueActions),

            Self::LibraryMedia
            | Self::LibraryEnqueue
            | Self::RecentMedia
            | Self::LibrarySort
            | Self::LibraryViewStyle
            | Self::WatchedFolders
            | Self::Playlists
            | Self::SavedStreams
            | Self::RemoveSavedStream => Some(Self::Library),

            Self::ThemeMode
            | Self::AppIcon
            | Self::AccentColor
            | Self::AutoHideControls
            | Self::AutoHideDelay
            | Self::ShowTopBarFullscreen
            | Self::ShowOsdShortcuts
            | Self::OpenOnHome
            | Self::RememberWindowSize => Some(Self::Appearance),

            Self::ShortSeekJump
            | Self::LongSeekJump
            | Self::DoubleClickFullscreen
            | Self::ScrollWheelVolume
            | Self::SaveRecentHistory
            | Self::SaveResumePositions
            | Self::AllowMetadataNetwork => Some(Self::ControlsPrivacy),

            Self::NetworkCache
            | Self::PreferIpv4
            | Self::DecodingThreads
            | Self::SkipH264LoopFilter
            | Self::RealtimePriority
            | Self::AutoScanFolders
            | Self::HideWatched => Some(Self::NetworkPerformance),

            Self::LibrarySection
            | Self::InspectorPanel
            | Self::SettingsCategory
            | Self::QuickPopovers => Some(Self::Navigation),
        }
    }

    pub fn canonical_path(self) -> Vec<Self> {
        let mut out = Vec::new();
        let mut cur = Some(self);
        while let Some(node) = cur {
            out.push(node);
            cur = node.parent();
        }
        out.reverse();
        out
    }

    pub fn placeholder(self) -> &'static str {
        match self {
            Self::AudioTrack
            | Self::SubtitleTrack
            | Self::VideoTrack
            | Self::QueueJump
            | Self::QueueRemove => "Type track/item number (1, 2…) or name…",
            Self::SubtitleColor => "Type color (Silver, White, Yellow, Gold, Cyan…)",
            Self::AudioDevice => "Type output device name or number…",
            Self::PlaybackSpeed => "Type speed (0.75, 1.0, 1.5, 2.0…)",
            Self::LibraryMedia | Self::LibraryEnqueue | Self::RecentMedia => {
                "Type movie, episode, or song title…"
            }
            _ => "Filter options…",
        }
    }
}

#[derive(Clone, Debug)]
pub enum PaletteAction {
    // Playback actions
    TogglePlayPause,
    StopPlayback,
    NextItem,
    PrevItem,
    NextFrame,
    PrevFrame,
    SetSpeed(f32),
    JumpMs(i64),
    SeekToStart,
    SetRepeat(RepeatMode),
    SetShuffle(bool),
    SetAbLoopA,
    SetAbLoopB,
    ClearAbLoop,
    SetSleepTimer(Option<u32>),
    SetDefaultSpeed(f32),
    SetAutoQueueEpisodes(bool),
    SetResumePromptEnabled(bool),
    SetPauseOnMinimize(bool),

    // Subtitle actions
    SelectSubtitleTrack(Option<String>),
    LoadSubtitleFile,
    SetSubtitleColor(&'static str),
    SetSubtitleScale(f32),
    SetSubtitleDelayMs(i64),
    SetSubtitleOutline(&'static str),
    SetSubtitleBgOpacity(i32),
    SetSubtitleBold(bool),
    SetSubtitleLanguage(&'static str),
    SetSubtitleAutoDetect(SubtitleAutoDetect),

    // Audio actions
    SelectAudioTrack(Option<String>),
    SelectAudioDevice(String),
    SetAudioOutputModule(&'static str, &'static str),
    ToggleMute,
    SetVolume(i32),
    SetAudioDelayMs(i64),
    ToggleEqualizer,
    ApplyEqPreset(&'static str),
    SetStartupVolume(i32),
    SetAllowVolumeBoost200(bool),
    SetAudioTimeStretch(bool),

    // Video actions
    SelectVideoTrack(Option<String>),
    SetVideoFit(VideoFitMode),
    SetAspectRatio(&'static str),
    SetCropRatio(&'static str),
    SetVideoRotate(i32),
    SetVideoFlip(VideoFlip),
    ToggleVideoAdjust,
    ResetVideoAdjust,
    SetVideoBrightness(f32),
    SetVideoContrast(f32),
    SetVideoSaturation(f32),
    SetVideoGamma(f32),
    SetHardwareDecoding(&'static str),
    SetDeinterlace(&'static str),
    SetDropLateFrames(bool),
    SetDefaultFitMode(&'static str),

    // Appearance & interface
    SetThemeMode(ThemeMode),
    SetAppIconStyle(AppIconStyle, &'static str),
    SetAccentHex(&'static str, &'static str),
    SetAutoHideControls(bool),
    SetAutoHideDelay(f32),
    SetShowTopBarFullscreen(bool),
    SetShowOsdShortcuts(bool),
    SetOpenOnHome(bool),
    SetRememberWindowSize(bool),

    // Controls & privacy
    SetShortSeekJump(i32),
    SetLongSeekJump(i32),
    SetDoubleClickFullscreen(bool),
    SetScrollWheelVolume(bool),
    SetSaveRecentHistory(bool),
    SetSaveResumePositions(bool),
    SetAllowMetadataNetwork(bool),
    ClearWatchHistory,

    // Network & performance
    SetNetworkCacheMs(i32),
    SetPreferIpv4(bool),
    SetDecodingThreads(i32),
    SetSkipH264LoopFilter(&'static str),
    SetRealtimePriority(bool),
    SetAutoScanFolders(bool),
    SetHideWatched(bool),
    ResetAllPreferences,
    ResetCurrentVideoPrefs,

    // Navigation & files
    OpenMediaFile,
    AddLibraryFolder,
    ImportM3uFile,
    OpenNetworkStreamDialog,
    OpenNewPlaylistDialog,
    OpenHotkeysDialog,
    SwitchView(ViewMode),
    SwitchLibrarySection(LibrarySection),
    ToggleCompactLibrary,
    BrowseCurrentFolderInLibrary,
    ToggleQueue,
    SetInspectorTab(Option<InspectorTab>),
    PlayQueueIndex(usize),
    RemoveQueueIndex(usize),
    MoveCurrentQueueItem(isize),
    ClearQueue,
    CycleRepeatMode,
    ToggleShuffle,
    PlaySavedStream(String, String),
    DeleteSavedStream(String),
    OpenSettingsCategory(SettingsCategory),
    ToggleSettingsModal,
    ToggleSettingsAdvanced,
    OpenQuickPopover(QuickPopover),
    ToggleCompactPip,
    TogglePinControls,
    AcceptResumePrompt,
    DismissResumePrompt,
    DismissErrorBanner,
    ToggleUiHidden,
    ToggleFullscreen,

    // Step / relative & extra controls
    StepSpeed(f32),
    StepVolume(i32),
    StepSubtitleDelayMs(i64),
    StepAudioDelayMs(i64),
    RefreshAudioDevices,
    SetEqPreamp(f32),
    ResetEqualizer,
    SetVideoHue(f32),
    ResetAllVideoTransforms,

    // Library, folders, and playlists
    PlayLibraryItem(LibraryItem),
    EnqueueLibraryItem(LibraryItem),
    PlayRecentEntry(String, String, String, bool),
    SetLibrarySort(SortOrder),
    CycleLibrarySort,
    SetLibraryViewStyle(LibraryViewStyle),
    ToggleLibraryViewStyle,
    RescanLibrary,
    ClearLibraryFolderFilter,
    ClearLibrarySearch,
    TogglePinFolder(PathBuf),
    RemoveWatchedFolder(PathBuf),
    OpenPinnedFolder(usize),
    OpenPlaylist(String),
    AddCurrentToPlaylist(String),
}

#[derive(Clone, Debug)]
pub enum PaletteKind {
    Drill(PaletteNodeId),
    Action(PaletteAction),
}

#[derive(Clone, Debug)]
pub struct PaletteEntry {
    pub id: String,
    pub title: String,
    pub breadcrumb: String,
    pub subtitle: String,
    pub current_value: Option<String>,
    pub swatch_rgb: Option<u32>,
    pub shortcut: Option<&'static str>,
    pub active: bool,
    pub index_badge: Option<usize>,
    pub kind: PaletteKind,
    pub keywords: String,
}

impl PaletteEntry {
    fn drill(
        node: PaletteNodeId,
        breadcrumb: impl Into<String>,
        subtitle: impl Into<String>,
        current_value: Option<String>,
        swatch_rgb: Option<u32>,
        keywords: impl Into<String>,
    ) -> Self {
        Self {
            id: format!("drill-{node:?}"),
            title: node.title().to_string(),
            breadcrumb: breadcrumb.into(),
            subtitle: subtitle.into(),
            current_value,
            swatch_rgb,
            shortcut: None,
            active: false,
            index_badge: None,
            kind: PaletteKind::Drill(node),
            keywords: keywords.into(),
        }
    }

    fn action(
        id: impl Into<String>,
        title: impl Into<String>,
        breadcrumb: impl Into<String>,
        subtitle: impl Into<String>,
        action: PaletteAction,
    ) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            breadcrumb: breadcrumb.into(),
            subtitle: subtitle.into(),
            current_value: None,
            swatch_rgb: None,
            shortcut: None,
            active: false,
            index_badge: None,
            kind: PaletteKind::Action(action),
            keywords: String::new(),
        }
    }

    fn with_swatch(mut self, rgb: u32) -> Self {
        self.swatch_rgb = Some(rgb);
        self
    }

    fn with_shortcut(mut self, sc: &'static str) -> Self {
        self.shortcut = Some(sc);
        self
    }

    fn with_active(mut self, active: bool) -> Self {
        self.active = active;
        self
    }

    fn with_index(mut self, idx: usize) -> Self {
        self.index_badge = Some(idx);
        self
    }

    fn with_keywords(mut self, kw: impl Into<String>) -> Self {
        self.keywords = kw.into();
        self
    }
}

pub struct CommandPaletteState {
    pub open: bool,
    pub query: TextEdit,
    pub path: Vec<PaletteNodeId>,
    pub selected: usize,
}

impl Default for CommandPaletteState {
    fn default() -> Self {
        Self {
            open: false,
            query: TextEdit::new(""),
            path: Vec::new(),
            selected: 0,
        }
    }
}

impl CommandPaletteState {
    pub fn current_node(&self) -> Option<PaletteNodeId> {
        self.path.last().copied()
    }
}

fn active_audio_track_summary(s: &AppState) -> String {
    if let Some((i, tr)) = s.audio_tracks.iter().enumerate().find(|(_, t)| t.selected) {
        format!("{} · {}", i + 1, tr.name)
    } else if s.audio_tracks.is_empty() {
        "None".into()
    } else {
        "Off".into()
    }
}

fn active_sub_track_summary(s: &AppState) -> String {
    if let Some((i, tr)) = s.subtitle_tracks.iter().enumerate().find(|(_, t)| t.selected) {
        format!("{} · {}", i + 1, tr.name)
    } else {
        "Off".into()
    }
}

fn active_video_track_summary(s: &AppState) -> String {
    if let Some((i, tr)) = s.video_tracks.iter().enumerate().find(|(_, t)| t.selected) {
        format!("{} · {}", i + 1, tr.name)
    } else if s.video_tracks.is_empty() {
        "None".into()
    } else {
        "Off".into()
    }
}

fn active_audio_device_summary(s: &AppState) -> String {
    if let Some(id) = &s.active_audio_device {
        if let Some(d) = s.audio_devices.iter().find(|d| &d.id == id) {
            return d.description.clone();
        }
    }
    "System Default".into()
}

fn aout_label(v: &str) -> &'static str {
    match v {
        "avsamplebuffer" => "AVSampleBuffer",
        "auhal" => "AUHAL",
        _ => "Auto",
    }
}

fn theme_label(m: ThemeMode) -> &'static str {
    match m {
        ThemeMode::Dark => "Dark",
        ThemeMode::Light => "Light",
        ThemeMode::System => "System",
    }
}

fn icon_label(st: AppIconStyle) -> &'static str {
    match st {
        AppIconStyle::Auto => "Auto",
        AppIconStyle::Dark => "Dark",
        AppIconStyle::Light => "Light",
    }
}

fn on_off(b: bool) -> String {
    if b { "ON".into() } else { "OFF".into() }
}

fn bool_choices(
    prefix: &str,
    breadcrumb: &str,
    current: bool,
    on_desc: &str,
    off_desc: &str,
    on_act: PaletteAction,
    off_act: PaletteAction,
) -> Vec<PaletteEntry> {
    vec![
        PaletteEntry::action(format!("{prefix}-on"), "On", breadcrumb, on_desc, on_act)
            .with_active(current)
            .with_keywords("enable true yes on 1"),
        PaletteEntry::action(format!("{prefix}-off"), "Off", breadcrumb, off_desc, off_act)
            .with_active(!current)
            .with_keywords("disable false no off 0"),
    ]
}

/// Immediate children of a given node (or root overview when `node` is `None`).
pub fn children_for_node(s: &AppState, node: Option<PaletteNodeId>) -> Vec<PaletteEntry> {
    match node {
        None => root_entries(s),

        // ── Domain Containers ───────────────────────────────────────────────
        Some(PaletteNodeId::Subtitle) => vec![
            PaletteEntry::drill(
                PaletteNodeId::SubtitleTrack,
                "Subtitle",
                "Switch active subtitle track or turn off",
                Some(active_sub_track_summary(s)),
                None,
                "subtitle track cc captions language",
            ),
            PaletteEntry::drill(
                PaletteNodeId::SubtitleColor,
                "Subtitle",
                "Text color for freetype subtitle renderer",
                Some(s.settings.subtitle_color.clone()),
                Some(subtitle_color_rgb(&s.settings.subtitle_color)),
                "subtitle colour color silver white yellow gold cyan lime amber gray black",
            ),
            PaletteEntry::drill(
                PaletteNodeId::SubtitleSize,
                "Subtitle",
                "Live subtitle text scale percentage",
                Some(format!("{}%", (s.sub_scale * 100.0).round() as i32)),
                None,
                "subtitle font size scale big small large",
            ),
            PaletteEntry::drill(
                PaletteNodeId::SubtitleDelay,
                "Subtitle",
                "Synchronize subtitle timing offset",
                Some(format!("{:+} ms", s.sub_delay_ms)),
                None,
                "subtitle delay sync offset timing",
            ),
            PaletteEntry::drill(
                PaletteNodeId::SubtitleOutline,
                "Subtitle",
                "Border stroke thickness around subtitle glyphs",
                Some(s.settings.subtitle_outline_thickness.clone()),
                None,
                "subtitle outline border stroke shadow",
            ),
            PaletteEntry::drill(
                PaletteNodeId::SubtitleBgOpacity,
                "Subtitle",
                "Translucent backdrop box opacity behind subtitles",
                Some(format!("{}%", s.settings.subtitle_bg_opacity)),
                None,
                "subtitle background box opacity plate",
            ),
            PaletteEntry::drill(
                PaletteNodeId::SubtitleBold,
                "Subtitle",
                "Render subtitle font in bold weight",
                Some(on_off(s.settings.subtitle_bold)),
                None,
                "subtitle bold weight font",
            ),
            PaletteEntry::drill(
                PaletteNodeId::SubtitleLanguage,
                "Subtitle",
                "Preferred default subtitle language",
                Some(s.settings.default_subtitle_lang.clone()),
                None,
                "subtitle default language english japanese spanish french german korean",
            ),
            PaletteEntry::drill(
                PaletteNodeId::SubtitleAutoDetect,
                "Subtitle",
                "Plain-English matching rule for sibling .srt/.ass files",
                Some(s.settings.subtitle_auto_detect.label().into()),
                None,
                "subtitle auto detect fuzziness precision match srt ass",
            ),
            PaletteEntry::action(
                "act-load-sub-file",
                "Load Subtitle File…",
                "Subtitle",
                "Attach an external .srt, .ass, or .vtt subtitle file",
                PaletteAction::LoadSubtitleFile,
            )
            .with_keywords("add open external subtitle file srt ass vtt"),
        ],

        Some(PaletteNodeId::Audio) => vec![
            PaletteEntry::drill(
                PaletteNodeId::AudioTrack,
                "Audio",
                "Choose active audio language or stream track",
                Some(active_audio_track_summary(s)),
                None,
                "audio track language channel stream switch",
            ),
            PaletteEntry::drill(
                PaletteNodeId::AudioDevice,
                "Audio",
                "Switch live macOS audio output device",
                Some(active_audio_device_summary(s)),
                None,
                "audio output device speakers airpods headphones hdmi",
            ),
            PaletteEntry::drill(
                PaletteNodeId::AudioOutputModule,
                "Audio",
                "AVSampleBuffer (Spatial Audio) vs AUHAL CoreAudio",
                Some(aout_label(&s.settings.audio_output_module).into()),
                None,
                "audio output module avsamplebuffer auhal coreaudio spatial",
            ),
            PaletteEntry::drill(
                PaletteNodeId::AudioVolume,
                "Audio",
                "Set volume level (0–200%) or mute",
                Some(if s.muted {
                    "Muted".into()
                } else {
                    format!("{}%", s.volume)
                }),
                None,
                "audio volume mute loudness boost gain",
            ),
            PaletteEntry::drill(
                PaletteNodeId::AudioDelay,
                "Audio",
                "Adjust audio/video lip-sync delay",
                Some(format!("{:+} ms", s.audio_delay_ms)),
                None,
                "audio delay sync lip offset",
            ),
            PaletteEntry::drill(
                PaletteNodeId::AudioEqualizer,
                "Audio",
                "10-band graphic equalizer presets",
                Some(if s.eq_enabled {
                    s.eq_preset.clone()
                } else {
                    "Off".into()
                }),
                None,
                "audio eq equalizer preset cinema voice bass music night flat",
            ),
            PaletteEntry::drill(
                PaletteNodeId::AudioStartupVolume,
                "Audio",
                "Default volume level when launching Ansuz",
                Some(format!("{}%", s.settings.default_volume)),
                None,
                "audio startup default volume",
            ),
            PaletteEntry::drill(
                PaletteNodeId::AudioBoost200,
                "Audio",
                "Allow software boost past 100% up to 200%",
                Some(on_off(s.settings.allow_volume_boost_200)),
                None,
                "audio volume boost 200 meter",
            ),
            PaletteEntry::drill(
                PaletteNodeId::AudioTimeStretch,
                "Audio",
                "Keep voices natural when changing playback speed",
                Some(on_off(s.settings.audio_time_stretch)),
                None,
                "audio time stretch pitch speed",
            ),
        ],

        Some(PaletteNodeId::Video) => vec![
            PaletteEntry::drill(
                PaletteNodeId::VideoTrack,
                "Video",
                "Choose active video stream track",
                Some(active_video_track_summary(s)),
                None,
                "video track stream switch",
            ),
            PaletteEntry::drill(
                PaletteNodeId::VideoFit,
                "Video",
                "Fit inside window, Fill, or 1:1 Original",
                Some(s.video_fit.label().into()),
                None,
                "video fit fill zoom original scale",
            ),
            PaletteEntry::drill(
                PaletteNodeId::VideoAspect,
                "Video",
                "Override display aspect ratio",
                Some(s.aspect_ratio.clone()),
                None,
                "video aspect ratio 16:9 21:9 4:3",
            ),
            PaletteEntry::drill(
                PaletteNodeId::VideoCrop,
                "Video",
                "Crop frame to widescreen or classic ratio",
                Some(s.crop_ratio.clone()),
                None,
                "video crop ratio letterbox",
            ),
            PaletteEntry::drill(
                PaletteNodeId::VideoRotate,
                "Video",
                "Rotate video canvas in 90° increments",
                Some(format!("{}°", s.video_rotate_deg)),
                None,
                "video rotate orientation 90 180 270",
            ),
            PaletteEntry::drill(
                PaletteNodeId::VideoFlip,
                "Video",
                "Mirror horizontally or vertically",
                Some(format!("{:?}", s.video_flip)),
                None,
                "video flip mirror horizontal vertical",
            ),
            PaletteEntry::drill(
                PaletteNodeId::VideoAdjust,
                "Video",
                "Brightness, contrast, saturation, and gamma",
                Some(on_off(s.video_adjust.enabled)),
                None,
                "video color adjustments brightness contrast saturation gamma",
            ),
            PaletteEntry::drill(
                PaletteNodeId::VideoHwDecode,
                "Video",
                "Apple VideoToolbox hardware decoding vs Software",
                Some(s.settings.hardware_decoding.clone()),
                None,
                "video hardware decoding videotoolbox software gpu",
            ),
            PaletteEntry::drill(
                PaletteNodeId::VideoDeinterlace,
                "Video",
                "Deinterlacing mode for interlaced streams",
                Some(s.settings.deinterlace.clone()),
                None,
                "video deinterlace broadcast",
            ),
            PaletteEntry::drill(
                PaletteNodeId::VideoDropLateFrames,
                "Video",
                "Drop late video frames to maintain A/V sync",
                Some(on_off(s.settings.drop_late_frames)),
                None,
                "video drop late frames sync",
            ),
            PaletteEntry::drill(
                PaletteNodeId::VideoDefaultFit,
                "Video",
                "Default fit mode when opening new videos",
                Some(s.settings.default_fit_mode.clone()),
                None,
                "video default fit mode",
            ),
        ],

        Some(PaletteNodeId::Playback) => vec![
            PaletteEntry::action(
                "act-play-pause",
                "Play / Pause",
                "Playback",
                "Toggle media playback",
                PaletteAction::TogglePlayPause,
            )
            .with_shortcut("Space")
            .with_keywords("play pause resume toggle"),
            PaletteEntry::drill(
                PaletteNodeId::QueueActions,
                "Playback",
                "Jump to item, reorder, remove, clear, repeat, shuffle",
                Some(format!("{} items", s.queue.len())),
                None,
                "queue clear reorder move remove jump shuffle repeat up next",
            ),
            PaletteEntry::drill(
                PaletteNodeId::PlaybackSpeed,
                "Playback",
                "Change live playback speed multiplier or step faster/slower",
                Some(format!("{:.2}×", s.rate)),
                None,
                "playback speed rate fast slow 1.5x 2x faster slower",
            ),
            PaletteEntry::action(
                "act-speed-faster",
                "Speed Faster (+0.10×)",
                "Playback",
                "Increase live playback speed by 0.10×",
                PaletteAction::StepSpeed(0.10),
            )
            .with_shortcut("]")
            .with_keywords("speed faster increase rate"),
            PaletteEntry::action(
                "act-speed-slower",
                "Speed Slower (−0.10×)",
                "Playback",
                "Decrease live playback speed by 0.10×",
                PaletteAction::StepSpeed(-0.10),
            )
            .with_shortcut("[")
            .with_keywords("speed slower decrease rate"),
            PaletteEntry::action(
                "act-speed-reset",
                "Reset Playback Speed (1.00×)",
                "Playback",
                "Return playback speed to normal 1.00×",
                PaletteAction::SetSpeed(1.0),
            )
            .with_shortcut("=")
            .with_keywords("speed reset normal 1.0"),
            PaletteEntry::action(
                "act-resume-accept",
                "Continue from Saved Position",
                "Playback",
                if let Some(rp) = &s.resume_prompt {
                    format!("Jump to {}", format_time_ms(rp.position_ms))
                } else {
                    "Resume saved playback timestamp when available".into()
                },
                PaletteAction::AcceptResumePrompt,
            )
            .with_keywords("resume continue saved timestamp banner"),
            PaletteEntry::action(
                "act-reset-video-prefs",
                "Reset Saved Settings for Current Video",
                "Playback",
                "Clear remembered tracks, subtitle appearance, sync delays & transforms for this video",
                PaletteAction::ResetCurrentVideoPrefs,
            )
            .with_keywords("reset clear saved video preferences tracks subtitle appearance forget"),
            PaletteEntry::action(
                "act-resume-dismiss",
                "Dismiss Resume Banner / Start Over",
                "Playback",
                "Close the continue-watching prompt",
                PaletteAction::DismissResumePrompt,
            )
            .with_keywords("dismiss resume start over banner"),
            PaletteEntry::drill(
                PaletteNodeId::PlaybackJump,
                "Playback",
                "Jump backward, forward, or to start",
                None,
                None,
                "playback seek jump skip rewind forward",
            ),
            PaletteEntry::drill(
                PaletteNodeId::PlaybackRepeat,
                "Playback",
                "Repeat Off, Repeat All, or Repeat One",
                Some(s.repeat.label().into()),
                None,
                "playback repeat loop all one off",
            ),
            PaletteEntry::drill(
                PaletteNodeId::PlaybackShuffle,
                "Playback",
                "Shuffle upcoming items in queue",
                Some(on_off(s.shuffle)),
                None,
                "playback shuffle random queue",
            ),
            PaletteEntry::drill(
                PaletteNodeId::PlaybackAbLoop,
                "Playback",
                "Loop a custom A–B segment",
                Some(match (s.ab_loop_a, s.ab_loop_b) {
                    (Some(_), Some(_)) => "Active".into(),
                    (Some(_), None) => "Point A Set".into(),
                    _ => "Off".into(),
                }),
                None,
                "playback ab loop segment repeat",
            ),
            PaletteEntry::drill(
                PaletteNodeId::PlaybackSleepTimer,
                "Playback",
                "Automatically pause playback after a timer",
                Some(
                    s.sleep_timer_mins
                        .map(|m| format!("{m} min"))
                        .unwrap_or_else(|| "Off".into()),
                ),
                None,
                "playback sleep timer auto pause bed",
            ),
            PaletteEntry::action(
                "act-next-item",
                "Next Item in Queue",
                "Playback",
                "Skip to the next queued episode or track",
                PaletteAction::NextItem,
            )
            .with_keywords("next episode track queue skip"),
            PaletteEntry::action(
                "act-prev-item",
                "Previous Item in Queue",
                "Playback",
                "Restart or return to previous queued item",
                PaletteAction::PrevItem,
            )
            .with_keywords("previous back episode track queue"),
            PaletteEntry::action(
                "act-next-frame",
                "Step Next Frame",
                "Playback",
                "Advance video by a single frame",
                PaletteAction::NextFrame,
            )
            .with_shortcut("E")
            .with_keywords("frame step single next"),
            PaletteEntry::action(
                "act-prev-frame",
                "Step Previous Frame",
                "Playback",
                "Step video back by a single frame",
                PaletteAction::PrevFrame,
            )
            .with_keywords("frame step single previous"),
            PaletteEntry::action(
                "act-stop",
                "Stop Playback",
                "Playback",
                "Stop active playback and save resume position",
                PaletteAction::StopPlayback,
            )
            .with_keywords("stop halt playback"),
            PaletteEntry::drill(
                PaletteNodeId::PlaybackDefaultSpeed,
                "Playback",
                "Initial playback speed for newly opened files",
                Some(format!("{:.2}×", s.settings.default_playback_speed)),
                None,
                "playback default speed",
            ),
            PaletteEntry::drill(
                PaletteNodeId::PlaybackAutoQueue,
                "Playback",
                "Automatically queue sibling episodes in folder",
                Some(on_off(s.settings.auto_queue_folder_episodes)),
                None,
                "playback auto queue folder episodes",
            ),
            PaletteEntry::drill(
                PaletteNodeId::PlaybackResumePrompt,
                "Playback",
                "Show centered Continue from timestamp banner",
                Some(on_off(s.settings.resume_prompt_enabled)),
                None,
                "playback resume banner prompt continue",
            ),
            PaletteEntry::drill(
                PaletteNodeId::PlaybackPauseMinimize,
                "Playback",
                "Pause playback when window is minimized",
                Some(on_off(s.settings.pause_on_minimize)),
                None,
                "playback pause minimize",
            ),
        ],

        Some(PaletteNodeId::Library) => vec![
            PaletteEntry::drill(
                PaletteNodeId::LibraryMedia,
                "Library",
                "Search and play any video or audio file in your library",
                Some(format!("{} items", s.library_items.len())),
                None,
                "play library media video movie episode song file",
            ),
            PaletteEntry::drill(
                PaletteNodeId::LibraryEnqueue,
                "Library",
                "Add any video or audio file from your library to the queue",
                Some(format!("{} items", s.library_items.len())),
                None,
                "enqueue add queue library media video song",
            ),
            PaletteEntry::drill(
                PaletteNodeId::RecentMedia,
                "Library",
                "Continue watching or replay recent videos & music",
                Some(format!("{} recent", s.store.recent.len())),
                None,
                "recent continue watching listen again history resume",
            ),
            PaletteEntry::drill(
                PaletteNodeId::Playlists,
                "Library",
                "Open a playlist, add current media to playlist, or create new",
                Some(format!("{} playlists", s.store.playlists.len())),
                None,
                "playlists add current create open watchlist",
            ),
            PaletteEntry::drill(
                PaletteNodeId::SavedStreams,
                "Library",
                "Play a saved internet radio, HLS, or IPTV stream",
                Some(format!("{} streams", s.store.network_streams.len())),
                None,
                "network stream radio live play hls iptv",
            ),
            PaletteEntry::drill(
                PaletteNodeId::RemoveSavedStream,
                "Library",
                "Delete a saved network stream",
                None,
                None,
                "remove delete network stream",
            ),
            PaletteEntry::drill(
                PaletteNodeId::WatchedFolders,
                "Library",
                "Pin, unpin, browse, or remove watched library folders",
                Some(format!("{} folders", s.store.folders.len())),
                None,
                "watched folders pin unpin remove directory",
            ),
            PaletteEntry::drill(
                PaletteNodeId::LibrarySort,
                "Library",
                "Sort library by Name, Recently Modified, Unwatched, or Watched",
                Some(s.library_sort.label().into()),
                None,
                "sort order name date unwatched watched",
            ),
            PaletteEntry::drill(
                PaletteNodeId::LibraryViewStyle,
                "Library",
                "Switch Library layout between Grid and List",
                Some(match s.library_view_style {
                    LibraryViewStyle::Grid => "Grid".into(),
                    LibraryViewStyle::List => "List".into(),
                }),
                None,
                "grid list view layout style",
            ),
            PaletteEntry::action(
                "act-import-m3u",
                "Import .M3U / .M3U8 Playlist…",
                "Library",
                "Import IPTV or internet radio streams from an M3U playlist file",
                PaletteAction::ImportM3uFile,
            )
            .with_keywords("import m3u m3u8 iptv streams playlist"),
            PaletteEntry::action(
                "act-rescan-library",
                "Rescan Library Folders",
                "Library",
                "Refresh all watched media folders from disk",
                PaletteAction::RescanLibrary,
            )
            .with_keywords("rescan refresh scan folders library"),
            PaletteEntry::action(
                "act-browse-cur-folder",
                "Browse Current Folder in Library Sidebar",
                "Library",
                "Filter compact library drawer to the active file's folder",
                PaletteAction::BrowseCurrentFolderInLibrary,
            )
            .with_keywords("browse current folder sidebar filter"),
            PaletteEntry::action(
                "act-clear-folder-filter",
                "Clear Library Folder Filter",
                "Library",
                "Show all folders in the library view",
                PaletteAction::ClearLibraryFolderFilter,
            )
            .with_keywords("clear back folder filter library"),
            PaletteEntry::action(
                "act-clear-lib-search",
                "Clear Library Search Query",
                "Library",
                "Reset active library search bar text",
                PaletteAction::ClearLibrarySearch,
            )
            .with_keywords("clear reset library search"),
        ],

        Some(PaletteNodeId::Appearance) => vec![
            PaletteEntry::drill(
                PaletteNodeId::ThemeMode,
                "Appearance",
                "Switch between Dark, Light, or System appearance",
                Some(theme_label(s.settings.theme_mode).into()),
                None,
                "appearance theme dark light system mode",
            ),
            PaletteEntry::drill(
                PaletteNodeId::AppIcon,
                "Appearance",
                "Switch live macOS Dock icon between Auto, Dark, and Light",
                Some(icon_label(s.settings.app_icon_style).into()),
                None,
                "appearance app icon ansuz rune dock dark light auto",
            ),
            PaletteEntry::drill(
                PaletteNodeId::AccentColor,
                "Appearance",
                "Customize accent color across controls and seek bar",
                Some(s.settings.accent_hex.clone()),
                Some(subtitle_color_rgb(&s.settings.accent_hex)),
                "appearance accent color orange blue emerald violet crimson amber",
            ),
            PaletteEntry::drill(
                PaletteNodeId::AutoHideControls,
                "Appearance",
                "Fade player top and bottom bars during playback",
                Some(on_off(s.settings.auto_hide_controls)),
                None,
                "interface auto hide controls chrome bars",
            ),
            PaletteEntry::drill(
                PaletteNodeId::AutoHideDelay,
                "Appearance",
                "Delay before player controls fade away",
                Some(format!("{:.1} s", s.settings.auto_hide_delay_sec)),
                None,
                "interface auto hide delay seconds",
            ),
            PaletteEntry::drill(
                PaletteNodeId::ShowTopBarFullscreen,
                "Appearance",
                "Keep title and breadcrumb bar visible on hover in fullscreen",
                Some(on_off(s.settings.show_top_bar_in_fullscreen)),
                None,
                "interface top bar fullscreen",
            ),
            PaletteEntry::drill(
                PaletteNodeId::ShowOsdShortcuts,
                "Appearance",
                "Show pressed shortcut badges in OSD pills",
                Some(on_off(s.settings.show_osd_shortcuts)),
                None,
                "interface osd shortcuts badge",
            ),
            PaletteEntry::drill(
                PaletteNodeId::OpenOnHome,
                "Appearance",
                "Start on Home Library dashboard instead of empty player",
                Some(on_off(s.settings.open_on_home)),
                None,
                "general startup home library",
            ),
            PaletteEntry::drill(
                PaletteNodeId::RememberWindowSize,
                "Appearance",
                "Restore window dimensions on relaunch",
                Some(on_off(s.settings.remember_window_size)),
                None,
                "general remember window size",
            ),
            PaletteEntry::action(
                "act-toggle-ui",
                if s.ui_hidden { "Show Player UI" } else { "Hide Player UI" },
                "Appearance",
                "Toggle distraction-free chrome hiding",
                PaletteAction::ToggleUiHidden,
            )
            .with_shortcut("⌘⇧H")
            .with_keywords("hide show ui chrome clean minimal"),
            PaletteEntry::action(
                "act-toggle-fs",
                "Toggle Fullscreen",
                "Appearance",
                "Enter or exit macOS fullscreen mode",
                PaletteAction::ToggleFullscreen,
            )
            .with_shortcut("F")
            .with_keywords("fullscreen window maximize"),
        ],

        Some(PaletteNodeId::ControlsPrivacy) => vec![
            PaletteEntry::drill(
                PaletteNodeId::ShortSeekJump,
                "Controls",
                "Seconds jumped on Left/Right arrow press",
                Some(format!("{} s", s.settings.short_jump_sec)),
                None,
                "controls short seek jump arrow",
            ),
            PaletteEntry::drill(
                PaletteNodeId::LongSeekJump,
                "Controls",
                "Seconds jumped on Shift + Left/Right arrow",
                Some(format!("{} s", s.settings.long_jump_sec)),
                None,
                "controls long seek jump shift arrow",
            ),
            PaletteEntry::drill(
                PaletteNodeId::DoubleClickFullscreen,
                "Controls",
                "Toggle fullscreen when double-clicking video",
                Some(on_off(s.settings.double_click_fullscreen)),
                None,
                "controls double click fullscreen",
            ),
            PaletteEntry::drill(
                PaletteNodeId::ScrollWheelVolume,
                "Controls",
                "Use scroll wheel / trackpad over video to change volume",
                Some(on_off(s.settings.scroll_wheel_volume)),
                None,
                "controls scroll wheel trackpad volume",
            ),
            PaletteEntry::drill(
                PaletteNodeId::SaveRecentHistory,
                "Privacy",
                "Track recently played items for Home dashboard",
                Some(on_off(s.settings.save_recent_history)),
                None,
                "privacy save recent history",
            ),
            PaletteEntry::drill(
                PaletteNodeId::SaveResumePositions,
                "Privacy",
                "Store playback timestamps locally for resume",
                Some(on_off(s.settings.save_resume_positions)),
                None,
                "privacy resume positions timestamps",
            ),
            PaletteEntry::drill(
                PaletteNodeId::AllowMetadataNetwork,
                "Privacy",
                "Allow libVLC to fetch remote cover art or metadata",
                Some(on_off(s.settings.allow_metadata_network)),
                None,
                "privacy metadata network cover art",
            ),
            PaletteEntry::action(
                "act-clear-history",
                "Clear Local Watch History",
                "Privacy",
                "Erase recent items and saved resume timestamps",
                PaletteAction::ClearWatchHistory,
            )
            .with_keywords("privacy clear watch history erase recent"),
            PaletteEntry::action(
                "act-open-hotkeys",
                "Keyboard Shortcuts Reference",
                "Controls",
                "View all keyboard bindings",
                PaletteAction::OpenHotkeysDialog,
            )
            .with_shortcut("⌘/")
            .with_keywords("keyboard shortcuts hotkeys bindings help"),
        ],

        Some(PaletteNodeId::NetworkPerformance) => vec![
            PaletteEntry::drill(
                PaletteNodeId::NetworkCache,
                "Network",
                "Pre-buffer duration for HTTP, HLS, and RTSP streams",
                Some(format!("{} ms", s.settings.network_cache_ms)),
                None,
                "network cache buffer ms hls rtsp stream",
            ),
            PaletteEntry::drill(
                PaletteNodeId::PreferIpv4,
                "Network",
                "Prefer IPv4 resolution for dual-stack streams",
                Some(on_off(s.settings.prefer_ipv4)),
                None,
                "network ipv4 iptv stream",
            ),
            PaletteEntry::drill(
                PaletteNodeId::DecodingThreads,
                "Performance",
                "CPU threads used for software decoding (0 = Auto)",
                Some(if s.settings.decoding_threads == 0 {
                    "Auto (0)".into()
                } else {
                    s.settings.decoding_threads.to_string()
                }),
                None,
                "performance decoding threads cpu cores",
            ),
            PaletteEntry::drill(
                PaletteNodeId::SkipH264LoopFilter,
                "Performance",
                "Skip H.264 deblocking loop filter for speed",
                Some(s.settings.skip_h264_loop_filter.clone()),
                None,
                "performance skip h264 loop filter",
            ),
            PaletteEntry::drill(
                PaletteNodeId::RealtimePriority,
                "Performance",
                "Prioritize media decoder threads during heavy system load",
                Some(on_off(s.settings.realtime_priority)),
                None,
                "performance realtime priority",
            ),
            PaletteEntry::drill(
                PaletteNodeId::AutoScanFolders,
                "Library",
                "Refresh watched folders in background on launch",
                Some(on_off(s.settings.auto_scan_folders)),
                None,
                "library auto scan folders startup",
            ),
            PaletteEntry::drill(
                PaletteNodeId::HideWatched,
                "Library",
                "Hide watched items by default in Library views",
                Some(on_off(s.settings.hide_watched_by_default)),
                None,
                "library hide watched",
            ),
            PaletteEntry::action(
                "act-reset-prefs",
                "Reset All Preferences to Defaults",
                "General",
                "Restore factory settings for appearance, playback, and subtitles",
                PaletteAction::ResetAllPreferences,
            )
            .with_keywords("reset defaults factory preferences settings"),
        ],

        Some(PaletteNodeId::Navigation) => vec![
            PaletteEntry::action(
                "act-open-file",
                "Open Media File…",
                "File",
                "Choose a local video or audio file",
                PaletteAction::OpenMediaFile,
            )
            .with_shortcut("⌘O")
            .with_keywords("open file video movie audio"),
            PaletteEntry::action(
                "act-add-folder",
                "Add Folder to Library…",
                "File",
                "Scan a folder into your Ansuz media library",
                PaletteAction::AddLibraryFolder,
            )
            .with_shortcut("⌘⇧O")
            .with_keywords("add folder directory library scan"),
            PaletteEntry::action(
                "act-open-stream",
                "Open Network Stream…",
                "File",
                "Play an HTTP, HLS (.m3u8), or RTSP URL",
                PaletteAction::OpenNetworkStreamDialog,
            )
            .with_shortcut("⌘N")
            .with_keywords("open stream url hls rtsp radio network"),
            PaletteEntry::action(
                "act-new-playlist",
                "New Playlist…",
                "Library",
                "Create a new custom playlist",
                PaletteAction::OpenNewPlaylistDialog,
            )
            .with_keywords("new create playlist"),
            PaletteEntry::action(
                "act-view-home",
                "Go to Home Library",
                "Navigation",
                "Switch to Continue Watching & media library",
                PaletteAction::SwitchView(ViewMode::Home),
            )
            .with_shortcut("⌘1")
            .with_active(s.view_mode == ViewMode::Home)
            .with_keywords("home library dashboard browse"),
            PaletteEntry::action(
                "act-view-player",
                "Go to Player Stage",
                "Navigation",
                "Switch to active video playback stage",
                PaletteAction::SwitchView(ViewMode::Player),
            )
            .with_shortcut("⌘1")
            .with_active(s.view_mode == ViewMode::Player)
            .with_keywords("player stage watch video"),
            PaletteEntry::action(
                "act-toggle-pip",
                if s.always_on_top {
                    "Exit Compact PiP Mode (Standard Size)"
                } else {
                    "Enter Compact PiP Mode (520×310)"
                },
                "Window",
                "Toggle compact Picture-in-Picture window layout",
                PaletteAction::ToggleCompactPip,
            )
            .with_active(s.always_on_top)
            .with_keywords("pip compact mini picture in picture float window resize"),
            PaletteEntry::action(
                "act-toggle-settings",
                if s.settings_open {
                    "Close Settings Modal"
                } else {
                    "Open Settings…"
                },
                "Navigation",
                "Toggle the 12-category Settings modal",
                PaletteAction::ToggleSettingsModal,
            )
            .with_shortcut("⌘,")
            .with_keywords("settings preferences options modal"),
            PaletteEntry::action(
                "act-toggle-settings-adv",
                "Toggle Settings Advanced Options",
                "Navigation",
                "Expand or collapse Advanced Options inside Settings",
                PaletteAction::ToggleSettingsAdvanced,
            )
            .with_keywords("settings advanced options expand collapse"),
            PaletteEntry::drill(
                PaletteNodeId::QuickPopovers,
                "Navigation",
                "Open App Menu, Quick Audio, or Quick Subtitles popover",
                None,
                None,
                "popover menu audio subtitles quick",
            ),
            PaletteEntry::action(
                "act-toggle-pin-controls",
                if s.controls_pinned_visible {
                    "Unpin Player Controls (Allow Auto-Hide)"
                } else {
                    "Pin Player Controls Always Visible"
                },
                "Window",
                "Keep player chrome pinned visible regardless of pointer stillness",
                PaletteAction::TogglePinControls,
            )
            .with_active(s.controls_pinned_visible)
            .with_keywords("pin unpin controls chrome visible"),
            PaletteEntry::action(
                "act-dismiss-error",
                "Dismiss Playback Error Banner",
                "Window",
                "Clear active error notification banner",
                PaletteAction::DismissErrorBanner,
            )
            .with_keywords("dismiss clear error banner notification"),
            PaletteEntry::drill(
                PaletteNodeId::LibrarySection,
                "Navigation",
                "Jump directly to Home, Videos, Music, Network, Playlists, or Recent",
                None,
                None,
                "library section videos music network playlists recent",
            ),
            PaletteEntry::drill(
                PaletteNodeId::InspectorPanel,
                "Navigation",
                "Open Subtitles, Audio, Video, or Playback inspector tab",
                Some(
                    s.inspector_tab
                        .map(|t| t.label().into())
                        .unwrap_or_else(|| "Closed".into()),
                ),
                None,
                "inspector sidebar panel subtitles audio video playback",
            ),
            PaletteEntry::drill(
                PaletteNodeId::SettingsCategory,
                "Navigation",
                "Jump straight into any of the 12 Settings sections",
                None,
                None,
                "open settings preferences category panel",
            ),
            PaletteEntry::action(
                "act-toggle-compact-lib",
                "Toggle Compact Library Sidebar",
                "Navigation",
                "Show or hide the in-player folder drawer",
                PaletteAction::ToggleCompactLibrary,
            )
            .with_shortcut("⌘L")
            .with_keywords("compact library sidebar drawer"),
            PaletteEntry::action(
                "act-toggle-queue",
                "Toggle Queue Drawer",
                "Navigation",
                "Show or hide the playback queue sidebar",
                PaletteAction::ToggleQueue,
            )
            .with_shortcut("⌘U")
            .with_keywords("queue drawer up next"),
        ],

        // ── Subtitle Deep Leaves ────────────────────────────────────────────
        Some(PaletteNodeId::SubtitleTrack) => {
            let mut out = Vec::new();
            let none_selected = !s.subtitle_tracks.iter().any(|t| t.selected);
            out.push(
                PaletteEntry::action(
                    "sub-track-off",
                    "Off (No Subtitles)",
                    "Subtitle › Subtitle Track",
                    "Disable subtitle overlay",
                    PaletteAction::SelectSubtitleTrack(None),
                )
                .with_index(0)
                .with_active(none_selected)
                .with_keywords("0 off none disable subtitles"),
            );
            for (i, tr) in s.subtitle_tracks.iter().enumerate() {
                let num = i + 1;
                let detail = match &tr.language {
                    Some(lang) if !lang.is_empty() => format!("{} · {}", tr.codec, lang),
                    _ => tr.codec.clone(),
                };
                out.push(
                    PaletteEntry::action(
                        format!("sub-track-{}", tr.id),
                        tr.name.clone(),
                        "Subtitle › Subtitle Track",
                        detail,
                        PaletteAction::SelectSubtitleTrack(Some(tr.id.clone())),
                    )
                    .with_index(num)
                    .with_active(tr.selected)
                    .with_keywords(format!("{num} track {num} {} {}", tr.name, tr.codec)),
                );
            }
            out.push(
                PaletteEntry::action(
                    "sub-track-load",
                    "Load External Subtitle File…",
                    "Subtitle › Subtitle Track",
                    "Browse for .srt, .ass, or .vtt",
                    PaletteAction::LoadSubtitleFile,
                )
                .with_keywords("add load file srt ass vtt"),
            );
            out
        }

        Some(PaletteNodeId::SubtitleColor) => SUBTITLE_COLOR_PRESETS
            .iter()
            .map(|p| {
                let on = s.settings.subtitle_color.eq_ignore_ascii_case(p.name);
                PaletteEntry::action(
                    format!("sub-color-{}", p.name.to_ascii_lowercase()),
                    p.name,
                    "Subtitle › Color",
                    format!("{} · freetype subtitle text color", p.hex),
                    PaletteAction::SetSubtitleColor(p.name),
                )
                .with_swatch(p.rgb)
                .with_active(on)
                .with_keywords(format!(
                    "subtitle color colour {} {}",
                    p.name.to_ascii_lowercase(),
                    p.hex.to_ascii_lowercase()
                ))
            })
            .collect(),

        Some(PaletteNodeId::SubtitleSize) => [
            ("50% (Tiny)", 0.50f32),
            ("75% (Small)", 0.75),
            ("100% (Medium)", 1.00),
            ("125%", 1.25),
            ("135% (Large)", 1.35),
            ("175% (XL)", 1.75),
            ("200%", 2.00),
            ("250% (Max)", 2.50),
        ]
        .into_iter()
        .map(|(lbl, val)| {
            PaletteEntry::action(
                format!("sub-scale-{}", (val * 100.0) as i32),
                lbl,
                "Subtitle › Size / Scale",
                "Set live subtitle text scale",
                PaletteAction::SetSubtitleScale(val),
            )
            .with_active((s.sub_scale - val).abs() < 0.04)
            .with_keywords(format!("subtitle size scale {lbl}"))
        })
        .collect(),

        Some(PaletteNodeId::SubtitleDelay) => {
            let mut out = vec![
                PaletteEntry::action(
                    "sub-delay-step-m50",
                    "Earlier (−50 ms)",
                    "Subtitle › Delay",
                    "Nudge subtitles 50 ms earlier",
                    PaletteAction::StepSubtitleDelayMs(-50),
                )
                .with_shortcut("G")
                .with_keywords("subtitle delay earlier minus -50"),
                PaletteEntry::action(
                    "sub-delay-step-p50",
                    "Later (+50 ms)",
                    "Subtitle › Delay",
                    "Nudge subtitles 50 ms later",
                    PaletteAction::StepSubtitleDelayMs(50),
                )
                .with_shortcut("H")
                .with_keywords("subtitle delay later plus +50"),
                PaletteEntry::action(
                    "sub-delay-step-m100",
                    "Earlier (−100 ms)",
                    "Subtitle › Delay",
                    "Nudge subtitles 100 ms earlier",
                    PaletteAction::StepSubtitleDelayMs(-100),
                ),
                PaletteEntry::action(
                    "sub-delay-step-p100",
                    "Later (+100 ms)",
                    "Subtitle › Delay",
                    "Nudge subtitles 100 ms later",
                    PaletteAction::StepSubtitleDelayMs(100),
                ),
            ];
            for (lbl, ms) in [
                ("-1000 ms (-1.0 s)", -1000i64),
                ("-500 ms", -500),
                ("-250 ms", -250),
                ("-100 ms", -100),
                ("-50 ms", -50),
                ("0 ms (Reset)", 0),
                ("+50 ms", 50),
                ("+100 ms", 100),
                ("+250 ms", 250),
                ("+500 ms", 500),
                ("+1000 ms (+1.0 s)", 1000),
            ] {
                out.push(
                    PaletteEntry::action(
                        format!("sub-delay-{ms}"),
                        lbl,
                        "Subtitle › Delay",
                        "Set subtitle synchronization delay",
                        PaletteAction::SetSubtitleDelayMs(ms),
                    )
                    .with_active(s.sub_delay_ms == ms)
                    .with_keywords(format!("subtitle delay sync {lbl}")),
                );
            }
            out
        }

        Some(PaletteNodeId::SubtitleOutline) => [
            ("None", "No text outline"),
            ("Thin", "Subtle 2 px dark outline"),
            ("Normal", "Balanced 4 px dark outline"),
            ("Thick", "Heavy 6 px high-contrast outline"),
        ]
        .into_iter()
        .map(|(lbl, desc)| {
            PaletteEntry::action(
                format!("sub-outline-{}", lbl.to_ascii_lowercase()),
                lbl,
                "Subtitle › Outline Thickness",
                desc,
                PaletteAction::SetSubtitleOutline(lbl),
            )
            .with_active(s.settings.subtitle_outline_thickness.eq_ignore_ascii_case(lbl))
            .with_keywords(format!("subtitle outline border {lbl}"))
        })
        .collect(),

        Some(PaletteNodeId::SubtitleBgOpacity) => [
            ("0% (Transparent)", 0),
            ("25% (Subtle)", 25),
            ("50% (Semi-Transparent)", 50),
            ("75% (Dark Box)", 75),
            ("100% (Opaque Box)", 100),
        ]
        .into_iter()
        .map(|(lbl, pct)| {
            PaletteEntry::action(
                format!("sub-bg-{pct}"),
                lbl,
                "Subtitle › Background Opacity",
                "Backdrop opacity behind subtitle text",
                PaletteAction::SetSubtitleBgOpacity(pct),
            )
            .with_active(s.settings.subtitle_bg_opacity == pct)
            .with_keywords(format!("subtitle background opacity box {pct}%"))
        })
        .collect(),

        Some(PaletteNodeId::SubtitleBold) => bool_choices(
            "sub-bold",
            "Subtitle › Bold Text",
            s.settings.subtitle_bold,
            "Render subtitles in bold weight",
            "Use regular subtitle font weight",
            PaletteAction::SetSubtitleBold(true),
            PaletteAction::SetSubtitleBold(false),
        ),

        Some(PaletteNodeId::SubtitleLanguage) => {
            ["English", "Japanese", "Spanish", "French", "German", "Korean", "Off"]
                .into_iter()
                .map(|lang| {
                    PaletteEntry::action(
                        format!("sub-lang-{}", lang.to_ascii_lowercase()),
                        lang,
                        "Subtitle › Default Language",
                        "Preferred automatic subtitle track language",
                        PaletteAction::SetSubtitleLanguage(lang),
                    )
                    .with_active(s.settings.default_subtitle_lang.eq_ignore_ascii_case(lang))
                    .with_keywords(format!("subtitle language {lang}"))
                })
                .collect()
        }

        Some(PaletteNodeId::SubtitleAutoDetect) => SubtitleAutoDetect::ALL
            .iter()
            .copied()
            .map(|opt| {
                PaletteEntry::action(
                    format!("sub-detect-{opt:?}"),
                    opt.label(),
                    "Subtitle › Auto-Detection Precision",
                    "Folder subtitle matching rule",
                    PaletteAction::SetSubtitleAutoDetect(opt),
                )
                .with_active(s.settings.subtitle_auto_detect == opt)
                .with_keywords(format!("subtitle auto detect {}", opt.label()))
            })
            .collect(),

        // ── Audio Deep Leaves ───────────────────────────────────────────────
        Some(PaletteNodeId::AudioTrack) => {
            let mut out = Vec::new();
            for (i, tr) in s.audio_tracks.iter().enumerate() {
                let num = i + 1;
                let detail = if tr.sample_rate > 0 {
                    format!(
                        "{} · {} ch · {:.1} kHz",
                        tr.codec,
                        tr.channels,
                        tr.sample_rate as f32 / 1000.0
                    )
                } else {
                    tr.codec.clone()
                };
                out.push(
                    PaletteEntry::action(
                        format!("audio-track-{}", tr.id),
                        tr.name.clone(),
                        "Audio › Audio Track",
                        detail,
                        PaletteAction::SelectAudioTrack(Some(tr.id.clone())),
                    )
                    .with_index(num)
                    .with_active(tr.selected)
                    .with_keywords(format!(
                        "{num} track {num} audio track {num} {} {}",
                        tr.name, tr.codec
                    )),
                );
            }
            let none_on = !s.audio_tracks.iter().any(|t| t.selected);
            out.push(
                PaletteEntry::action(
                    "audio-track-off",
                    "Off (Disable Audio Track)",
                    "Audio › Audio Track",
                    "Unselect all audio tracks",
                    PaletteAction::SelectAudioTrack(None),
                )
                .with_index(0)
                .with_active(none_on)
                .with_keywords("0 off disable none audio track"),
            );
            out
        }

        Some(PaletteNodeId::AudioDevice) => {
            if s.audio_devices.is_empty() {
                vec![PaletteEntry::action(
                    "audio-dev-none",
                    "System Default Output",
                    "Audio › Output Device",
                    "No alternate devices reported by CoreAudio yet",
                    PaletteAction::SelectAudioDevice(String::new()),
                )
                .with_active(true)]
            } else {
                s.audio_devices
                    .iter()
                    .enumerate()
                    .map(|(i, dev)| {
                        let num = i + 1;
                        let on = s.active_audio_device.as_deref() == Some(dev.id.as_str());
                        PaletteEntry::action(
                            format!("audio-dev-{}", dev.id),
                            dev.description.clone(),
                            "Audio › Output Device",
                            dev.id.clone(),
                            PaletteAction::SelectAudioDevice(dev.id.clone()),
                        )
                        .with_index(num)
                        .with_active(on)
                        .with_keywords(format!("{num} device {} {}", dev.description, dev.id))
                    })
                    .collect()
            }
        }

        Some(PaletteNodeId::AudioOutputModule) => [
            (
                "AVSampleBuffer",
                "avsamplebuffer",
                "Modern macOS Spatial Audio & AirPods renderer (recommended)",
            ),
            ("AUHAL", "auhal", "Classic macOS CoreAudio HAL output"),
            ("Auto", "any", "Let libVLC choose automatically"),
        ]
        .into_iter()
        .map(|(lbl, val, desc)| {
            PaletteEntry::action(
                format!("aout-{val}"),
                lbl,
                "Audio › Output Module",
                desc,
                PaletteAction::SetAudioOutputModule(lbl, val),
            )
            .with_active(s.settings.audio_output_module == val)
            .with_keywords(format!("audio output module {lbl} {val}"))
        })
        .collect(),

        Some(PaletteNodeId::AudioVolume) => {
            let mut out = vec![
                PaletteEntry::action(
                    "vol-mute-toggle",
                    if s.muted { "Unmute Audio" } else { "Mute Audio" },
                    "Audio › Volume",
                    "Toggle audio mute",
                    PaletteAction::ToggleMute,
                )
                .with_shortcut("M")
                .with_active(s.muted)
                .with_keywords("mute unmute silent"),
                PaletteEntry::action(
                    "vol-step-up",
                    "Volume Up (+5%)",
                    "Audio › Volume",
                    "Increase playback volume by 5%",
                    PaletteAction::StepVolume(5),
                )
                .with_shortcut("↑")
                .with_keywords("volume up louder increase +5"),
                PaletteEntry::action(
                    "vol-step-down",
                    "Volume Down (−5%)",
                    "Audio › Volume",
                    "Decrease playback volume by 5%",
                    PaletteAction::StepVolume(-5),
                )
                .with_shortcut("↓")
                .with_keywords("volume down quieter decrease -5"),
            ];
            let max_v = if s.settings.allow_volume_boost_200 { 200 } else { 100 };
            for pct in [0, 25, 50, 75, 100, 125, 150, 175, 200] {
                if pct <= max_v {
                    out.push(
                        PaletteEntry::action(
                            format!("vol-{pct}"),
                            format!("{pct}%"),
                            "Audio › Volume",
                            if pct > 100 {
                                "Software volume boost"
                            } else if pct == 100 {
                                "Unity gain (100%)"
                            } else {
                                "Set playback volume"
                            },
                            PaletteAction::SetVolume(pct),
                        )
                        .with_active(!s.muted && s.volume == pct)
                        .with_keywords(format!("volume {pct} {pct}%")),
                    );
                }
            }
            out
        }

        Some(PaletteNodeId::AudioDelay) => {
            let mut out = vec![
                PaletteEntry::action(
                    "audio-delay-step-m50",
                    "Earlier (−50 ms)",
                    "Audio › Audio Delay",
                    "Nudge audio 50 ms earlier",
                    PaletteAction::StepAudioDelayMs(-50),
                )
                .with_shortcut("J")
                .with_keywords("audio delay earlier -50"),
                PaletteEntry::action(
                    "audio-delay-step-p50",
                    "Later (+50 ms)",
                    "Audio › Audio Delay",
                    "Nudge audio 50 ms later",
                    PaletteAction::StepAudioDelayMs(50),
                )
                .with_shortcut("K")
                .with_keywords("audio delay later +50"),
            ];
            for (lbl, ms) in [
                ("-500 ms", -500i64),
                ("-250 ms", -250),
                ("-100 ms", -100),
                ("-50 ms", -50),
                ("0 ms (Reset)", 0),
                ("+50 ms", 50),
                ("+100 ms", 100),
                ("+250 ms", 250),
                ("+500 ms", 500),
            ] {
                out.push(
                    PaletteEntry::action(
                        format!("audio-delay-{ms}"),
                        lbl,
                        "Audio › Audio Delay",
                        "Set audio lip-sync delay",
                        PaletteAction::SetAudioDelayMs(ms),
                    )
                    .with_active(s.audio_delay_ms == ms)
                    .with_keywords(format!("audio delay sync {lbl}")),
                );
            }
            out
        }

        Some(PaletteNodeId::AudioEqualizer) => {
            let mut out = vec![
                PaletteEntry::action(
                    "eq-toggle",
                    if s.eq_enabled {
                        "Disable Equalizer"
                    } else {
                        "Enable Equalizer"
                    },
                    "Audio › Equalizer Preset",
                    "Toggle 10-band graphic equalizer",
                    PaletteAction::ToggleEqualizer,
                )
                .with_active(s.eq_enabled)
                .with_keywords("equalizer eq toggle enable disable"),
                PaletteEntry::drill(
                    PaletteNodeId::AudioEqPreamp,
                    "Audio › Equalizer Preset",
                    "Adjust equalizer master preamp gain (dB)",
                    Some(format!("{:+.1} dB", s.eq_preamp)),
                    None,
                    "equalizer preamp gain db boost cut",
                ),
                PaletteEntry::action(
                    "eq-reset",
                    "Reset Equalizer to Flat",
                    "Audio › Equalizer Preset",
                    "Zero preamp and all 10 frequency bands",
                    PaletteAction::ResetEqualizer,
                )
                .with_keywords("equalizer eq reset flat zero"),
                PaletteEntry::action(
                    "audio-refresh-devs",
                    "Refresh Audio Output Devices",
                    "Audio",
                    "Re-query macOS CoreAudio output devices",
                    PaletteAction::RefreshAudioDevices,
                )
                .with_keywords("refresh rescan audio output devices airpods"),
            ];
            for preset in FRIENDLY_EQ_PRESETS {
                out.push(
                    PaletteEntry::action(
                        format!("eq-{}", preset.name.to_ascii_lowercase()),
                        preset.name,
                        "Audio › Equalizer Preset",
                        format!("Preamp {:+.1} dB", preset.preamp),
                        PaletteAction::ApplyEqPreset(preset.name),
                    )
                    .with_active(s.eq_enabled && s.eq_preset == preset.name)
                    .with_keywords(format!("equalizer eq preset {}", preset.name)),
                );
            }
            out
        }

        Some(PaletteNodeId::AudioEqPreamp) => [-6.0f32, -3.0, 0.0, 3.0, 6.0]
            .into_iter()
            .map(|db| {
                PaletteEntry::action(
                    format!("eq-preamp-{db:+.0}"),
                    if db.abs() < 0.05 {
                        "0.0 dB (Neutral)".into()
                    } else {
                        format!("{db:+.1} dB")
                    },
                    "Audio › Equalizer Preset › Equalizer Preamp",
                    "Set equalizer preamp level",
                    PaletteAction::SetEqPreamp(db),
                )
                .with_active(s.eq_enabled && (s.eq_preamp - db).abs() < 0.2)
            })
            .collect(),

        Some(PaletteNodeId::AudioStartupVolume) => [75, 100, 125]
            .into_iter()
            .map(|v| {
                PaletteEntry::action(
                    format!("startup-vol-{v}"),
                    format!("{v}%"),
                    "Audio › Startup Volume",
                    "Initial volume on app launch",
                    PaletteAction::SetStartupVolume(v),
                )
                .with_active(s.settings.default_volume == v)
            })
            .collect(),

        Some(PaletteNodeId::AudioBoost200) => bool_choices(
            "audio-boost-200",
            "Audio › 200% Volume Boost",
            s.settings.allow_volume_boost_200,
            "Allow amplifying volume up to 200%",
            "Cap volume slider at 100%",
            PaletteAction::SetAllowVolumeBoost200(true),
            PaletteAction::SetAllowVolumeBoost200(false),
        ),

        Some(PaletteNodeId::AudioTimeStretch) => bool_choices(
            "audio-time-stretch",
            "Audio › Pitch-Preserving Time Stretch",
            s.settings.audio_time_stretch,
            "Keep voice pitch natural at faster/slower speeds",
            "Allow pitch shift when changing speed",
            PaletteAction::SetAudioTimeStretch(true),
            PaletteAction::SetAudioTimeStretch(false),
        ),

        // ── Video Deep Leaves ───────────────────────────────────────────────
        Some(PaletteNodeId::VideoTrack) => {
            let mut out = Vec::new();
            for (i, tr) in s.video_tracks.iter().enumerate() {
                let num = i + 1;
                let detail = if tr.width > 0 && tr.height > 0 {
                    format!("{} · {}×{}", tr.codec, tr.width, tr.height)
                } else {
                    tr.codec.clone()
                };
                out.push(
                    PaletteEntry::action(
                        format!("video-track-{}", tr.id),
                        tr.name.clone(),
                        "Video › Video Track",
                        detail,
                        PaletteAction::SelectVideoTrack(Some(tr.id.clone())),
                    )
                    .with_index(num)
                    .with_active(tr.selected)
                    .with_keywords(format!("{num} video track {num} {} {}", tr.name, tr.codec)),
                );
            }
            let none_on = !s.video_tracks.iter().any(|t| t.selected);
            out.push(
                PaletteEntry::action(
                    "video-track-off",
                    "Off (Audio Only)",
                    "Video › Video Track",
                    "Disable video output track",
                    PaletteAction::SelectVideoTrack(None),
                )
                .with_index(0)
                .with_active(none_on),
            );
            out
        }

        Some(PaletteNodeId::VideoFit) => [
            (VideoFitMode::Fit, "Preserve full frame inside window"),
            (VideoFitMode::Fill, "Scale to fill window edges"),
            (VideoFitMode::Original, "Display at native 1:1 scale"),
        ]
        .into_iter()
        .map(|(mode, desc)| {
            PaletteEntry::action(
                format!("video-fit-{mode:?}"),
                mode.label(),
                "Video › Fit Mode",
                desc,
                PaletteAction::SetVideoFit(mode),
            )
            .with_active(s.video_fit == mode)
        })
        .collect(),

        Some(PaletteNodeId::VideoAspect) => ["Default", "16:9", "16:10", "21:9", "4:3", "1:1"]
            .into_iter()
            .map(|ar| {
                PaletteEntry::action(
                    format!("aspect-{ar}"),
                    ar,
                    "Video › Aspect Ratio",
                    "Force display aspect ratio",
                    PaletteAction::SetAspectRatio(ar),
                )
                .with_active(s.aspect_ratio == ar)
            })
            .collect(),

        Some(PaletteNodeId::VideoCrop) => ["Default", "16:9", "21:9", "4:3", "1:1"]
            .into_iter()
            .map(|cr| {
                PaletteEntry::action(
                    format!("crop-{cr}"),
                    cr,
                    "Video › Crop Ratio",
                    "Crop video edges to aspect ratio",
                    PaletteAction::SetCropRatio(cr),
                )
                .with_active(s.crop_ratio == cr)
            })
            .collect(),

        Some(PaletteNodeId::VideoRotate) => [0, 90, 180, 270]
            .into_iter()
            .map(|deg| {
                PaletteEntry::action(
                    format!("rotate-{deg}"),
                    format!("{deg}°"),
                    "Video › Rotation",
                    "Rotate video orientation",
                    PaletteAction::SetVideoRotate(deg),
                )
                .with_active(s.video_rotate_deg == deg)
            })
            .collect(),

        Some(PaletteNodeId::VideoFlip) => [
            (VideoFlip::None, "None (Normal)"),
            (VideoFlip::Horizontal, "Horizontal Mirror"),
            (VideoFlip::Vertical, "Vertical Flip"),
        ]
        .into_iter()
        .map(|(f, lbl)| {
            PaletteEntry::action(
                format!("flip-{f:?}"),
                lbl,
                "Video › Flip",
                "Flip video canvas",
                PaletteAction::SetVideoFlip(f),
            )
            .with_active(s.video_flip == f)
        })
        .collect(),

        Some(PaletteNodeId::VideoAdjust) => vec![
            PaletteEntry::action(
                "vadj-toggle",
                if s.video_adjust.enabled {
                    "Disable Color Adjustments"
                } else {
                    "Enable Color Adjustments"
                },
                "Video › Color Adjustments",
                "Toggle live brightness, contrast, saturation, and gamma filters",
                PaletteAction::ToggleVideoAdjust,
            )
            .with_active(s.video_adjust.enabled),
            PaletteEntry::drill(
                PaletteNodeId::VideoBrightness,
                "Video › Color Adjustments",
                "Adjust video brightness",
                Some(format!("{:.2}", s.video_adjust.brightness)),
                None,
                "video brightness luminance light dark",
            ),
            PaletteEntry::drill(
                PaletteNodeId::VideoContrast,
                "Video › Color Adjustments",
                "Adjust video contrast",
                Some(format!("{:.2}", s.video_adjust.contrast)),
                None,
                "video contrast punch",
            ),
            PaletteEntry::drill(
                PaletteNodeId::VideoSaturation,
                "Video › Color Adjustments",
                "Adjust color saturation (0.0 = grayscale)",
                Some(format!("{:.2}", s.video_adjust.saturation)),
                None,
                "video saturation color vivid grayscale black white",
            ),
            PaletteEntry::drill(
                PaletteNodeId::VideoGamma,
                "Video › Color Adjustments",
                "Adjust midtone gamma curve",
                Some(format!("{:.2}", s.video_adjust.gamma)),
                None,
                "video gamma midtones",
            ),
            PaletteEntry::drill(
                PaletteNodeId::VideoHue,
                "Video › Color Adjustments",
                "Rotate color hue angle (−180° to +180°)",
                Some(format!("{:+.0}°", s.video_adjust.hue)),
                None,
                "video hue tint color angle",
            ),
            PaletteEntry::action(
                "vadj-reset",
                "Reset Color Adjustments",
                "Video › Color Adjustments",
                "Restore neutral 1.0 brightness, contrast, saturation, gamma, and 0° hue",
                PaletteAction::ResetVideoAdjust,
            ),
            PaletteEntry::action(
                "video-reset-all",
                "Reset All Video Transforms & Filters",
                "Video",
                "Reset fit, aspect, crop, rotation, flip, and color adjustments",
                PaletteAction::ResetAllVideoTransforms,
            )
            .with_keywords("reset video all transform flip rotate crop aspect filter"),
        ],

        Some(PaletteNodeId::VideoBrightness) => [0.75f32, 0.90, 1.00, 1.15, 1.30]
            .into_iter()
            .map(|v| {
                PaletteEntry::action(
                    format!("vbright-{v:.2}"),
                    if (v - 1.0).abs() < 0.01 {
                        "1.00 (Default)".into()
                    } else {
                        format!("{v:.2}")
                    },
                    "Video › Color Adjustments › Brightness",
                    "Set video brightness level",
                    PaletteAction::SetVideoBrightness(v),
                )
                .with_active(s.video_adjust.enabled && (s.video_adjust.brightness - v).abs() < 0.03)
            })
            .collect(),

        Some(PaletteNodeId::VideoContrast) => [0.80f32, 0.90, 1.00, 1.15, 1.35]
            .into_iter()
            .map(|v| {
                PaletteEntry::action(
                    format!("vcontrast-{v:.2}"),
                    if (v - 1.0).abs() < 0.01 {
                        "1.00 (Default)".into()
                    } else {
                        format!("{v:.2}")
                    },
                    "Video › Color Adjustments › Contrast",
                    "Set video contrast level",
                    PaletteAction::SetVideoContrast(v),
                )
                .with_active(s.video_adjust.enabled && (s.video_adjust.contrast - v).abs() < 0.03)
            })
            .collect(),

        Some(PaletteNodeId::VideoSaturation) => [
            ("0.00 (Grayscale)", 0.00f32),
            ("0.75 (Muted)", 0.75),
            ("1.00 (Default)", 1.00),
            ("1.25 (Vivid)", 1.25),
            ("1.50 (Rich)", 1.50),
        ]
        .into_iter()
        .map(|(lbl, v)| {
            PaletteEntry::action(
                format!("vsat-{v:.2}"),
                lbl,
                "Video › Color Adjustments › Saturation",
                "Set video color saturation",
                PaletteAction::SetVideoSaturation(v),
            )
            .with_active(s.video_adjust.enabled && (s.video_adjust.saturation - v).abs() < 0.03)
        })
        .collect(),

        Some(PaletteNodeId::VideoGamma) => [0.80f32, 1.00, 1.20, 1.40, 1.60]
            .into_iter()
            .map(|v| {
                PaletteEntry::action(
                    format!("vgamma-{v:.2}"),
                    if (v - 1.0).abs() < 0.01 {
                        "1.00 (Default)".into()
                    } else {
                        format!("{v:.2}")
                    },
                    "Video › Color Adjustments › Gamma",
                    "Set video gamma curve",
                    PaletteAction::SetVideoGamma(v),
                )
                .with_active(s.video_adjust.enabled && (s.video_adjust.gamma - v).abs() < 0.03)
            })
            .collect(),

        Some(PaletteNodeId::VideoHue) => [-90.0f32, -45.0, 0.0, 45.0, 90.0]
            .into_iter()
            .map(|deg| {
                PaletteEntry::action(
                    format!("vhue-{deg:+.0}"),
                    if deg.abs() < 0.5 {
                        "0° (Default)".into()
                    } else {
                        format!("{deg:+.0}°")
                    },
                    "Video › Color Adjustments › Hue",
                    "Set video color hue shift",
                    PaletteAction::SetVideoHue(deg),
                )
                .with_active(s.video_adjust.enabled && (s.video_adjust.hue - deg).abs() < 2.0)
            })
            .collect(),

        Some(PaletteNodeId::VideoHwDecode) => [
            ("Automatic (VideoToolbox)", "Hardware accelerated Apple Silicon / GPU decoding"),
            ("Disabled (Software)", "CPU software decoding"),
        ]
        .into_iter()
        .map(|(val, desc)| {
            PaletteEntry::action(
                format!("hwdec-{val}"),
                val,
                "Video › Hardware Decoding",
                desc,
                PaletteAction::SetHardwareDecoding(val),
            )
            .with_active(s.settings.hardware_decoding == val)
        })
        .collect(),

        Some(PaletteNodeId::VideoDeinterlace) => ["Auto", "On", "Off"]
            .into_iter()
            .map(|val| {
                PaletteEntry::action(
                    format!("deint-{val}"),
                    val,
                    "Video › Deinterlacing",
                    "Deinterlacing mode",
                    PaletteAction::SetDeinterlace(val),
                )
                .with_active(s.settings.deinterlace == val)
            })
            .collect(),

        Some(PaletteNodeId::VideoDropLateFrames) => bool_choices(
            "drop-late",
            "Video › Drop Late Frames",
            s.settings.drop_late_frames,
            "Drop late frames to preserve sync",
            "Render every frame even if delayed",
            PaletteAction::SetDropLateFrames(true),
            PaletteAction::SetDropLateFrames(false),
        ),

        Some(PaletteNodeId::VideoDefaultFit) => ["Fit", "Fill", "1:1 Original"]
            .into_iter()
            .map(|val| {
                PaletteEntry::action(
                    format!("def-fit-{val}"),
                    val,
                    "Video › Default Video Fit",
                    "Default framing for newly opened videos",
                    PaletteAction::SetDefaultFitMode(val),
                )
                .with_active(s.settings.default_fit_mode == val)
            })
            .collect(),

        // ── Playback Deep Leaves ────────────────────────────────────────────
        Some(PaletteNodeId::PlaybackSpeed) => [
            ("0.25×", 0.25f32),
            ("0.50×", 0.50),
            ("0.75×", 0.75),
            ("1.00× (Normal)", 1.00),
            ("1.25×", 1.25),
            ("1.50×", 1.50),
            ("1.75×", 1.75),
            ("2.00×", 2.00),
            ("2.50×", 2.50),
            ("3.00×", 3.00),
            ("4.00×", 4.00),
        ]
        .into_iter()
        .map(|(lbl, val)| {
            PaletteEntry::action(
                format!("speed-{val:.2}"),
                lbl,
                "Playback › Playback Speed",
                "Apply live playback rate",
                PaletteAction::SetSpeed(val),
            )
            .with_active((s.rate - val).abs() < 0.02)
            .with_keywords(format!("speed rate {lbl} {val}"))
        })
        .collect(),

        Some(PaletteNodeId::PlaybackJump) => vec![
            PaletteEntry::action(
                "jump-start",
                "Jump to Start (0:00)",
                "Playback › Seek / Jump",
                "Restart current media from the beginning",
                PaletteAction::SeekToStart,
            ),
            PaletteEntry::action("jump-m60", "Back 60 seconds", "Playback › Seek / Jump", "−1 min", PaletteAction::JumpMs(-60_000)),
            PaletteEntry::action("jump-m30", "Back 30 seconds", "Playback › Seek / Jump", "Long jump backward", PaletteAction::JumpMs(-30_000)).with_shortcut("⇧←"),
            PaletteEntry::action("jump-m10", "Back 10 seconds", "Playback › Seek / Jump", "−10 s", PaletteAction::JumpMs(-10_000)),
            PaletteEntry::action("jump-m5", "Back 5 seconds", "Playback › Seek / Jump", "Short jump backward", PaletteAction::JumpMs(-5_000)).with_shortcut("←"),
            PaletteEntry::action("jump-p5", "Forward 5 seconds", "Playback › Seek / Jump", "Short jump forward", PaletteAction::JumpMs(5_000)).with_shortcut("→"),
            PaletteEntry::action("jump-p10", "Forward 10 seconds", "Playback › Seek / Jump", "+10 s", PaletteAction::JumpMs(10_000)),
            PaletteEntry::action("jump-p30", "Forward 30 seconds", "Playback › Seek / Jump", "Long jump forward", PaletteAction::JumpMs(30_000)).with_shortcut("⇧→"),
            PaletteEntry::action("jump-p60", "Forward 60 seconds", "Playback › Seek / Jump", "+1 min", PaletteAction::JumpMs(60_000)),
        ],

        Some(PaletteNodeId::PlaybackRepeat) => [
            (RepeatMode::Off, "Off", "Stop after the queue finishes"),
            (RepeatMode::All, "Repeat All", "Loop the entire playback queue"),
            (RepeatMode::One, "Repeat One", "Loop the current item continuously"),
        ]
        .into_iter()
        .map(|(m, lbl, desc)| {
            PaletteEntry::action(
                format!("repeat-{m:?}"),
                lbl,
                "Playback › Repeat Mode",
                desc,
                PaletteAction::SetRepeat(m),
            )
            .with_active(s.repeat == m)
        })
        .collect(),

        Some(PaletteNodeId::PlaybackShuffle) => bool_choices(
            "shuffle",
            "Playback › Shuffle Queue",
            s.shuffle,
            "Randomize next queued item",
            "Play queue in sequential order",
            PaletteAction::SetShuffle(true),
            PaletteAction::SetShuffle(false),
        ),

        Some(PaletteNodeId::PlaybackAbLoop) => vec![
            PaletteEntry::action(
                "ab-set-a",
                "Set Loop Point A (Current Time)",
                "Playback › A–B Loop",
                "Mark start of A–B loop segment",
                PaletteAction::SetAbLoopA,
            )
            .with_active(s.ab_loop_a.is_some()),
            PaletteEntry::action(
                "ab-set-b",
                "Set Loop Point B (Current Time)",
                "Playback › A–B Loop",
                "Mark end and activate A–B loop",
                PaletteAction::SetAbLoopB,
            )
            .with_active(s.ab_loop_b.is_some()),
            PaletteEntry::action(
                "ab-clear",
                "Clear A–B Loop",
                "Playback › A–B Loop",
                "Disable A–B segment looping",
                PaletteAction::ClearAbLoop,
            )
            .with_active(s.ab_loop_a.is_none() && s.ab_loop_b.is_none()),
        ],

        Some(PaletteNodeId::PlaybackSleepTimer) => [
            ("Off (Cancel Timer)", None),
            ("15 minutes", Some(15u32)),
            ("30 minutes", Some(30)),
            ("45 minutes", Some(45)),
            ("60 minutes", Some(60)),
            ("90 minutes", Some(90)),
        ]
        .into_iter()
        .map(|(lbl, mins)| {
            PaletteEntry::action(
                format!("sleep-{mins:?}"),
                lbl,
                "Playback › Sleep Timer",
                "Automatically pause playback when timer expires",
                PaletteAction::SetSleepTimer(mins),
            )
            .with_active(s.sleep_timer_mins == mins)
        })
        .collect(),

        Some(PaletteNodeId::PlaybackDefaultSpeed) => [0.75f32, 1.0, 1.25, 1.5]
            .into_iter()
            .map(|v| {
                PaletteEntry::action(
                    format!("def-speed-{v:.2}"),
                    format!("{v:.2}×"),
                    "Playback › Default Playback Speed",
                    "Initial speed for newly opened media",
                    PaletteAction::SetDefaultSpeed(v),
                )
                .with_active((s.settings.default_playback_speed - v).abs() < 0.02)
            })
            .collect(),

        Some(PaletteNodeId::PlaybackAutoQueue) => bool_choices(
            "auto-queue",
            "Playback › Auto-Queue Folder Episodes",
            s.settings.auto_queue_folder_episodes,
            "Queue sibling videos in natural episode order",
            "Open only the selected file",
            PaletteAction::SetAutoQueueEpisodes(true),
            PaletteAction::SetAutoQueueEpisodes(false),
        ),

        Some(PaletteNodeId::PlaybackResumePrompt) => bool_choices(
            "resume-prompt",
            "Playback › Resume Prompt Banner",
            s.settings.resume_prompt_enabled,
            "Offer to resume saved playback timestamps",
            "Always start playback without resume banner",
            PaletteAction::SetResumePromptEnabled(true),
            PaletteAction::SetResumePromptEnabled(false),
        ),

        Some(PaletteNodeId::PlaybackPauseMinimize) => bool_choices(
            "pause-min",
            "Playback › Pause When Minimized",
            s.settings.pause_on_minimize,
            "Pause video when window is minimized",
            "Keep playing when minimized",
            PaletteAction::SetPauseOnMinimize(true),
            PaletteAction::SetPauseOnMinimize(false),
        ),

        // ── Appearance Deep Leaves ──────────────────────────────────────────
        Some(PaletteNodeId::ThemeMode) => [
            (ThemeMode::Dark, "Dark", "Matte obsidian dark interface"),
            (ThemeMode::Light, "Light", "Clean alabaster light interface"),
            (ThemeMode::System, "System", "Follow macOS Dark / Light appearance"),
        ]
        .into_iter()
        .map(|(m, lbl, desc)| {
            PaletteEntry::action(
                format!("theme-{lbl}"),
                lbl,
                "Appearance › Theme Mode",
                desc,
                PaletteAction::SetThemeMode(m),
            )
            .with_active(s.settings.theme_mode == m)
        })
        .collect(),

        Some(PaletteNodeId::AppIcon) => [
            (AppIconStyle::Auto, "Auto", "Match active Dark / Light UI theme"),
            (AppIconStyle::Dark, "Dark", "Obsidian Dark Ansuz (ᚨ) icon"),
            (AppIconStyle::Light, "Light", "Alabaster Light Ansuz (ᚨ) icon"),
        ]
        .into_iter()
        .map(|(st, lbl, desc)| {
            PaletteEntry::action(
                format!("icon-{lbl}"),
                lbl,
                "Appearance › App Icon (Ansuz ᚨ)",
                desc,
                PaletteAction::SetAppIconStyle(st, lbl),
            )
            .with_active(s.settings.app_icon_style == st)
        })
        .collect(),

        Some(PaletteNodeId::AccentColor) => ACCENT_PRESETS
            .iter()
            .map(|p| {
                let on = s.settings.accent_hex.eq_ignore_ascii_case(p.hex);
                PaletteEntry::action(
                    format!("accent-{}", p.id),
                    p.label,
                    "Appearance › Accent Color",
                    p.hex,
                    PaletteAction::SetAccentHex(p.hex, p.label),
                )
                .with_swatch(p.rgb)
                .with_active(on)
                .with_keywords(format!("accent color {} {}", p.label, p.hex))
            })
            .collect(),

        Some(PaletteNodeId::AutoHideControls) => bool_choices(
            "autohide",
            "Appearance › Auto-Hide Player Controls",
            s.settings.auto_hide_controls,
            "Fade chrome after pointer stillness",
            "Keep top & bottom bars always visible",
            PaletteAction::SetAutoHideControls(true),
            PaletteAction::SetAutoHideControls(false),
        ),

        Some(PaletteNodeId::AutoHideDelay) => [("1.5 s", 1.5f32), ("2.5 s", 2.5), ("4.0 s", 4.0)]
            .into_iter()
            .map(|(lbl, v)| {
                PaletteEntry::action(
                    format!("autohide-delay-{lbl}"),
                    lbl,
                    "Appearance › Auto-Hide Delay",
                    "Seconds before controls hide",
                    PaletteAction::SetAutoHideDelay(v),
                )
                .with_active((s.settings.auto_hide_delay_sec - v).abs() < 0.05)
            })
            .collect(),

        Some(PaletteNodeId::ShowTopBarFullscreen) => bool_choices(
            "topbar-fs",
            "Appearance › Show Top Bar in Fullscreen",
            s.settings.show_top_bar_in_fullscreen,
            "Show title & breadcrumbs on hover in fullscreen",
            "Hide top bar in fullscreen",
            PaletteAction::SetShowTopBarFullscreen(true),
            PaletteAction::SetShowTopBarFullscreen(false),
        ),

        Some(PaletteNodeId::ShowOsdShortcuts) => bool_choices(
            "osd-sc",
            "Appearance › Show Shortcuts in OSD",
            s.settings.show_osd_shortcuts,
            "Display hotkey badges in on-screen messages",
            "Hide hotkey badges in OSD",
            PaletteAction::SetShowOsdShortcuts(true),
            PaletteAction::SetShowOsdShortcuts(false),
        ),

        Some(PaletteNodeId::OpenOnHome) => bool_choices(
            "open-home",
            "Appearance › Open on Home Library",
            s.settings.open_on_home,
            "Open Home dashboard on startup",
            "Open directly to Player stage",
            PaletteAction::SetOpenOnHome(true),
            PaletteAction::SetOpenOnHome(false),
        ),

        Some(PaletteNodeId::RememberWindowSize) => bool_choices(
            "rem-win",
            "Appearance › Remember Window Size",
            s.settings.remember_window_size,
            "Restore last window dimensions",
            "Use default window size on startup",
            PaletteAction::SetRememberWindowSize(true),
            PaletteAction::SetRememberWindowSize(false),
        ),

        // ── Controls & Privacy Deep Leaves ──────────────────────────────────
        Some(PaletteNodeId::ShortSeekJump) => [3, 5, 10]
            .into_iter()
            .map(|sec| {
                PaletteEntry::action(
                    format!("short-jump-{sec}"),
                    format!("{sec} s"),
                    "Controls › Short Seek Jump",
                    "Arrow key skip step",
                    PaletteAction::SetShortSeekJump(sec),
                )
                .with_active(s.settings.short_jump_sec == sec)
            })
            .collect(),

        Some(PaletteNodeId::LongSeekJump) => [15, 30, 60]
            .into_iter()
            .map(|sec| {
                PaletteEntry::action(
                    format!("long-jump-{sec}"),
                    format!("{sec} s"),
                    "Controls › Long Seek Jump",
                    "Shift + Arrow skip step",
                    PaletteAction::SetLongSeekJump(sec),
                )
                .with_active(s.settings.long_jump_sec == sec)
            })
            .collect(),

        Some(PaletteNodeId::DoubleClickFullscreen) => bool_choices(
            "dblclick-fs",
            "Controls › Double-Click Fullscreen",
            s.settings.double_click_fullscreen,
            "Double-click video stage to toggle fullscreen",
            "Ignore double-click on video",
            PaletteAction::SetDoubleClickFullscreen(true),
            PaletteAction::SetDoubleClickFullscreen(false),
        ),

        Some(PaletteNodeId::ScrollWheelVolume) => bool_choices(
            "wheel-vol",
            "Controls › Scroll Wheel Volume",
            s.settings.scroll_wheel_volume,
            "Scroll over player to adjust volume",
            "Disable scroll wheel volume control",
            PaletteAction::SetScrollWheelVolume(true),
            PaletteAction::SetScrollWheelVolume(false),
        ),

        Some(PaletteNodeId::SaveRecentHistory) => bool_choices(
            "save-recent",
            "Privacy › Save Recent History",
            s.settings.save_recent_history,
            "Record recently played media",
            "Do not record recent items",
            PaletteAction::SetSaveRecentHistory(true),
            PaletteAction::SetSaveRecentHistory(false),
        ),

        Some(PaletteNodeId::SaveResumePositions) => bool_choices(
            "save-resume",
            "Privacy › Remember Resume Positions",
            s.settings.save_resume_positions,
            "Save playback timestamps locally",
            "Do not persist resume positions",
            PaletteAction::SetSaveResumePositions(true),
            PaletteAction::SetSaveResumePositions(false),
        ),

        Some(PaletteNodeId::AllowMetadataNetwork) => bool_choices(
            "allow-meta-net",
            "Privacy › Allow Metadata Network Access",
            s.settings.allow_metadata_network,
            "Allow libVLC network metadata lookup",
            "Keep metadata strictly offline",
            PaletteAction::SetAllowMetadataNetwork(true),
            PaletteAction::SetAllowMetadataNetwork(false),
        ),

        // ── Network & Performance Deep Leaves ───────────────────────────────
        Some(PaletteNodeId::NetworkCache) => [300, 1000, 3000]
            .into_iter()
            .map(|ms| {
                PaletteEntry::action(
                    format!("net-cache-{ms}"),
                    format!("{ms} ms"),
                    "Network › Cache Buffer",
                    "Network stream buffer size",
                    PaletteAction::SetNetworkCacheMs(ms),
                )
                .with_active(s.settings.network_cache_ms == ms)
            })
            .collect(),

        Some(PaletteNodeId::PreferIpv4) => bool_choices(
            "prefer-ipv4",
            "Network › Prefer IPv4 Streams",
            s.settings.prefer_ipv4,
            "Prefer IPv4 resolution",
            "Allow IPv6 & IPv4",
            PaletteAction::SetPreferIpv4(true),
            PaletteAction::SetPreferIpv4(false),
        ),

        Some(PaletteNodeId::DecodingThreads) => [("Auto (0)", 0), ("4 Threads", 4), ("8 Threads", 8)]
            .into_iter()
            .map(|(lbl, v)| {
                PaletteEntry::action(
                    format!("dec-threads-{v}"),
                    lbl,
                    "Performance › Decoding Threads",
                    "Software decoder thread count",
                    PaletteAction::SetDecodingThreads(v),
                )
                .with_active(s.settings.decoding_threads == v)
            })
            .collect(),

        Some(PaletteNodeId::SkipH264LoopFilter) => ["Never", "Non-ref", "All"]
            .into_iter()
            .map(|v| {
                PaletteEntry::action(
                    format!("h264-loop-{v}"),
                    v,
                    "Performance › Skip H.264 Loop Filter",
                    "H.264 deblocking mode",
                    PaletteAction::SetSkipH264LoopFilter(v),
                )
                .with_active(s.settings.skip_h264_loop_filter == v)
            })
            .collect(),

        Some(PaletteNodeId::RealtimePriority) => bool_choices(
            "rt-prio",
            "Performance › Real-Time Priority",
            s.settings.realtime_priority,
            "Prioritize media decoder threads",
            "Use normal OS thread priority",
            PaletteAction::SetRealtimePriority(true),
            PaletteAction::SetRealtimePriority(false),
        ),

        Some(PaletteNodeId::AutoScanFolders) => bool_choices(
            "auto-scan",
            "Library › Auto-Scan Folders",
            s.settings.auto_scan_folders,
            "Scan watched folders on launch",
            "Scan folders only on demand",
            PaletteAction::SetAutoScanFolders(true),
            PaletteAction::SetAutoScanFolders(false),
        ),

        Some(PaletteNodeId::HideWatched) => bool_choices(
            "hide-watched",
            "Library › Hide Watched by Default",
            s.settings.hide_watched_by_default,
            "Filter out completed episodes/movies",
            "Show all media items",
            PaletteAction::SetHideWatched(true),
            PaletteAction::SetHideWatched(false),
        ),

        // ── Navigation Deep Leaves ──────────────────────────────────────────
        Some(PaletteNodeId::LibrarySection) => [
            (LibrarySection::Home, "Home"),
            (LibrarySection::Videos, "Videos"),
            (LibrarySection::Music, "Music"),
            (LibrarySection::Network, "Network Streams"),
            (LibrarySection::Playlists, "Playlists"),
            (LibrarySection::Recent, "Recent"),
        ]
        .into_iter()
        .map(|(sec, lbl)| {
            PaletteEntry::action(
                format!("lib-sec-{sec:?}"),
                lbl,
                "Navigation › Library Section",
                "Open section in Home Library",
                PaletteAction::SwitchLibrarySection(sec),
            )
            .with_active(s.view_mode == ViewMode::Home && s.library_section == sec)
        })
        .collect(),

        Some(PaletteNodeId::InspectorPanel) => {
            let mut out: Vec<PaletteEntry> = InspectorTab::ALL
                .iter()
                .copied()
                .map(|tab| {
                    PaletteEntry::action(
                        format!("insp-tab-{tab:?}"),
                        format!("{} Inspector", tab.label()),
                        "Navigation › Inspector Tab",
                        "Open 4-tab right inspector directly on this tab",
                        PaletteAction::SetInspectorTab(Some(tab)),
                    )
                    .with_active(s.inspector_tab == Some(tab))
                })
                .collect();
            out.push(
                PaletteEntry::action(
                    "insp-close-act",
                    "Close Inspector",
                    "Navigation › Inspector Tab",
                    "Dismiss right inspector sidebar",
                    PaletteAction::SetInspectorTab(None),
                )
                .with_active(s.inspector_tab.is_none()),
            );
            out
        }

        Some(PaletteNodeId::QueueJump) => {
            if s.queue.is_empty() {
                vec![PaletteEntry::action(
                    "queue-empty-open",
                    "Queue is empty — Open Media File…",
                    "Navigation › Queue",
                    "Pick a local file to start playback",
                    PaletteAction::OpenMediaFile,
                )]
            } else {
                s.queue
                    .iter()
                    .enumerate()
                    .map(|(i, item)| {
                        let num = i + 1;
                        PaletteEntry::action(
                            format!("queue-jump-{}", item.id),
                            item.title.clone(),
                            "Navigation › Queue",
                            format!("{} · {}", item.folder_name, item.duration_label),
                            PaletteAction::PlayQueueIndex(i),
                        )
                        .with_index(num)
                        .with_active(s.queue_index == Some(i))
                        .with_keywords(format!("{num} queue {} {}", item.title, item.folder_name))
                    })
                    .collect()
            }
        }

        Some(PaletteNodeId::SavedStreams) => s
            .store
            .network_streams
            .iter()
            .enumerate()
            .map(|(i, st)| {
                let num = i + 1;
                PaletteEntry::action(
                    format!("stream-play-{}", st.id),
                    st.name.clone(),
                    "Navigation › Saved Streams",
                    format!("{} · {}", st.group, st.url),
                    PaletteAction::PlaySavedStream(st.name.clone(), st.url.clone()),
                )
                .with_index(num)
                .with_keywords(format!("{num} stream {} {} {}", st.name, st.group, st.url))
            })
            .collect(),

        Some(PaletteNodeId::QueueActions) => vec![
            PaletteEntry::drill(
                PaletteNodeId::QueueJump,
                "Playback › Queue Controls",
                "Play any episode or track currently in the queue",
                Some(format!("{} items", s.queue.len())),
                None,
                "queue jump play episode track",
            ),
            PaletteEntry::drill(
                PaletteNodeId::QueueRemove,
                "Playback › Queue Controls",
                "Remove a specific item from the queue by number or title",
                None,
                None,
                "queue remove delete item",
            ),
            PaletteEntry::action(
                "queue-move-cur-up",
                "Move Current Queue Item Up",
                "Playback › Queue Controls",
                "Move the active playing item one slot earlier in queue",
                PaletteAction::MoveCurrentQueueItem(-1),
            )
            .with_keywords("queue reorder move up"),
            PaletteEntry::action(
                "queue-move-cur-down",
                "Move Current Queue Item Down",
                "Playback › Queue Controls",
                "Move the active playing item one slot later in queue",
                PaletteAction::MoveCurrentQueueItem(1),
            )
            .with_keywords("queue reorder move down"),
            PaletteEntry::action(
                "queue-cycle-repeat",
                "Cycle Repeat Mode",
                "Playback › Queue Controls",
                format!("Currently: {}", s.repeat.label()),
                PaletteAction::CycleRepeatMode,
            )
            .with_keywords("repeat cycle off all one loop"),
            PaletteEntry::action(
                "queue-toggle-shuffle",
                if s.shuffle { "Turn Shuffle Off" } else { "Turn Shuffle On" },
                "Playback › Queue Controls",
                "Toggle queue shuffle mode",
                PaletteAction::ToggleShuffle,
            )
            .with_active(s.shuffle)
            .with_keywords("shuffle toggle random"),
            PaletteEntry::action(
                "queue-clear-all",
                "Clear Entire Queue",
                "Playback › Queue Controls",
                "Remove all items from the playback queue",
                PaletteAction::ClearQueue,
            )
            .with_keywords("clear empty queue reset"),
        ],

        Some(PaletteNodeId::QueueRemove) => {
            if s.queue.is_empty() {
                vec![PaletteEntry::action(
                    "qrem-empty",
                    "Queue is already empty",
                    "Playback › Queue Controls › Remove Item from Queue",
                    "Nothing to remove",
                    PaletteAction::ClearQueue,
                )]
            } else {
                s.queue
                    .iter()
                    .enumerate()
                    .map(|(i, item)| {
                        let num = i + 1;
                        PaletteEntry::action(
                            format!("queue-rem-{}", item.id),
                            format!("Remove {}", item.title),
                            "Playback › Queue Controls › Remove Item from Queue",
                            format!("{} · {}", item.folder_name, item.duration_label),
                            PaletteAction::RemoveQueueIndex(i),
                        )
                        .with_index(num)
                        .with_keywords(format!("{num} remove delete queue {}", item.title))
                    })
                    .collect()
            }
        }

        Some(PaletteNodeId::LibraryMedia) => {
            if s.library_items.is_empty() {
                vec![PaletteEntry::action(
                    "lib-media-add-folder",
                    "Library is empty — Add Folder…",
                    "Library › Play Media from Library",
                    "Scan a folder into your Ansuz library",
                    PaletteAction::AddLibraryFolder,
                )]
            } else {
                s.library_items
                    .iter()
                    .take(80)
                    .enumerate()
                    .map(|(i, item)| {
                        let num = i + 1;
                        PaletteEntry::action(
                            format!("lib-play-{i}"),
                            item.title.clone(),
                            "Library › Play Media from Library",
                            format!("{} · {}", item.folder_name, item.duration_label),
                            PaletteAction::PlayLibraryItem(item.clone()),
                        )
                        .with_index(num)
                        .with_active(s.current_path.as_deref() == Some(item.path.as_str()))
                        .with_keywords(format!(
                            "{num} play library {} {}",
                            item.title, item.folder_name
                        ))
                    })
                    .collect()
            }
        }

        Some(PaletteNodeId::LibraryEnqueue) => {
            if s.library_items.is_empty() {
                vec![PaletteEntry::action(
                    "lib-enq-add-folder",
                    "Library is empty — Add Folder…",
                    "Library › Add Library Media to Queue",
                    "Scan a folder first",
                    PaletteAction::AddLibraryFolder,
                )]
            } else {
                s.library_items
                    .iter()
                    .take(80)
                    .enumerate()
                    .map(|(i, item)| {
                        let num = i + 1;
                        PaletteEntry::action(
                            format!("lib-enq-{i}"),
                            format!("+ Queue: {}", item.title),
                            "Library › Add Library Media to Queue",
                            format!("{} · {}", item.folder_name, item.duration_label),
                            PaletteAction::EnqueueLibraryItem(item.clone()),
                        )
                        .with_index(num)
                        .with_keywords(format!(
                            "{num} enqueue add queue {} {}",
                            item.title, item.folder_name
                        ))
                    })
                    .collect()
            }
        }

        Some(PaletteNodeId::RecentMedia) => {
            if s.store.recent.is_empty() {
                vec![PaletteEntry::action(
                    "recent-empty",
                    "No recent items — Open Media File…",
                    "Library › Continue Watching / Recent",
                    "Open a video or audio file to populate history",
                    PaletteAction::OpenMediaFile,
                )]
            } else {
                s.store
                    .recent
                    .iter()
                    .enumerate()
                    .map(|(i, r)| {
                        let num = i + 1;
                        let pct = (r.progress() * 100.0).round() as i32;
                        PaletteEntry::action(
                            format!("recent-play-{i}"),
                            r.title.clone(),
                            "Library › Continue Watching / Recent",
                            format!(
                                "{} · {} ({pct}%)",
                                r.folder_name,
                                format_time_ms(r.position_ms)
                            ),
                            PaletteAction::PlayRecentEntry(
                                r.path.clone(),
                                r.title.clone(),
                                r.folder_name.clone(),
                                r.is_audio,
                            ),
                        )
                        .with_index(num)
                        .with_keywords(format!(
                            "{num} recent continue watching {} {}",
                            r.title, r.folder_name
                        ))
                    })
                    .collect()
            }
        }

        Some(PaletteNodeId::LibrarySort) => {
            let mut out = vec![PaletteEntry::action(
                "lib-sort-cycle",
                "Cycle Sort Order",
                "Library › Library Sort Order",
                format!("Next after {}", s.library_sort.label()),
                PaletteAction::CycleLibrarySort,
            )
            .with_keywords("sort cycle next order")];
            for &ord in SortOrder::ALL {
                out.push(
                    PaletteEntry::action(
                        format!("lib-sort-{ord:?}"),
                        ord.label(),
                        "Library › Library Sort Order",
                        "Apply library sort order",
                        PaletteAction::SetLibrarySort(ord),
                    )
                    .with_active(s.library_sort == ord),
                );
            }
            out
        }

        Some(PaletteNodeId::LibraryViewStyle) => vec![
            PaletteEntry::action(
                "lib-view-toggle",
                "Toggle Grid / List View",
                "Library › Library View Style",
                "Switch between card Grid and compact List",
                PaletteAction::ToggleLibraryViewStyle,
            ),
            PaletteEntry::action(
                "lib-view-grid",
                "Grid View",
                "Library › Library View Style",
                "Show media cards in a responsive grid",
                PaletteAction::SetLibraryViewStyle(LibraryViewStyle::Grid),
            )
            .with_active(s.library_view_style == LibraryViewStyle::Grid),
            PaletteEntry::action(
                "lib-view-list",
                "List View",
                "Library › Library View Style",
                "Show media items in compact rows",
                PaletteAction::SetLibraryViewStyle(LibraryViewStyle::List),
            )
            .with_active(s.library_view_style == LibraryViewStyle::List),
        ],

        Some(PaletteNodeId::WatchedFolders) => {
            let mut out = vec![
                PaletteEntry::action(
                    "wf-add",
                    "+ Add Media Folder…",
                    "Library › Watched Folders",
                    "Choose a folder to add to your library",
                    PaletteAction::AddLibraryFolder,
                )
                .with_shortcut("⌘⇧O"),
                PaletteEntry::action(
                    "wf-rescan",
                    "Rescan All Watched Folders",
                    "Library › Watched Folders",
                    "Re-index media files from disk",
                    PaletteAction::RescanLibrary,
                ),
            ];
            for (i, dir) in s.store.folders.iter().enumerate() {
                let pinned = s.store.pinned_folders.contains(dir);
                let name = dir
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_else(|| dir.display().to_string());
                out.push(
                    PaletteEntry::action(
                        format!("wf-pin-{i}"),
                        format!("{} Folder: {name}", if pinned { "Unpin" } else { "Pin" }),
                        "Library › Watched Folders",
                        dir.display().to_string(),
                        PaletteAction::TogglePinFolder(dir.clone()),
                    )
                    .with_active(pinned),
                );
                out.push(PaletteEntry::action(
                    format!("wf-rem-{i}"),
                    format!("Remove Folder: {name}"),
                    "Library › Watched Folders",
                    dir.display().to_string(),
                    PaletteAction::RemoveWatchedFolder(dir.clone()),
                ));
            }
            for (pidx, dir) in s.store.pinned_folders.iter().enumerate() {
                let name = dir
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_else(|| dir.display().to_string());
                out.push(PaletteEntry::action(
                    format!("wf-open-pin-{pidx}"),
                    format!("Open Pinned Folder: {name}"),
                    "Library › Watched Folders",
                    dir.display().to_string(),
                    PaletteAction::OpenPinnedFolder(pidx),
                ));
            }
            out
        }

        Some(PaletteNodeId::Playlists) => {
            let mut out = vec![PaletteEntry::action(
                "pl-create-new",
                "+ Create New Playlist…",
                "Library › Playlists",
                "Open New Playlist dialog",
                PaletteAction::OpenNewPlaylistDialog,
            )];
            for pl in &s.store.playlists {
                out.push(
                    PaletteEntry::action(
                        format!("pl-open-{}", pl.id),
                        format!("Open Playlist: {}", pl.name),
                        "Library › Playlists",
                        format!("{} items", pl.items.len()),
                        PaletteAction::OpenPlaylist(pl.id.clone()),
                    )
                    .with_active(s.active_playlist_id.as_deref() == Some(pl.id.as_str())),
                );
                out.push(PaletteEntry::action(
                    format!("pl-addcur-{}", pl.id),
                    format!("Add Current Media to \"{}\"", pl.name),
                    "Library › Playlists",
                    "Append currently playing file to this playlist",
                    PaletteAction::AddCurrentToPlaylist(pl.id.clone()),
                ));
            }
            out
        }

        Some(PaletteNodeId::RemoveSavedStream) => s
            .store
            .network_streams
            .iter()
            .enumerate()
            .map(|(i, st)| {
                let num = i + 1;
                PaletteEntry::action(
                    format!("stream-del-{}", st.id),
                    format!("Delete Stream: {}", st.name),
                    "Library › Remove Saved Stream",
                    st.url.clone(),
                    PaletteAction::DeleteSavedStream(st.id.clone()),
                )
                .with_index(num)
            })
            .collect(),

        Some(PaletteNodeId::QuickPopovers) => vec![
            PaletteEntry::action(
                "pop-app-menu",
                "Open Player App Menu Popover",
                "Navigation › Quick Popovers",
                "Show top-bar quick menu",
                PaletteAction::OpenQuickPopover(QuickPopover::AppMenu),
            ),
            PaletteEntry::action(
                "pop-audio",
                "Open Quick Audio Popover",
                "Navigation › Quick Popovers",
                "Show bottom-bar Audio Track & Device popover",
                PaletteAction::OpenQuickPopover(QuickPopover::Audio),
            ),
            PaletteEntry::action(
                "pop-subtitles",
                "Open Quick Subtitles Popover",
                "Navigation › Quick Popovers",
                "Show bottom-bar Subtitle Track selector popover",
                PaletteAction::OpenQuickPopover(QuickPopover::Subtitles),
            ),
        ],

        Some(PaletteNodeId::SettingsCategory) => SettingsCategory::ALL
            .iter()
            .copied()
            .map(|cat| {
                PaletteEntry::action(
                    format!("open-set-{cat:?}"),
                    format!("{} Settings", cat.label()),
                    "Navigation › Settings",
                    "Open full Settings dialog on this category",
                    PaletteAction::OpenSettingsCategory(cat),
                )
                .with_active(s.settings_open && s.settings_category == cat)
                .with_keywords(cat.search_keywords())
            })
            .collect(),
    }
}

fn root_entries(s: &AppState) -> Vec<PaletteEntry> {
    vec![
        // Quick-access drill-down settings right at top of root
        PaletteEntry::drill(
            PaletteNodeId::AudioTrack,
            "Audio",
            "Switch active audio track by number or language",
            Some(active_audio_track_summary(s)),
            None,
            "audio track language stream",
        ),
        PaletteEntry::drill(
            PaletteNodeId::SubtitleTrack,
            "Subtitle",
            "Switch subtitle track or disable captions",
            Some(active_sub_track_summary(s)),
            None,
            "subtitle track cc captions",
        ),
        PaletteEntry::drill(
            PaletteNodeId::Subtitle,
            "Domain",
            "Tracks, color, size, delay, outline, opacity, bold, language",
            Some(s.settings.subtitle_color.clone()),
            Some(subtitle_color_rgb(&s.settings.subtitle_color)),
            "subtitle subtitles cc captions color silver font delay outline",
        ),
        PaletteEntry::drill(
            PaletteNodeId::Audio,
            "Domain",
            "Tracks, output devices, AVSampleBuffer/AUHAL, volume, delay, EQ",
            Some(if s.muted {
                "Muted".into()
            } else {
                format!("{}%", s.volume)
            }),
            None,
            "audio sound track device eq equalizer volume delay spatial",
        ),
        PaletteEntry::drill(
            PaletteNodeId::Video,
            "Domain",
            "Tracks, fit, aspect ratio, crop, rotate, flip, color adjust, VideoToolbox",
            Some(s.video_fit.label().into()),
            None,
            "video aspect crop rotate flip brightness contrast saturation gamma hardware",
        ),
        PaletteEntry::drill(
            PaletteNodeId::Playback,
            "Domain",
            "Play/pause, speed, seek/jump, queue, repeat, shuffle, A–B loop, sleep timer",
            Some(format!("{:.2}×", s.rate)),
            None,
            "playback speed rate seek jump queue repeat shuffle loop sleep timer",
        ),
        PaletteEntry::drill(
            PaletteNodeId::Library,
            "Domain",
            "Play/enqueue library media, recent, playlists, streams, M3U, folders, sort, grid/list",
            Some(format!("{} items", s.library_items.len())),
            None,
            "library media playlists streams m3u folders sort grid list recent continue watching",
        ),
        PaletteEntry::drill(
            PaletteNodeId::Appearance,
            "Domain",
            "Theme, Ansuz (ᚨ) app icon, accent color, auto-hide chrome, fullscreen",
            Some(theme_label(s.settings.theme_mode).into()),
            Some(subtitle_color_rgb(&s.settings.accent_hex)),
            "appearance interface general theme dark light icon accent color chrome",
        ),
        PaletteEntry::drill(
            PaletteNodeId::ControlsPrivacy,
            "Domain",
            "Seek step lengths, double-click, scroll wheel, watch history & privacy",
            None,
            None,
            "controls privacy keyboard mouse scroll wheel history resume",
        ),
        PaletteEntry::drill(
            PaletteNodeId::NetworkPerformance,
            "Domain",
            "Stream cache buffer, IPv4, decoding threads, H.264 loop filter, library scan",
            None,
            None,
            "network performance cache threads h264 library reset",
        ),
        PaletteEntry::drill(
            PaletteNodeId::Navigation,
            "Domain",
            "Open file/folder/stream, switch views, inspector, queue, settings",
            None,
            None,
            "navigation file open stream folder library queue inspector settings",
        ),
    ]
}

fn collect_recursive_entries(
    s: &AppState,
    node: PaletteNodeId,
    depth: usize,
    out: &mut Vec<(PaletteEntry, usize)>,
) {
    for entry in children_for_node(s, Some(node)) {
        let drill_child = match &entry.kind {
            PaletteKind::Drill(child) => Some(*child),
            PaletteKind::Action(_) => None,
        };
        out.push((entry, depth));
        if let Some(child) = drill_child {
            collect_recursive_entries(s, child, depth + 1, out);
        }
    }
}

fn score_entry(entry: &PaletteEntry, raw_query: &str, tokens: &[String], depth: usize) -> Option<i32> {
    if tokens.is_empty() {
        return Some(1000 - (depth as i32 * 10));
    }

    let title_l = entry.title.to_ascii_lowercase();
    let crumb_l = entry.breadcrumb.to_ascii_lowercase();
    let sub_l = entry.subtitle.to_ascii_lowercase();
    let kw_l = entry.keywords.to_ascii_lowercase();
    let cur_l = entry
        .current_value
        .as_deref()
        .unwrap_or("")
        .to_ascii_lowercase();

    let mut score: i32 = 0;

    // Exact index match (e.g., typing "2" inside Audio Track or Subtitle Track!)
    if let Some(idx) = entry.index_badge {
        if raw_query == idx.to_string() {
            score += 900;
        }
    }

    // Exact title or full-path phrase match
    if title_l == raw_query {
        score += 520;
    } else if title_l.starts_with(raw_query) {
        score += 360;
    } else if title_l.contains(raw_query) {
        score += 240;
    }

    let full_path = if crumb_l.is_empty() {
        title_l.clone()
    } else {
        format!("{crumb_l} {title_l}")
    };
    if full_path == raw_query {
        score += 460;
    } else if full_path.contains(raw_query) {
        score += 220;
    }

    // Every query token must match somewhere in the entry's searchable fields (or fuzzy subsequence on title)
    let mut title_hits = 0i32;
    let mut crumb_hits = 0i32;
    for tok in tokens {
        if let Some(idx) = entry.index_badge {
            if tok == &idx.to_string() {
                score += 260;
                title_hits += 1;
                continue;
            }
        }
        if title_l.split(|c: char| !c.is_alphanumeric()).any(|w| w == tok) {
            score += 170;
            title_hits += 1;
        } else if title_l.starts_with(tok) {
            score += 145;
            title_hits += 1;
        } else if title_l.contains(tok) {
            score += 110;
            title_hits += 1;
        } else if crumb_l.contains(tok) {
            score += 85;
            crumb_hits += 1;
        } else if kw_l.contains(tok) {
            score += 65;
        } else if sub_l.contains(tok) || cur_l.contains(tok) {
            score += 40;
        } else if is_subsequence(tok, &title_l) && tok.len() >= 2 {
            score += 30;
        } else {
            return None;
        }
    }

    // Bonus when drill-down setting matches the query cleanly (e.g., "subtitle color" -> Color ›, "audio track" -> Audio Track ›)
    let is_drill = matches!(entry.kind, PaletteKind::Drill(_));
    if is_drill && (title_hits + crumb_hits) as usize >= tokens.len() {
        score += 130;
    }
    // Bonus when the final token matches the leaf title directly (e.g., "subtitle color silver" -> Silver)
    if let Some(last_tok) = tokens.last() {
        if title_l == *last_tok || title_l.starts_with(last_tok) {
            score += 140;
        }
        if let Some(idx) = entry.index_badge {
            if last_tok == &idx.to_string() {
                score += 180;
            }
        }
    }

    // Slight preference for shallower nodes on ties so "Subtitle" beats deep children when typing "subtitle"
    score -= (depth as i32) * 14;
    Some(score)
}

fn is_subsequence(needle: &str, haystack: &str) -> bool {
    let mut hi = haystack.chars();
    for nc in needle.chars() {
        if !hi.any(|hc| hc == nc) {
            return false;
        }
    }
    true
}

/// Computes the currently visible, ranked list of Command Palette entries for the active path & query.
pub fn visible_entries(s: &AppState) -> Vec<PaletteEntry> {
    let raw_trimmed = s.command_palette.query.text.trim().to_ascii_lowercase();
    // Normalize breadcrumb separators (`>`, `/`, `›`) into spaces so "subtitle > color > silver" works!
    let normalized: String = raw_trimmed
        .chars()
        .map(|c| match c {
            '>' | '/' | '›' => ' ',
            other => other,
        })
        .collect();
    let tokens: Vec<String> = normalized
        .split_whitespace()
        .map(String::from)
        .collect();

    let current = s.command_palette.current_node();
    if tokens.is_empty() {
        return children_for_node(s, current);
    }

    let mut candidates: Vec<(PaletteEntry, usize)> = Vec::new();
    match current {
        None => {
            // Search across the entire deep tree (all domains, all settings, all dynamic tracks/values!)
            let domains = [
                PaletteNodeId::Subtitle,
                PaletteNodeId::Audio,
                PaletteNodeId::Video,
                PaletteNodeId::Playback,
                PaletteNodeId::Library,
                PaletteNodeId::Appearance,
                PaletteNodeId::ControlsPrivacy,
                PaletteNodeId::NetworkPerformance,
                PaletteNodeId::Navigation,
            ];
            for entry in root_entries(s) {
                if matches!(entry.kind, PaletteKind::Drill(d) if domains.contains(&d)) {
                    candidates.push((entry, 0));
                }
            }
            for dom in domains {
                collect_recursive_entries(s, dom, 1, &mut candidates);
            }
        }
        Some(node) => {
            // Search within the drilled-in subtree (direct children first, then deeper descendants!)
            collect_recursive_entries(s, node, 0, &mut candidates);
        }
    }

    let query_norm = tokens.join(" ");
    let mut scored: Vec<(i32, usize, PaletteEntry)> = candidates
        .into_iter()
        .enumerate()
        .filter_map(|(ord, (entry, depth))| {
            score_entry(&entry, &query_norm, &tokens, depth).map(|sc| (sc, ord, entry))
        })
        .collect();

    scored.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));

    // Deduplicate by id while preserving top score order
    let mut seen = std::collections::HashSet::new();
    let mut out = Vec::new();
    for (_, _, entry) in scored {
        if seen.insert(entry.id.clone()) {
            out.push(entry);
            if out.len() >= 48 {
                break;
            }
        }
    }
    out
}

pub fn execute_palette_action(s: &mut AppState, action: PaletteAction, tx: &mut Tx) {
    match action {
        // Playback
        PaletteAction::TogglePlayPause => s.toggle_play_pause(),
        PaletteAction::StopPlayback => s.stop_playback(),
        PaletteAction::NextItem => s.play_next(),
        PaletteAction::PrevItem => s.play_prev(),
        PaletteAction::NextFrame => {
            s.engine.send(EngineCommand::NextFrame);
            s.show_osd("Next Frame", Some("E"));
        }
        PaletteAction::PrevFrame => {
            s.engine.send(EngineCommand::PrevFrame);
            s.show_osd("Previous Frame", None);
        }
        PaletteAction::SetSpeed(rate) => s.set_rate(rate, None),
        PaletteAction::JumpMs(delta) => s.jump_ms(delta, None),
        PaletteAction::SeekToStart => {
            s.seek_ms(0);
            s.show_osd("Seek to Start (0:00)", None);
        }
        PaletteAction::SetRepeat(mode) => {
            s.repeat = mode;
            s.show_osd(mode.label(), None);
        }
        PaletteAction::SetShuffle(on) => {
            s.shuffle = on;
            s.show_osd(if on { "Shuffle: On" } else { "Shuffle: Off" }, None);
        }
        PaletteAction::SetAbLoopA => {
            s.ab_loop_a = Some(s.time_ms);
            s.ab_loop_b = None;
            s.show_osd("A–B Loop: Point A Set", None);
        }
        PaletteAction::SetAbLoopB => {
            let a = s.ab_loop_a.unwrap_or(0);
            let b = s.time_ms.max(a + 500);
            s.ab_loop_a = Some(a);
            s.ab_loop_b = Some(b);
            s.engine.send(EngineCommand::SetAbLoop(Some((a, b))));
            s.show_osd("A–B Loop Active", None);
        }
        PaletteAction::ClearAbLoop => {
            s.ab_loop_a = None;
            s.ab_loop_b = None;
            s.engine.send(EngineCommand::SetAbLoop(None));
            s.show_osd("A–B Loop Cleared", None);
        }
        PaletteAction::SetSleepTimer(mins) => {
            s.sleep_timer_mins = mins;
            s.sleep_timer_end = mins.map(|m| Instant::now() + Duration::from_secs(m as u64 * 60));
            match mins {
                Some(m) => s.show_osd(format!("Sleep Timer: {m} min"), None),
                None => s.show_osd("Sleep Timer: Off", None),
            }
        }
        PaletteAction::SetDefaultSpeed(v) => {
            s.settings.default_playback_speed = v;
            s.persist_settings();
            s.show_osd(format!("Default Speed: {v:.2}×"), None);
        }
        PaletteAction::SetAutoQueueEpisodes(on) => {
            s.settings.auto_queue_folder_episodes = on;
            s.persist_settings();
            s.show_osd(format!("Auto-Queue Episodes: {}", on_off(on)), None);
        }
        PaletteAction::SetResumePromptEnabled(on) => {
            s.settings.resume_prompt_enabled = on;
            s.persist_settings();
            s.show_osd(format!("Resume Prompt: {}", on_off(on)), None);
        }
        PaletteAction::SetPauseOnMinimize(on) => {
            s.settings.pause_on_minimize = on;
            s.persist_settings();
            s.show_osd(format!("Pause When Minimized: {}", on_off(on)), None);
        }

        // Subtitles
        PaletteAction::SelectSubtitleTrack(id) => s.select_subtitle_track(id),
        PaletteAction::LoadSubtitleFile => open_subtitle_file_dialog(tx),
        PaletteAction::SetSubtitleColor(color) => s.set_subtitle_color(color),
        PaletteAction::SetSubtitleScale(scale) => s.set_sub_scale(scale),
        PaletteAction::SetSubtitleDelayMs(ms) => s.set_sub_delay_ms(ms, None),
        PaletteAction::SetSubtitleOutline(th) => s.set_subtitle_outline_thickness(th),
        PaletteAction::SetSubtitleBgOpacity(pct) => s.set_subtitle_bg_opacity(pct),
        PaletteAction::SetSubtitleBold(bold) => s.set_subtitle_bold(bold),
        PaletteAction::SetSubtitleLanguage(lang) => {
            s.settings.default_subtitle_lang = lang.into();
            s.persist_settings();
            s.show_osd(format!("Default Subtitle Language: {lang}"), None);
        }
        PaletteAction::SetSubtitleAutoDetect(opt) => {
            s.settings.subtitle_auto_detect = opt;
            s.persist_settings();
            s.show_osd(format!("Subtitle Auto-Detect: {}", opt.label()), None);
        }

        // Audio
        PaletteAction::SelectAudioTrack(id) => s.select_audio_track(id),
        PaletteAction::SelectAudioDevice(id) => {
            if !id.is_empty() {
                s.select_audio_device(id);
            }
        }
        PaletteAction::SetAudioOutputModule(lbl, val) => {
            s.settings.audio_output_module = val.into();
            s.engine
                .send(EngineCommand::SetAudioOutputModule(val.into()));
            s.persist_settings();
            s.show_osd(format!("Audio Output: {lbl}"), None);
        }
        PaletteAction::ToggleMute => s.toggle_mute(Some("M")),
        PaletteAction::SetVolume(vol) => s.set_volume(vol, None),
        PaletteAction::SetAudioDelayMs(ms) => s.set_audio_delay_ms(ms, None),
        PaletteAction::ToggleEqualizer => {
            s.eq_enabled = !s.eq_enabled;
            s.sync_equalizer();
            s.show_osd(format!("Equalizer: {}", on_off(s.eq_enabled)), None);
        }
        PaletteAction::ApplyEqPreset(name) => {
            s.apply_eq_preset(name);
            s.show_osd(format!("Equalizer Preset: {name}"), None);
        }
        PaletteAction::SetStartupVolume(v) => {
            s.settings.default_volume = v;
            s.persist_settings();
            s.show_osd(format!("Startup Volume: {v}%"), None);
        }
        PaletteAction::SetAllowVolumeBoost200(on) => {
            s.settings.allow_volume_boost_200 = on;
            if !on && s.volume > 100 {
                s.set_volume(100, None);
            }
            s.persist_settings();
            s.show_osd(format!("200% Volume Boost: {}", on_off(on)), None);
        }
        PaletteAction::SetAudioTimeStretch(on) => {
            s.settings.audio_time_stretch = on;
            s.persist_settings();
            s.show_osd(format!("Time Stretch: {}", on_off(on)), None);
        }

        // Video
        PaletteAction::SelectVideoTrack(id) => s.select_video_track(id),
        PaletteAction::SetVideoFit(mode) => {
            s.set_video_fit(mode);
            s.show_osd(format!("Video Fit: {}", mode.label()), None);
        }
        PaletteAction::SetAspectRatio(ar) => {
            s.set_aspect_ratio(ar);
            s.show_osd(format!("Aspect Ratio: {ar}"), None);
        }
        PaletteAction::SetCropRatio(cr) => {
            s.set_crop_ratio(cr);
            s.show_osd(format!("Crop Ratio: {cr}"), None);
        }
        PaletteAction::SetVideoRotate(deg) => {
            s.set_video_rotate_deg(deg);
            s.show_osd(format!("Video Rotation: {deg}°"), None);
        }
        PaletteAction::SetVideoFlip(flip) => {
            s.set_video_flip(flip);
            s.show_osd(format!("Video Flip: {flip:?}"), None);
        }
        PaletteAction::ToggleVideoAdjust => {
            s.video_adjust.enabled = !s.video_adjust.enabled;
            s.save_video_adjust();
            s.show_osd(
                format!("Color Adjustments: {}", on_off(s.video_adjust.enabled)),
                None,
            );
        }
        PaletteAction::ResetVideoAdjust => {
            s.video_adjust = crate::vlc::VideoAdjust::neutral();
            s.save_video_adjust();
            s.show_osd("Color Adjustments Reset", None);
        }
        PaletteAction::SetVideoBrightness(v) => {
            s.video_adjust.enabled = true;
            s.video_adjust.brightness = v;
            s.save_video_adjust();
            s.show_osd(format!("Brightness: {v:.2}"), None);
        }
        PaletteAction::SetVideoContrast(v) => {
            s.video_adjust.enabled = true;
            s.video_adjust.contrast = v;
            s.save_video_adjust();
            s.show_osd(format!("Contrast: {v:.2}"), None);
        }
        PaletteAction::SetVideoSaturation(v) => {
            s.video_adjust.enabled = true;
            s.video_adjust.saturation = v;
            s.save_video_adjust();
            s.show_osd(format!("Saturation: {v:.2}"), None);
        }
        PaletteAction::SetVideoGamma(v) => {
            s.video_adjust.enabled = true;
            s.video_adjust.gamma = v;
            s.save_video_adjust();
            s.show_osd(format!("Gamma: {v:.2}"), None);
        }
        PaletteAction::SetHardwareDecoding(val) => {
            s.settings.hardware_decoding = val.into();
            s.persist_settings();
            s.show_osd(format!("Hardware Decoding: {val}"), None);
        }
        PaletteAction::SetDeinterlace(val) => {
            s.settings.deinterlace = val.into();
            s.persist_settings();
            s.show_osd(format!("Deinterlacing: {val}"), None);
        }
        PaletteAction::SetDropLateFrames(on) => {
            s.settings.drop_late_frames = on;
            s.persist_settings();
            s.show_osd(format!("Drop Late Frames: {}", on_off(on)), None);
        }
        PaletteAction::SetDefaultFitMode(val) => {
            s.settings.default_fit_mode = val.into();
            s.persist_settings();
            s.show_osd(format!("Default Video Fit: {val}"), None);
        }

        // Appearance
        PaletteAction::SetThemeMode(mode) => {
            s.set_theme_mode(mode, tx);
            s.show_osd(format!("Theme: {}", theme_label(mode)), None);
        }
        PaletteAction::SetAppIconStyle(style, lbl) => {
            s.set_app_icon_style(style);
            s.show_osd(format!("App Icon: {lbl}"), None);
        }
        PaletteAction::SetAccentHex(hex, lbl) => {
            s.set_accent_hex(hex);
            s.show_osd(format!("Accent Color: {lbl}"), None);
        }
        PaletteAction::SetAutoHideControls(on) => {
            s.settings.auto_hide_controls = on;
            s.persist_settings();
            s.show_osd(format!("Auto-Hide Controls: {}", on_off(on)), None);
        }
        PaletteAction::SetAutoHideDelay(v) => {
            s.settings.auto_hide_delay_sec = v;
            s.persist_settings();
            s.show_osd(format!("Auto-Hide Delay: {v:.1} s"), None);
        }
        PaletteAction::SetShowTopBarFullscreen(on) => {
            s.settings.show_top_bar_in_fullscreen = on;
            s.persist_settings();
            s.show_osd(format!("Top Bar in Fullscreen: {}", on_off(on)), None);
        }
        PaletteAction::SetShowOsdShortcuts(on) => {
            s.settings.show_osd_shortcuts = on;
            s.persist_settings();
            s.show_osd(format!("OSD Shortcuts: {}", on_off(on)), None);
        }
        PaletteAction::SetOpenOnHome(on) => {
            s.settings.open_on_home = on;
            s.persist_settings();
            s.show_osd(format!("Open on Home Library: {}", on_off(on)), None);
        }
        PaletteAction::SetRememberWindowSize(on) => {
            s.settings.remember_window_size = on;
            s.persist_settings();
            s.show_osd(format!("Remember Window Size: {}", on_off(on)), None);
        }

        // Controls & privacy
        PaletteAction::SetShortSeekJump(sec) => {
            s.settings.short_jump_sec = sec;
            s.persist_settings();
            s.show_osd(format!("Short Seek Jump: {sec} s"), None);
        }
        PaletteAction::SetLongSeekJump(sec) => {
            s.settings.long_jump_sec = sec;
            s.persist_settings();
            s.show_osd(format!("Long Seek Jump: {sec} s"), None);
        }
        PaletteAction::SetDoubleClickFullscreen(on) => {
            s.settings.double_click_fullscreen = on;
            s.persist_settings();
            s.show_osd(format!("Double-Click Fullscreen: {}", on_off(on)), None);
        }
        PaletteAction::SetScrollWheelVolume(on) => {
            s.settings.scroll_wheel_volume = on;
            s.persist_settings();
            s.show_osd(format!("Scroll Wheel Volume: {}", on_off(on)), None);
        }
        PaletteAction::SetSaveRecentHistory(on) => {
            s.settings.save_recent_history = on;
            s.persist_settings();
            s.show_osd(format!("Save Recent History: {}", on_off(on)), None);
        }
        PaletteAction::SetSaveResumePositions(on) => {
            s.settings.save_resume_positions = on;
            s.persist_settings();
            s.show_osd(format!("Remember Resume Positions: {}", on_off(on)), None);
        }
        PaletteAction::SetAllowMetadataNetwork(on) => {
            s.settings.allow_metadata_network = on;
            s.persist_settings();
            s.show_osd(format!("Metadata Network Access: {}", on_off(on)), None);
        }
        PaletteAction::ClearWatchHistory => {
            s.store.recent.clear();
            s.store.resume_map.clear();
            s.persist_library();
            s.show_osd("Watch History Cleared", None);
        }

        // Network & performance
        PaletteAction::SetNetworkCacheMs(ms) => {
            s.settings.network_cache_ms = ms;
            s.persist_settings();
            s.show_osd(format!("Network Cache: {ms} ms"), None);
        }
        PaletteAction::SetPreferIpv4(on) => {
            s.settings.prefer_ipv4 = on;
            s.persist_settings();
            s.show_osd(format!("Prefer IPv4: {}", on_off(on)), None);
        }
        PaletteAction::SetDecodingThreads(v) => {
            s.settings.decoding_threads = v;
            s.persist_settings();
            s.show_osd(
                if v == 0 {
                    "Decoding Threads: Auto".into()
                } else {
                    format!("Decoding Threads: {v}")
                },
                None,
            );
        }
        PaletteAction::SetSkipH264LoopFilter(val) => {
            s.settings.skip_h264_loop_filter = val.into();
            s.persist_settings();
            s.show_osd(format!("Skip H.264 Loop Filter: {val}"), None);
        }
        PaletteAction::SetRealtimePriority(on) => {
            s.settings.realtime_priority = on;
            s.persist_settings();
            s.show_osd(format!("Real-Time Priority: {}", on_off(on)), None);
        }
        PaletteAction::SetAutoScanFolders(on) => {
            s.settings.auto_scan_folders = on;
            s.persist_settings();
            s.show_osd(format!("Auto-Scan Folders: {}", on_off(on)), None);
        }
        PaletteAction::SetHideWatched(on) => {
            s.settings.hide_watched_by_default = on;
            s.persist_settings();
            s.show_osd(format!("Hide Watched: {}", on_off(on)), None);
        }
        PaletteAction::ResetAllPreferences => {
            s.settings = Default::default();
            s.global_subtitle_defaults =
                crate::persistence::SubtitleAppearance::from_settings(&s.settings);
            s.sub_scale = s.settings.subtitle_scale;
            s.set_theme_mode(ThemeMode::Dark, tx);
            s.sync_subtitle_style();
            s.engine.send(EngineCommand::SetSubScale(s.sub_scale));
            s.persist_settings();
            s.show_osd("All Preferences Reset to Defaults", None);
        }

        // Navigation & files
        PaletteAction::OpenMediaFile => open_media_file_dialog(tx),
        PaletteAction::AddLibraryFolder => open_folder_dialog(tx),
        PaletteAction::ImportM3uFile => open_m3u_file_dialog(tx),
        PaletteAction::OpenNetworkStreamDialog => s.open_stream_open = true,
        PaletteAction::OpenNewPlaylistDialog => s.new_playlist_open = true,
        PaletteAction::OpenHotkeysDialog => s.hotkeys_open = true,
        PaletteAction::SwitchView(v) => {
            s.settings_open = false;
            s.view_mode = v;
        }
        PaletteAction::SwitchLibrarySection(sec) => {
            s.settings_open = false;
            s.view_mode = ViewMode::Home;
            s.library_section = sec;
            s.library_folder_filter = None;
        }
        PaletteAction::ToggleCompactLibrary => {
            s.view_mode = ViewMode::Player;
            s.compact_library_open = !s.compact_library_open;
        }
        PaletteAction::BrowseCurrentFolderInLibrary => {
            s.view_mode = ViewMode::Player;
            if !s.current_folder.is_empty() {
                s.library_folder_filter = Some(s.current_folder.clone());
            }
            s.compact_library_open = true;
        }
        PaletteAction::ToggleQueue => {
            s.view_mode = ViewMode::Player;
            s.queue_open = !s.queue_open;
        }
        PaletteAction::SetInspectorTab(tab) => {
            s.view_mode = ViewMode::Player;
            s.inspector_tab = tab;
        }
        PaletteAction::PlayQueueIndex(idx) => s.play_queue_index(idx),
        PaletteAction::RemoveQueueIndex(idx) => {
            s.remove_queue_item(idx);
            s.show_osd("Removed Item from Queue", None);
        }
        PaletteAction::MoveCurrentQueueItem(delta) => {
            if let Some(cur) = s.queue_index {
                let target = (cur as isize + delta).clamp(0, s.queue.len().saturating_sub(1) as isize) as usize;
                if target != cur {
                    s.move_queue_item(cur, target);
                    s.show_osd(format!("Moved Queue Item to #{}", target + 1), None);
                }
            }
        }
        PaletteAction::ClearQueue => {
            s.queue.clear();
            s.queue_index = None;
            s.show_osd("Queue Cleared", None);
        }
        PaletteAction::CycleRepeatMode => {
            s.repeat = s.repeat.next();
            s.show_osd(s.repeat.label(), None);
        }
        PaletteAction::ToggleShuffle => {
            s.shuffle = !s.shuffle;
            s.show_osd(if s.shuffle { "Shuffle: On" } else { "Shuffle: Off" }, None);
        }
        PaletteAction::PlaySavedStream(name, url) => s.open_stream(name, url, false),
        PaletteAction::DeleteSavedStream(id) => {
            s.store.network_streams.retain(|st| st.id != id);
            s.persist_library();
            s.show_osd("Saved Stream Removed", None);
        }
        PaletteAction::OpenSettingsCategory(cat) => {
            s.settings_category = cat;
            s.settings_open = true;
            s.settings_advanced_open = false;
        }
        PaletteAction::ToggleSettingsModal => {
            s.settings_open = !s.settings_open;
        }
        PaletteAction::ToggleSettingsAdvanced => {
            s.settings_open = true;
            s.settings_advanced_open = !s.settings_advanced_open;
        }
        PaletteAction::OpenQuickPopover(pop) => {
            s.view_mode = ViewMode::Player;
            s.active_popover = Some(pop);
        }
        PaletteAction::ToggleCompactPip => {
            s.view_mode = ViewMode::Player;
            s.always_on_top = !s.always_on_top;
            if s.always_on_top {
                s.compact_library_open = false;
                s.queue_open = false;
                s.inspector_tab = None;
                tx.resize_window((520.0, 310.0));
                s.show_osd("Compact PiP Mode", None);
            } else {
                tx.resize_window((1280.0, 780.0));
                s.show_osd("Standard Window Size", None);
            }
        }
        PaletteAction::TogglePinControls => {
            s.controls_pinned_visible = !s.controls_pinned_visible;
            s.show_osd(
                if s.controls_pinned_visible {
                    "Player Controls Pinned Visible"
                } else {
                    "Player Controls Auto-Hide Enabled"
                },
                None,
            );
        }
        PaletteAction::AcceptResumePrompt => {
            if let Some(rp) = s.resume_prompt.take() {
                s.seek_ms(rp.position_ms);
                s.show_osd(format!("Resumed at {}", format_time_ms(rp.position_ms)), None);
            } else if let Some(path) = s.current_path.clone() {
                if let Some(entry) = s.store.resume_map.get(&path).cloned() {
                    s.seek_ms(entry.position_ms);
                    s.show_osd(format!("Resumed at {}", format_time_ms(entry.position_ms)), None);
                }
            }
        }
        PaletteAction::DismissResumePrompt => {
            s.resume_prompt = None;
            s.show_osd("Resume Prompt Dismissed", None);
        }
        PaletteAction::DismissErrorBanner => {
            s.last_error = None;
        }
        PaletteAction::ToggleUiHidden => s.toggle_ui_hidden(),
        PaletteAction::ToggleFullscreen => {
            tx.toggle_full_screen();
            s.show_osd("Toggle Fullscreen", Some("F"));
        }

        // Step / relative & extra controls
        PaletteAction::StepSpeed(delta) => s.set_rate(s.rate + delta, None),
        PaletteAction::StepVolume(delta) => s.set_volume(s.volume + delta, None),
        PaletteAction::StepSubtitleDelayMs(delta) => s.set_sub_delay_ms(s.sub_delay_ms + delta, None),
        PaletteAction::StepAudioDelayMs(delta) => s.set_audio_delay_ms(s.audio_delay_ms + delta, None),
        PaletteAction::RefreshAudioDevices => {
            s.engine.send(EngineCommand::RefreshAudioDevices);
            s.show_osd("Refreshing Audio Devices…", None);
        }
        PaletteAction::SetEqPreamp(db) => {
            s.eq_enabled = true;
            s.eq_preamp = db.clamp(-20.0, 20.0);
            s.sync_equalizer();
            s.show_osd(format!("EQ Preamp: {:+.1} dB", s.eq_preamp), None);
        }
        PaletteAction::ResetEqualizer => {
            s.apply_eq_preset("Flat");
            s.show_osd("Equalizer Reset to Flat", None);
        }
        PaletteAction::SetVideoHue(deg) => {
            s.video_adjust.enabled = true;
            s.video_adjust.hue = deg.clamp(-180.0, 180.0);
            s.save_video_adjust();
            s.show_osd(format!("Video Hue: {:+.0}°", s.video_adjust.hue), None);
        }
        PaletteAction::ResetAllVideoTransforms => {
            s.reset_video_transforms();
            s.show_osd("All Video Transforms & Filters Reset", None);
        }
        PaletteAction::ResetCurrentVideoPrefs => s.reset_current_media_prefs(),

        // Library, folders, and playlists
        PaletteAction::PlayLibraryItem(item) => s.play_library_item(&item),
        PaletteAction::EnqueueLibraryItem(item) => s.enqueue_library_item(&item),
        PaletteAction::PlayRecentEntry(path, title, folder, is_audio) => {
            let item = LibraryItem {
                path: path.clone(),
                file_path: Some(PathBuf::from(&path)),
                title,
                folder_name: folder,
                folder_path: PathBuf::from(&path).parent().map(PathBuf::from),
                kind: if is_audio {
                    MediaKind::Audio
                } else {
                    MediaKind::Video
                },
                size_bytes: 0,
                modified_epoch: 0,
                duration_label: String::new(),
            };
            s.play_library_item(&item);
        }
        PaletteAction::SetLibrarySort(ord) => {
            s.library_sort = ord;
            s.show_osd(format!("Library Sort: {}", ord.label()), None);
        }
        PaletteAction::CycleLibrarySort => {
            s.library_sort = s.library_sort.next();
            s.show_osd(format!("Library Sort: {}", s.library_sort.label()), None);
        }
        PaletteAction::SetLibraryViewStyle(st) => {
            s.library_view_style = st;
            s.show_osd(
                match st {
                    LibraryViewStyle::Grid => "Library View: Grid",
                    LibraryViewStyle::List => "Library View: List",
                },
                None,
            );
        }
        PaletteAction::ToggleLibraryViewStyle => {
            s.library_view_style = match s.library_view_style {
                LibraryViewStyle::Grid => LibraryViewStyle::List,
                LibraryViewStyle::List => LibraryViewStyle::Grid,
            };
            s.show_osd(
                match s.library_view_style {
                    LibraryViewStyle::Grid => "Library View: Grid",
                    LibraryViewStyle::List => "Library View: List",
                },
                None,
            );
        }
        PaletteAction::RescanLibrary => {
            s.trigger_library_scan();
            s.show_osd("Rescanning Library Folders…", None);
        }
        PaletteAction::ClearLibraryFolderFilter => {
            s.library_folder_filter = None;
            s.show_osd("Folder Filter Cleared", None);
        }
        PaletteAction::ClearLibrarySearch => {
            s.library_search = TextEdit::new("");
            s.show_osd("Library Search Cleared", None);
        }
        PaletteAction::TogglePinFolder(dir) => {
            s.toggle_pin_folder(dir);
            s.show_osd("Updated Pinned Folders", None);
        }
        PaletteAction::RemoveWatchedFolder(dir) => {
            s.store.folders.retain(|f| f != &dir);
            s.store.pinned_folders.retain(|f| f != &dir);
            s.persist_library();
            s.trigger_library_scan();
            s.show_osd("Removed Watched Folder", None);
        }
        PaletteAction::OpenPinnedFolder(idx) => {
            s.settings_open = false;
            s.view_mode = ViewMode::Home;
            s.library_section = LibrarySection::Pinned(idx);
            s.library_folder_filter = None;
        }
        PaletteAction::OpenPlaylist(id) => {
            s.settings_open = false;
            s.view_mode = ViewMode::Home;
            s.library_section = LibrarySection::Playlists;
            s.active_playlist_id = Some(id);
        }
        PaletteAction::AddCurrentToPlaylist(id) => {
            s.add_current_to_playlist(&id);
        }
    }
}
