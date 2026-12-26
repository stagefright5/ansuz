#![allow(dead_code)]

use rune::Icon;

/// Dark-surface Dock-optimized flat 2D Magic Rune × VLC emblem (bold minimal Bind-Rune on clean orange cone + bottom reflective band).
pub const VLC_RUNE_DARK: Icon = Icon::svg(
    "vlc-rune-dark",
    r##"<svg viewBox="0 0 24 24" xmlns="http://www.w3.org/2000/svg">
  <circle cx="12" cy="12.2" r="9.0" stroke="#5C6378" stroke-width="1.0" fill="none"/>
  <polygon points="3.0,11.2 4.0,12.2 3.0,13.2 2.0,12.2" fill="#FF8C18"/>
  <polygon points="21.0,11.2 22.0,12.2 21.0,13.2 20.0,12.2" fill="#FF8C18"/>
  <path d="M11.1 2.7C11.4 2.0 12.6 2.0 12.9 2.7L18.1 18.2H5.9L11.1 2.7Z" fill="#EC6300"/>
  <path d="M6.4 16.3H17.6L18.0 17.5H6.0L6.4 16.3Z" fill="#FFFFFF"/>
  <rect x="4.0" y="18.1" width="16.0" height="2.3" rx="1.1" fill="#3D4352"/>
  <path d="M12 6.8V15.4M12 8.9L14.2 11.1L12 13.3L9.8 11.1ZM12 8.2L10.4 6.8M12 8.2L13.6 6.8M12 13.3L9.7 15.4M12 13.3L14.3 15.4" stroke="#FFFDF5" stroke-width="1.35" stroke-linejoin="miter" stroke-linecap="butt" fill="none"/>
</svg>"##,
);

/// Light-surface Dock-optimized flat 2D Magic Rune × VLC emblem (bold minimal Bind-Rune on clean orange cone + bottom reflective band).
pub const VLC_RUNE_LIGHT: Icon = Icon::svg(
    "vlc-rune-light",
    r##"<svg viewBox="0 0 24 24" xmlns="http://www.w3.org/2000/svg">
  <circle cx="12" cy="12.2" r="9.0" stroke="#A6AEC2" stroke-width="1.0" fill="none"/>
  <polygon points="3.0,11.2 4.0,12.2 3.0,13.2 2.0,12.2" fill="#E86600"/>
  <polygon points="21.0,11.2 22.0,12.2 21.0,13.2 20.0,12.2" fill="#E86600"/>
  <path d="M11.1 2.7C11.4 2.0 12.6 2.0 12.9 2.7L18.1 18.2H5.9L11.1 2.7Z" fill="#EC6300"/>
  <path d="M6.4 16.3H17.6L18.0 17.5H6.0L6.4 16.3Z" fill="#FFFFFF"/>
  <rect x="4.0" y="18.1" width="16.0" height="2.3" rx="1.1" fill="#232732"/>
  <rect x="4.4" y="19.7" width="15.2" height="0.8" rx="0.4" fill="#E06000"/>
  <path d="M12 6.8V15.4M12 8.9L14.2 11.1L12 13.3L9.8 11.1ZM12 8.2L10.4 6.8M12 8.2L13.6 6.8M12 13.3L9.7 15.4M12 13.3L14.3 15.4" stroke="#FFFDF5" stroke-width="1.35" stroke-linejoin="miter" stroke-linecap="butt" fill="none"/>
</svg>"##,
);

/// Returns the Dark or Light Magic Rune × VLC emblem matching the active UI theme.
pub fn vlc_rune(dark: bool) -> &'static Icon {
    if dark {
        &VLC_RUNE_DARK
    } else {
        &VLC_RUNE_LIGHT
    }
}

/// Legacy alias pointing to the dark Magic Rune cone emblem.
pub const VLC_CONE: Icon = VLC_RUNE_DARK;

pub const PLAY: Icon = Icon {
    name: "play",
    view: 24.0,
    body: r#"<path d="M7.5 5.4C7.5 4.6 8.4 4.1 9.1 4.5L19.1 11.1C19.7 11.5 19.7 12.5 19.1 12.9L9.1 19.5C8.4 19.9 7.5 19.4 7.5 18.6V5.4Z" fill="currentColor"/>"#,
};

pub const PAUSE: Icon = Icon {
    name: "pause",
    view: 24.0,
    body: r#"<rect x="6" y="4.5" width="4.2" height="15" rx="1.2" fill="currentColor"/><rect x="13.8" y="4.5" width="4.2" height="15" rx="1.2" fill="currentColor"/>"#,
};

