#![allow(dead_code)]

use std::cmp::Ordering;
use std::fs;
use std::path::{Path, PathBuf};

use crate::persistence::{is_audio_file, is_media_file, is_video_file, SavedStream};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MediaKind {
    Video,
    Audio,
    Stream,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LibraryItem {
    pub path: String,
    pub file_path: Option<PathBuf>,
    pub title: String,
    pub folder_name: String,
    pub folder_path: Option<PathBuf>,
    pub kind: MediaKind,
    pub size_bytes: u64,
    pub modified_epoch: u64,
    pub duration_label: String,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SortOrder {
    #[default]
    NameAsc,
    DateDesc,
    UnwatchedFirst,
    WatchedFirst,
}

impl SortOrder {
    pub const ALL: &'static [Self] = &[
        Self::NameAsc,
        Self::DateDesc,
        Self::UnwatchedFirst,
        Self::WatchedFirst,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::NameAsc => "Name (A–Z)",
            Self::DateDesc => "Recently Modified",
            Self::UnwatchedFirst => "Unwatched First",
            Self::WatchedFirst => "Watched First",
        }
    }

    pub fn next(self) -> Self {
        match self {
            Self::NameAsc => Self::DateDesc,
            Self::DateDesc => Self::UnwatchedFirst,
            Self::UnwatchedFirst => Self::WatchedFirst,
            Self::WatchedFirst => Self::NameAsc,
        }
    }
}

/// Recursively scan a list of folders for supported media files (capped depth for safety).
pub fn scan_folders(folders: &[PathBuf]) -> Vec<LibraryItem> {
    let mut items = Vec::new();
    for root in folders {
        scan_dir_recursive(root, 0, &mut items);
    }
    items.sort_by(|a, b| natural_cmp(&a.title, &b.title));
    items
}

fn scan_dir_recursive(dir: &Path, depth: usize, out: &mut Vec<LibraryItem>) {
    if depth > 5 || out.len() >= 2500 {
        return;
    }
    let Ok(rd) = fs::read_dir(dir) else { return };
    for entry in rd.flatten() {
        let path = entry.path();
        if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
            if name.starts_with('.') {
                continue;
            }
        }
        if path.is_dir() {
            scan_dir_recursive(&path, depth + 1, out);
        } else if is_media_file(&path) {
            out.push(item_from_path(&path));
        }
    }
}

pub fn item_from_path(path: &Path) -> LibraryItem {
    let title = path
        .file_name()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| path.display().to_string());
    let folder_path = path.parent().map(Path::to_path_buf);
    let folder_name = folder_path
        .as_ref()
        .and_then(|p| p.file_name())
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| "Files".into());
    let meta = fs::metadata(path).ok();
    let size_bytes = meta.as_ref().map(|m| m.len()).unwrap_or(0);
    let modified_epoch = meta
        .and_then(|m| m.modified().ok())
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let kind = if is_audio_file(path) {
        MediaKind::Audio
    } else if is_video_file(path) {
        MediaKind::Video
    } else {
        MediaKind::Video
    };

    LibraryItem {
        path: path.display().to_string(),
        file_path: Some(path.to_path_buf()),
        title,
        folder_name,
        folder_path,
        kind,
        size_bytes,
        modified_epoch,
        duration_label: format_size(size_bytes),
    }
}

/// Find sibling media files in the same directory in natural episode order (for auto-queue).
pub fn sibling_media_files(path: &Path) -> Vec<PathBuf> {
    let Some(parent) = path.parent() else {
        return vec![path.to_path_buf()];
    };
    let target_is_audio = is_audio_file(path);
    let Ok(rd) = fs::read_dir(parent) else {
        return vec![path.to_path_buf()];
    };
    let mut files: Vec<PathBuf> = rd
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            p.is_file()
                && if target_is_audio {
                    is_audio_file(p)
                } else {
                    is_video_file(p)
                }
        })
        .collect();
    files.sort_by(|a, b| {
        let sa = a.file_name().map(|n| n.to_string_lossy()).unwrap_or_default();
        let sb = b.file_name().map(|n| n.to_string_lossy()).unwrap_or_default();
        natural_cmp(&sa, &sb)
    });
    if files.is_empty() {
        vec![path.to_path_buf()]
    } else {
        files
    }
}

/// Parse an `.m3u` / `.m3u8` text payload into saved network streams.
pub fn parse_m3u_playlist(content: &str, default_group: &str) -> Vec<SavedStream> {
    let mut out = Vec::new();
    let mut pending_title: Option<String> = None;
    for raw in content.lines() {
        let line = raw.trim();
        if line.is_empty() {
            continue;
        }
        if let Some(rest) = line.strip_prefix("#EXTINF:") {
            if let Some((_, title)) = rest.split_once(',') {
                let t = title.trim();
                if !t.is_empty() {
                    pending_title = Some(t.to_string());
                }
            }
        } else if !line.starts_with('#') {
            let name = pending_title.take().unwrap_or_else(|| {
                line.rsplit('/')
                    .next()
                    .filter(|s| !s.is_empty())
                    .unwrap_or(line)
                    .to_string()
            });
            let id = format!("stream-{}", out.len() + 1);
            out.push(SavedStream {
                id,
                name,
                url: line.to_string(),
                group: default_group.to_string(),
            });
        }
    }
    out
}

