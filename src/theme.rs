#![allow(dead_code)]

use rune::Color;
use rune_kit::{Kit, PaletteSeed};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum ThemeMode {
    #[default]
    Dark,
    Light,
    System,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AccentPreset {
    pub id: &'static str,
    pub label: &'static str,
    pub hex: &'static str,
    pub rgb: u32,
}

pub const ACCENT_PRESETS: &[AccentPreset] = &[
    AccentPreset {
        id: "ansuz-amber",
        label: "Ansuz Amber",
        hex: "#FF8800",
        rgb: 0xFF8800,
    },
    AccentPreset {
        id: "electric-blue",
        label: "Cobalt",
        hex: "#3B82F6",
        rgb: 0x3B82F6,
    },
    AccentPreset {
        id: "emerald",
        label: "Emerald",
        hex: "#10B981",
        rgb: 0x10B981,
    },
    AccentPreset {
        id: "violet",
        label: "Violet",
        hex: "#8B5CF6",
        rgb: 0x8B5CF6,
    },
    AccentPreset {
        id: "rose",
        label: "Crimson",
        hex: "#F43F5E",
        rgb: 0xF43F5E,
    },
    AccentPreset {
        id: "amber",
        label: "Amber",
        hex: "#F59E0B",
        rgb: 0xF59E0B,
    },
];

/// Juxtopposed VLC Redesign visual tokens: matte dark charcoal (or crisp neutral light),
/// subtle rectangular corners, and customizable accent color.
#[derive(Clone, Copy, Debug)]
pub struct VlcTokens {
    pub dark: bool,
    pub canvas: Color,
    pub surface: Color,
    pub surface_elevated: Color,
    pub surface_hover: Color,
    pub surface_active: Color,
    pub chrome_overlay: Color,
    pub chrome_scrim: Color,
    pub border: Color,
    pub border_subtle: Color,
    pub text: Color,
    pub text_secondary: Color,
    pub text_muted: Color,
    pub accent: Color,
    pub accent_soft: Color,
    pub accent_text: Color,
    pub danger: Color,
    pub vol_green: Color,
    pub vol_yellow: Color,
    pub vol_red: Color,
    pub r_sm: f32,
    pub r_md: f32,
    pub r_lg: f32,
}

impl VlcTokens {
    pub fn resolve(mode: ThemeMode, system_dark: bool, accent_hex: &str) -> Self {
        let dark = match mode {
            ThemeMode::Dark => true,
            ThemeMode::Light => false,
            ThemeMode::System => system_dark,
        };
        let accent = parse_hex_color(accent_hex).unwrap_or_else(|| Color::srgb(0xFF8800));
        let accent_soft = Color {
            r: accent.r,
            g: accent.g,
            b: accent.b,
            a: if dark { 0.18 } else { 0.14 },
        };
        let accent_text = if accent.luminance() > 0.42 {
            Color::srgb(0x111113)
        } else {
            Color::srgb(0xFFFFFF)
        };

        if dark {
            Self {
                dark: true,
                canvas: Color::srgb(0x0B0B0C),
                surface: Color::srgb(0x131315),
                surface_elevated: Color::srgb(0x1B1B1F),
                surface_hover: Color::srgb(0x232328),
                surface_active: Color::srgb(0x2B2B32),
                chrome_overlay: Color::srgba(0x111113E6),
                chrome_scrim: Color::srgba(0x000000A8),
                border: Color::srgb(0x2A2A30),
                border_subtle: Color::srgb(0x1E1E23),
                text: Color::srgb(0xF2F2F5),
                text_secondary: Color::srgb(0xB4B4BC),
                text_muted: Color::srgb(0x767680),
                accent,
                accent_soft,
                accent_text,
                danger: Color::srgb(0xEF4444),
                vol_green: Color::srgb(0x76C92E),
                vol_yellow: Color::srgb(0xEAB308),
                vol_red: Color::srgb(0xEF4444),
                r_sm: 4.0,
                r_md: 6.0,
                r_lg: 8.0,
            }
        } else {
            Self {
                dark: false,
                canvas: Color::srgb(0xF5F5F7),
                surface: Color::srgb(0xFFFFFF),
                surface_elevated: Color::srgb(0xEFEFF2),
                surface_hover: Color::srgb(0xE6E6EB),
                surface_active: Color::srgb(0xDCDCE3),
                chrome_overlay: Color::srgba(0xFFFFFFEB),
                chrome_scrim: Color::srgba(0x0A0A0CA0),
                border: Color::srgb(0xD6D6DE),
                border_subtle: Color::srgb(0xE5E5EC),
                text: Color::srgb(0x141418),
                text_secondary: Color::srgb(0x4E4E58),
                text_muted: Color::srgb(0x7C7C88),
                accent,
                accent_soft,
                accent_text,
                danger: Color::srgb(0xDC2626),
                vol_green: Color::srgb(0x65A30D),
                vol_yellow: Color::srgb(0xCA8A04),
                vol_red: Color::srgb(0xDC2626),
                r_sm: 4.0,
                r_md: 6.0,
                r_lg: 8.0,
            }
        }
    }

    pub fn build_kit(&self) -> Kit {
        Kit::from_palette(PaletteSeed {
            bg: self.surface,
            fg: self.text,
            accent: self.accent,
        })
    }
}

pub fn parse_hex_color(raw: &str) -> Option<Color> {
    let trimmed = raw.trim().trim_start_matches('#');
    if trimmed.len() == 6 {
        let rgb = u32::from_str_radix(trimmed, 16).ok()?;
        Some(Color::srgb(rgb))
    } else {
        None
    }
}