pub const PREV: Icon = Icon {
    name: "prev",
    view: 24.0,
    body: r#"<rect x="5" y="5.5" width="2.2" height="13" rx="0.8" fill="currentColor"/><path d="M18.2 6.2C18.2 5.5 17.4 5.1 16.8 5.5L8.6 11.2C8.1 11.6 8.1 12.4 8.6 12.8L16.8 18.5C17.4 18.9 18.2 18.5 18.2 17.8V6.2Z" fill="currentColor"/>"#,
};

pub const NEXT: Icon = Icon {
    name: "next",
    view: 24.0,
    body: r#"<rect x="16.8" y="5.5" width="2.2" height="13" rx="0.8" fill="currentColor"/><path d="M5.8 6.2C5.8 5.5 6.6 5.1 7.2 5.5L15.4 11.2C15.9 11.6 15.9 12.4 15.4 12.8L7.2 18.5C6.6 18.9 5.8 18.5 5.8 17.8V6.2Z" fill="currentColor"/>"#,
};

pub const STOP: Icon = Icon {
    name: "stop",
    view: 24.0,
    body: r#"<rect x="5.5" y="5.5" width="13" height="13" rx="2" fill="currentColor"/>"#,
};

pub const VOLUME: Icon = Icon {
    name: "volume",
    view: 24.0,
    body: r#"<path d="M4 9.5H7.8L13 5.2V18.8L7.8 14.5H4V9.5Z" fill="currentColor"/><path d="M16.2 8.8C17.4 9.7 18 10.8 18 12C18 13.2 17.4 14.3 16.2 15.2" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" fill="none"/><path d="M18.6 6.2C20.4 7.7 21.4 9.8 21.4 12C21.4 14.2 20.4 16.3 18.6 17.8" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" fill="none"/>"#,
};

pub const VOLUME_MUTE: Icon = Icon {
    name: "volume-mute",
    view: 24.0,
    body: r#"<path d="M4 9.5H7.8L13 5.2V18.8L7.8 14.5H4V9.5Z" fill="currentColor"/><path d="M16 9.5L21 14.5M21 9.5L16 14.5" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" fill="none"/>"#,
};

pub const AUDIO_WAVE: Icon = Icon {
    name: "audio-wave",
    view: 24.0,
    body: r#"<path d="M4 10V14M8 7V17M12 4.5V19.5M16 7.5V16.5M20 10V14" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" fill="none"/>"#,
};

pub const SUBTITLES: Icon = Icon {
    name: "subtitles",
    view: 24.0,
    body: r#"<rect x="3" y="5" width="18" height="14" rx="2.5" stroke="currentColor" stroke-width="1.8" fill="none"/><path d="M6.5 13H11M13 13H17.5M6.5 16H14.5" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"/>"#,
};

pub const SLIDERS: Icon = Icon {
    name: "sliders",
    view: 24.0,
    body: r#"<path d="M4 7H20M4 12H20M4 17H20" stroke="currentColor" stroke-width="1.7" stroke-linecap="round"/><circle cx="9" cy="7" r="2.2" fill="currentColor"/><circle cx="15.5" cy="12" r="2.2" fill="currentColor"/><circle cx="10.5" cy="17" r="2.2" fill="currentColor"/>"#,
};

pub const QUEUE: Icon = Icon {
    name: "queue",
    view: 24.0,
    body: r#"<path d="M4 6.5H19M4 11.5H15M4 16.5H12" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"/><path d="M16 14.2L20.5 16.8L16 19.4V14.2Z" fill="currentColor"/>"#,
};

pub const SIDEBAR: Icon = Icon {
    name: "sidebar",
    view: 24.0,
    body: r#"<rect x="3.5" y="4.5" width="17" height="15" rx="2.2" stroke="currentColor" stroke-width="1.7" fill="none"/><path d="M9.5 4.5V19.5" stroke="currentColor" stroke-width="1.7"/>"#,
};

pub const HOME: Icon = Icon {
    name: "home",
    view: 24.0,
    body: r#"<path d="M4 10.5L12 4L20 10.5V19C20 19.6 19.6 20 19 20H14.5V14.5H9.5V20H5C4.4 20 4 19.6 4 19V10.5Z" stroke="currentColor" stroke-width="1.7" stroke-linejoin="round" fill="none"/>"#,
};