/// Natural sort comparator so `S01E02` comes before `S01E10`.
pub fn natural_cmp(a: &str, b: &str) -> Ordering {
    let mut ia = a.chars().peekable();
    let mut ib = b.chars().peekable();

    loop {
        match (ia.peek(), ib.peek()) {
            (None, None) => return Ordering::Equal,
            (None, Some(_)) => return Ordering::Less,
            (Some(_), None) => return Ordering::Greater,
            (Some(ca), Some(cb)) if ca.is_ascii_digit() && cb.is_ascii_digit() => {
                let mut na = String::new();
                while let Some(&c) = ia.peek() {
                    if c.is_ascii_digit() {
                        na.push(c);
                        ia.next();
                    } else {
                        break;
                    }
                }
                let mut nb = String::new();
                while let Some(&c) = ib.peek() {
                    if c.is_ascii_digit() {
                        nb.push(c);
                        ib.next();
                    } else {
                        break;
                    }
                }
                let va = na.trim_start_matches('0');
                let vb = nb.trim_start_matches('0');
                let ord = va.len().cmp(&vb.len()).then_with(|| va.cmp(vb));
                if ord != Ordering::Equal {
                    return ord;
                }
            }
            (Some(_), Some(_)) => {
                let ca = ia.next().unwrap().to_ascii_lowercase();
                let cb = ib.next().unwrap().to_ascii_lowercase();
                let ord = ca.cmp(&cb);
                if ord != Ordering::Equal {
                    return ord;
                }
            }
        }
    }
}

pub fn format_size(bytes: u64) -> String {
    const KB: f64 = 1024.0;
    const MB: f64 = KB * 1024.0;
    const GB: f64 = MB * 1024.0;
    let b = bytes as f64;
    if b >= GB {
        format!("{:.1} GB", b / GB)
    } else if b >= MB {
        format!("{:.0} MB", b / MB)
    } else if b >= KB {
        format!("{:.0} KB", b / KB)
    } else if bytes > 0 {
        format!("{bytes} B")
    } else {
        String::new()
    }
}

pub fn format_time_ms(ms: i64) -> String {
    let total_secs = (ms.max(0) / 1000) as u64;
    let h = total_secs / 3600;
    let m = (total_secs % 3600) / 60;
    let s = total_secs % 60;
    if h > 0 {
        format!("{h:02}:{m:02}:{s:02}")
    } else {
        format!("{m:02}:{s:02}")
    }
}

/// Populate realistic demo items for deterministic headless screenshots & tests.
pub fn sample_demo_library() -> Vec<LibraryItem> {
    let episodes = [
        ("The_Wand_S01E01.mp4", "S01", "22:45", 420_000_000),
        ("The_Wand_S01E02.mp4", "S01", "23:12", 448_000_000),
        ("The_Wand_S01E03.mp4", "S01", "21:58", 410_000_000),
        ("The_Wand_S01E04.mp4", "S01", "24:05", 465_000_000),
        ("The_Wand_S01E05.mp4", "S01", "23:06", 452_000_000),
        ("The_Wand_S01E06.mp4", "S01", "22:51", 440_000_000),
        ("The_Wand_S01E07.mp4", "S01", "23:34", 460_000_000),
        ("Dune_Part_Two_4K_HDR.mkv", "Movies", "2:46:10", 14_200_000_000),
    ];
    let songs = [
        ("untangle - juxtopposed.flac", "My Songs", "03:42", 28_000_000),
        ("moonlight - juxtopposed.flac", "My Songs", "04:15", 32_000_000),
        ("black bird - juxtopposed.flac", "My Songs", "03:18", 25_000_000),
    ];

    let mut out = Vec::new();
    for (i, (name, folder, dur, sz)) in episodes.iter().enumerate() {
        out.push(LibraryItem {
            path: format!("/demo/{folder}/{name}"),
            file_path: Some(PathBuf::from(format!("/demo/{folder}/{name}"))),
            title: (*name).into(),
            folder_name: (*folder).into(),
            folder_path: Some(PathBuf::from(format!("/demo/{folder}"))),
            kind: MediaKind::Video,
            size_bytes: *sz,
            modified_epoch: 1_760_000_000 + (i as u64) * 3600,
            duration_label: (*dur).into(),
        });
    }
    for (i, (name, folder, dur, sz)) in songs.iter().enumerate() {
        out.push(LibraryItem {
            path: format!("/demo/{folder}/{name}"),
            file_path: Some(PathBuf::from(format!("/demo/{folder}/{name}"))),
            title: (*name).into(),
            folder_name: (*folder).into(),
            folder_path: Some(PathBuf::from(format!("/demo/{folder}"))),
            kind: MediaKind::Audio,
            size_bytes: *sz,
            modified_epoch: 1_760_100_000 + (i as u64) * 3600,
            duration_label: (*dur).into(),
        });
    }
    out
}