pub const VIDEO_FOLDER: Icon = Icon {
    name: "video-folder",
    view: 24.0,
    body: r#"<path d="M3.5 6.5C3.5 5.7 4.2 5 5 5H9.6L11.4 7H19C19.8 7 20.5 7.7 20.5 8.5V17.5C20.5 18.3 19.8 19 19 19H5C4.2 19 3.5 18.3 3.5 17.5V6.5Z" stroke="currentColor" stroke-width="1.7" fill="none"/><path d="M10.5 10.6L14.8 13L10.5 15.4V10.6Z" fill="currentColor"/>"#,
};

pub const MUSIC_FOLDER: Icon = Icon {
    name: "music-folder",
    view: 24.0,
    body: r#"<path d="M3.5 6.5C3.5 5.7 4.2 5 5 5H9.6L11.4 7H19C19.8 7 20.5 7.7 20.5 8.5V17.5C20.5 18.3 19.8 19 19 19H5C4.2 19 3.5 18.3 3.5 17.5V6.5Z" stroke="currentColor" stroke-width="1.7" fill="none"/><path d="M12.5 15.5V10.2L15.8 9.6V14.2" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round" fill="none"/><circle cx="11.2" cy="15.7" r="1.4" fill="currentColor"/>"#,
};

pub const NETWORK: Icon = Icon {
    name: "network",
    view: 24.0,
    body: r#"<circle cx="12" cy="12" r="2.2" fill="currentColor"/><path d="M8.5 8.5C6.7 10.4 6.7 13.6 8.5 15.5M15.5 8.5C17.3 10.4 17.3 13.6 15.5 15.5M5.8 5.8C2.5 9.2 2.5 14.8 5.8 18.2M18.2 5.8C21.5 9.2 21.5 14.8 18.2 18.2" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" fill="none"/>"#,
};

pub const RECENT: Icon = Icon {
    name: "recent",
    view: 24.0,
    body: r#"<circle cx="12" cy="12" r="8" stroke="currentColor" stroke-width="1.7" fill="none"/><path d="M12 7.5V12.2L15.2 14" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};

pub const FOLDER: Icon = Icon {
    name: "folder",
    view: 24.0,
    body: r#"<path d="M3.5 6.5C3.5 5.7 4.2 5 5 5H9.6L11.4 7H19C19.8 7 20.5 7.7 20.5 8.5V17.5C20.5 18.3 19.8 19 19 19H5C4.2 19 3.5 18.3 3.5 17.5V6.5Z" stroke="currentColor" stroke-width="1.7" fill="none"/>"#,
};

pub const PLUS: Icon = Icon {
    name: "plus",
    view: 24.0,
    body: r#"<path d="M12 5V19M5 12H19" stroke="currentColor" stroke-width="1.9" stroke-linecap="round"/>"#,
};

pub const CLOSE: Icon = Icon {
    name: "close",
    view: 24.0,
    body: r#"<path d="M6 6L18 18M18 6L6 18" stroke="currentColor" stroke-width="1.9" stroke-linecap="round"/>"#,
};

pub const FULLSCREEN: Icon = Icon {
    name: "fullscreen",
    view: 24.0,
    body: r#"<path d="M4.5 9.5V5.5C4.5 4.9 4.9 4.5 5.5 4.5H9.5M14.5 4.5H18.5C19.1 4.5 19.5 4.9 19.5 5.5V9.5M19.5 14.5V18.5C19.5 19.1 19.1 19.5 18.5 19.5H14.5M9.5 19.5H5.5C4.9 19.5 4.5 19.1 4.5 18.5V14.5" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" fill="none"/>"#,
};

pub const PIP: Icon = Icon {
    name: "pip",
    view: 24.0,
    body: r#"<rect x="3.5" y="5" width="17" height="14" rx="2" stroke="currentColor" stroke-width="1.7" fill="none"/><rect x="11.5" y="11" width="6.5" height="5" rx="1" fill="currentColor"/>"#,
};

pub const MENU_DOTS: Icon = Icon {
    name: "menu-dots",
    view: 24.0,
    body: r#"<circle cx="6" cy="12" r="1.6" fill="currentColor"/><circle cx="12" cy="12" r="1.6" fill="currentColor"/><circle cx="18" cy="12" r="1.6" fill="currentColor"/>"#,
};

pub const SEARCH: Icon = Icon {
    name: "search",
    view: 24.0,
    body: r#"<circle cx="11" cy="11" r="6.5" stroke="currentColor" stroke-width="1.8" fill="none"/><path d="M16 16L20.2 20.2" stroke="currentColor" stroke-width="1.9" stroke-linecap="round"/>"#,
};

pub const SETTINGS: Icon = Icon {
    name: "settings",
    view: 24.0,
    body: r#"<circle cx="12" cy="12" r="3" stroke="currentColor" stroke-width="1.8" fill="none"/><path d="M12 3.5V6M12 18V20.5M3.5 12H6M18 12H20.5M6 6L7.8 7.8M16.2 16.2L18 18M18 6L16.2 7.8M7.8 16.2L6 18" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"/>"#,
};

pub const SHUFFLE: Icon = Icon {
    name: "shuffle",
    view: 24.0,
    body: r#"<path d="M4 7H7.5L15.5 17H20M17.5 14.5L20 17L17.5 19.5M4 17H7.5L9.8 14.1M14.2 9.9L15.5 7H20M17.5 4.5L20 7L17.5 9.5" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};

pub const REPEAT: Icon = Icon {
    name: "repeat",
    view: 24.0,
    body: r#"<path d="M4.5 11.5V9.5C4.5 7.8 5.8 6.5 7.5 6.5H19M16.5 4L19.5 6.5L16.5 9M19.5 12.5V14.5C19.5 16.2 18.2 17.5 16.5 17.5H5M7.5 20L4.5 17.5L7.5 15" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};

pub const SORT: Icon = Icon {
    name: "sort",
    view: 24.0,
    body: r#"<path d="M7 5V19M7 19L4 16M7 19L10 16M17 19V5M17 5L14 8M17 5L20 8" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};

pub const GRID: Icon = Icon {
    name: "grid",
    view: 24.0,
    body: r#"<rect x="4" y="4" width="6.5" height="6.5" rx="1.2" stroke="currentColor" stroke-width="1.7" fill="none"/><rect x="13.5" y="4" width="6.5" height="6.5" rx="1.2" stroke="currentColor" stroke-width="1.7" fill="none"/><rect x="4" y="13.5" width="6.5" height="6.5" rx="1.2" stroke="currentColor" stroke-width="1.7" fill="none"/><rect x="13.5" y="13.5" width="6.5" height="6.5" rx="1.2" stroke="currentColor" stroke-width="1.7" fill="none"/>"#,
};

pub const LIST: Icon = Icon {
    name: "list",
    view: 24.0,
    body: r#"<path d="M8 7H20M8 12H20M8 17H20" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"/><circle cx="4.5" cy="7" r="1.2" fill="currentColor"/><circle cx="4.5" cy="12" r="1.2" fill="currentColor"/><circle cx="4.5" cy="17" r="1.2" fill="currentColor"/>"#,
};

pub const INFO: Icon = Icon {
    name: "info",
    view: 24.0,
    body: r#"<circle cx="12" cy="12" r="8.5" stroke="currentColor" stroke-width="1.6" fill="none"/><path d="M12 11V16.2" stroke="currentColor" stroke-width="1.8" stroke-linecap="round"/><circle cx="12" cy="8" r="1.1" fill="currentColor"/>"#,
};

pub const CHEVRON_DOWN: Icon = Icon {
    name: "chevron-down",
    view: 24.0,
    body: r#"<path d="M6.5 9.5L12 15L17.5 9.5" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};

pub const CHEVRON_RIGHT: Icon = Icon {
    name: "chevron-right",
    view: 24.0,
    body: r#"<path d="M9.5 6.5L15 12L9.5 17.5" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};

pub const EXPAND: Icon = Icon {
    name: "expand",
    view: 24.0,
    body: r#"<path d="M14 5H19V10M19 5L13 11M10 19H5V14M5 19L11 13" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" fill="none"/>"#,
};

pub const KEYBOARD: Icon = Icon {
    name: "keyboard",
    view: 24.0,
    body: r#"<rect x="3" y="6" width="18" height="12" rx="2" stroke="currentColor" stroke-width="1.7" fill="none"/><path d="M6.5 10H8M10 10H11.5M13.5 10H15M17 10H17.5M8 14H16" stroke="currentColor" stroke-width="1.7" stroke-linecap="round"/>"#,
};

pub const FILM: Icon = Icon {
    name: "film",
    view: 24.0,
    body: r#"<rect x="3.5" y="5" width="17" height="14" rx="2" stroke="currentColor" stroke-width="1.7" fill="none"/><path d="M7.5 5V19M16.5 5V19M3.5 9.5H7.5M3.5 14.5H7.5M16.5 9.5H20.5M16.5 14.5H20.5" stroke="currentColor" stroke-width="1.6"/>"#,
};
