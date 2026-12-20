use crate::art::Art;
use crate::auth;
use crate::discord::{Discord, Headline};
use crate::hotkeys::{self, Combo, Command, Hotkeys};
use crate::media::Media;
use crate::player::Player;
use crate::ui;
use crate::update::{self, Plan};
use crate::ytm::{Account, Client, Item, Lyrics, Page, QUICK_PICKS, Section, VIDEO_FRAME_HOST};
use crate::{APP_NAME, VERSION};
use eframe::egui::{self, Key, Modifiers, PointerButton};
use serde::{Deserialize, Serialize};
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::mpsc::{self, Receiver, Sender};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const RECENT_LIMIT: usize = 100;
const HISTORY_LOG_LIMIT: usize = 500;
const HISTORY_REPLAY_DEBOUNCE_SECS: u64 = 30;
const CACHED_PAGES: usize = 6;
const PAGES_KEPT_ON_TRIM: usize = 3;
const SEARCH_DEBOUNCE: Duration = Duration::from_millis(350);
const RESTART_AFTER_MS: u64 = 3000;
const NOTICE_TIME: Duration = Duration::from_secs(6);
const UPDATE_NOTICE_TIME: Duration = Duration::from_secs(20);
const LATEST_RELEASE: &str = concat!(env!("CARGO_PKG_REPOSITORY"), "/releases/latest");
const PLAYED_KEPT: usize = 50;
const PROGRESS_TICK: Duration = Duration::from_millis(250);
const RADIO_MARGIN: usize = 2;
const HOME_SEEDS: usize = 3;
const COVER_LOOKUPS: usize = 2;
const QUEUED_COVERS: usize = 30;
const REMEMBERED_COVERS: usize = 1500;
const WINDOW_KEY: &str = "window";
pub const WINDOW_SIZE: [f32; 2] = [1360.0, 860.0];
pub const WINDOW_MIN: [f32; 2] = [940.0, 600.0];

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct CustomPlaylist {
    pub id: String,
    pub name: String,
    pub songs: Vec<Item>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum SettingsTab {
    #[default]
    General,
    Appearance,
    Playback,
    Equalizer,
    Performance,
    GamingMode,
    MiniMode,
    GlobalHotkeys,
    Discord,
    DataStorage,
    About,
}

#[allow(dead_code)]
impl SettingsTab {
    pub const ALL: [SettingsTab; 11] = [
        SettingsTab::General,
        SettingsTab::Appearance,
        SettingsTab::Playback,
        SettingsTab::Equalizer,
        SettingsTab::Performance,
        SettingsTab::GamingMode,
        SettingsTab::MiniMode,
        SettingsTab::GlobalHotkeys,
        SettingsTab::Discord,
        SettingsTab::DataStorage,
        SettingsTab::About,
    ];

    pub fn name(&self) -> &'static str {
        match self {
            SettingsTab::General => "General",
            SettingsTab::Appearance => "Appearance",
            SettingsTab::Playback => "Playback",
            SettingsTab::Equalizer => "Equalizer",
            SettingsTab::Performance => "Performance",
            SettingsTab::GamingMode => "Gaming Mode",
            SettingsTab::MiniMode => "Mini Mode",
            SettingsTab::GlobalHotkeys => "Global Hotkeys",
            SettingsTab::Discord => "Discord",
            SettingsTab::DataStorage => "Data & storage",
            SettingsTab::About => "About",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum ThemeMode {
    #[default]
    Dark,
    Light,
    System,
}

#[allow(dead_code)]
impl ThemeMode {
    pub const ALL: [ThemeMode; 3] = [
        ThemeMode::Dark,
        ThemeMode::Light,
        ThemeMode::System,
    ];

    pub fn name(&self) -> &'static str {
        match self {
            ThemeMode::Dark => "Dark",
            ThemeMode::Light => "Light",
            ThemeMode::System => "System",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum ThemePreset {
    #[default]
    Default,
    Catppuccin,
    TokyoNight,
    Caffeine,
    Neon,
    Breeze,
    Amoled,
}

#[allow(dead_code)]
impl ThemePreset {
    pub const ALL: [ThemePreset; 7] = [
        ThemePreset::Default,
        ThemePreset::Catppuccin,
        ThemePreset::TokyoNight,
        ThemePreset::Caffeine,
        ThemePreset::Neon,
        ThemePreset::Breeze,
        ThemePreset::Amoled,
    ];

    pub fn name(&self) -> &'static str {
        match self {
            ThemePreset::Default => "Default",
            ThemePreset::Catppuccin => "Catppuccin",
            ThemePreset::TokyoNight => "Tokyo Night",
            ThemePreset::Caffeine => "Caffeine",
            ThemePreset::Neon => "Neon",
            ThemePreset::Breeze => "Breeze",
            ThemePreset::Amoled => "AMOLED",
        }
    }

    pub fn base_color(&self) -> eframe::egui::Color32 {
        match self {
            ThemePreset::Default => eframe::egui::Color32::from_rgb(10, 11, 14),
            ThemePreset::Catppuccin => eframe::egui::Color32::from_rgb(30, 30, 46),
            ThemePreset::TokyoNight => eframe::egui::Color32::from_rgb(26, 27, 38),
            ThemePreset::Caffeine => eframe::egui::Color32::from_rgb(30, 24, 21),
            ThemePreset::Neon => eframe::egui::Color32::from_rgb(8, 8, 15),
            ThemePreset::Breeze => eframe::egui::Color32::from_rgb(15, 23, 29),
            ThemePreset::Amoled => eframe::egui::Color32::from_rgb(0, 0, 0),
        }
    }

    pub fn panel_color(&self) -> eframe::egui::Color32 {
        match self {
            ThemePreset::Default => eframe::egui::Color32::from_rgb(7, 8, 10),
            ThemePreset::Catppuccin => eframe::egui::Color32::from_rgb(24, 24, 37),
            ThemePreset::TokyoNight => eframe::egui::Color32::from_rgb(22, 22, 30),
            ThemePreset::Caffeine => eframe::egui::Color32::from_rgb(23, 18, 16),
            ThemePreset::Neon => eframe::egui::Color32::from_rgb(12, 12, 22),
            ThemePreset::Breeze => eframe::egui::Color32::from_rgb(11, 18, 23),
            ThemePreset::Amoled => eframe::egui::Color32::from_rgb(8, 8, 8),
        }
    }

    pub fn default_accent(&self) -> MiniPalette {
        match self {
            ThemePreset::Default => MiniPalette::CyberViolet,
            ThemePreset::Catppuccin => MiniPalette::CyberViolet,
            ThemePreset::TokyoNight => MiniPalette::CobaltBlue,
            ThemePreset::Caffeine => MiniPalette::AmberGold,
            ThemePreset::Neon => MiniPalette::ElectricCyan,
            ThemePreset::Breeze => MiniPalette::ElectricCyan,
            ThemePreset::Amoled => MiniPalette::SunsetCrimson,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum StreamQuality {
    #[default]
    High,
    Low,
}

#[allow(dead_code)]
impl StreamQuality {
    pub const ALL: [StreamQuality; 2] = [
        StreamQuality::High,
        StreamQuality::Low,
    ];

    pub fn name(&self) -> &'static str {
        match self {
            StreamQuality::High => "High Quality (160 kbps Opus)",
            StreamQuality::Low => "Data Saver (70 kbps Opus)",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Debug, Default)]
pub enum MiniPalette {
    #[default]
    CyberViolet,
    NeonEmerald,
    ElectricCyan,
    SunsetCrimson,
    AmberGold,
    CobaltBlue,
    SakuraPink,
    Monochrome,
}

impl MiniPalette {
    pub const ALL: [MiniPalette; 8] = [
        MiniPalette::CyberViolet,
        MiniPalette::NeonEmerald,
        MiniPalette::ElectricCyan,
        MiniPalette::SunsetCrimson,
        MiniPalette::AmberGold,
        MiniPalette::CobaltBlue,
        MiniPalette::SakuraPink,
        MiniPalette::Monochrome,
    ];

    #[allow(dead_code)]
    pub fn name(&self) -> &'static str {
        match self {
            MiniPalette::CyberViolet => "Cyber Violet",
            MiniPalette::NeonEmerald => "Neon Emerald",
            MiniPalette::ElectricCyan => "Electric Cyan",
            MiniPalette::SunsetCrimson => "Sunset Crimson",
            MiniPalette::AmberGold => "Amber Gold",
            MiniPalette::CobaltBlue => "Cobalt Blue",
            MiniPalette::SakuraPink => "Sakura Pink",
            MiniPalette::Monochrome => "Monochrome Glass",
        }
    }

    pub fn color(&self) -> eframe::egui::Color32 {
        match self {
            MiniPalette::CyberViolet => eframe::egui::Color32::from_rgb(139, 92, 246),
            MiniPalette::NeonEmerald => eframe::egui::Color32::from_rgb(16, 185, 129),
            MiniPalette::ElectricCyan => eframe::egui::Color32::from_rgb(6, 182, 212),
            MiniPalette::SunsetCrimson => eframe::egui::Color32::from_rgb(244, 63, 94),
            MiniPalette::AmberGold => eframe::egui::Color32::from_rgb(245, 158, 11),
            MiniPalette::CobaltBlue => eframe::egui::Color32::from_rgb(59, 130, 246),
            MiniPalette::SakuraPink => eframe::egui::Color32::from_rgb(236, 72, 153),
            MiniPalette::Monochrome => eframe::egui::Color32::from_rgb(226, 232, 240),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Debug, Default)]
pub enum MiniBackground {
    #[default]
    Obsidian,
    MidnightNavy,
    SlateCarbon,
    FrostedSlate,
    PureOled,
    MatchAccent,
}

impl MiniBackground {
    pub const ALL: [MiniBackground; 6] = [
        MiniBackground::Obsidian,
        MiniBackground::MidnightNavy,
        MiniBackground::SlateCarbon,
        MiniBackground::FrostedSlate,
        MiniBackground::PureOled,
        MiniBackground::MatchAccent,
    ];

    pub fn name(&self) -> &'static str {
        match self {
            MiniBackground::Obsidian => "Obsidian",
            MiniBackground::MidnightNavy => "Midnight",
            MiniBackground::SlateCarbon => "Carbon",
            MiniBackground::FrostedSlate => "Frosted",
            MiniBackground::PureOled => "Pure OLED",
            MiniBackground::MatchAccent => "Accent Tint",
        }
    }

    pub fn color(&self, accent: eframe::egui::Color32) -> eframe::egui::Color32 {
        match self {
            MiniBackground::Obsidian => eframe::egui::Color32::from_rgb(12, 13, 20),
            MiniBackground::MidnightNavy => eframe::egui::Color32::from_rgb(10, 17, 36),
            MiniBackground::SlateCarbon => eframe::egui::Color32::from_rgb(24, 26, 33),
            MiniBackground::FrostedSlate => eframe::egui::Color32::from_rgb(36, 40, 52),
            MiniBackground::PureOled => eframe::egui::Color32::from_rgb(0, 0, 0),
            MiniBackground::MatchAccent => eframe::egui::Color32::from_rgb(
                (accent.r() / 8).max(8),
                (accent.g() / 8).max(8),
                (accent.b() / 8).max(12),
            ),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Debug, Default)]
pub enum ThemeBase {
    #[default]
    DarkObsidian,
    PureOled,
    MidnightNavy,
    CharcoalSlate,
}

#[allow(dead_code)]
impl ThemeBase {
    pub const ALL: [ThemeBase; 4] = [
        ThemeBase::DarkObsidian,
        ThemeBase::PureOled,
        ThemeBase::MidnightNavy,
        ThemeBase::CharcoalSlate,
    ];

    pub fn name(&self) -> &'static str {
        match self {
            ThemeBase::DarkObsidian => "Dark Obsidian",
            ThemeBase::PureOled => "Pure OLED Black",
            ThemeBase::MidnightNavy => "Midnight Navy",
            ThemeBase::CharcoalSlate => "Charcoal Slate",
        }
    }

    pub fn color(&self) -> eframe::egui::Color32 {
        match self {
            ThemeBase::DarkObsidian => eframe::egui::Color32::from_rgb(10, 11, 14),
            ThemeBase::PureOled => eframe::egui::Color32::from_rgb(0, 0, 0),
            ThemeBase::MidnightNavy => eframe::egui::Color32::from_rgb(7, 10, 18),
            ThemeBase::CharcoalSlate => eframe::egui::Color32::from_rgb(18, 20, 28),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Debug, Default)]
pub enum PerfProfile {
    #[default]
    CompetitiveGaming,
    Balanced,
    Audiophile,
    Custom,
}

#[allow(dead_code)]
impl PerfProfile {
    pub const ALL: [PerfProfile; 4] = [
        PerfProfile::CompetitiveGaming,
        PerfProfile::Balanced,
        PerfProfile::Audiophile,
        PerfProfile::Custom,
    ];

    #[allow(dead_code)]
    pub fn name(&self) -> &'static str {
        match self {
            PerfProfile::CompetitiveGaming => "Competitive Gaming",
            PerfProfile::Balanced => "Balanced Desktop",
            PerfProfile::Audiophile => "Audiophile Max",
            PerfProfile::Custom => "Custom Profile",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Debug, Default)]
pub enum ArtworkBgVariant {
    CanvasTint,
    #[default]
    BlurredBackdrop,
    FrostedDark,
    FrostedBright,
    AmbientRadialGlow,
    MinimalEdgeGlow,
}

#[allow(dead_code)]
impl ArtworkBgVariant {
    pub const ALL: [ArtworkBgVariant; 6] = [
        ArtworkBgVariant::CanvasTint,
        ArtworkBgVariant::BlurredBackdrop,
        ArtworkBgVariant::FrostedDark,
        ArtworkBgVariant::FrostedBright,
        ArtworkBgVariant::AmbientRadialGlow,
        ArtworkBgVariant::MinimalEdgeGlow,
    ];

    pub fn name(&self) -> &'static str {
        match self {
            ArtworkBgVariant::CanvasTint => "Canvas Tint",
            ArtworkBgVariant::BlurredBackdrop => "Frosted Blur",
            ArtworkBgVariant::FrostedDark => "Frosted Dark",
            ArtworkBgVariant::FrostedBright => "Frosted Bright",
            ArtworkBgVariant::AmbientRadialGlow => "Radial Glow",
            ArtworkBgVariant::MinimalEdgeGlow => "Edge Glow",
        }
    }
}

/// Backdrop style shared by the player deck and the queue panel.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum PanelBackdrop {
    /// Frosted glass with the ambient cover glow showing through.
    #[default]
    Glass,
    /// Sheer glass sheet: the canvas behind shows through clearly.
    Translucent,
    /// Fully opaque panel color.
    Solid,
    /// Washed with the currently playing cover's tint.
    Artwork,
    /// Shares the page's ambient canvas so everything reads as one surface.
    Unified,
}

#[allow(dead_code)]
impl PanelBackdrop {
    pub const ALL: [PanelBackdrop; 5] = [
        PanelBackdrop::Glass,
        PanelBackdrop::Translucent,
        PanelBackdrop::Solid,
        PanelBackdrop::Artwork,
        PanelBackdrop::Unified,
    ];

    pub fn name(&self) -> &'static str {
        match self {
            PanelBackdrop::Glass => "Glass",
            PanelBackdrop::Translucent => "Translucent",
            PanelBackdrop::Solid => "Solid",
            PanelBackdrop::Artwork => "Artwork",
            PanelBackdrop::Unified => "Unified",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum MiniVariant {
    #[default]
    ClassicHud,
    CapsulePill,
    StudioCard,
}

#[allow(dead_code)]
impl MiniVariant {
    pub const ALL: [MiniVariant; 3] = [
        MiniVariant::ClassicHud,
        MiniVariant::CapsulePill,
        MiniVariant::StudioCard,
    ];

    pub fn name(&self) -> &'static str {
        match self {
            MiniVariant::ClassicHud => "Classic HUD",
            MiniVariant::CapsulePill => "Capsule Pill",
            MiniVariant::StudioCard => "Studio Card",
        }
    }

    pub fn size(&self, queue_open: bool) -> (f32, f32) {
        match self {
            MiniVariant::ClassicHud => (384.0, if queue_open { 260.0 } else { 108.0 }),
            MiniVariant::CapsulePill => (330.0, 68.0),
            MiniVariant::StudioCard => (280.0, if queue_open { 530.0 } else { 390.0 }),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum BarLayout {
    #[default]
    Docked,
    FloatingPill,
    MiniCapsule,
}

#[allow(dead_code)]
impl BarLayout {
    pub const ALL: [BarLayout; 3] = [BarLayout::Docked, BarLayout::FloatingPill, BarLayout::MiniCapsule];

    pub fn name(&self) -> &'static str {
        match self {
            BarLayout::Docked => "Docked Full-Width",
            BarLayout::FloatingPill => "Floating Deck",
            BarLayout::MiniCapsule => "Trim Mini Capsule",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Route {
    Home,
    Search(String),
    Browse(String),
    Liked,
    Offline,
    #[allow(dead_code)]
    Recent,
    Stats,
    Settings(SettingsTab),
    CustomPlaylist(String),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum StatsPeriod {
    SevenDays,
    #[default]
    ThirtyDays,
    TwelveMonths,
    AllTime,
}

#[allow(dead_code)]
impl StatsPeriod {
    pub const ALL: [StatsPeriod; 4] = [
        StatsPeriod::SevenDays,
        StatsPeriod::ThirtyDays,
        StatsPeriod::TwelveMonths,
        StatsPeriod::AllTime,
    ];

    pub fn label(&self) -> &'static str {
        match self {
            StatsPeriod::SevenDays => "7 days",
            StatsPeriod::ThirtyDays => "30 days",
            StatsPeriod::TwelveMonths => "12 months",
            StatsPeriod::AllTime => "All time",
        }
    }

    pub fn subtitle_period(&self) -> &'static str {
        match self {
            StatsPeriod::SevenDays => "in the last 7 days",
            StatsPeriod::ThirtyDays => "in the last 30 days",
            StatsPeriod::TwelveMonths => "in the last 12 months",
            StatsPeriod::AllTime => "all time",
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, Default)]
pub struct DailyActivity {
    pub day_key: u32,
    pub listen_ms: u64,
    pub plays: u32,
    pub hourly_ms: [u32; 24],
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, Default)]
pub struct AlbumStat {
    pub title: String,
    pub artist: String,
    #[serde(default)]
    pub thumb: String,
    pub plays: u32,
    #[serde(default)]
    pub listen_ms: u64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TrackStat {
    pub video_id: String,
    pub title: String,
    pub artist: String,
    #[serde(default)]
    pub thumb: String,
    #[serde(default)]
    pub duration: String,
    pub plays: u32,
    #[serde(default)]
    pub listen_ms: u64,
    pub last_played: u64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ArtistStat {
    pub artist: String,
    #[serde(default)]
    pub thumb: String,
    pub plays: u32,
    #[serde(default)]
    pub listen_ms: u64,
}

pub enum Load {
    Loading,
    Ready(Box<Page>),
    Failed(String),
}

#[derive(Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub enum Repeat {
    #[default]
    Off,
    All,
    One,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum DiscordLineContent {
    #[default]
    Title,
    Artist,
    Album,
    ArtistAlbum,
    Off,
}

#[allow(dead_code)]
impl DiscordLineContent {
    pub const ALL: [DiscordLineContent; 5] = [
        DiscordLineContent::Title,
        DiscordLineContent::Artist,
        DiscordLineContent::Album,
        DiscordLineContent::ArtistAlbum,
        DiscordLineContent::Off,
    ];

    pub fn label(&self) -> &'static str {
        match self {
            DiscordLineContent::Title => "Song Title",
            DiscordLineContent::Artist => "Artist",
            DiscordLineContent::Album => "Album",
            DiscordLineContent::ArtistAlbum => "Artist · Album",
            DiscordLineContent::Off => "Off",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum DiscordStatusField {
    #[default]
    Line2Artist,
    Line1Title,
    Line3Album,
    ListeningToApp,
    Custom,
    None,
}

#[allow(dead_code)]
impl DiscordStatusField {
    pub const ALL: [DiscordStatusField; 6] = [
        DiscordStatusField::Line2Artist,
        DiscordStatusField::Line1Title,
        DiscordStatusField::Line3Album,
        DiscordStatusField::ListeningToApp,
        DiscordStatusField::Custom,
        DiscordStatusField::None,
    ];

    pub fn label(&self) -> &'static str {
        match self {
            DiscordStatusField::Line2Artist => "Line 2 · Artist",
            DiscordStatusField::Line1Title => "Line 1 · Song title",
            DiscordStatusField::Line3Album => "Line 3 · Album",
            DiscordStatusField::ListeningToApp => "Listening to App",
            DiscordStatusField::Custom => "Custom status text",
            DiscordStatusField::None => "None",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum DiscordButtonOption {
    #[default]
    ListenOnYtm,
    GetApp,
    None,
}

#[allow(dead_code)]
impl DiscordButtonOption {
    pub const ALL: [DiscordButtonOption; 3] = [
        DiscordButtonOption::ListenOnYtm,
        DiscordButtonOption::GetApp,
        DiscordButtonOption::None,
    ];

    pub fn label(&self) -> &'static str {
        match self {
            DiscordButtonOption::ListenOnYtm => "Listen on YouTube Music",
            DiscordButtonOption::GetApp => "Get AURI",
            DiscordButtonOption::None => "None",
        }
    }
}


#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum GameOverlayHotkey {
    #[default]
    CtrlShiftG,
    ShiftTab,
    F9,
    F12,
    CtrlF1,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum GameHudPosition {
    #[default]
    TopRight,
    TopCenter,
    TopLeft,
    BottomRight,
    BottomCenter,
    BottomLeft,
    Center,
    Custom,
}

impl GameHudPosition {
    pub const ALL: [GameHudPosition; 8] = [
        GameHudPosition::TopRight,
        GameHudPosition::TopCenter,
        GameHudPosition::TopLeft,
        GameHudPosition::BottomRight,
        GameHudPosition::BottomCenter,
        GameHudPosition::BottomLeft,
        GameHudPosition::Center,
        GameHudPosition::Custom,
    ];

    pub fn label(&self) -> &'static str {
        match self {
            GameHudPosition::TopRight => "Top-Right",
            GameHudPosition::TopCenter => "Top-Center",
            GameHudPosition::TopLeft => "Top-Left",
            GameHudPosition::BottomRight => "Bottom-Right",
            GameHudPosition::BottomCenter => "Bottom-Center",
            GameHudPosition::BottomLeft => "Bottom-Left",
            GameHudPosition::Center => "Center",
            GameHudPosition::Custom => "Custom",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum GameHudVariant {
    #[default]
    ClassicCard,
    CompactPill,
    CyberpunkBevel,
    StreamerBanner,
    MiniTicker,
    GlassmorphismHud,
}

impl GameHudVariant {
    pub const ALL: [GameHudVariant; 6] = [
        GameHudVariant::ClassicCard,
        GameHudVariant::CompactPill,
        GameHudVariant::CyberpunkBevel,
        GameHudVariant::StreamerBanner,
        GameHudVariant::MiniTicker,
        GameHudVariant::GlassmorphismHud,
    ];

    pub fn label(&self) -> &'static str {
        match self {
            GameHudVariant::ClassicCard => "Classic Card",
            GameHudVariant::CompactPill => "Compact Pill",
            GameHudVariant::CyberpunkBevel => "Cyberpunk Bevel",
            GameHudVariant::StreamerBanner => "Streamer Banner",
            GameHudVariant::MiniTicker => "Mini Ticker",
            GameHudVariant::GlassmorphismHud => "Glass HUD",
        }
    }

    pub fn description(&self) -> &'static str {
        match self {
            GameHudVariant::ClassicCard => "Balanced 380×144 card with full playback controls, scrubber & drawer.",
            GameHudVariant::CompactPill => "Minimalist 320×58 capsule for unobtrusive HUD with low screen footprint.",
            GameHudVariant::CyberpunkBevel => "Chamfered high-tech border with cyan neon accents and gaming telemetry.",
            GameHudVariant::StreamerBanner => "Wide 440×84 banner layout optimized for OBS, discord streaming & wide monitors.",
            GameHudVariant::MiniTicker => "Ultra-thin 280×44 floating ticker strip with scrolling title and transport buttons.",
            GameHudVariant::GlassmorphismHud => "Frosted glass HUD 360×136 with glowing border and luxury audio aesthetics.",
        }
    }

    pub fn base_size(&self, queue_open: bool) -> (f32, f32) {
        match self {
            GameHudVariant::ClassicCard => {
                let h = if queue_open { 350.0 } else { 144.0 };
                (380.0, h)
            }
            GameHudVariant::CompactPill => {
                let h = if queue_open { 240.0 } else { 58.0 };
                (320.0, h)
            }
            GameHudVariant::CyberpunkBevel => {
                let h = if queue_open { 350.0 } else { 144.0 };
                (380.0, h)
            }
            GameHudVariant::StreamerBanner => {
                let h = if queue_open { 280.0 } else { 84.0 };
                (440.0, h)
            }
            GameHudVariant::MiniTicker => {
                let h = if queue_open { 220.0 } else { 44.0 };
                (280.0, h)
            }
            GameHudVariant::GlassmorphismHud => {
                let h = if queue_open { 340.0 } else { 136.0 };
                (360.0, h)
            }
        }
    }
}

/// How much of the screen the in-game overlay covers when opened.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum GameOverlaySize {
    #[default]
    Full,
    Half,
    Compact,
}

#[allow(dead_code)]
impl GameOverlaySize {
    pub const ALL: [GameOverlaySize; 3] = [GameOverlaySize::Full, GameOverlaySize::Half, GameOverlaySize::Compact];

    pub fn name(&self) -> &'static str {
        match self {
            GameOverlaySize::Full => "Full screen",
            GameOverlaySize::Half => "Half screen",
            GameOverlaySize::Compact => "Compact",
        }
    }
}

#[allow(dead_code)]
impl GameOverlayHotkey {
    pub const ALL: [GameOverlayHotkey; 5] = [
        GameOverlayHotkey::CtrlShiftG,
        GameOverlayHotkey::ShiftTab,
        GameOverlayHotkey::F9,
        GameOverlayHotkey::F12,
        GameOverlayHotkey::CtrlF1,
    ];

    pub fn label(&self) -> &'static str {
        match self {
            GameOverlayHotkey::CtrlShiftG => "Ctrl + Shift + G",
            GameOverlayHotkey::ShiftTab => "Shift + Tab",
            GameOverlayHotkey::F9 => "F9",
            GameOverlayHotkey::F12 => "F12",
            GameOverlayHotkey::CtrlF1 => "Ctrl + F1",
        }
    }

    pub fn matches(&self, input: &egui::InputState) -> bool {
        match self {
            GameOverlayHotkey::CtrlShiftG => input.modifiers.ctrl && input.modifiers.shift && input.key_pressed(egui::Key::G),
            GameOverlayHotkey::ShiftTab => input.modifiers.shift && input.key_pressed(egui::Key::Tab),
            GameOverlayHotkey::F9 => input.key_pressed(egui::Key::F9),
            GameOverlayHotkey::F12 => input.key_pressed(egui::Key::F12),
            GameOverlayHotkey::CtrlF1 => input.modifiers.ctrl && input.key_pressed(egui::Key::F1),
        }
    }
}

fn default_discord_line1() -> DiscordLineContent { DiscordLineContent::Title }
fn default_discord_line2() -> DiscordLineContent { DiscordLineContent::Artist }
fn default_discord_line3() -> DiscordLineContent { DiscordLineContent::Album }
fn default_discord_button2() -> DiscordButtonOption { DiscordButtonOption::GetApp }
fn default_game_hud_corner_radius() -> f32 { 14.0 }
fn default_game_hud_scale() -> f32 { 1.0 }
fn default_game_hud_opacity() -> f32 { 0.95 }
fn default_cache_limit_mb() -> u32 { 200 }
fn default_corner_roundness() -> f32 { 12.0 }
fn default_background_tint_shade() -> f32 { 0.0 }
fn default_game_whitelist() -> Vec<String> {
    vec![
        "cs2.exe".into(),
        "valorant.exe".into(),
        "dota2.exe".into(),
        "r5apex.exe".into(),
        "fortniteclient-win64-shipping.exe".into(),
        "overwatch.exe".into(),
        "gta5.exe".into(),
    ]
}
fn default_game_blacklist() -> Vec<String> {
    vec![
        "chrome.exe".into(),
        "msedge.exe".into(),
        "firefox.exe".into(),
        "discord.exe".into(),
        "code.exe".into(),
        "vlc.exe".into(),
        "explorer.exe".into(),
        "spotify.exe".into(),
        "auri.exe".into(),
    ]
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum TitleBarBrandStyle {
    CapsulePill,
    BrandLockup,
    TrackedMonogram,
    SimpleText,
}

impl Default for TitleBarBrandStyle {
    fn default() -> Self {
        Self::CapsulePill
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum SidebarBrandStyle {
    SpectrumVisualizer,
    GrandMarquee,
    SoundwaveCrest,
    NeonGlassShield,
    ClassicText,
}

impl Default for SidebarBrandStyle {
    fn default() -> Self {
        Self::SpectrumVisualizer
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct HistoryEntry {
    pub item: Item,
    pub played_at: u64,
}

#[derive(Serialize, Deserialize)]
#[serde(default)]
pub struct Saved {
    pub volume: f32,
    pub liked: Vec<Item>,
    pub signed_out_liked: Option<Vec<Item>>,
    pub recent: Vec<Item>,
    #[serde(default)]
    pub listen_history: Vec<HistoryEntry>,
    pub pinned: Vec<Item>,
    pub visitor: String,
    pub queue_open: bool,
    pub shuffle: bool,
    pub repeat: Repeat,
    pub account: Option<Account>,
    pub covers: Covers,
    pub queue: Vec<Item>,
    pub current: Option<usize>,
    pub position_ms: u64,
    pub lyrics_open: bool,
    pub discord: bool,
    pub discord_headline: Headline,
    pub discord_name: String,
    pub mini_mode: bool,
    #[serde(default)]
    pub audio_device: Option<String>,
    pub loudness_normalizer: bool,
    pub hotkeys: bool,
    pub hotkey_combos: [Option<Combo>; 5],
    pub auto_purge_ram: bool,
    #[serde(default = "default_false")]
    pub auto_game_mode: bool,
    #[serde(default = "default_false")]
    pub performance_mode: bool,
    #[serde(default = "default_true")]
    pub perf_aggressive_ram: bool,
    #[serde(default = "default_true")]
    pub perf_disable_blurs: bool,
    #[serde(default = "default_true")]
    pub perf_compact_buffers: bool,
    #[serde(default)]
    pub perf_placeholder_mood_art: bool,
    #[serde(default = "default_false")]
    pub eq_enabled: bool,
    #[serde(default = "default_eq_preset")]
    pub eq_preset: crate::dsp::EqPreset,
    #[serde(default = "default_eq_gains")]
    pub eq_gains: [f32; 10],
    #[serde(default)]
    pub eq_preamp_db: f32,
    #[serde(default)]
    pub autoeq_headphone: crate::dsp::AutoEqHeadphone,
    #[serde(default = "default_discord_line1")]
    pub discord_line1: DiscordLineContent,
    #[serde(default = "default_discord_line2")]
    pub discord_line2: DiscordLineContent,
    #[serde(default = "default_discord_line3")]
    pub discord_line3: DiscordLineContent,
    #[serde(default = "default_false")]
    pub discord_show_when_paused: bool,
    #[serde(default = "default_false")]
    pub discord_hide_details: bool,
    #[serde(default)]
    pub discord_status_text: DiscordStatusField,
    #[serde(default)]
    pub discord_app_name: String,
    #[serde(default = "default_true")]
    pub discord_album_art: bool,
    #[serde(default = "default_true")]
    pub discord_provider_badge: bool,
    #[serde(default = "default_true")]
    pub discord_progress_bar: bool,
    #[serde(default = "default_false")]
    pub discord_line1_clickable: bool,
    #[serde(default = "default_false")]
    pub discord_line2_clickable: bool,
    #[serde(default = "default_false")]
    pub discord_art_clickable: bool,
    #[serde(default)]
    pub discord_button1: DiscordButtonOption,
    #[serde(default = "default_discord_button2")]
    pub discord_button2: DiscordButtonOption,

    #[serde(default)]
    pub game_overlay_hotkey: GameOverlayHotkey,
    #[serde(default)]
    pub game_hud_position: GameHudPosition,
    #[serde(default)]
    pub game_hud_custom_pos: Option<[f32; 2]>,
    #[serde(default)]
    pub game_hud_variant: GameHudVariant,
    #[serde(default = "default_game_hud_scale")]
    pub game_hud_scale: f32,
    #[serde(default = "default_game_hud_scale")]
    pub game_hud_font_scale: f32,
    #[serde(default = "default_game_hud_opacity")]
    pub game_hud_opacity: f32,
    #[serde(default)]
    pub game_hud_background: MiniBackground,
    #[serde(default = "default_game_hud_corner_radius")]
    pub game_hud_corner_radius: f32,
    #[serde(default)]
    pub titlebar_brand: TitleBarBrandStyle,
    #[serde(default)]
    pub sidebar_brand: SidebarBrandStyle,
    #[serde(default = "default_true")]
    pub game_hud_show_volume: bool,
    #[serde(default = "default_true")]
    pub game_hud_show_audio_picker: bool,
    #[serde(default = "default_true")]
    pub game_hud_show_heart: bool,
    #[serde(default = "default_true")]
    pub game_hud_show_scrubber: bool,
    #[serde(default = "default_true")]
    pub game_hud_show_art: bool,
    #[serde(default = "default_true")]
    pub auto_cache_songs: bool,
    #[serde(default = "default_cache_limit_mb")]
    pub cache_limit_mb: u32,
    #[serde(default = "default_game_whitelist")]
    pub game_whitelist: Vec<String>,
    #[serde(default = "default_game_blacklist")]
    pub game_blacklist: Vec<String>,

    #[serde(default)]
    pub mini_palette: MiniPalette,
    #[serde(default = "default_mini_opacity")]
    pub mini_opacity: f32,
    #[serde(default = "default_true")]
    pub mini_show_shuffle_repeat: bool,
    #[serde(default = "default_true")]
    pub mini_show_queue: bool,
    #[serde(default = "default_true")]
    pub mini_show_volume: bool,
    #[serde(default = "default_true")]
    pub mini_show_clock: bool,
    #[serde(default = "default_true")]
    pub mini_always_on_top: bool,
    #[serde(default)]
    pub mini_bg: MiniBackground,
    #[serde(default = "default_true")]
    pub mini_grain: bool,
    #[serde(default = "default_mini_grain_strength")]
    pub mini_grain_strength: f32,

    #[serde(default)]
    pub theme_palette: MiniPalette,
    #[serde(default)]
    pub theme_base: ThemeBase,
    #[serde(default = "default_true")]
    pub ambient_glow: bool,
    #[serde(default)]
    pub theme_mode: ThemeMode,
    #[serde(default)]
    pub theme_preset: ThemePreset,
    #[serde(default = "default_corner_roundness")]
    pub corner_roundness: f32,
    #[serde(default = "default_background_tint_shade")]
    pub background_tint_shade: f32,
    #[serde(default = "default_true")]
    pub close_to_tray: bool,
    #[serde(default = "default_true")]
    pub close_to_game_mode: bool,
    #[serde(default = "default_false")]
    pub song_notifications: bool,
    #[serde(default)]
    pub toast_bg_style: ToastBgStyle,
    #[serde(default = "default_false")]
    pub launch_on_startup: bool,
    #[serde(default = "default_true")]
    pub history_enabled: bool,
    #[serde(default = "default_home_filter")]
    pub home_filter: String,

    #[serde(default = "default_storage_dir")]
    pub storage_dir: String,
    #[serde(default)]
    pub playlists: Vec<CustomPlaylist>,

    #[serde(default = "default_true")]
    pub selection_glow: bool,
    #[serde(default)]
    pub mini_variant: MiniVariant,
    #[serde(default = "default_false")]
    pub mini_locked: bool,

    #[serde(default)]
    pub bar_layout: BarLayout,
    #[serde(default)]
    pub bar_backdrop: PanelBackdrop,
    #[serde(default = "default_bar_opacity")]
    pub bar_opacity: f32,
    #[serde(default = "default_false")]
    pub bar_grain: bool,
    #[serde(default = "default_bar_grain_strength")]
    pub bar_grain_strength: f32,
    #[serde(default)]
    pub queue_backdrop: PanelBackdrop,

    #[serde(default = "default_true")]
    pub sidebar_open: bool,
    #[serde(default = "default_false")]
    pub queue_retractable: bool,
    #[serde(default = "default_false")]
    pub mini_capsule_retractable: bool,

    #[serde(default)]
    pub perf_profile: PerfProfile,
    #[serde(default = "default_perf_audio_buffer")]
    pub perf_audio_buffer_mb: f32,
    #[serde(default = "default_perf_art_cache")]
    pub perf_art_cache_mb: usize,
    #[serde(default = "default_perf_tick_fps")]
    pub perf_tick_fps: u32,
    #[serde(default)]
    pub sync_room_code: String,
    #[serde(default)]
    pub custom_room_code: String,
    #[serde(default)]
    pub recent_searches: Vec<String>,

    #[serde(default)]
    pub stats_filter: StatsPeriod,
    #[serde(default)]
    pub stats_daily: Vec<DailyActivity>,
    #[serde(default)]
    pub stats_total_listen_ms: u64,
    #[serde(default)]
    pub stats_total_plays: u32,
    #[serde(default)]
    pub stats_top_tracks: Vec<TrackStat>,
    #[serde(default)]
    pub stats_top_artists: Vec<ArtistStat>,
    #[serde(default)]
    pub stats_top_albums: Vec<AlbumStat>,
    #[serde(default)]
    pub monthly_wraps: Vec<crate::wrap::MonthlyWrap>,

    #[serde(default = "default_true")]
    pub lyrics_synced_mode: bool,
    #[serde(default = "default_lyrics_font_size")]
    pub lyrics_font_size: f32,
    #[serde(default = "default_true")]
    pub lyrics_align_center: bool,
    #[serde(default = "default_lyrics_dim_unsung")]
    pub lyrics_dim_unsung: f32,
    #[serde(default)]
    pub lyrics_romanized: bool,
    #[serde(default)]
    pub lyrics_focus_mode: bool,
    #[serde(default)]
    pub lyrics_offsets: HashMap<String, i64>,

    #[serde(default)]
    pub stream_quality: StreamQuality,
    #[serde(default = "default_false")]
    pub crossfade_enabled: bool,
    #[serde(default = "default_crossfade_secs")]
    pub crossfade_secs: u8,
    #[serde(default)]
    pub blocked_artists: Vec<String>,
    #[serde(default)]
    pub last_playlist_id: Option<String>,
    #[serde(default = "default_true")]
    pub ambient_artwork_blur: bool,
    #[serde(default)]
    pub artwork_bg_variant: ArtworkBgVariant,
    #[serde(default = "default_artwork_bg_opacity")]
    pub artwork_bg_opacity: f32,
    #[serde(default = "default_artwork_bg_blur")]
    pub artwork_bg_blur: f32,
    #[serde(default)]
    pub download_quality_low: bool,
    #[serde(default)]
    pub manual_offline_mode: bool,
}

fn default_artwork_bg_opacity() -> f32 {
    0.50
}

fn default_artwork_bg_blur() -> f32 {
    0.60
}

fn default_crossfade_secs() -> u8 {
    3
}

fn default_lyrics_font_size() -> f32 {
    24.0
}

fn default_lyrics_dim_unsung() -> f32 {
    0.35
}

fn default_true() -> bool {
    true
}

fn default_false() -> bool {
    false
}

fn default_eq_preset() -> crate::dsp::EqPreset {
    crate::dsp::EqPreset::Flat
}

fn default_eq_gains() -> [f32; 10] {
    [0.0; 10]
}

fn default_mini_opacity() -> f32 {
    0.92
}

fn default_mini_grain_strength() -> f32 {
    0.15
}

fn default_bar_opacity() -> f32 {
    0.95
}

fn default_bar_grain_strength() -> f32 {
    0.10
}

fn default_storage_dir() -> String {
    if let Some(user_profile) = std::env::var_os("USERPROFILE") {
        let p = std::path::PathBuf::from(user_profile).join("Music").join("AURI");
        return p.to_string_lossy().to_string();
    }
    "Music/AURI".to_string()
}

fn default_home_filter() -> String {
    "All".to_string()
}

fn default_perf_audio_buffer() -> f32 {
    1.5
}

fn default_perf_art_cache() -> usize {
    4
}

fn default_perf_tick_fps() -> u32 {
    1
}

pub enum Words {
    Loading,
    Ready(Lyrics),
    Missing,
    Failed,
}

pub struct Notice {
    pub text: String,
    pub action: Option<(&'static str, Action)>,
    until: Instant,
}

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Covers {
    known: HashMap<String, String>,
    #[serde(skip)]
    wanted: RefCell<Vec<String>>,
}

impl Covers {
    pub fn of<'a>(&'a self, item: &'a Item) -> &'a str {
        if item.video_id.is_empty() || !item.thumb.contains(VIDEO_FRAME_HOST) {
            return &item.thumb;
        }
        match self.known.get(&item.video_id) {
            Some(cover) if !cover.is_empty() => cover,
            Some(_) => &item.thumb,
            None => {
                self.wanted.borrow_mut().push(item.video_id.clone());
                &item.thumb
            }
        }
    }
}

#[derive(Default)]
pub struct SignIn {
    pub cookie: String,
    pub busy: bool,
    pub status: String,
}

impl Default for Saved {
    fn default() -> Self {
        Self {
            volume: 0.8,
            liked: Vec::new(),
            signed_out_liked: None,
            recent: Vec::new(),
            listen_history: Vec::new(),
            pinned: Vec::new(),
            visitor: String::new(),
            queue_open: true,
            shuffle: false,
            repeat: Repeat::Off,
            account: None,
            covers: Covers::default(),
            queue: Vec::new(),
            current: None,
            position_ms: 0,
            lyrics_open: false,
            discord: false,
            discord_headline: Headline::App,
            discord_name: String::new(),
            mini_mode: false,
            audio_device: None,
            loudness_normalizer: true,
            hotkeys: false,
            hotkey_combos: hotkeys::standard_combos(),
            auto_purge_ram: true,
            auto_game_mode: false,
            performance_mode: false,
            perf_aggressive_ram: true,
            perf_disable_blurs: true,
            perf_compact_buffers: true,
            perf_placeholder_mood_art: false,
            eq_enabled: false,
            eq_preset: crate::dsp::EqPreset::Flat,
            eq_gains: [0.0; 10],
            eq_preamp_db: 0.0,
            autoeq_headphone: crate::dsp::AutoEqHeadphone::None,
            discord_line1: DiscordLineContent::Title,
            discord_line2: DiscordLineContent::Artist,
            discord_line3: DiscordLineContent::Album,
            discord_show_when_paused: false,
            discord_hide_details: false,
            discord_status_text: DiscordStatusField::Line2Artist,
            discord_app_name: String::new(),
            discord_album_art: true,
            discord_provider_badge: true,
            discord_progress_bar: true,
            discord_line1_clickable: false,
            discord_line2_clickable: false,
            discord_art_clickable: false,
            discord_button1: DiscordButtonOption::ListenOnYtm,
            discord_button2: DiscordButtonOption::GetApp,
            game_overlay_hotkey: GameOverlayHotkey::CtrlShiftG,
            game_hud_position: GameHudPosition::TopRight,
            game_hud_custom_pos: None,
            game_hud_variant: GameHudVariant::ClassicCard,
            game_hud_scale: default_game_hud_scale(),
            game_hud_font_scale: default_game_hud_scale(),
            game_hud_opacity: default_game_hud_opacity(),
            game_hud_background: MiniBackground::Obsidian,
            game_hud_corner_radius: default_game_hud_corner_radius(),
            game_hud_show_volume: true,
            game_hud_show_audio_picker: true,
            game_hud_show_heart: true,
            game_hud_show_scrubber: true,
            game_hud_show_art: true,
            auto_cache_songs: true,
            cache_limit_mb: default_cache_limit_mb(),
            game_whitelist: default_game_whitelist(),
            game_blacklist: default_game_blacklist(),
            mini_palette: MiniPalette::CyberViolet,
            mini_opacity: 0.92,
            mini_show_shuffle_repeat: true,
            mini_show_queue: true,
            mini_show_volume: true,
            mini_show_clock: true,
            mini_always_on_top: true,
            mini_bg: MiniBackground::Obsidian,
            mini_grain: true,
            mini_grain_strength: 0.15,
            theme_palette: MiniPalette::CyberViolet,
            theme_base: ThemeBase::DarkObsidian,
            ambient_glow: true,
            theme_mode: ThemeMode::Dark,
            download_quality_low: false,
            manual_offline_mode: false,
            theme_preset: ThemePreset::Default,
            corner_roundness: 12.0,
            background_tint_shade: 0.0,
            close_to_tray: true,
            close_to_game_mode: true,
            song_notifications: false,
            toast_bg_style: ToastBgStyle::default(),
            launch_on_startup: false,
            history_enabled: true,
            home_filter: default_home_filter(),
            storage_dir: default_storage_dir(),
            playlists: Vec::new(),
            selection_glow: true,
            mini_variant: MiniVariant::ClassicHud,
            mini_locked: false,
            bar_layout: BarLayout::Docked,
            bar_backdrop: PanelBackdrop::Glass,
            bar_opacity: 0.95,
            bar_grain: false,
            bar_grain_strength: 0.10,
            queue_backdrop: PanelBackdrop::Glass,
            sidebar_open: true,
            titlebar_brand: TitleBarBrandStyle::default(),
            sidebar_brand: SidebarBrandStyle::default(),
            queue_retractable: false,
            mini_capsule_retractable: false,
            perf_profile: PerfProfile::CompetitiveGaming,
            perf_audio_buffer_mb: 1.5,
            perf_art_cache_mb: 4,
            perf_tick_fps: 1,
            sync_room_code: String::new(),
            custom_room_code: String::new(),
            recent_searches: Vec::new(),
            stats_filter: StatsPeriod::ThirtyDays,
            stats_daily: Vec::new(),
            stats_total_listen_ms: 0,
            stats_total_plays: 0,
            stats_top_tracks: Vec::new(),
            stats_top_artists: Vec::new(),
            stats_top_albums: Vec::new(),
            monthly_wraps: Vec::new(),
            lyrics_synced_mode: true,
            lyrics_font_size: 24.0,
            lyrics_align_center: true,
            lyrics_dim_unsung: 0.35,
            lyrics_romanized: false,
            lyrics_focus_mode: false,
            lyrics_offsets: HashMap::new(),
            stream_quality: StreamQuality::High,
            crossfade_enabled: false,
            crossfade_secs: 3,
            blocked_artists: Vec::new(),
            last_playlist_id: None,
            ambient_artwork_blur: true,
            artwork_bg_variant: ArtworkBgVariant::BlurredBackdrop,
            artwork_bg_opacity: 0.50,
            artwork_bg_blur: 0.60,
        }
    }
}

impl Saved {
    fn leave_account(&mut self) {
        self.account = None;
        if let Some(liked) = self.signed_out_liked.take() {
            self.liked = liked;
        }
    }

    pub fn record_play(&mut self, item: Item, now_secs: u64) {
        if !self.history_enabled || !item.is_song() {
            return;
        }
        self.recent.retain(|recent| recent.video_id != item.video_id);
        self.recent.insert(0, item.clone());
        self.recent.truncate(RECENT_LIMIT);

        let same_recent = self.listen_history.first().is_some_and(|top| {
            top.item.video_id == item.video_id
                && now_secs >= top.played_at
                && now_secs - top.played_at < HISTORY_REPLAY_DEBOUNCE_SECS
        });
        if same_recent {
            if let Some(top) = self.listen_history.first_mut() {
                top.item = item;
                top.played_at = now_secs;
            }
        } else {
            self.listen_history.insert(0, HistoryEntry { item, played_at: now_secs });
            self.listen_history.truncate(HISTORY_LOG_LIMIT);
        }
    }

    pub fn remove_history_entry(&mut self, index: usize) -> Option<Item> {
        if index >= self.listen_history.len() {
            return None;
        }
        let removed = self.listen_history.remove(index).item;
        let still_logged = self.listen_history.iter().any(|entry| entry.item.video_id == removed.video_id);
        if !still_logged {
            self.recent.retain(|recent| recent.video_id != removed.video_id);
        }
        Some(removed)
    }

    pub fn remove_recent_song(&mut self, video_id: &str) -> Option<Item> {
        let pos = self.recent.iter().position(|recent| recent.video_id == video_id);
        let removed = pos.map(|i| self.recent.remove(i)).or_else(|| {
            self.listen_history
                .iter()
                .find(|entry| entry.item.video_id == video_id)
                .map(|entry| entry.item.clone())
        });
        self.listen_history.retain(|entry| entry.item.video_id != video_id);
        removed
    }
}

fn share_link(item: &Item) -> String {
    if item.is_song() {
        return format!("https://music.youtube.com/watch?v={}", item.video_id);
    }
    if !item.browse_id.is_empty() {
        if let Some(list_id) = item.browse_id.strip_prefix("VL") {
            return format!("https://music.youtube.com/playlist?list={list_id}");
        }
        return format!("https://music.youtube.com/browse/{}", item.browse_id);
    }
    if !item.artist_id.is_empty() {
        return format!("https://music.youtube.com/channel/{}", item.artist_id);
    }
    if !item.album_id.is_empty() {
        return format!("https://music.youtube.com/browse/{}", item.album_id);
    }
    String::new()
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum ToastBgStyle {
    #[default]
    FrostedAurora,
    NeonCornerHalos,
}

#[derive(Clone)]
pub enum Action {
    Go(Route),
    Back,
    Forward,
    Reload,
    Play(Vec<Item>, usize),
    ShufflePlay(Vec<Item>),
    Jump(usize),
    PlayNext(Item),
    PlayNextBatch(Vec<Item>),
    Enqueue(Item),
    EnqueueBatch(Vec<Item>),
    Remove(usize),
    Toggle,
    Next,
    Previous,
    Seek(u64),
    Volume(f32),
    Like(Item),
    Share(Item),
    Pin(Item),
    ToggleQueue,
    ToggleSidebar,
    ToggleMiniCapsuleRetractable,
    ToggleShuffle,
    CycleRepeat,
    SetAudioDevice(Option<String>),
    RefreshAudioDevices,
    OpenSignIn,
    CloseSignIn,
    BrowserSignIn,
    CookieSignIn,
    SignOut,
    SwitchAccount(Account),
    Undo,
    GetUpdate,
    OpenRelease,
    #[cfg_attr(not(any(windows, unix)), allow(dead_code))]
    Pause(bool),
    Move(usize, usize),
    Expand(bool),
    ShowLyrics(bool),
    ClearHistory,
    RestoreHistory(Vec<Item>, Vec<HistoryEntry>),
    RemoveHistoryEntry(usize),
    RemoveRecentSong(String),
    ShowOnDiscord(bool),
    ToggleMiniMode,
    ToggleLoudness,
    PurgeMemory,
    VolumeBy(f32),
    GlobalHotkeys(bool),
    Record(Option<Command>),
    ResetHotkeys,
    AutoPurgeRam(bool),
    TogglePerformanceMode,
    SetPerfAggressiveRam(bool),
    SetPerfDisableBlurs(bool),
    SetPerfCompactBuffers(bool),
    SetPerfPlaceholderMoodArt(bool),
    ToggleEq(bool),
    SetEqPreset(crate::dsp::EqPreset),
    SetEqGain(usize, f32),
    SetEqPreamp(f32),
    ResetEq,
    SetDiscordLine1(DiscordLineContent),
    SetDiscordLine2(DiscordLineContent),
    SetDiscordLine3(DiscordLineContent),
    #[allow(dead_code)]
    SetSettingsTab(SettingsTab),
    SetMiniPalette(MiniPalette),
    SetMiniOpacity(f32),
    SetMiniShowShuffleRepeat(bool),
    SetMiniShowQueue(bool),
    SetMiniShowVolume(bool),
    SetMiniShowClock(bool),
    SetMiniAlwaysOnTop(bool),
    ToggleMiniQueue,
    SetPerfProfile(PerfProfile),
    SetPerfAudioBuffer(f32),
    SetPerfArtCache(usize),
    SetPerfTickFps(u32),
    CreatePlaylist(String),
    DeletePlaylist(String),
    AddToPlaylist(String, Item),
    RemoveFromPlaylist(String, String),
    PromptCreatePlaylist,
    PromptCreatePlaylistWithSong(Item),
    PromptCreatePlaylistWithSongs(Vec<Item>),
    CancelCreatePlaylist,
    DownloadSong(Item),
    DownloadPlaylist {
        id: String,
        title: String,
        author: String,
        art_url: String,
        is_album: bool,
        items: Vec<Item>,
    },
    RemoveOfflineTrack(String),
    RemoveOfflinePlaylist(String),
    CancelDownloads,
    ClearAllDownloads,
    ImportLocalFolder,
    ImportLocalFiles,
    RescanLocalLibrary,
    RemoveLocalFolder(String),
    ToggleOfflineMode(bool),
    SetDownloadQualityLow(bool),
    ArchiveSearch(String),
    ArchiveOpenItem(crate::archive::ArchiveItem),
    ArchiveBack,
    ArchiveDownloadTrack(crate::archive::ArchiveTrack),
    ArchiveDownloadAll(Vec<crate::archive::ArchiveTrack>),
    ClearArchiveFlac,
    OpenFlacDir,
    SetMiniBackground(MiniBackground),
    SetMiniGrain(bool),
    SetMiniGrainStrength(f32),
    SetThemePalette(MiniPalette),
    SetAmbientGlow(bool),
    SetAmbientArtworkBlur(bool),
    SetSelectionGlow(bool),
    SetTitleBarBrand(TitleBarBrandStyle),
    SetSidebarBrand(SidebarBrandStyle),
    SetMiniVariant(MiniVariant),
    ToggleMiniLock,
    CheckUpdate,
    FetchReleaseHistory,
    SetBarLayout(BarLayout),
    SetBarBackdrop(crate::app::PanelBackdrop),
    SetQueueBackdrop(crate::app::PanelBackdrop),
    SetBarOpacity(f32),
    SetBarGrain(bool),
    SetBarGrainStrength(f32),
    #[allow(dead_code)]
    SetStorageDir(String),
    BrowseStorageDir,
    OpenStorageDir,
    ResetStorageDir,
    PurgeAudioCache,
    OpenCacheDir,
    StartSyncHost(String),
    StartSyncJoin(String),
    PromptSyncJoin(String),
    DismissSyncPrompt,
    StopSync,
    SetCustomRoomCode(String),
    CheckClipboardSync,
    TypeSearch,
    Notify(String),
    SetLyricsSyncedMode(bool),
    SetLyricsFontSize(f32),
    SetLyricsAlignCenter(bool),
    SetLyricsDimUnsung(f32),
    SetLyricsRomanized(bool),
    SetLyricsFocusMode(bool),
    NudgeLyricsOffset(String, i64),
    RefetchLyrics(bool),
    ClearStats,
    SetStatsPeriod(StatsPeriod),
    SetStatsViewMode(crate::wrap::StatsViewMode),
    SetWrapMonth(u32),
    SetWrapYear(u32),
    OpenWrapStory(crate::wrap::WrapScope),
    WrapStorySlide(isize),
    CloseWrapStory,
    ToggleWrapStoryAudio,
    #[allow(dead_code)]
    SetThemeMode(ThemeMode),
    #[allow(dead_code)]
    SetThemePreset(ThemePreset),
    #[allow(dead_code)]
    SetCloseToTray(bool),
    #[allow(dead_code)]
    SetCloseToGameMode(bool),
    #[allow(dead_code)]
    SetSongNotifications(bool),
    SetToastBgStyle(ToastBgStyle),
    #[allow(dead_code)]
    SetLaunchOnStartup(bool),
    RestoreFromTray,
    HideToTray,
    QuitApp,
    #[allow(dead_code)]
    SetHistoryEnabled(bool),
    SetHomeFilter(String),
    SetStreamQuality(StreamQuality),
    SetCrossfadeEnabled(bool),
    SetCrossfadeSecs(u8),
    BlockArtist(String),
    UnblockArtist(String),
    OpenUpdateDialog,
    CloseUpdateDialog,
    StartRadio(Item),
    Dislike(Item),
    ToggleGameMode,
    ExitGameMode,
    ToggleGameOverlay,
    ToggleGameHudQueue,
    ClearUpcomingQueue,
    SetAutoGameMode(bool),
    SetGameOverlayHotkey(GameOverlayHotkey),
    SetGameHudPosition(GameHudPosition),
    SetGameHudVariant(GameHudVariant),
    SetGameHudScale(f32),
    SetGameHudFontScale(f32),
    SaveGameHudCustomPos(f32, f32),
    SetGameHudOpacity(f32),
    SetGameHudBackground(MiniBackground),
    SetGameHudCornerRadius(f32),
    SetGameHudShowVolume(bool),
    SetGameHudShowAudioPicker(bool),
    SetGameHudShowHeart(bool),
    SetGameHudShowScrubber(bool),
    SetGameHudShowArt(bool),
    SetAutoCache(bool),
    SetCacheLimitMb(u32),
    TrimCacheNow,
    #[allow(dead_code)]
    AddGameWhitelist(String),
    #[allow(dead_code)]
    RemoveGameWhitelist(usize),
    #[allow(dead_code)]
    AddGameBlacklist(String),
    #[allow(dead_code)]
    RemoveGameBlacklist(usize),
    ResetDiscordDefaults,
    SetDiscordShowWhenPaused(bool),
    SetDiscordHideDetails(bool),
    SetDiscordStatusText(DiscordStatusField),
    SetDiscordCustomStatus(String),
    SetDiscordAppName(String),
    SetDiscordAlbumArt(bool),
    SetDiscordProviderBadge(bool),
    SetDiscordProgressBar(bool),
    SetDiscordLine1Clickable(bool),
    SetDiscordLine2Clickable(bool),
    SetDiscordArtClickable(bool),
    SetDiscordButton1(DiscordButtonOption),
    SetDiscordButton2(DiscordButtonOption),
    SetCornerRoundness(f32),
    SetBackgroundTintShade(f32),
    ResetThemeDefaults,
    ToggleSettingsPreview,
    SetArtworkBgVariant(ArtworkBgVariant),
    SetArtworkBgOpacity(f32),
    SetArtworkBgBlur(f32),
    ExitGameModeToMini,
    ToggleDiagnostics,
    OpenDiagnostics,
    CloseDiagnostics,
    CopyLogs,
    ClearLogs,
    OpenLogFolder,
}

pub enum Event {
    Page(Route, Result<Box<Page>, String>),
    Part(u64, usize, Vec<Section>),
    Radio(String, Vec<Item>),
    SignedIn(Result<(Account, String), String>),
    Library(Vec<Item>),
    Accounts(Vec<Account>),
    Liked(Vec<Item>),
    LikeRejected(Item, String),
    Cover(String, Option<String>),
    Release { version: String, notes: Vec<String> },
    ReleaseHistory(Vec<ReleaseHistoryItem>),
    Updated(Result<PathBuf, String>),
    UpdateProgress(crate::update::Progress),
    Pressed(Action),
    Lyrics(String, Result<Option<Lyrics>, String>),
    Discord(bool),
    Toast(String),
    StorageDir(String),
    SyncPacket(crate::sync::SyncPacket),
    Suggestions { query: String, list: Vec<String> },
    NetStatus(bool),
    LocalLibraryScanned(usize),
    ArchiveSearchResults(String, Result<Vec<crate::archive::ArchiveItem>, String>),
    ArchiveItemTracks(String, Result<Vec<crate::archive::ArchiveTrack>, String>),
}

#[derive(Clone, Debug)]
pub struct ToastParticle {
    pub x: f32,
    pub y: f32,
    pub vx: f32,
    pub vy: f32,
    pub size: f32,
    pub age: f32,
    pub life: f32,
    pub phase1: f32,
    pub phase2: f32,
    pub swirl_amp: f32,
    pub is_ember: bool,
    pub color: egui::Color32,
}

#[derive(Clone, Debug)]
pub struct SongToast {
    pub item: Item,
    pub shown_at: Instant,
    pub hovered: bool,
    pub particles: Vec<ToastParticle>,
    pub prev_sweep: f32,
    pub spawned_total: usize,
    pub rng_state: u64,
    pub last_frame: Instant,
    pub colorkey_hwnd: isize,
    pub first_painted: bool,
}

pub struct PendingPlay {
    pub item: Item,
    pub accumulated_ms: u64,
    pub qualified: bool,
}

#[derive(Clone, Debug)]
pub struct ReleaseHistoryItem {
    pub tag: String,
    pub summary: String,
    pub url: String,
}

pub struct App {
    ctx: egui::Context,
    yt: Arc<Client>,
    events: Receiver<Event>,
    sender: Sender<Event>,
    radio_seed: String,
    autoplay: Option<String>,
    home_parts: Vec<(usize, Vec<Section>)>,
    home_load: u64,
    geometry: Option<String>,
    cancel_sign_in: Arc<AtomicBool>,
    cover_queue: Vec<String>,
    cover_tried: HashSet<String>,
    cover_lookups: usize,
    media: Option<Media>,
    discord: Option<Discord>,
    hotkeys: Option<Hotkeys>,
    replaced: Option<(Vec<Item>, Option<usize>, u64)>,
    curated: bool,
    growing: Option<(Route, usize, usize)>,
    pub hidden_in_tray: bool,
    pub resume_at: Option<u64>,
    pub sign_in: Option<SignIn>,
    pub library: Vec<Item>,
    pub accounts: Vec<Account>,
    pub player: Player,
    pub art: Art,
    pub history: Vec<Route>,
    pub at: usize,
    pub pages: HashMap<Route, Load>,
    pub query: String,
    pub typed: Option<Instant>,
    pub focus_search: bool,
    pub expanded: bool,
    pub lyrics: Option<(String, Words)>,
    pub title_bar: ui::TitleBar,
    pub saved: Saved,
    pub notice: Option<Notice>,
    pub update: Option<String>,
    pub update_notes: Vec<String>,
    pub updating: bool,
    pub update_dialog_open: bool,
    pub update_progress: Option<crate::update::Progress>,
    pub discord_linked: Option<bool>,
    pub hotkey_taken: Vec<Command>,
    pub recording: Option<Command>,
    pub last_purge: Instant,
    pub mini_queue_open: bool,
    pub new_playlist_name: String,
    pub creating_playlist: bool,
    pub playlist_add_songs: Vec<Item>,
    pub sync: Option<crate::sync::SyncSession>,
    pub sync_mode: crate::sync::SyncMode,
    pub sync_room: String,
    pub sync_last_publish: Option<Instant>,
    pub sync_last_state: Option<(String, bool)>,
    pub sync_listeners: std::collections::HashMap<String, (String, Instant)>,
    pub sync_skew: crate::sync::SkewEstimator,
    pub sync_is_p2p: bool,
    /// Holds a pending room code when invited externally via deep link or Discord.
    pub pending_sync_join: Option<String>,
    pub prev_window_focused: bool,
    pub dismissed_sync_code: Option<String>,
    pub last_clipboard_code: Option<String>,
    /// Set when the user really wants to exit (tray Quit), so the
    /// close-to-tray interception lets the close through.
    pub force_quit: bool,
    pub icon_bound: bool,
    /// Last track a song notification was shown for.
    pub last_notified_track: Option<String>,
    pub song_toast: Option<SongToast>,
    /// Instant search suggestions for the live dropdown.
    pub suggestions: Vec<String>,
    /// The query the current suggestions belong to (stale replies drop out).
    pub suggestions_query: String,
    pub last_listen_tick: Option<Instant>,
    pub pending_play: Option<PendingPlay>,
    pub stats_view_mode: crate::wrap::StatsViewMode,
    pub wrap_month_key: Option<u32>,
    pub wrap_year: Option<u32>,
    pub wrap_story: Option<crate::wrap::WrapStoryState>,
    pub in_game_mode: bool,
    #[allow(dead_code)]
    pub game_hud_visible: bool,
    pub game_overlay_open: bool,
    pub game_hud_queue_open: bool,
    pub game_hud_opened_at: Instant,
    pub game_hud_has_focused: bool,
    pub game_hud_drag_pos: Option<egui::Pos2>,
    pub last_game_hwnd: isize,
    pub game_mode_start_time: Option<Instant>,
    game_hotkey_stop: Arc<AtomicBool>,
    pub last_game_check: Instant,
    pub auto_game_detected: bool,
    pub original_queue: Option<Vec<Item>>,
    pub settings_preview_open: bool,
    /// Queue dock state before the live preview took over the rail, restored
    /// when the preview session ends.
    pub queue_was_open: bool,
    pub diagnostics_open: bool,
    pub diagnostics_filter: usize,
    pub diagnostics_auto_scroll: bool,
    consecutive_skips: usize,
    pub audio_devices: Vec<String>,
    pub last_device_scan: Instant,
    pub release_history: Vec<ReleaseHistoryItem>,
    pub release_history_loading: bool,
    pub release_history_loaded: bool,
    pub download_manager: crate::offline::DownloadManager,
    pub download_quality_atomic: Arc<AtomicBool>,
    #[allow(dead_code)]
    pub lyrics_lrclib_atomic: Arc<AtomicBool>,
    pub lyrics_latin_atomic: Arc<AtomicBool>,
    pub auto_offline: bool,
    pub last_net_probe: Instant,
    pub net_probe_inflight: bool,
    pub archive_query: String,
    pub archive_results: Vec<crate::archive::ArchiveItem>,
    pub archive_loading: bool,
    pub archive_error: Option<String>,
    pub archive_selected: Option<crate::archive::ArchiveItem>,
    pub archive_tracks: Vec<crate::archive::ArchiveTrack>,
    pub archive_tracks_loading: bool,
    restart: Option<PathBuf>,
}

impl App {
    pub fn new(
        cc: &eframe::CreationContext<'_>,
        query: Option<String>,
        autoplay: bool,
        pending_join: Option<String>,
    ) -> Self {
        ui::install(&cc.egui_ctx);
        let mut saved: Saved = cc
            .storage
            .and_then(|storage| eframe::get_value(storage, eframe::APP_KEY))
            .unwrap_or_default();
        saved.theme_mode = ThemeMode::Dark;
        saved.queue_open = true;
        crate::cache::set_auto_cache(saved.auto_cache_songs);
        crate::cache::set_cache_limit_mb(saved.cache_limit_mb);
        // Readability floor: a nearly transparent glass HUD hides its controls
        // over light wallpapers, so lift older low-opacity configs once.
        saved.mini_opacity = saved.mini_opacity.clamp(0.55, 1.0);
        let yt = Arc::new(Client::new(saved.visitor.clone()));
        yt.set_session(auth::load());
        if !yt.signed_in() {
            saved.leave_account();
        }
        yt.act_as(saved.account.as_ref().map_or("", |account| &account.page));
        saved.current = saved.current.filter(|current| *current < saved.queue.len());
        if saved.listen_history.is_empty() && !saved.recent.is_empty() {
            saved.listen_history = saved
                .recent
                .iter()
                .cloned()
                .map(|item| HistoryEntry { item, played_at: 0 })
                .collect();
        }
        crate::wrap::seed_initial_wraps_from_legacy(
            &mut saved,
            crate::wrap::unix_secs_now(),
            crate::wrap::local_utc_offset_secs(),
        );
        let ctx = cc.egui_ctx.clone();
        let mut player = Player::new(yt.clone(), {
            let ctx = ctx.clone();
            move || ctx.request_repaint()
        });
        player.set_volume(saved.volume);
        player.set_loudness_normalizer(saved.loudness_normalizer);
        player.set_eq_enabled(saved.eq_enabled);
        player.set_eq_gains(saved.eq_gains);
        player.set_eq_preamp(saved.eq_preamp_db);
        let (sender, events) = mpsc::channel();
        let media = Media::new(cc, {
            let (sender, ctx) = (sender.clone(), ctx.clone());
            move |action| {
                let _ = sender.send(Event::Pressed(action));
                ctx.request_repaint();
            }
        });
        let discord = saved.discord.then(|| link_discord(&sender, &ctx));
        #[cfg(windows)]
        {
            // Trust the registry over the config: the launch-at-startup entry
            // is machine state, and the exe path may have moved.
            saved.launch_on_startup = startup_registered();
            crate::tray::set_visible(saved.close_to_tray || saved.song_notifications);
            crate::register_protocol();
            crate::start_ipc_server(sender.clone(), ctx.clone());
            let (tray_sender, tray_ctx) = (sender.clone(), ctx.clone());
            crate::tray::start(std::sync::Arc::new(move |action| {
                match action {
                    crate::tray::TrayAction::Restore => {
                        let _ = tray_sender.send(Event::Pressed(Action::RestoreFromTray));
                    }
                    crate::tray::TrayAction::Quit => {
                        let _ = tray_sender.send(Event::Pressed(Action::QuitApp));
                    }
                    crate::tray::TrayAction::PlayPause => {
                        let _ = tray_sender.send(Event::Pressed(Action::Toggle));
                    }
                    crate::tray::TrayAction::Next => {
                        let _ = tray_sender.send(Event::Pressed(Action::Next));
                    }
                    crate::tray::TrayAction::Prev => {
                        let _ = tray_sender.send(Event::Pressed(Action::Previous));
                    }
                }
                tray_ctx.request_repaint();
            }));
        }
        let download_quality_atomic = Arc::new(AtomicBool::new(saved.download_quality_low));
        let lyrics_lrclib_atomic = Arc::new(AtomicBool::new(false));
        let lyrics_latin_atomic = Arc::new(AtomicBool::new(saved.lyrics_romanized));
        let download_manager = crate::offline::DownloadManager::start(
            yt.clone(),
            yt.agent.clone(),
            ctx.clone(),
            download_quality_atomic.clone(),
            lyrics_lrclib_atomic.clone(),
            lyrics_latin_atomic.clone(),
        );
        crate::offline::set_offline_mode(saved.manual_offline_mode);

        let mut app = Self {
            art: Art::new(ctx.clone(), yt.agent.clone()),
            ctx: ctx.clone(),
            yt,
            events,
            sender: sender.clone(),
            radio_seed: String::new(),
            autoplay: query.clone().filter(|_| autoplay),
            home_parts: Vec::new(),
            home_load: 0,
            geometry: cc.storage.and_then(|storage| storage.get_string(WINDOW_KEY)),
            cancel_sign_in: Arc::default(),
            cover_queue: Vec::new(),
            cover_tried: HashSet::new(),
            cover_lookups: 0,
            media,
            discord,
            hotkeys: None,
            replaced: None,
            curated: !saved.queue.is_empty(),
            growing: None,
            hidden_in_tray: false,
            resume_at: saved.current.map(|_| saved.position_ms),
            sign_in: None,
            library: Vec::new(),
            accounts: Vec::new(),
            player,
            history: vec![Route::Home],
            at: 0,
            pages: HashMap::new(),
            query: String::new(),
            typed: None,
            focus_search: false,
            expanded: false,
            lyrics: None,
            title_bar: ui::TitleBar::new(cc),
            saved,
            notice: None,
            update: None,
            update_notes: Vec::new(),
            updating: false,
            update_dialog_open: false,
            update_progress: None,
            release_history: Vec::new(),
            release_history_loading: false,
            release_history_loaded: false,
            discord_linked: None,
            hotkey_taken: Vec::new(),
            recording: None,
            last_purge: Instant::now(),
            mini_queue_open: false,
            new_playlist_name: String::new(),
            creating_playlist: false,
            playlist_add_songs: Vec::new(),
            sync: {
                let (sync_sender, sync_ctx) = (sender.clone(), ctx.clone());
                Some(crate::sync::SyncSession::new(move |pkt| {
                    let _ = sync_sender.send(Event::SyncPacket(pkt));
                    sync_ctx.request_repaint();
                }))
            },
            sync_mode: crate::sync::SyncMode::Disconnected,
            sync_room: String::new(),
            sync_last_publish: None,
            sync_last_state: None,
            sync_listeners: std::collections::HashMap::new(),
            sync_skew: crate::sync::SkewEstimator::default(),
            sync_is_p2p: false,
            pending_sync_join: pending_join,
            prev_window_focused: true,
            dismissed_sync_code: None,
            last_clipboard_code: None,
            force_quit: false,
            icon_bound: false,
            last_notified_track: None,
            song_toast: None,
            suggestions: Vec::new(),
            suggestions_query: String::new(),
            last_listen_tick: None,
            pending_play: None,
            stats_view_mode: crate::wrap::StatsViewMode::Overview,
            wrap_month_key: None,
            wrap_year: None,
            wrap_story: None,
            in_game_mode: false,
            game_hud_visible: false,
            game_overlay_open: false,
            game_hud_queue_open: false,
            game_hud_opened_at: Instant::now(),
            game_hud_has_focused: false,
            game_hud_drag_pos: None,
            last_game_hwnd: 0,
            game_mode_start_time: None,
            game_hotkey_stop: Arc::default(),
            last_game_check: Instant::now(),
            auto_game_detected: false,
            original_queue: None,
            settings_preview_open: false,
            queue_was_open: false,
            diagnostics_open: false,
            diagnostics_filter: 0,
            diagnostics_auto_scroll: true,
            consecutive_skips: 0,
            audio_devices: crate::player::available_output_devices(),
            last_device_scan: Instant::now(),
            download_manager,
            download_quality_atomic,
            lyrics_lrclib_atomic,
            lyrics_latin_atomic,
            auto_offline: false,
            last_net_probe: Instant::now(),
            net_probe_inflight: false,
            archive_query: String::new(),
            archive_results: Vec::new(),
            archive_loading: false,
            archive_error: None,
            archive_selected: None,
            archive_tracks: Vec::new(),
            archive_tracks_loading: false,
            restart: None,
        };
        if !crate::offline::snapshot_local_folders().is_empty()
            || !crate::offline::snapshot_tracks().is_empty()
        {
            let sender_scan = app.sender.clone();
            let ctx_scan = app.ctx.clone();
            std::thread::spawn(move || {
                let count = crate::offline::rescan_local_library();
                let _ = sender_scan.send(Event::LocalLibraryScanned(count));
                ctx_scan.request_repaint();
            });
        }
        if let Some(target) = &app.saved.audio_device {
            app.player.set_target_device(Some(target.clone()));
        }
        app.art.set_budget_bytes(app.saved.perf_art_cache_mb * 1024 * 1024);
        app.yt.set_low_quality(app.saved.stream_quality == StreamQuality::Low);
        if app.saved.mini_mode {
            app.ctx.send_viewport_cmd(egui::ViewportCommand::Decorations(false));
            app.ctx.send_viewport_cmd(egui::ViewportCommand::Resizable(false));
            app.ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(false));
            let (w, h) = app.saved.mini_variant.size(app.mini_queue_open);
            app.ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(w, h)));
            let level = if app.saved.mini_always_on_top { egui::WindowLevel::AlwaysOnTop } else { egui::WindowLevel::Normal };
            app.ctx.send_viewport_cmd(egui::ViewportCommand::WindowLevel(level));
            let ppp = app.ctx.input(|i| i.viewport().native_pixels_per_point.unwrap_or(1.0)) as f32;
            app.ctx.send_viewport_cmd(egui::ViewportCommand::OuterPosition(app.title_bar.mini_anchor(egui::vec2(w, h), ppp)));
        }
        match query {
            Some(query) => {
                app.query = query.clone();
                app.go(Route::Search(query));
            }
            None => {
                let init_route = match app.saved.last_playlist_id.as_deref() {
                    Some("liked") => Route::Liked,
                    Some(id) if app.saved.playlists.iter().any(|p| p.id == id) => Route::CustomPlaylist(id.to_string()),
                    _ => Route::Home,
                };
                app.history = vec![init_route.clone()];
                app.ensure(&init_route);
            }
        }
        app.restart_hotkeys();
        app.load_library();
        if !app.saved.manual_offline_mode {
            app.probe_connectivity();
            app.background(|yt| {
                yt.refresh_clients();
                fetch_latest_release(&yt.agent)
            });
        }
        app
    }

    pub fn trigger_song_toast(&mut self, item: &Item) {
        let now = Instant::now();
        // If the toast is already visible, swap the track in place without re-running the entry slide.
        if let Some(existing) = self.song_toast.as_mut() {
            if existing.first_painted {
                existing.item = item.clone();
                existing.shown_at = now - Duration::from_secs_f32(0.95);
                existing.particles.clear();
                existing.prev_sweep = 0.0;
                existing.spawned_total = 0;
                self.last_notified_track = Some(item.video_id.clone());
                self.ctx.request_repaint();
                return;
            }
        }
        let seed = now.elapsed().as_nanos() as u64 ^ item.video_id.bytes().fold(0x9e37_79b9_7f4a_7c15u64, |a, b| a.rotate_left(7) ^ b as u64);
        self.song_toast = Some(SongToast {
            item: item.clone(),
            shown_at: now,
            hovered: false,
            particles: Vec::with_capacity(1200),
            prev_sweep: 0.0,
            spawned_total: 0,
            rng_state: seed.max(1),
            last_frame: now,
            colorkey_hwnd: 0,
            first_painted: false,
        });
        self.last_notified_track = Some(item.video_id.clone());
        self.ctx.request_repaint();
    }

    fn notify(&mut self, text: impl Into<String>) {
        self.offer(text, None, NOTICE_TIME);
    }

    pub fn check_clipboard_join(&mut self) {
        let Ok(mut cb) = arboard::Clipboard::new() else {
            return;
        };
        let Ok(text) = cb.get_text() else {
            return;
        };
        let Some(code) = extract_join_code(&text) else {
            return;
        };

        // Don't auto-join or notify if we are already in this room
        if self.sync_mode != crate::sync::SyncMode::Disconnected
            && self.sync_room.eq_ignore_ascii_case(&code)
        {
            return;
        }

        // Don't notify if the user dismissed this room code
        if let Some(dismissed) = &self.dismissed_sync_code {
            if dismissed.eq_ignore_ascii_case(&code) {
                return;
            }
        }

        // Don't repeat if already detected and prefilled this exact code
        if let Some(last) = &self.last_clipboard_code {
            if last.eq_ignore_ascii_case(&code) {
                return;
            }
        }

        self.last_clipboard_code = Some(code.clone());

        // Prefill join inputs in UI temp data
        let code_clone = code.clone();
        self.ctx.data_mut(|d| {
            d.insert_temp(egui::Id::new("topbar-team-join-code"), code_clone.clone());
            d.insert_temp(egui::Id::new("sync-join-code"), code_clone);
        });

        self.notify(format!("📋 Detected Listen Together room code in clipboard: {code}"));
    }

    fn offer(&mut self, text: impl Into<String>, action: Option<(&'static str, Action)>, lasts: Duration) {
        self.replaced = None;
        self.notice = Some(Notice {
            text: text.into(),
            action,
            until: Instant::now() + lasts,
        });
    }

    fn background(&self, work: impl FnOnce(&Client) -> Option<Event> + Send + 'static) {
        let (yt, sender, ctx) = (self.yt.clone(), self.sender.clone(), self.ctx.clone());
        std::thread::spawn(move || {
            if let Some(event) = work(&yt) {
                let _ = sender.send(event);
                ctx.request_repaint();
            }
        });
    }

    fn lyrics_wanted(&self) -> bool {
        self.expanded && self.saved.lyrics_open
    }

    fn song_seconds(&self, song: &crate::ytm::Item) -> u64 {
        let playing_secs = self.player.duration_ms() / 1000;
        if playing_secs > 0 {
            playing_secs
        } else {
            crate::ytm::parse_duration_secs(&song.duration).unwrap_or(0)
        }
    }

    pub fn is_offline(&self) -> bool {
        self.saved.manual_offline_mode || self.auto_offline
    }

    fn is_network_error(msg: &str) -> bool {
        let lower = msg.to_ascii_lowercase();
        lower.contains("dns")
            || lower.contains("failed to lookup")
            || lower.contains("timed out")
            || lower.contains("timeout")
            || lower.contains("connection")
            || lower.contains("network")
            || lower.contains("unreachable")
            || lower.contains("os error 11001")
            || lower.contains("os error 10051")
            || lower.contains("os error 10060")
            || lower.contains("os error 10061")
            || lower.contains("os error 10065")
            || lower.contains("could not reach youtube")
            || lower.contains("offline")
    }

    fn enter_auto_offline(&mut self) {
        if self.auto_offline {
            return;
        }
        crate::log_warn!("Offline", "No internet connection — switched to Offline Mode");
        self.auto_offline = true;
        crate::offline::set_offline_mode(true);
        self.download_manager.cancel_all();
        self.last_net_probe = Instant::now();
        self.pages.clear();
        let cur = self.route().clone();
        self.ensure(&cur);
        self.notify("No internet connection — switched to Offline Mode");
    }

    fn probe_connectivity(&mut self) {
        if self.net_probe_inflight || self.saved.manual_offline_mode {
            return;
        }
        self.net_probe_inflight = true;
        self.last_net_probe = Instant::now();
        let agent = self.yt.agent.clone();
        let sender = self.sender.clone();
        let ctx = self.ctx.clone();
        std::thread::spawn(move || {
            let online = agent
                .head("https://music.youtube.com/generate_204")
                .timeout(std::time::Duration::from_secs(2))
                .call()
                .is_ok();
            let _ = sender.send(Event::NetStatus(online));
            ctx.request_repaint();
        });
    }

    fn offline_home_page(&self) -> Page {
        let tracks = crate::offline::snapshot_tracks();
        let playlists = crate::offline::snapshot_playlists();
        let mut sections = Vec::new();

        if !playlists.is_empty() {
            sections.push(Section {
                title: "Offline Playlists & Albums".to_owned(),
                layout: crate::ytm::Layout::Cards,
                items: playlists.iter().map(|p| p.to_item()).collect(),
            });
        }

        let flac_tracks: Vec<Item> = tracks
            .iter()
            .filter(|t| t.ext.eq_ignore_ascii_case("flac"))
            .map(|t| t.to_item())
            .collect();
        if !flac_tracks.is_empty() {
            sections.push(Section {
                title: "Lossless FLAC".to_owned(),
                layout: crate::ytm::Layout::Tracks,
                items: flac_tracks,
            });
        }

        let downloaded: Vec<Item> = tracks
            .iter()
            .filter(|t| t.source == crate::offline::OfflineSource::Downloaded)
            .map(|t| t.to_item())
            .collect();
        if !downloaded.is_empty() {
            sections.push(Section {
                title: "Downloaded Songs".to_owned(),
                layout: crate::ytm::Layout::Tracks,
                items: downloaded,
            });
        }

        let local: Vec<Item> = tracks
            .iter()
            .filter(|t| t.source == crate::offline::OfflineSource::LocalFile)
            .map(|t| t.to_item())
            .collect();
        if !local.is_empty() {
            sections.push(Section {
                title: "Local Music".to_owned(),
                layout: crate::ytm::Layout::Tracks,
                items: local,
            });
        }

        let recent_offline: Vec<Item> = self
            .saved
            .listen_history
            .iter()
            .filter(|e| crate::offline::is_track_offline(&e.item.video_id))
            .take(15)
            .map(|e| e.item.clone())
            .collect();
        if !recent_offline.is_empty() {
            sections.push(Section {
                title: "Recently Played (Offline)".to_owned(),
                layout: crate::ytm::Layout::Tracks,
                items: recent_offline,
            });
        }

        let filter = self.saved.home_filter.trim();
        if !filter.is_empty() && !filter.eq_ignore_ascii_case("all") {
            let filter_lower = filter.to_lowercase();
            sections.retain(|s| {
                s.title.to_lowercase().contains(&filter_lower)
                    || s.items.iter().any(|it| {
                        it.title.to_lowercase().contains(&filter_lower)
                            || it.subtitle.to_lowercase().contains(&filter_lower)
                    })
            });
        }

        Page {
            header: None,
            sections,
            partial: false,
        }
    }

    fn offline_search_page(&self, query: &str) -> Page {
        let q = query.trim().to_lowercase();
        let tracks = crate::offline::snapshot_tracks();
        let playlists = crate::offline::snapshot_playlists();

        let matched_tracks: Vec<Item> = tracks
            .iter()
            .filter(|t| {
                q.is_empty()
                    || t.title.to_lowercase().contains(&q)
                    || t.artist.to_lowercase().contains(&q)
                    || t.album.to_lowercase().contains(&q)
            })
            .map(|t| t.to_item())
            .collect();

        let matched_playlists: Vec<Item> = playlists
            .iter()
            .filter(|p| {
                q.is_empty()
                    || p.title.to_lowercase().contains(&q)
                    || p.author.to_lowercase().contains(&q)
            })
            .map(|p| p.to_item())
            .collect();

        let mut sections = Vec::new();
        if !matched_playlists.is_empty() {
            sections.push(Section {
                title: "Offline Playlists & Albums".to_owned(),
                layout: crate::ytm::Layout::Cards,
                items: matched_playlists,
            });
        }
        if !matched_tracks.is_empty() {
            sections.push(Section {
                title: "Offline Songs & Local Files".to_owned(),
                layout: crate::ytm::Layout::Tracks,
                items: matched_tracks,
            });
        }
        Page {
            header: None,
            sections,
            partial: false,
        }
    }

    fn offline_browse_page(&self, id: &str) -> Option<Page> {
        let pl = crate::offline::get_offline_playlist(id)?;
        let items: Vec<Item> = pl
            .track_ids
            .iter()
            .filter_map(|tid| crate::offline::get_offline_track(tid).map(|t| t.to_item()))
            .collect();
        let header = pl.to_item();
        Some(Page {
            header: Some(header),
            sections: vec![Section {
                title: "Offline Tracks".to_owned(),
                layout: crate::ytm::Layout::Tracks,
                items,
            }],
            partial: false,
        })
    }

    fn look_up_lyrics(&mut self) {
        if !self.lyrics_wanted() {
            return;
        }
        let Some(song) = self.now_playing() else {
            return;
        };
        if self.lyrics.as_ref().is_some_and(|(known, _)| *known == song.video_id) {
            return;
        }
        if self.player.loading() {
            self.lyrics = None;
            return;
        }
        if let Some(offline_lyrics) = crate::offline::get_offline_lyrics(&song.video_id) {
            self.lyrics = Some((song.video_id.clone(), Words::Ready(offline_lyrics)));
            return;
        }
        if self.is_offline() || crate::offline::is_local_id(&song.video_id) {
            self.lyrics = Some((song.video_id.clone(), Words::Failed));
            return;
        }
        let (song, seconds, prefer_latin) = (song.clone(), self.song_seconds(&song), self.saved.lyrics_romanized);
        self.lyrics = Some((song.video_id.clone(), Words::Loading));
        self.background(move |yt| {
            let found = yt.lyrics_with_prefs(&song, seconds, false, prefer_latin);
            Some(Event::Lyrics(song.video_id, found))
        });
    }

    fn look_up_covers(&mut self) {
        if self.is_offline() {
            return;
        }
        for video_id in self.saved.covers.wanted.take() {
            if self.cover_tried.insert(video_id.clone()) {
                self.cover_queue.push(video_id);
            }
        }
        if self.cover_queue.len() > QUEUED_COVERS {
            let skipped = self.cover_queue.remove(0);
            self.cover_tried.remove(&skipped);
        }
        while self.cover_lookups < COVER_LOOKUPS {
            let Some(video_id) = self.cover_queue.pop() else { break };
            self.cover_lookups += 1;
            self.background(move |yt| {
                let cover = yt.cover(&video_id).ok();
                Some(Event::Cover(video_id, cover))
            });
        }
    }

    fn load_library(&self) {
        if !self.is_offline() && self.yt.signed_in() {
            self.background(|yt| yt.library().ok().map(Event::Library));
            self.background(|yt| yt.liked().ok().map(Event::Liked));
            self.background(|yt| yt.accounts().ok().map(Event::Accounts));
        }
    }

    fn refresh(&mut self) {
        self.pages.clear();
        self.library.clear();
        self.ensure(&self.route().clone());
        self.load_library();
    }

    fn start_sign_in(&mut self, status: &str, cookie: impl FnOnce() -> Result<String, String> + Send + 'static) {
        if let Some(sign_in) = &mut self.sign_in {
            sign_in.busy = true;
            sign_in.status = status.to_owned();
        }
        self.background(move |yt| {
            let signed = cookie().and_then(|cookie| Ok((yt.sign_in(cookie.clone())?, cookie)));
            Some(Event::SignedIn(signed))
        });
    }

    fn sign_out(&mut self) {
        self.yt.set_session(None);
        self.yt.act_as("");
        self.accounts.clear();
        auth::forget();
        self.saved.leave_account();
        self.refresh();
    }

    fn home_page(&self, partial: bool) -> Page {
        let mut sections: Vec<Section> = self.home_parts.iter().flat_map(|(_, sections)| sections.iter().cloned()).collect();
        if let Some(at) = sections.iter().position(|section| section.title.eq_ignore_ascii_case("quick picks") || section.title == QUICK_PICKS) {
            sections[..=at].rotate_right(1);
        } else if let Some(at) = sections.iter().position(|section| section.items.iter().any(Item::is_song)) {
            sections[..=at].rotate_right(1);
            sections[0].title = QUICK_PICKS.to_owned();
        }
        let filter = self.saved.home_filter.trim();
        if !filter.is_empty() && !filter.eq_ignore_ascii_case("all") {
            let filter_lower = filter.to_lowercase();
            sections.retain(|section| {
                section.title.to_lowercase().contains(&filter_lower)
                    || section.items.iter().any(|item| item.title.to_lowercase().contains(&filter_lower) || item.subtitle.to_lowercase().contains(&filter_lower))
            });
        }
        Page {
            header: None,
            sections,
            partial,
        }
    }

    pub fn route(&self) -> &Route {
        &self.history[self.at]
    }

    pub fn now_playing(&self) -> Option<&Item> {
        self.saved.queue.get(self.saved.current?)
    }

    pub fn playing(&self) -> bool {
        self.saved.current.is_some() && !self.player.paused()
    }

    pub fn system_summary(&self) -> String {
        let os = std::env::consts::OS;
        let arch = std::env::consts::ARCH;
        let track_info = self.now_playing().map_or_else(
            || "None".to_string(),
            |t| format!("{} - {} (video_id: {})", t.title, t.subtitle, t.video_id),
        );
        let pos_sec = self.player.position_ms() / 1000;
        let dur_sec = self.player.duration_ms() / 1000;
        let playing = self.playing();
        let loading = self.player.loading();
        let error = self.player.current_error();
        let device = self.player.device_name().unwrap_or_else(|| "None / Unbound".to_string());
        format!(
            "App: AURI v{} ({} {})\nAudio Output Device: {}\nPlayback State: playing={}, loading={}, pos={}s/{}s\nActive Track: {}\nPlayer Error: {:?}",
            crate::VERSION, os, arch, device, playing, loading, pos_sec, dur_sec, track_info, error
        )
    }

    fn ensure(&mut self, route: &Route) {
        if self.pages.contains_key(route) || matches!(route, Route::Liked | Route::Offline | Route::Recent | Route::Stats | Route::Settings(_) | Route::CustomPlaylist(_)) {
            return;
        }
        if self.is_offline() {
            let load = match route {
                Route::Home => Load::Ready(Box::new(self.offline_home_page())),
                Route::Search(q) => Load::Ready(Box::new(self.offline_search_page(q))),
                Route::Browse(id) => match self.offline_browse_page(id) {
                    Some(page) => Load::Ready(Box::new(page)),
                    None => Load::Failed("This playlist or album is not downloaded for offline playback.".to_owned()),
                },
                _ => return,
            };
            self.pages.insert(route.clone(), load);
            return;
        }
        if self.pages.len() >= CACHED_PAGES {
            let kept = &self.history[self.history.len().saturating_sub(PAGES_KEPT_ON_TRIM)..];
            self.pages.retain(|cached, _| kept.contains(cached));
        }
        self.pages.insert(route.clone(), Load::Loading);
        let mut seeds: Vec<Item> = Vec::new();
        let wanted = if self.yt.signed_in() { 0 } else { HOME_SEEDS };
        for item in self.saved.recent.iter().chain(&self.saved.liked) {
            if seeds.len() < wanted && !seeds.iter().any(|seed| seed.subtitle == item.subtitle) {
                seeds.push(item.clone());
            }
        }
        if *route == Route::Home {
            self.home_load += 1;
            self.home_parts.clear();
        }
        let load = self.home_load;
        let (yt, sender, ctx, route) = (self.yt.clone(), self.sender.clone(), self.ctx.clone(), route.clone());
        std::thread::spawn(move || {
            let emit = |order: usize, sections: Vec<Section>| {
                let _ = sender.send(Event::Part(load, order, sections));
                ctx.request_repaint();
            };
            let result = match &route {
                Route::Home => yt.home(&seeds, &emit).map(|()| Page::default()),
                Route::Search(query) => yt.search(query),
                Route::Browse(id) => yt.browse(id, &|page| {
                    let _ = sender.send(Event::Page(route.clone(), Ok(Box::new(page.clone()))));
                    ctx.request_repaint();
                }),
                Route::Liked | Route::Offline | Route::Recent | Route::Stats | Route::Settings(_) | Route::CustomPlaylist(_) => return,
            };
            let _ = sender.send(Event::Page(route, result.map(Box::new)));
            ctx.request_repaint();
        });
    }

    fn go(&mut self, route: Route) {
        if *self.route() == route {
            return;
        }
        if let Route::Search(query) = &route {
            let query = query.trim();
            if !query.is_empty() {
                self.saved.recent_searches.retain(|previous| previous != query);
                self.saved.recent_searches.insert(0, query.to_owned());
                self.saved.recent_searches.truncate(8);
            }
        }
        if matches!((self.route(), &route), (Route::Search(_), Route::Search(_))) {
            self.history[self.at] = route;
        } else {
            self.history.truncate(self.at + 1);
            self.history.push(route);
            self.at += 1;
        }
        self.ensure(&self.route().clone());
    }

    fn step(&mut self, at: usize) {
        self.at = at;
        let route = self.route().clone();
        if let Route::Search(query) = &route {
            self.query = query.clone();
        }
        self.ensure(&route);
    }

    fn growing_list(&self, items: &[Item]) -> Option<(Route, usize, usize)> {
        let Some(Load::Ready(page)) = self.pages.get(self.route()) else {
            return None;
        };
        let first = items.first().map(|item| &item.video_id);
        let at = page
            .sections
            .iter()
            .position(|section| section.items.first().map(|item| &item.video_id) == first)?;
        page.partial.then(|| (self.route().clone(), at, page.sections[at].items.len()))
    }

    fn grow_queue(&mut self, route: &Route, page: &Page) {
        let Some((from, at, offered)) = &mut self.growing else { return };
        if from != route {
            return;
        }
        let Some(section) = page.sections.get(*at) else { return };
        let fresh = section.items.iter().skip(*offered).filter(|item| item.is_song()).cloned();
        *offered = section.items.len();
        self.saved.queue.extend(fresh);
        if self.saved.shuffle {
            let upcoming = self.saved.current.map_or(0, |current| current + 1).min(self.saved.queue.len());
            shuffle(&mut self.saved.queue[upcoming..]);
        }
        if !page.partial {
            self.growing = None;
        }
    }

    fn play(&mut self, items: Vec<Item>, index: usize) {
        let chosen = items.get(index).map(|item| item.video_id.clone()).unwrap_or_default();
        let songs: Vec<Item> = items.into_iter().filter(Item::is_song).collect();
        self.growing = None;
        let before = std::mem::replace(&mut self.saved.queue, songs);
        let upcoming = self.saved.current.map_or(0, |current| current + 1);
        let same_list = before.len() == self.saved.queue.len()
            && before
                .iter()
                .all(|old| self.saved.queue.iter().any(|new| new.video_id == old.video_id));
        if self.curated && upcoming < before.len() && !same_list {
            let position = self.resume_at.unwrap_or_else(|| self.player.position_ms());
            self.offer("Queue replaced", Some(("Undo", Action::Undo)), NOTICE_TIME);
            self.replaced = Some((before, self.saved.current, position));
        }
        self.curated = self.saved.queue.len() > 1;
        let mut at = self.saved.queue.iter().position(|item| item.video_id == chosen).unwrap_or(0);
        let original = self.saved.queue.clone();
        if self.saved.shuffle && !self.saved.queue.is_empty() {
            self.original_queue = Some(original);
            self.saved.queue.swap(0, at);
            at = 0;
            shuffle(&mut self.saved.queue[1..]);
        } else {
            self.original_queue = None;
        }
        self.radio_seed.clear();
        self.play_index(at);
    }

    fn play_index(&mut self, index: usize) {
        if index >= self.saved.queue.len() {
            return;
        }
        let played = if self.saved.repeat == Repeat::All {
            0
        } else {
            index.saturating_sub(PLAYED_KEPT)
        };
        self.saved.queue.drain(..played);
        let index = index - played;
        let item = self.saved.queue[index].clone();
        self.resume_at = None;
        self.saved.current = Some(index);
        self.player.load(&item.video_id);
        if self.saved.performance_mode && self.saved.perf_aggressive_ram {
            self.apply(Action::PurgeMemory);
        }
        if let Some(next) = self.saved.queue.get(index + 1) {
            self.player.preload(&next.video_id);
        }
        if !self.is_offline()
            && !crate::offline::is_local_id(&item.video_id)
            && index + RADIO_MARGIN >= self.saved.queue.len()
            && self.radio_seed != item.video_id
        {
            self.radio_seed = item.video_id.clone();
            let (yt, sender, ctx, seed) = (self.yt.clone(), self.sender.clone(), self.ctx.clone(), item.video_id.clone());
            std::thread::spawn(move || {
                if let Ok(items) = yt.radio(&seed) {
                    let _ = sender.send(Event::Radio(seed, items));
                    ctx.request_repaint();
                }
            });
        }
        if self.saved.song_notifications {
            self.trigger_song_toast(&item);
        }
        if self.saved.history_enabled {
            self.pending_play = Some(PendingPlay {
                item: item.clone(),
                accumulated_ms: 0,
                qualified: false,
            });
            let now = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.as_secs())
                .unwrap_or(0);
            self.saved.record_play(item, now);
        } else {
            self.pending_play = None;
        }
    }

    pub fn qualify_pending_play_if_ready(&mut self, force_natural_finish: bool) {
        if !self.saved.history_enabled {
            self.pending_play = None;
            return;
        }
        let Some(pending) = self.pending_play.as_mut() else {
            return;
        };
        if pending.qualified {
            return;
        }
        let qualifies = pending.accumulated_ms >= crate::wrap::PLAY_QUALIFY_MS
            || (force_natural_finish && pending.accumulated_ms >= 2_000);
        if qualifies {
            pending.qualified = true;
            let item = pending.item.clone();
            self.record_stat_play(&item);
        }
    }

    pub fn record_stat_play(&mut self, item: &Item) {
        crate::wrap::record_qualified_play(
            &mut self.saved,
            item,
            crate::wrap::unix_secs_now(),
            crate::wrap::local_utc_offset_secs(),
        );
    }

    fn next(&mut self, automatic: bool) {
        if automatic {
            self.qualify_pending_play_if_ready(true);
        }
        let Some(current) = self.saved.current else { return };
        let mut idx = current + 1;
        while idx < self.saved.queue.len() {
            let item = &self.saved.queue[idx];
            let is_blocked = self.saved.blocked_artists.iter().any(|b| {
                item.subtitle.to_lowercase().contains(&b.to_lowercase())
            });
            if !is_blocked {
                self.play_index(idx);
                return;
            }
            idx += 1;
        }
        if self.saved.repeat == Repeat::All {
            for i in 0..self.saved.queue.len() {
                let item = &self.saved.queue[i];
                let is_blocked = self.saved.blocked_artists.iter().any(|b| {
                    item.subtitle.to_lowercase().contains(&b.to_lowercase())
                });
                if !is_blocked {
                    self.play_index(i);
                    return;
                }
            }
        } else if automatic {
            self.player.seek(0);
            self.player.set_paused(true);
        }
    }

    fn previous(&mut self) {
        match self.saved.current {
            Some(current) if current > 0 && self.player.position_ms() < RESTART_AFTER_MS => self.play_index(current - 1),
            Some(_) => self.player.seek(0),
            None => {}
        }
    }

    /// Guests heard from within the last 45s (they heartbeat every 15s).
    pub fn sync_listener_count(&self) -> usize {
        self.sync_listeners.values().filter(|(_, seen)| seen.elapsed() < Duration::from_secs(45)).count()
    }

    /// The tray icon exists while close-to-tray or song notifications need it.
    fn refresh_tray_visibility(&self) {
        crate::tray::set_visible(self.saved.close_to_tray || self.saved.song_notifications);
    }

    /// Polls the overlay hotkey on a dedicated thread while Gaming Mode is
    /// active, so the UI never needs a repaint loop just to watch the keyboard.
    /// Only a rising edge sends the toggle action and wakes the UI.
    fn start_game_hotkey(&mut self) {
        self.game_hotkey_stop.store(true, Relaxed);
        #[cfg(windows)]
        {
            let stop = Arc::new(AtomicBool::new(false));
            self.game_hotkey_stop = stop.clone();
            let (sender, ctx) = (self.sender.clone(), self.ctx.clone());
            let hotkey = self.saved.game_overlay_hotkey;
            std::thread::spawn(move || {
                let mut was_down = false;
                while !stop.load(Relaxed) {
                    let down = is_overlay_hotkey_pressed(hotkey);
                    if down && !was_down {
                        let _ = sender.send(Event::Pressed(Action::ToggleGameOverlay));
                        ctx.request_repaint();
                    }
                    was_down = down;
                    std::thread::sleep(Duration::from_millis(15));
                }
            });
        }
    }

    pub fn reposition_game_hud(&self) {
        let (base_w, base_h) = self.saved.game_hud_variant.base_size(self.game_hud_queue_open);
        let scale = self.saved.game_hud_scale.clamp(0.70, 1.60);
        let w_points = (base_w * scale).round();
        let h_points = (base_h * scale).round();
        #[cfg(windows)]
        {
            use windows_sys::Win32::Foundation::RECT;
            use windows_sys::Win32::UI::WindowsAndMessaging::{
                GetForegroundWindow, SetForegroundWindow, SetWindowPos, ShowWindow, IsZoomed,
                GetWindowRect, GetWindowLongPtrW, SetWindowLongPtrW,
                SWP_SHOWWINDOW, SWP_FRAMECHANGED, HWND_TOPMOST, SW_RESTORE, GWL_EXSTYLE,
                WS_EX_APPWINDOW, WS_EX_TOOLWINDOW,
            };
            use windows_sys::Win32::Graphics::Gdi::{
                GetMonitorInfoW, MonitorFromWindow, MONITORINFO, MONITOR_DEFAULTTONEAREST,
            };

            let auri_hwnd = crate::tray::main_hwnd();
            if !auri_hwnd.is_null() && unsafe { IsZoomed(auri_hwnd) } != 0 {
                unsafe {
                    ShowWindow(auri_hwnd, SW_RESTORE);
                }
            }

            let target_hwnd = if self.last_game_hwnd != 0 {
                self.last_game_hwnd as windows_sys::Win32::Foundation::HWND
            } else {
                unsafe { GetForegroundWindow() }
            };

            let ppp = self.ctx.input(|i| i.viewport().native_pixels_per_point.unwrap_or(1.0)) as f32;
            let w_px = (w_points * ppp).round() as i32;
            let h_px = (h_points * ppp).round() as i32;

            // Check if window is ALREADY visible and placed on screen:
            let mut live_pos: Option<(i32, i32)> = None;
            if !auri_hwnd.is_null() {
                let mut rect: RECT = unsafe { std::mem::zeroed() };
                if unsafe { GetWindowRect(auri_hwnd, &mut rect) } != 0 {
                    if rect.left > -10000 && rect.top > -10000 && rect.left < 30000 && rect.top < 30000 {
                        live_pos = Some((rect.left, rect.top));
                    }
                }
            }

            let hmon = unsafe { MonitorFromWindow(if live_pos.is_some() { auri_hwnd } else { target_hwnd }, MONITOR_DEFAULTTONEAREST) };
            let mut work: RECT = unsafe { std::mem::zeroed() };
            let mut has_monitor = false;
            if !hmon.is_null() {
                let mut info: MONITORINFO = unsafe { std::mem::zeroed() };
                info.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
                if unsafe { GetMonitorInfoW(hmon, &mut info) } != 0 {
                    work = info.rcWork;
                    has_monitor = true;
                }
            }

            let (x, y) = if let Some(live) = live_pos {
                // Item 2: PRESERVE live screen position! Keep HUD where user dragged/placed it.
                let mut cur_x = live.0;
                let mut cur_y = live.1;
                if has_monitor {
                    if cur_x + w_px > work.right {
                        cur_x = (work.right - w_px).max(work.left);
                    }
                    if cur_y + h_px > work.bottom {
                        cur_y = (work.bottom - h_px).max(work.top);
                    }
                }
                (cur_x, cur_y)
            } else if self.saved.game_hud_position == GameHudPosition::Custom {
                if let Some([cx, cy]) = self.saved.game_hud_custom_pos {
                    (cx as i32, cy as i32)
                } else if let Some(drag_pos) = self.game_hud_drag_pos {
                    ((drag_pos.x * ppp).round() as i32, (drag_pos.y * ppp).round() as i32)
                } else if has_monitor {
                    let margin = (24.0 * ppp).round() as i32;
                    (work.right - w_px - margin, work.top + margin)
                } else {
                    let (screen_w, _screen_h) = screen_size();
                    ((screen_w - w_points - 24.0) as i32, 24)
                }
            } else if let Some(drag_pos) = self.game_hud_drag_pos {
                ((drag_pos.x * ppp).round() as i32, (drag_pos.y * ppp).round() as i32)
            } else {
                let (screen_w, _screen_h) = screen_size();
                let mut calc_x = (screen_w - w_points - 24.0) as i32;
                let mut calc_y = 24;

                if has_monitor {
                    let margin = (24.0 * ppp).round() as i32;
                    match self.saved.game_hud_position {
                        GameHudPosition::TopLeft => {
                            calc_x = work.left + margin;
                            calc_y = work.top + margin;
                        }
                        GameHudPosition::TopCenter => {
                            calc_x = work.left + (work.right - work.left - w_px) / 2;
                            calc_y = work.top + margin;
                        }
                        GameHudPosition::TopRight => {
                            calc_x = work.right - w_px - margin;
                            calc_y = work.top + margin;
                        }
                        GameHudPosition::BottomRight => {
                            calc_x = work.right - w_px - margin;
                            calc_y = work.bottom - h_px - margin;
                        }
                        GameHudPosition::BottomCenter => {
                            calc_x = work.left + (work.right - work.left - w_px) / 2;
                            calc_y = work.bottom - h_px - margin;
                        }
                        GameHudPosition::BottomLeft => {
                            calc_x = work.left + margin;
                            calc_y = work.bottom - h_px - margin;
                        }
                        GameHudPosition::Center => {
                            calc_x = work.left + (work.right - work.left - w_px) / 2;
                            calc_y = work.top + (work.bottom - work.top - h_px) / 2;
                        }
                        GameHudPosition::Custom => {
                            if let Some([cx, cy]) = self.saved.game_hud_custom_pos {
                                calc_x = cx as i32;
                                calc_y = cy as i32;
                            } else {
                                calc_x = work.right - w_px - margin;
                                calc_y = work.top + margin;
                            }
                        }
                    }
                }
                (calc_x, calc_y)
            };

            if !auri_hwnd.is_null() {
                unsafe {
                    // Item 1: Guarantee WS_EX_TOOLWINDOW and strip WS_EX_APPWINDOW so no taskbar icon appears
                    let ex_style = GetWindowLongPtrW(auri_hwnd, GWL_EXSTYLE) as u32;
                    let new_ex = (ex_style & !WS_EX_APPWINDOW) | WS_EX_TOOLWINDOW;
                    SetWindowLongPtrW(auri_hwnd, GWL_EXSTYLE, new_ex as isize);

                    SetWindowPos(auri_hwnd, HWND_TOPMOST as _, x, y, w_px, h_px, SWP_SHOWWINDOW | SWP_FRAMECHANGED);
                    SetForegroundWindow(auri_hwnd);
                }
            }
        }
        #[cfg(not(windows))]
        {
            self.ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
        }
        self.ctx.send_viewport_cmd(egui::ViewportCommand::Decorations(false));
        self.ctx.send_viewport_cmd(egui::ViewportCommand::Resizable(false));
        self.ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(false));
        self.ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(w_points, h_points)));
        self.ctx.send_viewport_cmd(egui::ViewportCommand::WindowLevel(egui::WindowLevel::AlwaysOnTop));
        self.ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
        self.ctx.request_repaint();
    }

    fn drain(&mut self, ctx: &egui::Context) {
        // Leaving a live-preview settings page (tab switch, back navigation,
        // leaving Settings) ends the preview session and restores the queue
        // dock if it was open before the preview took over the rail.
        if self.settings_preview_open
            && !matches!(
                self.route(),
                Route::Settings(SettingsTab::Discord | SettingsTab::Appearance | SettingsTab::GamingMode)
            )
        {
            self.settings_preview_open = false;
            if self.queue_was_open && !self.saved.queue_open {
                self.saved.queue_open = true;
            }
            self.queue_was_open = false;
        }
        while let Ok(event) = self.events.try_recv() {
            match event {
                Event::Part(load, order, sections) if load == self.home_load => {
                    self.home_parts.push((order, sections));
                    self.home_parts.sort_by_key(|(order, _)| *order);
                    self.pages.insert(Route::Home, Load::Ready(Box::new(self.home_page(true))));
                }
                Event::Part(..) => {}
                Event::Page(Route::Home, result) => {
                    if let Err(message) = &result {
                        if Self::is_network_error(message) && !self.is_offline() {
                            self.enter_auto_offline();
                            continue;
                        }
                    }
                    let page = self.home_page(false);
                    let load = match result {
                        Err(message) if page.sections.is_empty() => Load::Failed(message),
                        _ => Load::Ready(Box::new(page)),
                    };
                    self.pages.insert(Route::Home, load);
                }
                Event::Page(route, Ok(page)) => {
                    let wanted = matches!(&route, Route::Search(query) if self.autoplay.as_ref() == Some(query));
                    let first = page.songs().into_iter().next().filter(|_| wanted);
                    self.grow_queue(&route, &page);
                    self.pages.insert(route, Load::Ready(page));
                    if let Some(song) = first {
                        self.autoplay = None;
                        self.play(vec![song], 0);
                    }
                }
                Event::Page(route, Err(message)) => {
                    if Self::is_network_error(&message) && !self.is_offline() {
                        self.enter_auto_offline();
                    } else {
                        self.pages.insert(route, Load::Failed(message));
                    }
                }
                Event::NetStatus(online) => {
                    self.net_probe_inflight = false;
                    if !online && !self.auto_offline && !self.saved.manual_offline_mode {
                        self.enter_auto_offline();
                    } else if online && self.auto_offline {
                        self.auto_offline = false;
                        crate::offline::set_offline_mode(self.saved.manual_offline_mode);
                        if !self.saved.manual_offline_mode {
                            crate::log_info!("Offline", "Internet connection restored — back Online");
                            self.pages.clear();
                            let cur = self.route().clone();
                            self.ensure(&cur);
                            self.load_library();
                            self.notify("Internet connection restored — back Online");
                        }
                    }
                }
                Event::LocalLibraryScanned(count) => {
                    if self.is_offline() {
                        self.pages.remove(&Route::Home);
                        if *self.route() == Route::Home {
                            self.ensure(&Route::Home);
                        }
                    }
                    if count > 0 {
                        crate::log_info!("Offline", "Local library scan complete: {count} tracks indexed");
                    }
                }
                Event::ArchiveSearchResults(query, res) => {
                    if query == self.archive_query {
                        self.archive_loading = false;
                        match res {
                            Ok(items) => {
                                self.archive_results = items;
                                self.archive_error = None;
                            }
                            Err(e) => {
                                self.archive_results.clear();
                                self.archive_error = Some(e);
                            }
                        }
                    }
                }
                Event::ArchiveItemTracks(identifier, res) => {
                    if self
                        .archive_selected
                        .as_ref()
                        .is_some_and(|it| it.identifier == identifier)
                    {
                        self.archive_tracks_loading = false;
                        match res {
                            Ok(tracks) => {
                                self.archive_tracks = tracks;
                                self.archive_error = None;
                            }
                            Err(e) => {
                                self.archive_tracks.clear();
                                self.archive_error = Some(e);
                            }
                        }
                    }
                }
                Event::Suggestions { query, list } => {
                    // Only the newest requested query may update the dropdown.
                    if query == self.suggestions_query {
                        self.suggestions = list;
                    }
                }
                Event::Radio(seed, items) if seed == self.radio_seed => {
                    let upcoming = self.saved.current.map_or(0, |current| current + 1);
                    let had_next = upcoming < self.saved.queue.len();
                    for item in items {
                        let is_blocked = self.saved.blocked_artists.iter().any(|b| {
                            item.subtitle.to_lowercase().contains(&b.to_lowercase())
                        });
                        if !is_blocked && !self.saved.queue.iter().any(|queued| queued.video_id == item.video_id) {
                            self.saved.queue.push(item);
                        }
                    }
                    if let (false, Some(next)) = (had_next, self.saved.queue.get(upcoming)) {
                        self.player.preload(&next.video_id);
                    }
                }
                Event::Radio(..) => {}
                Event::Library(items) => self.library = items,
                Event::Accounts(accounts) if self.yt.signed_in() => self.accounts = accounts,
                Event::Accounts(_) => {}
                Event::Liked(items) if self.yt.signed_in() => {
                    let shown = std::mem::replace(&mut self.saved.liked, items);
                    self.saved.signed_out_liked.get_or_insert(shown);
                }
                Event::Liked(_) => {}
                Event::LikeRejected(item, message) => {
                    if self.yt.signed_in() {
                        toggle(&mut self.saved.liked, item);
                    }
                    if Self::is_network_error(&message) && !self.is_offline() {
                        self.enter_auto_offline();
                    } else {
                        self.notify(message);
                    }
                }
                Event::Cover(video_id, cover) => {
                    self.cover_lookups -= 1;
                    if self.saved.covers.known.len() >= REMEMBERED_COVERS {
                        self.saved.covers.known.clear();
                    }
                    if let Some(cover) = cover {
                        self.saved.covers.known.insert(video_id, cover);
                    }
                }
                Event::SignedIn(Ok((account, cookie))) if self.sign_in.is_some() => {
                    if let Err(message) = auth::store(&cookie) {
                        self.notify(message);
                    }
                    self.saved.account = Some(account);
                    self.sign_in = None;
                    self.refresh();
                }
                Event::SignedIn(Ok(_)) => self.yt.set_session(None),
                Event::SignedIn(Err(message)) => {
                    if let Some(sign_in) = &mut self.sign_in {
                        sign_in.busy = false;
                        sign_in.status = message;
                    }
                }
                Event::Pressed(action) => self.apply(action),
                Event::Discord(linked) => self.discord_linked = Some(linked),
                Event::Lyrics(video_id, found) => {
                    if let Err(message) = &found {
                        if Self::is_network_error(message) && !self.is_offline() {
                            self.enter_auto_offline();
                        }
                    }
                    if let Some((_, words)) = self.lyrics.as_mut().filter(|(wanted, _)| *wanted == video_id) {
                        *words = match found {
                            Ok(Some(lyrics)) => Words::Ready(lyrics),
                            Ok(None) => Words::Missing,
                            Err(_) => Words::Failed,
                        };
                    }
                }
                Event::Release { version, notes } => {
                    self.offer(
                        format!("{APP_NAME} {version} is out"),
                        Some(("Update", Action::OpenUpdateDialog)),
                        UPDATE_NOTICE_TIME,
                    );
                    self.update = Some(version);
                    self.update_notes = notes;
                    self.update_dialog_open = true;
                }
                Event::ReleaseHistory(items) => {
                    self.release_history = items;
                    self.release_history_loading = false;
                    self.release_history_loaded = true;
                }
                Event::Updated(Ok(program)) => {
                    self.restart = Some(program);
                    self.ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
                Event::Updated(Err(reason)) => {
                    self.updating = false;
                    self.update_progress = None;
                    let page = Some(("Download page", Action::OpenRelease));
                    self.offer(format!("The update did not install: {reason}"), page, UPDATE_NOTICE_TIME);
                }
                Event::UpdateProgress(progress) => {
                    self.update_progress = Some(progress);
                }
                Event::Toast(msg) => self.notify(msg),
                Event::StorageDir(dir) => {
                    self.saved.storage_dir = dir.clone();
                    self.notify(format!("Storage directory set to: {}", dir));
                }
                Event::SyncPacket(pkt) => {
                    if pkt.p2p {
                        self.sync_is_p2p = true;
                    }
                    if pkt.kind == "ping" || pkt.kind == "pong" || pkt.kind == "candidate" {
                        return;
                    }
                    match self.sync_mode {
                        crate::sync::SyncMode::Guest if pkt.kind == "state" => {
                            // Shared queue: rebuild when the host's queue changed.
                            let items: Vec<Item> = pkt
                                .queue
                                .iter()
                                .map(|t| Item {
                                    video_id: t.id.clone(),
                                    title: t.title.clone(),
                                    subtitle: t.artist.clone(),
                                    ..Default::default()
                                })
                                .collect();
                            let queue_changed = !items.is_empty()
                                && (items.len() != self.saved.queue.len()
                                    || items.iter().zip(self.saved.queue.iter()).any(|(a, b)| a.video_id != b.video_id));
                            let current_id = self.saved.current.and_then(|c| self.saved.queue.get(c)).map(|it| it.video_id.clone());
                            if current_id.as_deref() != Some(&pkt.video_id) && !pkt.video_id.is_empty() {
                                if !items.is_empty() {
                                    let index = pkt.index.min(items.len() - 1);
                                    self.apply(Action::Play(items, index));
                                } else {
                                    let item = Item {
                                        video_id: pkt.video_id.clone(),
                                        title: pkt.title.clone(),
                                        subtitle: pkt.subtitle.clone(),
                                        ..Default::default()
                                    };
                                    self.apply(Action::Play(vec![item], 0));
                                }
                            } else if queue_changed {
                                self.saved.current = Some(pkt.index.min(items.len().saturating_sub(1)));
                                self.saved.queue = items;
                            }
                            if pkt.playing != self.playing() {
                                self.apply(Action::Pause(!pkt.playing));
                            }
                            if pkt.playing {
                                // Skew-corrected seek: cancels clock offset and
                                // latency jitter between the two machines.
                                let target = self.sync_skew.target_position(pkt.position_ms, pkt.timestamp_ms, crate::sync::now_timestamp_ms());
                                let cur_pos = self.player.position_ms();
                                if (target as i64 - cur_pos as i64).abs() > 2500 {
                                    self.player.seek(target);
                                }
                            }
                        }
                        crate::sync::SyncMode::Host => match pkt.kind.as_str() {
                            "hello" => {
                                let is_new = !self.sync_listeners.contains_key(&pkt.sender);
                                let name = if pkt.title.is_empty() { "Listener".to_owned() } else { pkt.title.clone() };
                                self.sync_listeners.insert(pkt.sender, (name, Instant::now()));
                                self.sync_listeners.retain(|_, (_, seen)| seen.elapsed() < Duration::from_secs(45));
                                if is_new {
                                    self.notify("🎧 Someone joined your Listen Together room");
                                }
                                // Force instant state broadcast so the guest syncs immediately:
                                self.sync_last_publish = None;
                                self.sync_last_state = None;
                            }
                            "bye" => {
                                self.sync_listeners.remove(&pkt.sender);
                            }
                            _ => {}
                        },
                        _ => {}
                    }
                }
            }
        }
        if self.yt.take_expired() {
            self.sign_out();
            self.notify("Your YouTube session ended. Sign in again.");
        }
        self.player.follow_default_device();
        if self.auto_offline
            && !self.saved.manual_offline_mode
            && !self.net_probe_inflight
            && self.last_net_probe.elapsed() >= Duration::from_secs(12)
        {
            self.probe_connectivity();
        }
        if self.player.position_ms() > 1000 {
            self.consecutive_skips = 0;
        }
        if let Some(message) = self.player.take_error() {
            if Self::is_network_error(&message) && !self.is_offline() {
                self.enter_auto_offline();
            }
            let is_offline_err = message.contains("Offline: track is not available");
            let is_unavailable = message.contains("UNPLAYABLE")
                || message.contains("not available")
                || is_offline_err
                || message.contains("No compatible audio stream")
                || message.contains("LOGIN_REQUIRED")
                || message.contains("Video unavailable")
                || message.contains("HTTP 404")
                || message.contains("HTTP 410");

            let has_next = self.saved.current.is_some()
                && (self.saved.current.unwrap() + 1 < self.saved.queue.len()
                    || (self.saved.repeat == Repeat::All && !self.saved.queue.is_empty()));

            if is_unavailable && has_next {
                if self.consecutive_skips < 5 && self.consecutive_skips < self.saved.queue.len() {
                    self.consecutive_skips += 1;
                    let track_title = self.now_playing().map(|i| i.title.clone()).unwrap_or_else(|| "Track".into());
                    if is_offline_err {
                        self.notify(format!("Skipped uncached track '{track_title}' (Offline Mode)"));
                    } else {
                        self.notify(format!("⚠️ \"{track_title}\" is unavailable on YouTube. Skipping to next..."));
                    }
                    self.next(true);
                } else {
                    self.consecutive_skips = 0;
                    self.player.set_paused(true);
                    self.notify("Multiple tracks are unavailable. Playback paused.");
                }
            } else {
                self.consecutive_skips = 0;
                self.player.set_paused(true);
                if is_offline_err {
                    let track_title = self.now_playing().map(|i| i.title.clone()).unwrap_or_else(|| "Track".into());
                    self.notify(format!("Track '{track_title}' is not cached for Offline Mode."));
                } else if is_unavailable {
                    let track_title = self.now_playing().map(|i| i.title.clone()).unwrap_or_else(|| "Track".into());
                    self.notify(format!("⚠️ \"{track_title}\" is unavailable on YouTube."));
                } else {
                    self.notify(message);
                }
            }
        }
        if self.player.take_ended() {
            if self.saved.repeat == Repeat::One {
                self.player.seek(0);
            } else {
                self.next(true);
            }
        }
        if let Some(typed) = self.typed {
            if typed.elapsed() >= SEARCH_DEBOUNCE {
                self.typed = None;
                let query = self.query.trim().to_owned();
                // The full results page prefetches lazily for the dropdown's
                // rich rows and for Enter. The user stays put; suggestions
                // already covered the instant feel on every keystroke.
                if !query.is_empty() && matches!(self.route(), Route::Search(_)) {
                    self.ensure(&Route::Search(query));
                }
            } else {
                ctx.request_repaint_after(SEARCH_DEBOUNCE - typed.elapsed());
            }
        }
        if let Some(notice) = &self.notice {
            let left = notice.until.saturating_duration_since(Instant::now());
            if left.is_zero() {
                self.notice = None;
                self.replaced = None;
            } else {
                ctx.request_repaint_after(left);
            }
        }
    }

    fn restart_hotkeys(&mut self) {
        self.hotkeys = None;
        self.hotkey_taken.clear();
        if !self.saved.hotkeys || self.recording.is_some() {
            return;
        }
        let bindings = Command::ALL
            .into_iter()
            .filter_map(|command| Some((command, self.saved.hotkey_combos[command as usize]?)))
            .collect();
        let (sender, ctx) = (self.sender.clone(), self.ctx.clone());
        let press = move |command: Command| {
            let _ = sender.send(Event::Pressed(command.action()));
            ctx.request_repaint();
        };
        if let Some((hotkeys, taken)) = Hotkeys::start(bindings, press) {
            self.hotkeys = Some(hotkeys);
            self.hotkey_taken = taken;
        }
    }

    fn set_recording(&mut self, command: Option<Command>) {
        if self.recording != command {
            self.recording = command;
            self.restart_hotkeys();
        }
    }

    fn bind(&mut self, command: Command, combo: Option<Combo>) {
        for other in &mut self.saved.hotkey_combos {
            if combo.is_some() && *other == combo {
                *other = None;
            }
        }
        self.saved.hotkey_combos[command as usize] = combo;
        self.restart_hotkeys();
    }

    fn record(&mut self, ctx: &egui::Context) -> bool {
        if !matches!(*self.route(), Route::Settings(_)) {
            self.set_recording(None);
        }
        let Some(command) = self.recording else {
            return false;
        };
        let pressed = ctx.input_mut(|input| {
            let pressed = input.events.iter().find_map(|event| match event {
                egui::Event::Key {
                    key,
                    pressed: true,
                    modifiers,
                    ..
                } => Some((*key, *modifiers)),
                _ => None,
            });
            input
                .events
                .retain(|event| !matches!(event, egui::Event::Key { .. } | egui::Event::Text(_)));
            pressed
        });
        match pressed {
            Some((Key::Escape, _)) => self.set_recording(None),
            Some((Key::Backspace | Key::Delete, _)) => {
                self.set_recording(None);
                self.bind(command, None);
            }
            Some((key, modifiers)) => {
                if let Some(combo) = Combo::from_input(key, modifiers) {
                    self.set_recording(None);
                    self.bind(command, Some(combo));
                }
            }
            None => {}
        }
        true
    }

    fn shortcuts(&mut self, ctx: &egui::Context) -> Vec<Action> {
        let mut out = Vec::new();
        let free = !ctx.wants_keyboard_input() && ctx.memory(|memory| memory.focused().is_none());
        ctx.input_mut(|input| {
            if input.consume_key(Modifiers::COMMAND, Key::K) || (free && input.consume_key(Modifiers::NONE, Key::Slash)) {
                self.focus_search = true;
            }
            if input.consume_key(Modifiers::ALT, Key::ArrowLeft) || input.pointer.button_pressed(PointerButton::Extra1) {
                out.push(Action::Back);
            }
            if input.consume_key(Modifiers::ALT, Key::ArrowRight) || input.pointer.button_pressed(PointerButton::Extra2) {
                out.push(Action::Forward);
            }
            if input.consume_key(Modifiers::COMMAND, Key::R) || input.consume_key(Modifiers::NONE, Key::F5) {
                out.push(Action::Reload);
            }
            if input.consume_key(Modifiers::COMMAND, Key::ArrowRight) {
                out.push(Action::Next);
            }
            if input.consume_key(Modifiers::COMMAND, Key::ArrowLeft) {
                out.push(Action::Previous);
            }
            if free && input.consume_key(Modifiers::NONE, Key::Space) {
                out.push(Action::Toggle);
            }
            if free && input.consume_key(Modifiers::COMMAND, Key::Z) {
                out.push(Action::Undo);
            }
            if input.modifiers.command && input.modifiers.shift && input.key_pressed(Key::L) {
                out.push(Action::ToggleDiagnostics);
            }
            if self.diagnostics_open && free && input.consume_key(Modifiers::NONE, Key::Escape) {
                out.push(Action::CloseDiagnostics);
            }
            if self.expanded && free && input.consume_key(Modifiers::NONE, Key::Escape) {
                out.push(Action::Expand(false));
            }
        });
        out
    }

    fn apply(&mut self, action: Action) {
        match action {
            Action::Go(route) => {
                self.expanded = false;
                self.go(route);
            }
            Action::Back if self.expanded => self.expanded = false,
            Action::Back if self.at > 0 => self.step(self.at - 1),
            Action::Forward if self.at + 1 < self.history.len() => self.step(self.at + 1),
            Action::Back | Action::Forward => {}
            Action::Reload => {
                let route = self.route().clone();
                self.pages.remove(&route);
                self.ensure(&route);
            }
            Action::Play(items, index) => {
                let growing = self.growing_list(&items);
                self.play(items, index);
                self.growing = growing;
            }
            Action::ShufflePlay(mut items) => {
                items.retain(Item::is_song);
                if items.is_empty() {
                    return;
                }
                self.saved.shuffle = true;
                let pick = SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .map_or(0, |d| (d.subsec_nanos() as usize) % items.len());
                let growing = self.growing_list(&items);
                self.play(items, pick);
                self.growing = growing;
            }
            Action::Jump(index) => self.play_index(index),
            Action::PlayNext(item) => {
                let at = self.saved.current.map_or(0, |current| current + 1).min(self.saved.queue.len());
                self.curated = true;
                self.saved.queue.insert(at, item);
                if self.saved.current.is_none() {
                    self.play_index(0);
                }
            }
            Action::PlayNextBatch(mut items) => {
                items.retain(Item::is_song);
                if items.is_empty() {
                    return;
                }
                let count = items.len();
                let at = self.saved.current.map_or(0, |current| current + 1).min(self.saved.queue.len());
                self.curated = true;
                self.saved.queue.splice(at..at, items);
                if self.saved.current.is_none() {
                    self.play_index(0);
                }
                self.notify(format!("Playing {count} {} next", if count == 1 { "song" } else { "songs" }));
            }
            Action::Enqueue(item) => {
                self.curated = true;
                self.saved.queue.push(item);
                if self.saved.current.is_none() {
                    self.play_index(0);
                }
            }
            Action::EnqueueBatch(mut items) => {
                items.retain(Item::is_song);
                if items.is_empty() {
                    return;
                }
                let count = items.len();
                self.curated = true;
                self.saved.queue.extend(items);
                if self.saved.current.is_none() {
                    self.play_index(0);
                }
                self.notify(format!("Added {count} {} to queue", if count == 1 { "song" } else { "songs" }));
            }
            Action::Remove(index) => {
                if index < self.saved.queue.len() && self.saved.current != Some(index) {
                    self.saved.queue.remove(index);
                    if let Some(current) = self.saved.current.as_mut().filter(|current| index < **current) {
                        *current -= 1;
                    }
                }
            }
            Action::Toggle => match (self.saved.current, self.resume_at) {
                (Some(current), Some(position)) => {
                    self.play_index(current);
                    self.player.seek(position);
                }
                (Some(_), None) => self.player.set_paused(!self.player.paused()),
                (None, _) => {}
            },
            Action::Next => self.next(false),
            Action::Previous => self.previous(),
            Action::Seek(ms) => self.player.seek(ms),
            Action::Volume(volume) => {
                self.saved.volume = volume.clamp(0.0, 1.0);
                self.player.set_volume(self.saved.volume);
            }
            Action::Like(item) => {
                let liked = !self.saved.liked.iter().any(|known| known.key() == item.key());
                toggle(&mut self.saved.liked, item.clone());
                if !self.is_offline() && self.yt.signed_in() && item.is_song() {
                    self.background(move |yt| {
                        let problem = yt.rate(&item.video_id, liked).err()?;
                        Some(Event::LikeRejected(item, format!("Like not saved. {problem}")))
                    });
                }
            }
            Action::Share(item) => {
                let link = share_link(&item);
                if link.is_empty() {
                    return;
                }
                self.ctx.copy_text(link);
                self.notify("Copied share link");
            }
            Action::Pin(item) => toggle(&mut self.saved.pinned, item),
            Action::ToggleQueue => {
                self.saved.queue_open ^= true;
                if self.saved.queue_open {
                    // Docking the queue replaces the live preview in the rail.
                    self.settings_preview_open = false;
                    self.queue_was_open = false;
                }
            }
            Action::ToggleSidebar => self.saved.sidebar_open ^= true,
            Action::ToggleMiniCapsuleRetractable => self.saved.mini_capsule_retractable ^= true,
            Action::ToggleShuffle => {
                self.saved.shuffle ^= true;
                if self.saved.shuffle {
                    self.original_queue = Some(self.saved.queue.clone());
                    let upcoming = self.saved.current.map_or(0, |current| current + 1).min(self.saved.queue.len());
                    shuffle(&mut self.saved.queue[upcoming..]);
                } else if let Some(orig) = self.original_queue.take() {
                    let cur_id = self.saved.current.and_then(|c| self.saved.queue.get(c)).map(|s| s.video_id.clone());
                    self.saved.queue = orig;
                    if let Some(id) = cur_id {
                        if let Some(pos) = self.saved.queue.iter().position(|s| s.video_id == id) {
                            self.saved.current = Some(pos);
                        }
                    }
                }
            }
            Action::CycleRepeat => {
                self.saved.repeat = match self.saved.repeat {
                    Repeat::Off => Repeat::All,
                    Repeat::All => Repeat::One,
                    Repeat::One => Repeat::Off,
                }
            }
            Action::OpenSignIn => self.sign_in = Some(SignIn::default()),
            Action::CloseSignIn => {
                self.cancel_sign_in.store(true, Relaxed);
                self.sign_in = None;
            }
            Action::BrowserSignIn => {
                self.cancel_sign_in.store(true, Relaxed);
                self.cancel_sign_in = Arc::default();
                let cancel = self.cancel_sign_in.clone();
                self.start_sign_in("Finish signing in in the browser window. It closes by itself.", move || {
                    auth::browser_sign_in(&cancel)
                });
            }
            Action::CookieSignIn => {
                let pasted = self.sign_in.as_ref().map(|sign_in| sign_in.cookie.clone()).unwrap_or_default();
                self.start_sign_in("Checking with YouTube.", move || auth::clean_cookie(&pasted));
            }
            Action::SignOut => self.sign_out(),
            Action::SwitchAccount(account) => {
                self.yt.act_as(&account.page);
                self.saved.account = Some(account);
                self.refresh();
            }
            Action::Undo => {
                if let Some((queue, current, position)) = self.replaced.take() {
                    self.saved.queue = queue;
                    self.curated = true;
                    self.notice = None;
                    if let Some(current) = current {
                        self.play_index(current);
                        self.player.seek(position);
                    }
                }
            }
            Action::GetUpdate => {
                let Some(version) = self.update.clone().filter(|_| !self.updating) else {
                    return;
                };
                match update::plan() {
                    Plan::InPlace => {
                        self.updating = true;
                        self.update_progress = Some(crate::update::Progress {
                            percent: 0.01,
                            downloaded_bytes: 0,
                            total_bytes: 0,
                            stage: "Connecting to GitHub...".to_string(),
                            speed_bps: 0.0,
                        });
                        self.offer(
                            format!("Downloading {APP_NAME} {version}. It restarts by itself."),
                            None,
                            UPDATE_NOTICE_TIME,
                        );
                        let (sender, ctx) = (self.sender.clone(), self.ctx.clone());
                        std::thread::spawn(move || {
                            let agent = update::update_agent();
                            let s = sender.clone();
                            let c = ctx.clone();
                            let result = update::install(&agent, &version, move |percent, downloaded, total, stage, speed| {
                                let _ = s.send(Event::UpdateProgress(crate::update::Progress {
                                    percent,
                                    downloaded_bytes: downloaded,
                                    total_bytes: total,
                                    stage: stage.to_string(),
                                    speed_bps: speed,
                                }));
                                c.request_repaint();
                            });
                            let _ = sender.send(Event::Updated(result));
                            ctx.request_repaint();
                        });
                    }
                    Plan::PackageManager(command) => {
                        self.offer(
                            format!("{APP_NAME} {version} is out. Update it with: {command}"),
                            None,
                            UPDATE_NOTICE_TIME,
                        );
                    }
                    Plan::DownloadPage => self.apply(Action::OpenRelease),
                }
            }
            Action::OpenRelease => {
                self.notice = None;
                let url = if let Some(ref ver) = self.update {
                    format!("{}/releases/tag/v{ver}", env!("CARGO_PKG_REPOSITORY"))
                } else {
                    LATEST_RELEASE.to_owned()
                };
                self.ctx.open_url(egui::OpenUrl::new_tab(url));
            }
            Action::Pause(paused) => {
                if paused == self.playing() {
                    self.apply(Action::Toggle);
                }
            }
            Action::Move(from, gap) => {
                let upcoming = self.saved.current.map_or(0, |current| current + 1);
                if reorder(&mut self.saved.queue, upcoming, from, gap) {
                    self.curated = true;
                    if from == upcoming || gap == upcoming {
                        self.player.preload(&self.saved.queue[upcoming].video_id);
                    }
                }
            }
            Action::Expand(open) => self.expanded = open && self.saved.current.is_some(),
            Action::ShowLyrics(open) => {
                self.saved.lyrics_open = open;
                if matches!(self.lyrics, Some((_, Words::Failed))) {
                    self.lyrics = None;
                }
            }
            Action::ClearHistory => {
                let prev_recent = std::mem::take(&mut self.saved.recent);
                let prev_log = std::mem::take(&mut self.saved.listen_history);
                let undo = Action::RestoreHistory(prev_recent, prev_log);
                self.offer("History cleared", Some(("Undo", undo)), NOTICE_TIME);
            }
            Action::RestoreHistory(recent, listen_history) => {
                self.saved.recent = recent;
                self.saved.listen_history = listen_history;
                self.notice = None;
            }
            Action::RemoveHistoryEntry(index) => {
                if let Some(removed) = self.saved.remove_history_entry(index) {
                    self.notify(format!("Removed '{}' from history", removed.title));
                }
            }
            Action::RemoveRecentSong(video_id) => {
                if let Some(removed) = self.saved.remove_recent_song(&video_id) {
                    self.notify(format!("Removed '{}' from history", removed.title));
                }
            }
            Action::ShowOnDiscord(shown) => {
                self.saved.discord = shown;
                self.discord_linked = None;
                self.discord = shown.then(|| link_discord(&self.sender, &self.ctx));
            }
            Action::ToggleMiniMode => {
                self.saved.mini_mode = !self.saved.mini_mode;
                if self.saved.mini_mode {
                    self.ctx.send_viewport_cmd(egui::ViewportCommand::Decorations(false));
                    self.ctx.send_viewport_cmd(egui::ViewportCommand::Resizable(false));
                    self.ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(false));
                    let (w, h) = self.saved.mini_variant.size(self.mini_queue_open);
                    self.ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(w, h)));
                    let level = if self.saved.mini_always_on_top { egui::WindowLevel::AlwaysOnTop } else { egui::WindowLevel::Normal };
                    self.ctx.send_viewport_cmd(egui::ViewportCommand::WindowLevel(level));
                    // Anchor the HUD at the bottom-right of the work area:
                    // un-maximizing alone keeps the top-left corner, parking
                    // the capsule over the main window.
                    let ppp = self.ctx.input(|i| i.viewport().native_pixels_per_point.unwrap_or(1.0)) as f32;
                    self.ctx.send_viewport_cmd(egui::ViewportCommand::OuterPosition(self.title_bar.mini_anchor(egui::vec2(w, h), ppp)));
                    self.ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
                    if self.saved.auto_purge_ram || (self.saved.performance_mode && self.saved.perf_aggressive_ram) {
                        self.apply(Action::PurgeMemory);
                    }
                } else {
                    // Restore without any intermediate size: maximize directly
                    // so the expansion is a single smooth morph from the mini
                    // window, never a small framed window in between.
                    self.ctx.send_viewport_cmd(egui::ViewportCommand::Decorations(false));
                    self.ctx.send_viewport_cmd(egui::ViewportCommand::Resizable(true));
                    self.ctx.send_viewport_cmd(egui::ViewportCommand::WindowLevel(egui::WindowLevel::Normal));
                    self.ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(true));
                    self.ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
                }
            }
            Action::ToggleLoudness => {
                self.saved.loudness_normalizer = !self.saved.loudness_normalizer;
                self.player.set_loudness_normalizer(self.saved.loudness_normalizer);
                self.notify(if self.saved.loudness_normalizer {
                    "Loudness Normalizer (-14 LUFS) Active"
                } else {
                    "Loudness Normalizer Bypassed (Raw Volume)"
                });
            }
            Action::PurgeMemory => {
                #[cfg(windows)]
                {
                    #[link(name = "psapi")]
                    unsafe extern "system" {
                        fn EmptyWorkingSet(h_process: isize) -> i32;
                        fn GetCurrentProcess() -> isize;
                    }
                    unsafe {
                        EmptyWorkingSet(GetCurrentProcess());
                    }
                }
            }
            Action::VolumeBy(step) => self.apply(Action::Volume(self.saved.volume + step)),
            Action::GlobalHotkeys(enabled) => {
                self.saved.hotkeys = enabled;
                self.recording = None;
                self.restart_hotkeys();
            }
            Action::Record(command) => self.set_recording(command),
            Action::ResetHotkeys => {
                self.saved.hotkey_combos = hotkeys::standard_combos();
                self.recording = None;
                self.restart_hotkeys();
            }
            Action::AutoPurgeRam(enabled) => self.saved.auto_purge_ram = enabled,
            Action::TogglePerformanceMode => {
                self.saved.performance_mode = !self.saved.performance_mode;
                if self.saved.performance_mode && self.saved.perf_aggressive_ram {
                    self.apply(Action::PurgeMemory);
                }
            }
            Action::SetPerfAggressiveRam(enabled) => self.saved.perf_aggressive_ram = enabled,
            Action::SetPerfDisableBlurs(enabled) => self.saved.perf_disable_blurs = enabled,
            Action::SetPerfCompactBuffers(enabled) => self.saved.perf_compact_buffers = enabled,
            Action::SetPerfPlaceholderMoodArt(enabled) => self.saved.perf_placeholder_mood_art = enabled,
            Action::ToggleEq(enabled) => {
                self.saved.eq_enabled = enabled;
                self.player.set_eq_enabled(enabled);
            }
            Action::SetEqPreset(preset) => {
                self.saved.eq_preset = preset;
                if preset != crate::dsp::EqPreset::Custom {
                    self.saved.eq_gains = preset.gains();
                    self.player.set_eq_gains(self.saved.eq_gains);
                }
            }
            Action::SetEqGain(band, gain) => {
                if band < 10 {
                    self.saved.eq_preset = crate::dsp::EqPreset::Custom;
                    self.saved.eq_gains[band] = gain;
                    self.player.set_eq_gains(self.saved.eq_gains);
                }
            }
            Action::SetEqPreamp(preamp) => {
                self.saved.eq_preamp_db = preamp.clamp(-12.0, 12.0);
                self.player.set_eq_preamp(self.saved.eq_preamp_db);
            }
            Action::ResetEq => {
                self.saved.eq_preset = crate::dsp::EqPreset::Flat;
                self.saved.autoeq_headphone = crate::dsp::AutoEqHeadphone::None;
                self.saved.eq_gains = [0.0; 10];
                self.saved.eq_preamp_db = 0.0;
                self.player.set_eq_gains([0.0; 10]);
                self.player.set_eq_preamp(0.0);
            }
            Action::SetDiscordLine1(c) => self.saved.discord_line1 = c,
            Action::SetDiscordLine2(c) => self.saved.discord_line2 = c,
            Action::SetDiscordLine3(c) => self.saved.discord_line3 = c,
            Action::SetSettingsTab(tab) => {
                self.expanded = false;
                self.go(Route::Settings(tab));
            }
            Action::SetAudioDevice(target) => {
                self.saved.audio_device = target.clone();
                self.player.set_target_device(target.clone());
                if let Some(name) = target {
                    self.notify(format!("Audio Output: {name}"));
                } else {
                    self.notify("Audio Output: System Default (Follows Windows)");
                }
            }
            Action::RefreshAudioDevices => {
                self.audio_devices = crate::player::available_output_devices();
                self.last_device_scan = Instant::now();
            }
            Action::SetMiniPalette(p) => self.saved.mini_palette = p,
            Action::SetMiniOpacity(o) => self.saved.mini_opacity = o.clamp(0.55, 1.0),
            Action::SetMiniShowShuffleRepeat(v) => self.saved.mini_show_shuffle_repeat = v,
            Action::SetMiniShowQueue(v) => self.saved.mini_show_queue = v,
            Action::SetMiniShowVolume(v) => self.saved.mini_show_volume = v,
            Action::SetMiniShowClock(v) => self.saved.mini_show_clock = v,
            Action::SetMiniAlwaysOnTop(v) => {
                self.saved.mini_always_on_top = v;
                if self.saved.mini_mode {
                    let level = if v { egui::WindowLevel::AlwaysOnTop } else { egui::WindowLevel::Normal };
                    self.ctx.send_viewport_cmd(egui::ViewportCommand::WindowLevel(level));
                }
            }
            Action::ToggleMiniQueue => {
                self.mini_queue_open = !self.mini_queue_open;
                if self.saved.mini_mode {
                    let (w, h) = self.saved.mini_variant.size(self.mini_queue_open);
                    self.ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(w, h)));
                }
            }
            Action::SetPerfProfile(profile) => {
                self.saved.perf_profile = profile;
                match profile {
                    PerfProfile::CompetitiveGaming => {
                        self.saved.perf_audio_buffer_mb = 1.5;
                        self.saved.perf_art_cache_mb = 4;
                        self.saved.perf_tick_fps = 1;
                        self.saved.perf_aggressive_ram = true;
                        self.saved.perf_disable_blurs = true;
                        self.saved.perf_compact_buffers = true;
                        self.apply(Action::PurgeMemory);
                    }
                    PerfProfile::Balanced => {
                        self.saved.perf_audio_buffer_mb = 4.0;
                        self.saved.perf_art_cache_mb = 12;
                        self.saved.perf_tick_fps = 30;
                        self.saved.perf_aggressive_ram = false;
                        self.saved.perf_disable_blurs = false;
                        self.saved.perf_compact_buffers = false;
                    }
                    PerfProfile::Audiophile => {
                        self.saved.perf_audio_buffer_mb = 8.0;
                        self.saved.perf_art_cache_mb = 32;
                        self.saved.perf_tick_fps = 60;
                        self.saved.perf_aggressive_ram = false;
                        self.saved.perf_disable_blurs = false;
                        self.saved.perf_compact_buffers = false;
                    }
                    PerfProfile::Custom => {}
                }
                self.art.set_budget_bytes(self.saved.perf_art_cache_mb * 1024 * 1024);
            }
            Action::SetPerfAudioBuffer(mb) => {
                self.saved.perf_profile = PerfProfile::Custom;
                self.saved.perf_audio_buffer_mb = mb.clamp(1.0, 32.0);
            }
            Action::SetPerfArtCache(mb) => {
                self.saved.perf_profile = PerfProfile::Custom;
                self.saved.perf_art_cache_mb = mb.clamp(2, 64);
                self.art.set_budget_bytes(self.saved.perf_art_cache_mb * 1024 * 1024);
            }
            Action::SetPerfTickFps(fps) => {
                self.saved.perf_profile = PerfProfile::Custom;
                self.saved.perf_tick_fps = fps.clamp(1, 144);
            }
            Action::CreatePlaylist(name) => {
                let name = name.trim();
                if !name.is_empty() {
                    let id = format!("pl-{}", SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_millis());
                    let seed = std::mem::take(&mut self.playlist_add_songs);
                    let notice_msg = match seed.len() {
                        0 => format!("Created playlist '{}'", name),
                        1 => format!("Created playlist '{}' with '{}'", name, seed[0].title),
                        n => format!("Created playlist '{}' with {} songs", name, n),
                    };
                    self.saved.playlists.push(CustomPlaylist {
                        id: id.clone(),
                        name: name.to_string(),
                        songs: seed,
                    });
                    self.creating_playlist = false;
                    self.new_playlist_name.clear();
                    self.notify(notice_msg);
                    self.go(Route::CustomPlaylist(id));
                }
            }
            Action::DeletePlaylist(id) => {
                if let Some(pos) = self.saved.playlists.iter().position(|p| p.id == id) {
                    let removed = self.saved.playlists.remove(pos);
                    self.notify(format!("Deleted playlist '{}'", removed.name));
                    if *self.route() == Route::CustomPlaylist(id) {
                        self.go(Route::Home);
                    }
                }
            }
            Action::AddToPlaylist(id, item) => {
                if let Some(pl) = self.saved.playlists.iter_mut().find(|p| p.id == id) {
                    if !pl.songs.iter().any(|s| s.video_id == item.video_id) {
                        let pl_name = pl.name.clone();
                        pl.songs.push(item);
                        self.notify(format!("Added to '{}'", pl_name));
                    } else {
                        self.notify("Already in playlist");
                    }
                }
            }
            Action::RemoveFromPlaylist(id, video_id) => {
                let mut removed = None;
                if let Some(pl) = self.saved.playlists.iter_mut().find(|p| p.id == id) {
                    if let Some(pos) = pl.songs.iter().position(|s| s.video_id == video_id) {
                        let song = pl.songs.remove(pos);
                        removed = Some((song.title, pl.name.clone()));
                    }
                }
                if let Some((title, pl_name)) = removed {
                    self.notify(format!("Removed '{}' from {}", title, pl_name));
                }
            }
            Action::PromptCreatePlaylist => {
                self.creating_playlist = true;
                self.new_playlist_name.clear();
                self.playlist_add_songs.clear();
            }
            Action::PromptCreatePlaylistWithSong(item) => {
                self.creating_playlist = true;
                self.new_playlist_name.clear();
                self.playlist_add_songs = vec![item];
            }
            Action::PromptCreatePlaylistWithSongs(items) => {
                self.creating_playlist = true;
                self.new_playlist_name.clear();
                self.playlist_add_songs = items;
            }
            Action::CancelCreatePlaylist => {
                self.creating_playlist = false;
                self.new_playlist_name.clear();
                self.playlist_add_songs.clear();
            }
            Action::DownloadSong(item) => {
                if crate::offline::is_track_offline(&item.video_id) {
                    self.notify(format!("'{}' is already available offline", item.title));
                } else {
                    let title = item.title.clone();
                    self.download_manager.enqueue_track(item);
                    self.notify(format!("Downloading '{}' for offline playback", title));
                }
            }
            Action::DownloadPlaylist {
                id,
                title,
                author,
                art_url,
                is_album,
                items,
            } => {
                let count = items
                    .iter()
                    .filter(|i| !i.video_id.is_empty() && !crate::offline::is_local_id(&i.video_id))
                    .count();
                if count == 0 {
                    self.notify("No downloadable tracks in this playlist");
                } else {
                    self.download_manager.enqueue_playlist(
                        id,
                        title.clone(),
                        author,
                        art_url,
                        is_album,
                        items,
                    );
                    self.notify(format!("Queued {count} tracks from '{title}' for offline"));
                }
            }
            Action::RemoveOfflineTrack(id) => {
                crate::offline::remove_offline_track(&id);
                if self.is_offline() {
                    self.pages.remove(&Route::Home);
                    if *self.route() == Route::Home {
                        self.ensure(&Route::Home);
                    }
                }
                self.notify("Removed track from offline library");
            }
            Action::RemoveOfflinePlaylist(id) => {
                crate::offline::remove_offline_playlist(&id);
                if self.is_offline() {
                    self.pages.remove(&Route::Home);
                    if *self.route() == Route::Home {
                        self.ensure(&Route::Home);
                    }
                }
                self.notify("Removed offline playlist");
            }
            Action::CancelDownloads => {
                self.download_manager.cancel_all();
                self.notify("Download queue cancelled");
            }
            Action::ClearAllDownloads => {
                crate::offline::clear_all_downloads();
                if self.is_offline() {
                    self.pages.remove(&Route::Home);
                    if *self.route() == Route::Home {
                        self.ensure(&Route::Home);
                    }
                }
                self.notify("Cleared all downloaded tracks");
            }
            Action::ImportLocalFolder => {
                let sender = self.sender.clone();
                let ctx = self.ctx.clone();
                std::thread::spawn(move || {
                    if let Some(folder) = crate::offline::pick_local_folder() {
                        let _ = sender.send(Event::Toast(format!(
                            "Scanning local music in {}...",
                            folder.display()
                        )));
                        ctx.request_repaint();
                        let count = crate::offline::import_local_folder(folder);
                        let _ = sender.send(Event::LocalLibraryScanned(count));
                        let _ = sender.send(Event::Toast(format!("Indexed {count} local audio tracks")));
                        ctx.request_repaint();
                    }
                });
            }
            Action::ImportLocalFiles => {
                let sender = self.sender.clone();
                let ctx = self.ctx.clone();
                std::thread::spawn(move || {
                    let files = crate::offline::pick_local_audio_files();
                    if !files.is_empty() {
                        let count = crate::offline::import_local_files(files);
                        let _ = sender.send(Event::LocalLibraryScanned(count));
                        let _ = sender.send(Event::Toast(format!("Local library now has {count} tracks")));
                        ctx.request_repaint();
                    }
                });
            }
            Action::RescanLocalLibrary => {
                let sender = self.sender.clone();
                let ctx = self.ctx.clone();
                self.notify("Rescanning local music folders...");
                std::thread::spawn(move || {
                    let count = crate::offline::rescan_local_library();
                    let _ = sender.send(Event::LocalLibraryScanned(count));
                    let _ = sender.send(Event::Toast(format!("Local scan complete: {count} tracks")));
                    ctx.request_repaint();
                });
            }
            Action::RemoveLocalFolder(folder) => {
                let sender = self.sender.clone();
                let ctx = self.ctx.clone();
                std::thread::spawn(move || {
                    crate::offline::remove_local_folder(&folder);
                    let count = crate::offline::snapshot_tracks()
                        .iter()
                        .filter(|t| t.source == crate::offline::OfflineSource::LocalFile)
                        .count();
                    let _ = sender.send(Event::LocalLibraryScanned(count));
                    let _ = sender.send(Event::Toast("Removed local music folder".to_owned()));
                    ctx.request_repaint();
                });
            }
            Action::ToggleOfflineMode(enabled) => {
                self.saved.manual_offline_mode = enabled;
                if !enabled {
                    self.auto_offline = false;
                }
                let offline = self.is_offline();
                crate::offline::set_offline_mode(offline);
                if offline {
                    self.download_manager.cancel_all();
                }
                self.pages.clear();
                let cur = self.route().clone();
                self.ensure(&cur);
                if !offline {
                    self.load_library();
                    self.notify("Switched to Online Mode");
                } else {
                    self.notify("Switched to Offline Mode");
                }
            }
            Action::SetDownloadQualityLow(low) => {
                self.saved.download_quality_low = low;
                self.download_quality_atomic
                    .store(low, std::sync::atomic::Ordering::Relaxed);
                self.notify(if low {
                    "Download quality: Data Saver (70 kbps)"
                } else {
                    "Download quality: High (160 kbps Opus)"
                });
            }
            Action::ArchiveSearch(query) => {
                let q = query.trim().to_owned();
                self.archive_query = q.clone();
                self.archive_selected = None;
                self.archive_tracks.clear();
                self.archive_error = None;
                if q.is_empty() {
                    self.archive_results.clear();
                    self.archive_loading = false;
                } else if self.is_offline() {
                    self.archive_loading = false;
                    self.archive_error = Some("Offline Mode is active.".to_owned());
                } else {
                    self.archive_loading = true;
                    let agent = self.yt.agent.clone();
                    let sender = self.sender.clone();
                    let ctx = self.ctx.clone();
                    std::thread::spawn(move || {
                        let res = crate::archive::search_flac(&agent, &q);
                        let _ = sender.send(Event::ArchiveSearchResults(q, res));
                        ctx.request_repaint();
                    });
                }
            }
            Action::ArchiveOpenItem(item) => {
                let id = item.identifier.clone();
                self.archive_selected = Some(item.clone());
                self.archive_tracks.clear();
                self.archive_error = None;
                self.archive_tracks_loading = true;
                let agent = self.yt.agent.clone();
                let sender = self.sender.clone();
                let ctx = self.ctx.clone();
                std::thread::spawn(move || {
                    let res = crate::archive::fetch_item_tracks(&agent, &item);
                    let _ = sender.send(Event::ArchiveItemTracks(id, res));
                    ctx.request_repaint();
                });
            }
            Action::ArchiveBack => {
                self.archive_selected = None;
                self.archive_tracks.clear();
                self.archive_tracks_loading = false;
                self.archive_error = None;
            }
            Action::ArchiveDownloadTrack(track) => {
                let title = track.title.clone();
                self.download_manager.enqueue_archive_track(track);
                self.notify(format!("Downloading FLAC: '{title}'"));
            }
            Action::ArchiveDownloadAll(tracks) => {
                let count = tracks.len();
                if count > 0 {
                    self.download_manager.enqueue_archive_tracks(tracks);
                    self.notify(format!("Queued {count} FLAC tracks for download"));
                }
            }
            Action::ClearArchiveFlac => {
                crate::offline::clear_archive_flac();
                self.notify("Cleared Archive FLAC downloads");
            }
            Action::OpenFlacDir => {
                let dir = crate::offline::get_offline_flac_dir();
                let _ = std::process::Command::new("explorer").arg(&dir).spawn();
            }
            Action::SetMiniBackground(bg) => {
                self.saved.mini_bg = bg;
            }
            Action::SetMiniGrain(v) => {
                self.saved.mini_grain = v;
            }
            Action::SetMiniGrainStrength(v) => {
                self.saved.mini_grain_strength = v.clamp(0.01, 0.50);
            }
            Action::SetThemePalette(palette) => {
                self.saved.theme_palette = palette;
            }
            Action::SetAmbientGlow(v) => {
                self.saved.ambient_glow = v;
            }
            Action::SetAmbientArtworkBlur(v) => {
                self.saved.ambient_artwork_blur = v;
            }
            Action::SetSelectionGlow(v) => {
                self.saved.selection_glow = v;
            }
            Action::SetTitleBarBrand(style) => {
                self.saved.titlebar_brand = style;
            }
            Action::SetSidebarBrand(style) => {
                self.saved.sidebar_brand = style;
            }
            Action::SetMiniVariant(v) => {
                self.saved.mini_variant = v;
                if self.saved.mini_mode {
                    let (w, h) = v.size(self.mini_queue_open);
                    self.ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(w, h)));
                }
            }
            Action::ToggleMiniLock => {
                self.saved.mini_locked = !self.saved.mini_locked;
                self.notify(if self.saved.mini_locked {
                    "Mini Mode Locked (Movement Restricted)"
                } else {
                    "Mini Mode Unlocked (Freely Draggable)"
                });
            }
            Action::SetBarLayout(layout) => {
                self.saved.bar_layout = layout;
            }
            Action::SetBarBackdrop(backdrop) => {
                self.saved.bar_backdrop = backdrop;
            }
            Action::SetQueueBackdrop(backdrop) => {
                self.saved.queue_backdrop = backdrop;
            }
            Action::SetBarOpacity(opacity) => {
                self.saved.bar_opacity = opacity.clamp(0.20, 1.0);
            }
            Action::SetBarGrain(grain) => {
                self.saved.bar_grain = grain;
            }
            Action::SetBarGrainStrength(strength) => {
                self.saved.bar_grain_strength = strength.clamp(0.02, 0.50);
            }
            Action::CheckUpdate => {
                self.notify("Checking for updates...");
                let sender = self.sender.clone();
                let ctx = self.ctx.clone();
                std::thread::spawn(move || {
                    let agent = ureq::agent();
                    if let Some(ev) = fetch_latest_release(&agent) {
                        let _ = sender.send(ev);
                    } else {
                        let _ = sender.send(Event::Toast(format!("AURI v{} is up to date", VERSION)));
                    }
                    ctx.request_repaint();
                });
            }
            Action::FetchReleaseHistory => {
                if !self.release_history_loading {
                    self.release_history_loading = true;
                    let sender = self.sender.clone();
                    let ctx = self.ctx.clone();
                    std::thread::spawn(move || {
                        let agent = ureq::agent();
                        let items = fetch_release_history(&agent);
                        let _ = sender.send(Event::ReleaseHistory(items));
                        ctx.request_repaint();
                    });
                }
            }
            Action::SetStorageDir(dir) => {
                self.saved.storage_dir = dir;
            }
            Action::BrowseStorageDir => {
                let sender = self.sender.clone();
                let ctx = self.ctx.clone();
                std::thread::spawn(move || {
                    #[cfg(windows)]
                    {
                        let script = "Add-Type -AssemblyName System.Windows.Forms; $f = New-Object System.Windows.Forms.FolderBrowserDialog; $f.AutoUpgradeEnabled = $true; $f.Description = 'Select AURI Storage & Downloads Directory'; if ($f.ShowDialog() -eq [System.Windows.Forms.DialogResult]::OK) { Write-Output $f.SelectedPath }";
                        let out = std::process::Command::new("powershell")
                            .args(["-NoProfile", "-Command", script])
                            .output();
                        if let Ok(res) = out {
                            let path = String::from_utf8_lossy(&res.stdout).trim().to_string();
                            if !path.is_empty() {
                                let _ = sender.send(Event::StorageDir(path));
                                ctx.request_repaint();
                            }
                        }
                    }
                });
            }
            Action::OpenStorageDir => {
                let dir = PathBuf::from(&self.saved.storage_dir).join("downloads");
                let _ = std::fs::create_dir_all(&dir);
                let _ = std::process::Command::new("explorer").arg(&dir).spawn();
            }
            Action::ResetStorageDir => {
                self.saved.storage_dir = default_storage_dir();
                self.notify("Storage directory reset to default");
            }
            Action::PurgeAudioCache => {
                crate::cache::purge_cache();
                self.notify("Offline audio cache purged");
            }
            Action::OpenCacheDir => {
                let dir = crate::cache::get_cache_dir();
                let _ = std::process::Command::new("explorer").arg(&dir).spawn();
            }
            Action::StartSyncHost(room) => {
                if self.is_offline() {
                    self.notify("Listen Together is unavailable in Offline Mode");
                    return;
                }
                self.sync_mode = crate::sync::SyncMode::Host;
                self.sync_room = room.clone();
                self.saved.sync_room_code = room.clone();
                self.sync_last_state = None;
                self.sync_listeners.clear();
                self.sync_is_p2p = false;
                if let Some(s) = &self.sync {
                    s.host(room);
                }
                self.notify("🎧 Hosting Listen Together — share the code, or friends can click Join on your Discord profile");
            }
            Action::StartSyncJoin(room) => {
                if self.is_offline() {
                    self.notify("Listen Together is unavailable in Offline Mode");
                    return;
                }
                self.sync_mode = crate::sync::SyncMode::Guest;
                self.sync_room = room.clone();
                self.saved.sync_room_code = room.clone();
                self.sync_skew = crate::sync::SkewEstimator::default();
                self.sync_is_p2p = false;
                if let Some(s) = &self.sync {
                    // The display name travels in hello packets so hosts can
                    // list who is listening.
                    let name = self
                        .saved
                        .account
                        .as_ref()
                        .map(|account| account.name.clone())
                        .filter(|name| !name.is_empty())
                        .unwrap_or_else(|| "Listener".to_owned());
                    s.join(room, name);
                }
                self.notify("🎧 Joined Listen Together Session (Syncing)");
            }
            Action::PromptSyncJoin(room) => {
                if crate::sync::is_valid_room_code(&room) {
                    self.pending_sync_join = Some(room);
                    self.saved.mini_mode = false;
                    self.hidden_in_tray = false;
                    crate::tray::restore_main_window();
                    self.ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
                }
            }
            Action::DismissSyncPrompt => {
                if let Some(room) = self.pending_sync_join.take() {
                    self.dismissed_sync_code = Some(room);
                }
            }
            Action::SetCustomRoomCode(code) => {
                self.saved.custom_room_code = code;
            }
            Action::CheckClipboardSync => {
                self.check_clipboard_join();
            }
            Action::StopSync => {
                self.sync_mode = crate::sync::SyncMode::Disconnected;
                self.sync_room.clear();
                self.sync_listeners.clear();
                self.sync_last_state = None;
                self.sync_is_p2p = false;
                if let Some(s) = &self.sync {
                    s.disconnect();
                }
                self.notify("Disconnected from Listen Together Session");
            }
            Action::TypeSearch => {
                self.typed = Some(Instant::now());
                if self.is_offline() {
                    self.suggestions.clear();
                } else {
                    // Suggestions fire on every keystroke (latest-wins: stale
                    // replies are dropped), so the dropdown feels instant.
                    let query = self.query.trim().to_owned();
                    if !query.is_empty() && self.suggestions_query != query {
                        self.suggestions_query = query.clone();
                        self.suggestions.clear();
                        let (yt, sender, ctx, fetch_query) = (self.yt.clone(), self.sender.clone(), self.ctx.clone(), query);
                        std::thread::spawn(move || {
                            let list = yt.suggestions(&fetch_query).unwrap_or_default();
                            let _ = sender.send(Event::Suggestions { query: fetch_query, list });
                            ctx.request_repaint();
                        });
                    }
                }
            }
            Action::Notify(message) => self.notify(message),
            Action::SetLyricsSyncedMode(v) => self.saved.lyrics_synced_mode = v,
            Action::SetLyricsFontSize(sz) => self.saved.lyrics_font_size = sz,
            Action::SetLyricsAlignCenter(v) => self.saved.lyrics_align_center = v,
            Action::SetLyricsDimUnsung(dim) => self.saved.lyrics_dim_unsung = dim,
            Action::SetLyricsRomanized(romanized) => {
                self.saved.lyrics_romanized = romanized;
                self.lyrics_latin_atomic
                    .store(romanized, std::sync::atomic::Ordering::Relaxed);
            }
            Action::SetLyricsFocusMode(focus) => {
                self.saved.lyrics_focus_mode = focus;
            }
            Action::NudgeLyricsOffset(video_id, delta_ms) => {
                if delta_ms == 0 {
                    self.saved.lyrics_offsets.remove(&video_id);
                } else {
                    let entry = self.saved.lyrics_offsets.entry(video_id.clone()).or_insert(0);
                    *entry = (*entry + delta_ms).clamp(-15_000, 15_000);
                    if *entry == 0 {
                        self.saved.lyrics_offsets.remove(&video_id);
                    }
                }
            }
            Action::RefetchLyrics(prefer_lrclib) => {
                if let Some(song) = self.now_playing().cloned() {
                    let seconds = self.song_seconds(&song);
                    let prefer_latin = self.saved.lyrics_romanized;
                    self.lyrics = Some((song.video_id.clone(), Words::Loading));
                    self.background(move |yt| {
                        let found = yt.lyrics_with_prefs(&song, seconds, prefer_lrclib, prefer_latin);
                        Some(Event::Lyrics(song.video_id, found))
                    });
                }
            }
            Action::ClearStats => {
                self.saved.stats_total_listen_ms = 0;
                self.saved.stats_total_plays = 0;
                self.saved.stats_top_tracks.clear();
                self.saved.stats_top_artists.clear();
                self.saved.stats_top_albums.clear();
                self.saved.stats_daily.clear();
                self.saved.monthly_wraps.clear();
                self.pending_play = None;
                self.notify("Listening statistics reset");
            }
            Action::SetStatsPeriod(period) => {
                self.saved.stats_filter = period;
            }
            Action::SetStatsViewMode(mode) => {
                self.stats_view_mode = mode;
            }
            Action::SetWrapMonth(mk) => {
                self.wrap_month_key = Some(mk);
                self.stats_view_mode = crate::wrap::StatsViewMode::Monthly;
            }
            Action::SetWrapYear(year) => {
                self.wrap_year = Some(year);
                self.stats_view_mode = crate::wrap::StatsViewMode::Yearly;
            }
            Action::OpenWrapStory(scope) => {
                let summary = crate::wrap::compute_wrap_summary(
                    &self.saved,
                    scope,
                    crate::wrap::unix_secs_now(),
                    crate::wrap::local_utc_offset_secs(),
                );
                let items = crate::wrap::top_tracks_as_items(&summary.top_tracks, 10);
                let mut started_audio = false;
                if !items.is_empty() && !self.playing() {
                    self.apply(Action::Play(items, 0));
                    started_audio = true;
                }
                self.wrap_story = Some(crate::wrap::WrapStoryState {
                    scope,
                    slide: 0,
                    muted: false,
                    started_audio,
                });
            }
            Action::WrapStorySlide(delta) => {
                if let Some(story) = self.wrap_story.as_mut() {
                    let next = (story.slide as isize + delta).clamp(0, 5) as usize;
                    story.slide = next;
                }
            }
            Action::CloseWrapStory => {
                self.wrap_story = None;
            }
            Action::ToggleWrapStoryAudio => {
                let mut start_scope: Option<crate::wrap::WrapScope> = None;
                let mut should_pause: Option<bool> = None;
                if let Some(story) = self.wrap_story.as_mut() {
                    story.muted = !story.muted;
                    if story.muted {
                        should_pause = Some(true);
                    } else if self.saved.current.is_some() {
                        should_pause = Some(false);
                    } else {
                        start_scope = Some(story.scope);
                    }
                }
                if let Some(paused) = should_pause {
                    self.player.set_paused(paused);
                } else if let Some(scope) = start_scope {
                    let summary = crate::wrap::compute_wrap_summary(
                        &self.saved,
                        scope,
                        crate::wrap::unix_secs_now(),
                        crate::wrap::local_utc_offset_secs(),
                    );
                    let items = crate::wrap::top_tracks_as_items(&summary.top_tracks, 10);
                    if !items.is_empty() {
                        self.apply(Action::Play(items, 0));
                        if let Some(story) = self.wrap_story.as_mut() {
                            story.started_audio = true;
                        }
                    }
                }
            }
            Action::SetThemeMode(_mode) => {
                // Light mode is frozen/locked to Dark mode
                self.saved.theme_mode = ThemeMode::Dark;
            }
            Action::SetThemePreset(preset) => {
                self.saved.theme_preset = preset;
                self.saved.theme_palette = preset.default_accent();
            }
            Action::SetCloseToTray(val) => {
                self.saved.close_to_tray = val;
                self.refresh_tray_visibility();
            }
            Action::SetCloseToGameMode(val) => {
                self.saved.close_to_game_mode = val;
            }
            Action::SetSongNotifications(val) => {
                self.saved.song_notifications = val;
                self.refresh_tray_visibility();
            }
            Action::SetToastBgStyle(style) => {
                self.saved.toast_bg_style = style;
            }
            Action::SetLaunchOnStartup(val) => {
                self.saved.launch_on_startup = val;
                apply_startup_registration(val);
            }
            Action::RestoreFromTray => {
                if self.in_game_mode {
                    self.apply(Action::ExitGameMode);
                } else {
                    self.hidden_in_tray = false;
                    self.force_quit = false;
                    crate::tray::restore_main_window();
                    self.ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
                    self.ctx.send_viewport_cmd(egui::ViewportCommand::Decorations(false));
                    self.ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
                }
            }
            Action::HideToTray => {
                self.hidden_in_tray = true;
                crate::tray::hide_main_window_to_tray();
            }
            Action::QuitApp => {
                self.force_quit = true;
                crate::tray::shutdown();
                self.ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                std::process::exit(0);
            }
            Action::SetHistoryEnabled(val) => {
                self.saved.history_enabled = val;
                self.notify(if val {
                    "Playback history & stats resumed"
                } else {
                    "Playback history & stats paused"
                });
            }
            Action::SetHomeFilter(filter) => {
                self.saved.home_filter = filter;
                self.refresh();
            }
            Action::SetStreamQuality(quality) => {
                self.saved.stream_quality = quality;
                self.yt.set_low_quality(quality == StreamQuality::Low);
                self.notify(format!("Stream Quality: {}", quality.name()));
            }
            Action::SetCrossfadeEnabled(enabled) => {
                self.saved.crossfade_enabled = enabled;
            }
            Action::SetCrossfadeSecs(secs) => {
                self.saved.crossfade_secs = secs.clamp(1, 10);
            }
            Action::BlockArtist(artist) => {
                let trimmed = artist.trim().to_string();
                if !trimmed.is_empty() && !self.saved.blocked_artists.iter().any(|a| a.eq_ignore_ascii_case(&trimmed)) {
                    self.saved.blocked_artists.push(trimmed.clone());
                    self.notify(format!("Blocked artist: {trimmed}"));
                }
            }
            Action::UnblockArtist(artist) => {
                self.saved.blocked_artists.retain(|a| !a.eq_ignore_ascii_case(&artist));
                self.notify(format!("Unblocked artist: {artist}"));
            }
            Action::OpenUpdateDialog => {
                self.update_dialog_open = true;
            }
            Action::CloseUpdateDialog => {
                self.update_dialog_open = false;
            }
            Action::ToggleDiagnostics => {
                self.diagnostics_open = !self.diagnostics_open;
            }
            Action::OpenDiagnostics => {
                self.diagnostics_open = true;
            }
            Action::CloseDiagnostics => {
                self.diagnostics_open = false;
            }
            Action::CopyLogs => {
                let summary = self.system_summary();
                let report = crate::logger::export_report(&summary);
                self.ctx.copy_text(report);
                self.notify("Diagnostic logs copied to clipboard!");
            }
            Action::ClearLogs => {
                crate::logger::clear();
                self.notify("Diagnostic logs cleared.");
            }
            Action::OpenLogFolder => {
                if let Some(path) = crate::logger::log_file_path() {
                    if let Some(dir) = path.parent() {
                        let _ = std::process::Command::new("explorer").arg(dir).spawn();
                    }
                }
            }
            Action::StartRadio(item) => {
                let seed = item.video_id.clone();
                self.curated = false;
                self.saved.queue = vec![item.clone()];
                self.saved.current = Some(0);
                self.play_index(0);
                if self.is_offline() || crate::offline::is_local_id(&seed) {
                    self.notify("Radio is unavailable in Offline Mode or for local tracks");
                } else {
                    self.radio_seed = seed.clone();
                    let (yt, sender, ctx) = (self.yt.clone(), self.sender.clone(), self.ctx.clone());
                    std::thread::spawn(move || {
                        if let Ok(items) = yt.radio(&seed) {
                            let _ = sender.send(Event::Radio(seed, items));
                            ctx.request_repaint();
                        }
                    });
                    self.notify(format!("Starting radio for {}", item.title));
                }
            }
            Action::Dislike(item) => {
                if self.saved.current.and_then(|c| self.saved.queue.get(c)).is_some_and(|cur| cur.video_id == item.video_id) {
                    self.next(false);
                }
                let mut i = 0;
                while i < self.saved.queue.len() {
                    if self.saved.queue[i].video_id == item.video_id {
                        self.saved.queue.remove(i);
                        if let Some(current) = self.saved.current.as_mut().filter(|current| i < **current) {
                            *current -= 1;
                        }
                    } else {
                        i += 1;
                    }
                }
                self.notify(format!("Disliked and removed: {}", item.title));
            }
            Action::ToggleGameMode => {
                if self.in_game_mode {
                    self.apply(Action::ExitGameMode);
                } else {
                    self.in_game_mode = true;
                    self.game_overlay_open = false;
                    self.game_mode_start_time = Some(Instant::now());
                    self.art.set_budget_bytes(1024 * 1024);
                    self.apply(Action::PurgeMemory);
                    self.start_game_hotkey();

                    #[cfg(windows)]
                    {
                        let auri_hwnd = crate::tray::main_hwnd();
                        if !auri_hwnd.is_null() {
                            crate::tray::remove_from_taskbar(auri_hwnd);
                        }
                        crate::tray::hide_main_window_to_tray();
                    }
                    #[cfg(not(windows))]
                    {
                        self.ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
                    }

                    self.notify("⚡ Gaming Mode Active · Press Ctrl+Shift+G for Quick HUD");
                }
            }
            Action::ExitGameMode => {
                self.in_game_mode = false;
                self.game_overlay_open = false;
                self.game_hud_queue_open = false;
                self.game_hud_drag_pos = None;
                self.game_hud_has_focused = false;
                self.last_game_hwnd = 0;
                self.game_mode_start_time = None;
                self.game_hotkey_stop.store(true, Relaxed);
                self.art.set_budget_bytes(self.saved.perf_art_cache_mb * 1024 * 1024);
                self.hidden_in_tray = false;

                #[cfg(windows)]
                {
                    let auri_hwnd = crate::tray::main_hwnd();
                    if !auri_hwnd.is_null() {
                        crate::tray::add_to_taskbar(auri_hwnd);
                    }
                    crate::tray::restore_main_window();
                }
                #[cfg(not(windows))]
                {
                    self.ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
                }

                self.ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
                self.ctx.send_viewport_cmd(egui::ViewportCommand::Decorations(false));
                self.ctx.send_viewport_cmd(egui::ViewportCommand::Resizable(true));
                self.ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(true));
                self.ctx.send_viewport_cmd(egui::ViewportCommand::WindowLevel(egui::WindowLevel::Normal));
                self.ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
                self.notify("Restored Normal AURI Mode");
            }
            Action::ExitGameModeToMini => {
                self.in_game_mode = false;
                self.game_overlay_open = false;
                self.game_hud_queue_open = false;
                self.game_hud_drag_pos = None;
                self.game_hud_has_focused = false;
                self.last_game_hwnd = 0;
                self.game_mode_start_time = None;
                self.game_hotkey_stop.store(true, Relaxed);
                self.art.set_budget_bytes(self.saved.perf_art_cache_mb * 1024 * 1024);
                #[cfg(windows)]
                {
                    crate::tray::restore_main_window();
                }
                self.saved.mini_mode = true;
                let (w, h) = self.saved.mini_variant.size(self.mini_queue_open);
                let ppp = self.ctx.input(|i| i.viewport().native_pixels_per_point.unwrap_or(1.0)) as f32;
                self.ctx.send_viewport_cmd(egui::ViewportCommand::OuterPosition(self.title_bar.mini_anchor(egui::vec2(w, h), ppp)));
                self.ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(w, h)));
                let level = if self.saved.mini_always_on_top { egui::WindowLevel::AlwaysOnTop } else { egui::WindowLevel::Normal };
                self.ctx.send_viewport_cmd(egui::ViewportCommand::WindowLevel(level));
                self.ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
                self.notify("Switched to Mini Player Mode");
            }
            Action::ToggleGameOverlay => {
                if !self.in_game_mode {
                    self.apply(Action::ToggleGameMode);
                }
                if self.game_overlay_open {
                    self.game_overlay_open = false;
                    self.game_hud_has_focused = false;
                    #[cfg(windows)]
                    {
                        use windows_sys::Win32::UI::WindowsAndMessaging::{
                            SetWindowPos, SetForegroundWindow, GetWindowLongPtrW, SetWindowLongPtrW,
                            GWL_EXSTYLE, WS_EX_APPWINDOW, WS_EX_TOOLWINDOW,
                            SWP_NOACTIVATE, SWP_NOZORDER, SWP_NOSIZE, SWP_FRAMECHANGED,
                        };
                        let auri_hwnd = crate::tray::main_hwnd();
                        if !auri_hwnd.is_null() {
                            unsafe {
                                let mut rect: windows_sys::Win32::Foundation::RECT = std::mem::zeroed();
                                if windows_sys::Win32::UI::WindowsAndMessaging::GetWindowRect(auri_hwnd, &mut rect) != 0 {
                                    if rect.left > -10000 && rect.top > -10000 && rect.left < 30000 && rect.top < 30000 {
                                        self.saved.game_hud_custom_pos = Some([rect.left as f32, rect.top as f32]);
                                    }
                                }
                                let ex_style = GetWindowLongPtrW(auri_hwnd, GWL_EXSTYLE) as u32;
                                let new_ex = (ex_style & !WS_EX_APPWINDOW) | WS_EX_TOOLWINDOW;
                                SetWindowLongPtrW(auri_hwnd, GWL_EXSTYLE, new_ex as isize);
                                SetWindowPos(auri_hwnd, std::ptr::null_mut(), -32000, -32000, 0, 0, SWP_NOACTIVATE | SWP_NOZORDER | SWP_NOSIZE | SWP_FRAMECHANGED);
                            }
                            crate::tray::remove_from_taskbar(auri_hwnd);
                        }
                        if self.last_game_hwnd != 0 {
                            unsafe {
                                SetForegroundWindow(self.last_game_hwnd as windows_sys::Win32::Foundation::HWND);
                            }
                        }
                    }
                    #[cfg(not(windows))]
                    {
                        self.ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
                    }
                    self.apply(Action::PurgeMemory);
                } else {
                    self.game_overlay_open = true;
                    self.game_hud_opened_at = Instant::now();
                    self.game_hud_has_focused = false;
                    #[cfg(windows)]
                    {
                        let auri_hwnd = crate::tray::main_hwnd();
                        let fg = unsafe { windows_sys::Win32::UI::WindowsAndMessaging::GetForegroundWindow() };
                        if !fg.is_null() && (auri_hwnd.is_null() || fg != auri_hwnd) {
                            self.last_game_hwnd = fg as isize;
                        }
                    }
                    self.reposition_game_hud();
                }
            }
            Action::ToggleGameHudQueue => {
                self.game_hud_queue_open = !self.game_hud_queue_open;
                if self.in_game_mode && self.game_overlay_open {
                    self.reposition_game_hud();
                }
            }
            Action::ClearUpcomingQueue => {
                let upcoming = self.saved.current.map_or(0, |c| c + 1);
                self.saved.queue.truncate(upcoming);
            }
            Action::SetAutoGameMode(on) => {
                self.saved.auto_game_mode = on;
            }
            Action::SetGameOverlayHotkey(hk) => {
                self.saved.game_overlay_hotkey = hk;
                if self.in_game_mode {
                    // Restart the polling thread with the new binding.
                    self.start_game_hotkey();
                }
            }
            Action::SetGameHudPosition(pos) => {
                self.saved.game_hud_position = pos;
                if self.in_game_mode && self.game_overlay_open {
                    self.reposition_game_hud();
                }
            }
            Action::SetGameHudBackground(bg) => {
                self.saved.game_hud_background = bg;
            }
            Action::SetGameHudCornerRadius(radius) => {
                self.saved.game_hud_corner_radius = radius.clamp(0.0, 32.0);
            }
            Action::SetGameHudShowVolume(val) => {
                self.saved.game_hud_show_volume = val;
            }
            Action::SetGameHudShowAudioPicker(val) => {
                self.saved.game_hud_show_audio_picker = val;
            }
            Action::SetGameHudShowHeart(val) => {
                self.saved.game_hud_show_heart = val;
            }
            Action::SetGameHudVariant(variant) => {
                self.saved.game_hud_variant = variant;
                if self.in_game_mode && self.game_overlay_open {
                    self.reposition_game_hud();
                }
            }
            Action::SetGameHudScale(scale) => {
                self.saved.game_hud_scale = scale.clamp(0.70, 1.60);
                if self.in_game_mode && self.game_overlay_open {
                    self.reposition_game_hud();
                }
            }
            Action::SetGameHudFontScale(scale) => {
                self.saved.game_hud_font_scale = scale.clamp(0.80, 1.50);
            }
            Action::SaveGameHudCustomPos(x, y) => {
                self.saved.game_hud_custom_pos = Some([x, y]);
            }
            Action::SetGameHudOpacity(opacity) => {
                self.saved.game_hud_opacity = opacity.clamp(0.50, 1.00);
            }
            Action::SetGameHudShowScrubber(val) => {
                self.saved.game_hud_show_scrubber = val;
            }
            Action::SetGameHudShowArt(val) => {
                self.saved.game_hud_show_art = val;
            }
            Action::SetAutoCache(val) => {
                self.saved.auto_cache_songs = val;
                crate::cache::set_auto_cache(val);
                self.notify(if val { "Auto-cache enabled" } else { "Auto-cache disabled" });
            }
            Action::SetCacheLimitMb(mb) => {
                self.saved.cache_limit_mb = mb.max(50);
                crate::cache::set_cache_limit_mb(self.saved.cache_limit_mb);
                crate::cache::trim_cache_if_needed(crate::cache::get_cache_limit_bytes());
                self.notify(format!("Cache limit set to {} MB", self.saved.cache_limit_mb));
            }
            Action::TrimCacheNow => {
                crate::cache::trim_cache_if_needed(crate::cache::get_cache_limit_bytes());
                self.notify("Enforced cache quota limit");
            }
            Action::AddGameWhitelist(exe) => {
                let trimmed = exe.trim().to_string();
                if !trimmed.is_empty() && !self.saved.game_whitelist.iter().any(|g| g.eq_ignore_ascii_case(&trimmed)) {
                    self.saved.game_whitelist.push(trimmed.clone());
                    self.notify(format!("Added \"{}\" to game whitelist", trimmed));
                }
            }
            Action::RemoveGameWhitelist(idx) => {
                if idx < self.saved.game_whitelist.len() {
                    let removed = self.saved.game_whitelist.remove(idx);
                    self.notify(format!("Removed \"{}\" from whitelist", removed));
                }
            }
            Action::AddGameBlacklist(exe) => {
                let trimmed = exe.trim().to_string();
                if !trimmed.is_empty() && !self.saved.game_blacklist.iter().any(|b| b.eq_ignore_ascii_case(&trimmed)) {
                    self.saved.game_blacklist.push(trimmed.clone());
                    self.notify(format!("Added \"{}\" to app blacklist", trimmed));
                }
            }
            Action::RemoveGameBlacklist(idx) => {
                if idx < self.saved.game_blacklist.len() {
                    let removed = self.saved.game_blacklist.remove(idx);
                    self.notify(format!("Removed \"{}\" from blacklist", removed));
                }
            }
            Action::ResetDiscordDefaults => {
                self.saved.discord_show_when_paused = false;
                self.saved.discord_hide_details = false;
                self.saved.discord_status_text = DiscordStatusField::Line2Artist;
                self.saved.discord_name = String::new();
                self.saved.discord_app_name = String::new();
                self.saved.discord_line1 = DiscordLineContent::Title;
                self.saved.discord_line2 = DiscordLineContent::Artist;
                self.saved.discord_line3 = DiscordLineContent::Album;
                self.saved.discord_album_art = true;
                self.saved.discord_provider_badge = true;
                self.saved.discord_progress_bar = true;
                self.saved.discord_line1_clickable = false;
                self.saved.discord_line2_clickable = false;
                self.saved.discord_art_clickable = false;
                self.saved.discord_button1 = DiscordButtonOption::ListenOnYtm;
                self.saved.discord_button2 = DiscordButtonOption::GetApp;
                self.notify("Discord settings reset to defaults");
            }
            Action::SetDiscordShowWhenPaused(val) => self.saved.discord_show_when_paused = val,
            Action::SetDiscordHideDetails(val) => self.saved.discord_hide_details = val,
            Action::SetDiscordStatusText(st) => self.saved.discord_status_text = st,
            Action::SetDiscordCustomStatus(name) => self.saved.discord_name = name,
            Action::SetDiscordAppName(name) => self.saved.discord_app_name = name,
            Action::SetDiscordAlbumArt(val) => self.saved.discord_album_art = val,
            Action::SetDiscordProviderBadge(val) => self.saved.discord_provider_badge = val,
            Action::SetDiscordProgressBar(val) => self.saved.discord_progress_bar = val,
            Action::SetDiscordLine1Clickable(val) => self.saved.discord_line1_clickable = val,
            Action::SetDiscordLine2Clickable(val) => self.saved.discord_line2_clickable = val,
            Action::SetDiscordArtClickable(val) => self.saved.discord_art_clickable = val,
            Action::SetDiscordButton1(b) => self.saved.discord_button1 = b,
            Action::SetDiscordButton2(b) => self.saved.discord_button2 = b,
            Action::SetCornerRoundness(r) => {
                self.saved.corner_roundness = r.clamp(0.0, 24.0);
            }
            Action::SetBackgroundTintShade(s) => {
                self.saved.background_tint_shade = s.clamp(0.0, 1.0);
            }
            Action::ResetThemeDefaults => {
                self.saved.theme_palette = self.saved.theme_preset.default_accent();
                self.saved.theme_base = ThemeBase::DarkObsidian;
                self.saved.corner_roundness = 12.0;
                self.saved.background_tint_shade = 0.0;
                self.saved.artwork_bg_variant = ArtworkBgVariant::BlurredBackdrop;
                self.saved.artwork_bg_opacity = 0.50;
                self.saved.artwork_bg_blur = 0.60;
                self.notify("Appearance reset to preset defaults");
            }
            Action::ToggleSettingsPreview => {
                if !self.settings_preview_open {
                    // Opening the live preview takes over the queue's rail
                    // slot; remember the queue state so leaving the preview
                    // can restore it.
                    self.queue_was_open = self.saved.queue_open;
                    self.settings_preview_open = true;
                    self.saved.queue_open = false;
                } else {
                    self.settings_preview_open = false;
                    if self.queue_was_open && !self.saved.queue_open {
                        self.saved.queue_open = true;
                    }
                    self.queue_was_open = false;
                }
            }
            Action::SetArtworkBgVariant(v) => self.saved.artwork_bg_variant = v,
            Action::SetArtworkBgOpacity(v) => self.saved.artwork_bg_opacity = v.clamp(0.05, 1.0),
            Action::SetArtworkBgBlur(v) => self.saved.artwork_bg_blur = v.clamp(0.1, 1.0),
        }
    }
}

#[cfg(windows)]
pub fn detect_fullscreen_game(whitelist: &[String], blacklist: &[String]) -> bool {
    use windows_sys::Win32::Foundation::CloseHandle;
    use windows_sys::Win32::Graphics::Gdi::{GetMonitorInfoW, MonitorFromWindow, MONITORINFO, MONITOR_DEFAULTTONEAREST};
    use windows_sys::Win32::System::Threading::{OpenProcess, QueryFullProcessImageNameW, PROCESS_QUERY_LIMITED_INFORMATION};
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        GetClassNameW, GetForegroundWindow, GetWindowLongPtrW, GetWindowRect, GetWindowTextW, GetWindowThreadProcessId,
        GWL_STYLE, WS_CAPTION, WS_POPUP,
    };
    unsafe {
        let hwnd = GetForegroundWindow();
        if hwnd.is_null() {
            return false;
        }
        let mut pid = 0;
        GetWindowThreadProcessId(hwnd, &mut pid);
        if pid == 0 || pid == std::process::id() {
            return false;
        }

        // 1. Query process executable name
        let mut proc_name = String::new();
        let h_proc = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if !h_proc.is_null() {
            let mut buf = [0u16; 512];
            let mut size = 512u32;
            if QueryFullProcessImageNameW(h_proc, 0, buf.as_mut_ptr(), &mut size) != 0 && size > 0 {
                let full = String::from_utf16_lossy(&buf[..size as usize]);
                if let Some(exe) = full.split('\\').last() {
                    proc_name = exe.to_lowercase();
                }
            }
            CloseHandle(h_proc);
        }

        // 2. Query window title
        let mut title_buf = [0u16; 512];
        let tlen = GetWindowTextW(hwnd, title_buf.as_mut_ptr(), 512);
        let win_title = if tlen > 0 {
            String::from_utf16_lossy(&title_buf[..tlen as usize]).to_lowercase()
        } else {
            String::new()
        };

        // Built-in system processes that must NEVER trigger gaming mode
        const BUILTIN_BLACKLIST: &[&str] = &[
            "explorer.exe", "chrome.exe", "msedge.exe", "firefox.exe", "brave.exe", "opera.exe",
            "code.exe", "devenv.exe", "idea64.exe", "discord.exe", "slack.exe", "teams.exe",
            "spotify.exe", "auri.exe", "taskmgr.exe", "shellexperiencehost.exe", "searchhost.exe",
            "startmenuexperiencehost.exe", "lockapp.exe", "cmd.exe", "powershell.exe", "pwsh.exe",
            "windowsterminal.exe", "notepad.exe", "calc.exe", "systemsettings.exe", "applicationframehost.exe",
        ];
        if BUILTIN_BLACKLIST.iter().any(|b| proc_name.eq_ignore_ascii_case(b)) {
            return false;
        }

        // 3. User blacklist check: if foreground app matches blacklist, never trigger gaming mode
        for b in blacklist {
            let b_lower = b.trim().to_lowercase();
            if !b_lower.is_empty() && (proc_name == b_lower || proc_name.contains(&b_lower) || win_title.contains(&b_lower)) {
                return false;
            }
        }

        // 4. Whitelist check: if foreground app matches whitelist, trigger gaming mode immediately
        for w in whitelist {
            let w_lower = w.trim().to_lowercase();
            if !w_lower.is_empty() && (proc_name == w_lower || proc_name.contains(&w_lower) || win_title.contains(&w_lower)) {
                return true;
            }
        }

        // 5. Fallback: Check if window covers its active monitor screen (hardware display bounds)
        let hmon = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST);
        if !hmon.is_null() {
            let mut info: MONITORINFO = std::mem::zeroed();
            info.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
            if GetMonitorInfoW(hmon, &mut info) != 0 {
                let mon = info.rcMonitor;
                let mut rect = std::mem::zeroed();
                if GetWindowRect(hwnd, &mut rect) != 0 {
                    // True fullscreen games cover the monitor hardware bounds completely
                    let covers_screen = rect.left <= mon.left && rect.top <= mon.top && rect.right >= mon.right && rect.bottom >= mon.bottom;
                    if covers_screen {
                        let style = GetWindowLongPtrW(hwnd, GWL_STYLE) as u32;
                        let is_captioned = (style & WS_CAPTION) == WS_CAPTION && (style & WS_POPUP) == 0;
                        if !is_captioned {
                            let mut class_name = [0u16; 256];
                            let len = GetClassNameW(hwnd, class_name.as_mut_ptr(), 256);
                            if len > 0 {
                                let s = String::from_utf16_lossy(&class_name[..len as usize]);
                                if s != "Progman" && s != "WorkerW" && s != "Shell_TrayWnd" && s != "Shell_SecondaryTrayWnd" && s != "Windows.UI.Core.CoreWindow" {
                                    return true;
                                }
                            }
                        }
                    }
                }
            }
        }
        false
    }
}

#[cfg(not(windows))]
pub fn detect_fullscreen_game(_whitelist: &[String], _blacklist: &[String]) -> bool {
    false
}

#[cfg(windows)]
pub fn is_overlay_hotkey_pressed(hotkey: GameOverlayHotkey) -> bool {
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
        GetAsyncKeyState, VK_CONTROL, VK_F1, VK_F12, VK_F9, VK_SHIFT, VK_TAB,
    };
    unsafe {
        let is_down = |vk: i32| (GetAsyncKeyState(vk) as u16 & 0x8000) != 0;
        match hotkey {
            GameOverlayHotkey::CtrlShiftG => is_down(VK_CONTROL as i32) && is_down(VK_SHIFT as i32) && is_down(0x47 /* 'G' */),
            GameOverlayHotkey::ShiftTab => is_down(VK_SHIFT as i32) && is_down(VK_TAB as i32),
            GameOverlayHotkey::F9 => is_down(VK_F9 as i32),
            GameOverlayHotkey::F12 => is_down(VK_F12 as i32),
            GameOverlayHotkey::CtrlF1 => is_down(VK_CONTROL as i32) && is_down(VK_F1 as i32),
        }
    }
}

/// Primary monitor size in physical pixels.
#[allow(dead_code)]
pub fn screen_size() -> (f32, f32) {
    #[cfg(windows)]
    {
        use windows_sys::Win32::UI::WindowsAndMessaging::{GetSystemMetrics, SM_CXSCREEN, SM_CYSCREEN};
        unsafe { (GetSystemMetrics(SM_CXSCREEN) as f32, GetSystemMetrics(SM_CYSCREEN) as f32) }
    }
    #[cfg(not(windows))]
    {
        (1920.0, 1080.0)
    }
}

#[cfg(not(windows))]
pub fn is_overlay_hotkey_pressed(_hotkey: GameOverlayHotkey) -> bool {
    false
}

impl eframe::App for App {
    fn clear_color(&self, visuals: &egui::Visuals) -> [f32; 4] {
        if self.in_game_mode || self.saved.mini_mode {
            [0.0, 0.0, 0.0, 0.0]
        } else {
            let fill = visuals.panel_fill;
            [
                fill.r() as f32 / 255.0,
                fill.g() as f32 / 255.0,
                fill.b() as f32 / 255.0,
                1.0,
            ]
        }
    }

    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Close interception: only intercept when "Run in background (system tray) on close" is enabled.
        // If close_to_tray is OFF, OS/window close must actually exit the app (unless force_quit is false? no, exit!).
        let force_quit = self.force_quit || crate::tray::is_force_quit();
        if !force_quit && ctx.input(|input| input.viewport().close_requested()) && self.saved.close_to_tray {
            if self.saved.close_to_game_mode && (self.playing() || self.player.loading() || self.in_game_mode) {
                ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
                if !self.in_game_mode {
                    self.apply(Action::ToggleGameMode);
                } else if self.game_overlay_open {
                    self.apply(Action::ToggleGameOverlay);
                }
            } else {
                self.hidden_in_tray = true;
                ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
                crate::tray::hide_main_window_to_tray();
            }
        }
        let (size, minimized) = ctx.input(|input| (input.content_rect().size(), input.viewport().minimized == Some(true)));
        let window_focused = ctx.input(|input| input.focused);
        #[cfg(windows)]
        if !self.icon_bound {
            let hwnd = crate::tray::main_hwnd();
            if !hwnd.is_null() {
                crate::tray::set_window_icon(hwnd);
                self.icon_bound = true;
            }
        }
        if window_focused && !self.prev_window_focused {
            self.check_clipboard_join();
            #[cfg(windows)]
            {
                let hwnd = crate::tray::main_hwnd();
                if !hwnd.is_null() {
                    crate::tray::set_window_icon(hwnd);
                    self.icon_bound = true;
                }
            }
        }
        self.prev_window_focused = window_focused;
        if minimized && (self.saved.auto_purge_ram || (self.saved.performance_mode && self.saved.perf_aggressive_ram)) {
            self.apply(Action::PurgeMemory);
        }
        if self.saved.performance_mode && self.saved.perf_aggressive_ram && self.last_purge.elapsed() >= Duration::from_secs(30) {
            self.apply(Action::PurgeMemory);
            self.last_purge = Instant::now();
        }
        #[cfg(windows)]
        if self.saved.auto_game_mode && self.last_game_check.elapsed() >= Duration::from_millis(2500) {
            self.last_game_check = Instant::now();
            let is_gaming = detect_fullscreen_game(&self.saved.game_whitelist, &self.saved.game_blacklist);
            if is_gaming && !self.in_game_mode {
                self.auto_game_detected = true;
                self.apply(Action::ToggleGameMode);
            } else if !is_gaming && self.in_game_mode && self.auto_game_detected {
                self.auto_game_detected = false;
                self.apply(Action::ExitGameMode);
            }
        }
        if self.sync_mode == crate::sync::SyncMode::Host {
            let state = self
                .saved
                .current
                .and_then(|c| self.saved.queue.get(c))
                .map(|cur| (cur.video_id.clone(), self.playing()));
            // Publish instantly on track/play-pause changes, else every 8s drift-check.
            let changed = state.is_some() && state != self.sync_last_state;
            let due = self.sync_last_publish.map_or(true, |last| last.elapsed() > Duration::from_millis(8000));
            if let (Some((video_id, playing)), true) = (state.clone(), changed || due) {
                self.sync_last_publish = Some(Instant::now());
                self.sync_last_state = state;
                if let Some(cur_index) = self.saved.current {
                    if let Some(cur) = self.saved.queue.get(cur_index) {
                        // Share a window of the queue around the current track
                        // (16 tracks safely fits within 1472-byte UDP MTU without IP fragmentation).
                        let len = self.saved.queue.len();
                        let start = cur_index.saturating_sub(6).min(len.saturating_sub(16));
                        let queue: Vec<crate::sync::SyncTrack> = self.saved.queue[start..(start + 16).min(len)]
                            .iter()
                            .map(|it| crate::sync::SyncTrack {
                                id: it.video_id.clone(),
                                title: it.title.clone(),
                                artist: it.subtitle.clone(),
                            })
                            .collect();
                        let pkt = crate::sync::SyncPacket {
                            video_id,
                            title: cur.title.clone(),
                            subtitle: cur.subtitle.clone(),
                            position_ms: self.player.position_ms(),
                            playing,
                            queue,
                            index: cur_index - start,
                            ..Default::default()
                        };
                        if let Some(s) = &self.sync {
                            s.publish(pkt);
                        }
                    }
                }
            }
        }
        let is_maximized = ctx.input(|i| i.viewport().maximized == Some(true));
        if !minimized && !self.in_game_mode && !self.saved.mini_mode && !is_maximized && size.x > 50.0 && size.y > 50.0 && (size.x < WINDOW_MIN[0] - 1.0 || size.y < WINDOW_MIN[1] - 1.0) {
            ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(WINDOW_SIZE.into()));
        }
        self.art.begin_frame(ctx);
        self.drain(ctx);
        let mut actions = if self.record(ctx) { Vec::new() } else { self.shortcuts(ctx) };

        if self.in_game_mode {
            if self.game_overlay_open {
                #[cfg(windows)]
                {
                    let auri_hwnd = crate::tray::main_hwnd();
                    if !auri_hwnd.is_null() {
                        let mut rect: windows_sys::Win32::Foundation::RECT = unsafe { std::mem::zeroed() };
                        if unsafe { windows_sys::Win32::UI::WindowsAndMessaging::GetWindowRect(auri_hwnd, &mut rect) } != 0 {
                            if rect.left > -10000 && rect.top > -10000 && rect.left < 30000 && rect.top < 30000 {
                                self.saved.game_hud_custom_pos = Some([rect.left as f32, rect.top as f32]);
                            }
                        }
                    }
                }
                if window_focused {
                    self.game_hud_has_focused = true;
                }
                if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
                    actions.push(Action::ToggleGameOverlay);
                }
                // Auto-close overlay when clicking outside / losing focus:
                // Only trigger if HUD had gained focus and then lost it, preventing false closes from Windows game foreground locks.
                let outside_clicked = if self.game_hud_opened_at.elapsed() >= Duration::from_millis(300) {
                    self.game_hud_has_focused && !window_focused
                } else {
                    false
                };
                if outside_clicked {
                    actions.push(Action::ToggleGameOverlay);
                }
                actions.extend(ui::draw_game_hud(self, ctx));
                // Light idle tick for the clock and scrubber; input events
                // repaint on their own. When the overlay is closed there is no
                // fast repaint loop at all: the hotkey thread and player events
                // wake the UI, so idle CPU/GPU stay near zero. The slow 1s tick
                // only services auto game detection and the idle RAM trim.
                ctx.request_repaint_after(Duration::from_millis(200));
            } else {
                ctx.request_repaint_after(Duration::from_millis(1000));
                if self.last_purge.elapsed() >= Duration::from_secs(15) {
                    self.apply(Action::PurgeMemory);
                    self.last_purge = Instant::now();
                }
            }
        } else if self.hidden_in_tray {
            // Hidden in tray: do not render heavy UI components to keep CPU/GPU at 0%.
        } else if self.saved.mini_mode {
            let is_maximized = ctx.input(|input| input.viewport().maximized == Some(true));
            if is_maximized {
                ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(false));
                ctx.send_viewport_cmd(egui::ViewportCommand::Decorations(false));
                ctx.send_viewport_cmd(egui::ViewportCommand::Resizable(false));
                let (w, h) = self.saved.mini_variant.size(self.mini_queue_open);
                ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(egui::vec2(w, h)));
                // Back to the HUD anchor instead of staying stretched over
                // the work area.
                let ppp = ctx.input(|input| input.viewport().native_pixels_per_point.unwrap_or(1.0)) as f32;
                ctx.send_viewport_cmd(egui::ViewportCommand::OuterPosition(self.title_bar.mini_anchor(egui::vec2(w, h), ppp)));
            }
            actions.extend(ui::draw_mini(self, ctx));
        } else {
            actions.extend(ui::draw(self, ctx));
        }
        if self.song_toast.is_some() && !self.in_game_mode {
            actions.extend(ui::draw_song_toast(self, ctx));
            ctx.request_repaint_after(Duration::from_millis(16));
        }
        for action in actions {
            self.apply(action);
        }
        let hud_closed = self.in_game_mode && !self.game_overlay_open;
        if !self.hidden_in_tray && !hud_closed {
            self.look_up_covers();
            self.look_up_lyrics();
        }
        let minimized = self.ctx.input(|input| input.viewport().minimized == Some(true)) || self.hidden_in_tray;
        if self.playing() || self.player.loading() {
            let tick = if self.hidden_in_tray || hud_closed {
                Duration::from_millis(1000)
            } else if minimized || self.in_game_mode {
                Duration::from_millis(500)
            } else if self.saved.performance_mode {
                Duration::from_millis(1000 / self.saved.perf_tick_fps.max(1) as u64)
            } else {
                PROGRESS_TICK
            };
            ctx.request_repaint_after(tick);
        }

        // Seamless crossfade transition (bypassed / disabled in Performance & Gaming Mode)
        if self.saved.crossfade_enabled && !self.saved.performance_mode && self.playing() && self.saved.repeat != Repeat::One {
            let pos_ms = self.player.position_ms();
            let dur_ms = self.player.duration_ms();
            let fade_ms = (self.saved.crossfade_secs as u64) * 1000;
            if dur_ms > fade_ms + 2000 && pos_ms >= dur_ms.saturating_sub(fade_ms) {
                let remaining = dur_ms.saturating_sub(pos_ms);
                if remaining <= 250 {
                    self.next(true);
                }
            }
        }

        let item = self.saved.current.and_then(|current| self.saved.queue.get(current)).cloned();
        let playing = item.is_some() && !self.player.paused();
        if playing && self.saved.history_enabled {
            let now = std::time::Instant::now();
            if let Some(prev) = self.last_listen_tick {
                let delta = now.duration_since(prev).as_millis() as u64;
                if delta > 0 && delta < 2000 {
                    if let Some(pending) = self.pending_play.as_mut() {
                        pending.accumulated_ms = pending.accumulated_ms.saturating_add(delta);
                    }
                    self.qualify_pending_play_if_ready(false);
                    if let Some(ref it) = item {
                        crate::wrap::record_listen_tick(
                            &mut self.saved,
                            it,
                            delta,
                            crate::wrap::unix_secs_now(),
                            crate::wrap::local_utc_offset_secs(),
                        );
                    }
                }
            }
            self.last_listen_tick = Some(now);
        } else {
            self.last_listen_tick = None;
        }
        let item = item.as_ref();
        crate::tray::set_playing(playing);
        let (position_ms, duration_ms) = (self.player.position_ms(), self.player.duration_ms());
        if let Some(media) = &mut self.media {
            media.show(item, playing, position_ms, duration_ms);
        }
        let sync_party_size = if self.sync_mode == crate::sync::SyncMode::Host { self.sync_listener_count() + 1 } else { 1 };
        if let Some(discord) = self.discord.as_mut() {
            let track = item.filter(|_| playing || self.saved.discord_show_when_paused).map(|item| (item, self.saved.covers.of(item)));
            let (headline, name) = (self.saved.discord_headline, &self.saved.discord_name);
            let fmt = crate::discord::DiscordFormat {
                show_when_paused: self.saved.discord_show_when_paused,
                hide_details: self.saved.discord_hide_details,
                status_text: self.saved.discord_status_text,
                app_name: self.saved.discord_app_name.clone(),
                line1: self.saved.discord_line1,
                line2: self.saved.discord_line2,
                line3: self.saved.discord_line3,
                album_art: self.saved.discord_album_art,
                provider_badge: self.saved.discord_provider_badge,
                progress_bar: self.saved.discord_progress_bar,
                line1_clickable: self.saved.discord_line1_clickable,
                line2_clickable: self.saved.discord_line2_clickable,
                art_clickable: self.saved.discord_art_clickable,
                button1: self.saved.discord_button1,
                button2: self.saved.discord_button2,
            };
            let party = if self.sync_mode == crate::sync::SyncMode::Disconnected {
                None
            } else {
                Some((self.sync_room.as_str(), sync_party_size))
            };
            discord.show(track, headline, name, position_ms, duration_ms, fmt, playing, party);
        }
        // Song-change custom AURI glass toast notification (fires whenever the song changes).
        if self.saved.song_notifications {
            let id = item.map(|it| it.video_id.clone());
            if id.is_some() && id != self.last_notified_track {
                if let Some(it) = item {
                    let it_clone = it.clone();
                    self.trigger_song_toast(&it_clone);
                }
            }
        } else if self.last_notified_track.is_some() {
            self.last_notified_track = None;
            self.song_toast = None;
        }
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        crate::tray::shutdown();
        if let Some(program) = &self.restart {
            update::restart(program, &crate::profile_arguments());
        }
    }

    fn save(&mut self, storage: &mut dyn eframe::Storage) {
        let minimized = self.ctx.input(|input| input.viewport().minimized == Some(true));
        match (&self.geometry, minimized) {
            (Some(geometry), true) => storage.set_string(WINDOW_KEY, geometry.clone()),
            (_, true) => {}
            (_, false) => self.geometry = storage.get_string(WINDOW_KEY),
        }
        self.saved.visitor = self.yt.visitor();
        self.saved.position_ms = if self.playing() {
            self.player.position_ms()
        } else {
            self.resume_at.unwrap_or_else(|| self.player.position_ms())
        };
        match self.route() {
            Route::CustomPlaylist(id) => self.saved.last_playlist_id = Some(id.clone()),
            Route::Liked => self.saved.last_playlist_id = Some("liked".to_string()),
            Route::Home => self.saved.last_playlist_id = None,
            _ => {}
        }
        eframe::set_value(storage, eframe::APP_KEY, &self.saved);
    }
}

/// Registers/unregisters AURI in the current user's Windows startup entries.
#[cfg(windows)]
fn apply_startup_registration(enabled: bool) {
    use std::os::windows::process::CommandExt;
    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
    const RUN_KEY: &str = r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run";
    let Some(exe) = std::env::current_exe().ok().map(|path| path.to_string_lossy().into_owned()) else {
        return;
    };
    let mut command = std::process::Command::new("reg");
    if enabled {
        command.args(["add", RUN_KEY, "/v", "AURI", "/t", "REG_SZ", "/d", &format!("\"{exe}\""), "/f"]);
    } else {
        command.args(["delete", RUN_KEY, "/v", "AURI", "/f"]);
    }
    let _ = command.creation_flags(CREATE_NO_WINDOW).status();
}

#[cfg(not(windows))]
fn apply_startup_registration(_enabled: bool) {}

/// Whether the startup entry currently exists in the registry.
#[cfg(windows)]
fn startup_registered() -> bool {
    use std::os::windows::process::CommandExt;
    std::process::Command::new("reg")
        .args(["query", r"HKCU\Software\Microsoft\Windows\CurrentVersion\Run", "/v", "AURI"])
        .creation_flags(0x0800_0000)
        .output()
        .map(|out| out.status.success())
        .unwrap_or(false)
}

#[cfg(not(windows))]
fn startup_registered() -> bool {
    false
}

fn link_discord(sender: &Sender<Event>, ctx: &egui::Context) -> Discord {
    let (report_sender, report_ctx) = (sender.clone(), ctx.clone());
    let (join_sender, join_ctx) = (sender.clone(), ctx.clone());
    Discord::start(
        move |linked| {
            let _ = report_sender.send(Event::Discord(linked));
            report_ctx.request_repaint();
        },
        move |secret| {
            // A friend clicked Join on this user's Discord profile: prompt
            // confirmation to join their Listen Together room.
            let _ = join_sender.send(Event::Pressed(Action::PromptSyncJoin(secret)));
            join_ctx.request_repaint();
        },
    )
}

fn newer_version(release_url: &str, current: &str) -> Option<String> {
    let numbers = |version: &str| version.split('.').map(|part| part.parse().ok()).collect::<Option<Vec<u32>>>();
    let latest = release_url.rsplit_once("/tag/v")?.1;
    (numbers(latest)? > numbers(current)?).then(|| latest.to_owned())
}

fn fetch_latest_release(agent: &ureq::Agent) -> Option<Event> {
    const GITHUB_API_LATEST: &str = "https://api.github.com/repos/SuryakiranMK/AURI/releases/latest";
    let req = agent.get(GITHUB_API_LATEST).set("User-Agent", "AURI-Desktop");
    if let Ok(resp) = req.call() {
        if let Ok(json) = resp.into_json::<serde_json::Value>() {
            if let Some(tag) = json["tag_name"].as_str() {
                let tag_path = format!("/tag/{tag}");
                if let Some(version) = newer_version(&tag_path, VERSION) {
                    let mut notes = Vec::new();
                    if let Some(body) = json["body"].as_str() {
                        for line in body.lines() {
                            let line = line.trim();
                            if line.starts_with("• ") || line.starts_with("- ") || line.starts_with("* ") {
                                let item = line.trim_start_matches(|c| c == '•' || c == '-' || c == '*' || c == ' ').trim();
                                if !item.is_empty() && !item.starts_with('#') {
                                    notes.push(item.to_string());
                                }
                            } else if let Some((num, rest)) = line.split_once(". **") {
                                if num.chars().all(|c| c.is_ascii_digit()) {
                                    if let Some((heading, _)) = rest.split_once("**") {
                                        notes.push(heading.to_string());
                                    }
                                }
                            }
                        }
                    }
                    return Some(Event::Release { version, notes });
                }
            }
        }
    }

    let latest = agent.head(LATEST_RELEASE).call().ok()?;
    let version = newer_version(latest.get_url(), VERSION)?;
    Some(Event::Release { version, notes: Vec::new() })
}

fn fetch_release_history(agent: &ureq::Agent) -> Vec<ReleaseHistoryItem> {
    const GITHUB_API_RELEASES: &str = "https://api.github.com/repos/SuryakiranMK/AURI/releases?per_page=12";
    let Ok(resp) = agent.get(GITHUB_API_RELEASES).set("User-Agent", "AURI-Desktop").call() else {
        return Vec::new();
    };
    let Ok(json) = resp.into_json::<serde_json::Value>() else {
        return Vec::new();
    };
    let Some(arr) = json.as_array() else {
        return Vec::new();
    };

    let mut out = Vec::new();
    for rel in arr {
        let Some(tag) = rel["tag_name"].as_str().map(str::trim).filter(|s| !s.is_empty()) else {
            continue;
        };
        let url = rel["html_url"]
            .as_str()
            .filter(|s| !s.is_empty())
            .map(ToOwned::to_owned)
            .unwrap_or_else(|| format!("{}/releases/tag/{}", env!("CARGO_PKG_REPOSITORY"), tag));

        let raw_name = rel["name"].as_str().unwrap_or("").trim();
        let cleaned_name = raw_name
            .strip_prefix("AURI ")
            .unwrap_or(raw_name)
            .strip_prefix("release: ")
            .unwrap_or(raw_name)
            .trim();
        let stripped_tag = cleaned_name
            .strip_prefix(tag)
            .unwrap_or(cleaned_name)
            .trim_start_matches(|c: char| c == ' ' || c == '—' || c == '-' || c == ':')
            .trim();

        let summary = if !stripped_tag.is_empty() && stripped_tag != raw_name.trim_start_matches("AURI ") {
            stripped_tag.to_string()
        } else {
            rel["body"]
                .as_str()
                .and_then(|b| {
                    b.lines()
                        .map(str::trim)
                        .find(|l| !l.is_empty() && !l.starts_with('#') && !l.starts_with("SHA-256"))
                        .map(|l| l.trim_start_matches(|c| c == '-' || c == '*' || c == '•' || c == ' ').replace("**", ""))
                })
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| format!("AURI {tag} release"))
        };

        out.push(ReleaseHistoryItem {
            tag: tag.to_string(),
            summary,
            url,
        });
    }
    out
}

fn reorder(queue: &mut Vec<Item>, upcoming: usize, from: usize, gap: usize) -> bool {
    let to = if gap > from { gap - 1 } else { gap };
    if from == to || from.min(to) < upcoming || from.max(to) >= queue.len() {
        return false;
    }
    let item = queue.remove(from);
    queue.insert(to, item);
    true
}

fn toggle(list: &mut Vec<Item>, item: Item) {
    match list.iter().position(|existing| existing.key() == item.key()) {
        Some(at) => drop(list.remove(at)),
        None => list.insert(0, item),
    }
}

fn shuffle(items: &mut [Item]) {
    let mut state = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(1, |elapsed| elapsed.as_nanos() as u64)
        | 1;
    for index in (1..items.len()).rev() {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        items.swap(index, (state % (index as u64 + 1)) as usize);
    }
}

/// Extracts and validates a Listen Together join code from raw text, deep links,
/// or web invite URLs.
pub fn extract_join_code(text: &str) -> Option<String> {
    let clean = text.trim().trim_matches('"').trim_matches('\'').trim();
    if clean.is_empty() {
        return None;
    }

    let candidate = if let Some(idx) = clean.find("://") {
        let scheme = &clean[..idx];
        let rest = &clean[idx + 3..];
        if scheme == "auri" || scheme.starts_with("discord-") {
            if let Some(s) = rest.strip_prefix("join?secret=") {
                s.split('&').next().unwrap_or(s)
            } else if let Some(s) = rest.strip_prefix("join?room=") {
                s.split('&').next().unwrap_or(s)
            } else if let Some(s) = rest.strip_prefix("?secret=") {
                s.split('&').next().unwrap_or(s)
            } else if let Some(s) = rest.strip_prefix("join/") {
                s.trim_matches('/')
            } else {
                rest.trim_matches('/')
            }
        } else if let Some(pos) = clean.find("join?room=") {
            let rest = &clean[pos + 10..];
            rest.split('&').next().unwrap_or(rest)
        } else if let Some(pos) = clean.find("join?secret=") {
            let rest = &clean[pos + 12..];
            rest.split('&').next().unwrap_or(rest)
        } else {
            return None;
        }
    } else {
        clean
    };

    let candidate = candidate.trim().trim_matches('/');
    let candidate = candidate.split(['?', '&']).next().unwrap_or(candidate).trim();
    if candidate.is_empty() {
        return None;
    }

    let code = candidate.to_uppercase();
    if crate::sync::is_valid_room_code(&code) {
        Some(code)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn offers_only_releases_newer_than_this_build() {
        let release = |tag: &str| format!("https://github.com/SuryakiranMK/AURI/releases/tag/{tag}");
        assert_eq!(newer_version(&release("v0.2.0"), "0.1.9").as_deref(), Some("0.2.0"));
        assert_eq!(newer_version(&release("v0.10.0"), "0.9.1").as_deref(), Some("0.10.0"));
        assert_eq!(newer_version(&release("v0.1.0"), "0.1.0"), None);
        assert_eq!(newer_version(&release("v0.1.0"), "0.2.0"), None);
        assert_eq!(newer_version(&release("nightly"), "0.1.0"), None);
        assert_eq!(newer_version("https://github.com/SuryakiranMK/AURI/releases", "0.1.0"), None);
    }

    #[test]
    fn reorders_only_the_upcoming_part_of_the_queue() {
        let order = |queue: &[Item]| queue.iter().map(|item| item.video_id.as_str()).collect::<String>();
        let mut queue: Vec<Item> = "abcde"
            .chars()
            .map(|id| Item {
                video_id: id.to_string(),
                ..Item::default()
            })
            .collect();
        assert!(reorder(&mut queue, 1, 1, 4));
        assert_eq!(order(&queue), "acdbe");
        assert!(reorder(&mut queue, 1, 4, 1));
        assert_eq!(order(&queue), "aecdb");
        assert!(reorder(&mut queue, 1, 1, 5));
        assert_eq!(order(&queue), "acdbe");
        for (from, gap) in [(2, 2), (2, 3), (0, 3), (3, 0), (9, 2), (2, 9)] {
            assert!(!reorder(&mut queue, 1, from, gap));
        }
        assert_eq!(order(&queue), "acdbe");
    }

    #[test]
    fn test_custom_playlist_lifecycle() {
        let mut pl = CustomPlaylist {
            id: "pl_123".into(),
            name: "Gaming Mix".into(),
            songs: Vec::new(),
        };
        let song = Item {
            video_id: "vid_1".into(),
            title: "Test Track".into(),
            subtitle: "Artist".into(),
            ..Item::default()
        };
        pl.songs.push(song.clone());
        assert_eq!(pl.songs.len(), 1);
        assert_eq!(pl.songs[0].title, "Test Track");

        // Serialize and deserialize test
        let json = serde_json::to_string(&pl).unwrap();
        let deserialized: CustomPlaylist = serde_json::from_str(&json).unwrap();
        assert_eq!(deserialized, pl);

        // Remove song
        let pos = pl.songs.iter().position(|s| s.video_id == "vid_1");
        assert_eq!(pos, Some(0));
        pl.songs.remove(pos.unwrap());
        assert!(pl.songs.is_empty());
    }

    #[test]
    fn test_theme_base_and_mini_background_colors() {
        assert_eq!(ThemeBase::PureOled.color(), eframe::egui::Color32::from_rgb(0, 0, 0));
        assert_eq!(MiniBackground::PureOled.color(eframe::egui::Color32::RED), eframe::egui::Color32::from_rgb(0, 0, 0));
        let accent = eframe::egui::Color32::from_rgb(139, 92, 246);
        let match_col = MiniBackground::MatchAccent.color(accent);
        assert!(match_col.r() >= 8 && match_col.b() >= 12);
    }

    #[test]
    fn test_storage_dir_default() {
        let dir = default_storage_dir();
        assert!(!dir.is_empty());
        assert!(dir.contains("Music") || dir.contains("AURI"));
    }

    #[test]
    fn test_bar_layout_and_mini_sizes() {
        assert_eq!(BarLayout::ALL.len(), 3);
        assert_eq!(BarLayout::Docked.name(), "Docked Full-Width");
        assert_eq!(BarLayout::FloatingPill.name(), "Floating Deck");
        assert_eq!(BarLayout::MiniCapsule.name(), "Trim Mini Capsule");

        let saved = Saved::default();
        assert!(saved.sidebar_open);
        assert!(saved.queue_open);

        let (cw, ch) = MiniVariant::ClassicHud.size(false);
        assert_eq!((cw, ch), (384.0, 108.0));
        let (pw, ph) = MiniVariant::CapsulePill.size(false);
        assert_eq!((pw, ph), (330.0, 68.0));
        let (sw, sh) = MiniVariant::StudioCard.size(false);
        assert_eq!((sw, sh), (280.0, 390.0));
        let (sw_q, sh_q) = MiniVariant::StudioCard.size(true);
        assert_eq!((sw_q, sh_q), (280.0, 530.0));
    }

    #[test]
    fn test_stats_and_lyrics_customization() {
        let mut saved = Saved::default();
        assert!(saved.lyrics_synced_mode);
        assert_eq!(saved.lyrics_font_size, 24.0);
        assert!(saved.lyrics_align_center);
        assert_eq!(saved.lyrics_dim_unsung, 0.35);
        assert!(!saved.lyrics_romanized);
        assert!(!saved.lyrics_focus_mode);
        assert!(saved.lyrics_offsets.is_empty());

        saved.stats_total_plays += 5;
        saved.stats_total_listen_ms += 120000;
        assert_eq!(saved.stats_total_plays, 5);
        assert_eq!(saved.stats_total_listen_ms, 120000);

        saved.stats_top_tracks.push(TrackStat {
            video_id: "test123".into(),
            title: "Test Song".into(),
            artist: "Test Artist".into(),
            thumb: String::new(),
            duration: "3:30".into(),
            plays: 5,
            listen_ms: 60000,
            last_played: 1000,
        });
        assert_eq!(saved.stats_top_tracks.len(), 1);
        assert_eq!(saved.stats_top_tracks[0].plays, 5);

        let now_ts = (crate::wrap::days_from_civil(2026, 12, 2) as u64) * 86400 + 3600;
        saved.stats_daily.push(DailyActivity {
            day_key: (now_ts / 86400) as u32,
            listen_ms: 180_000,
            plays: 3,
            hourly_ms: [0u32; 24],
        });
        crate::wrap::seed_initial_wraps_from_legacy(&mut saved, now_ts, 0);
        assert!(!saved.monthly_wraps.is_empty());

        let legacy_json = r#"{"stats_total_plays": 2}"#;
        let restored: Saved = serde_json::from_str(legacy_json).expect("legacy json without monthly_wraps");
        assert!(restored.monthly_wraps.is_empty());
        assert_eq!(restored.stats_total_plays, 2);
    }

    #[test]
    fn test_stream_quality_crossfade_and_blocked_artists() {
        let mut saved = Saved::default();
        assert_eq!(saved.stream_quality, StreamQuality::High);
        assert!(!saved.crossfade_enabled);
        assert_eq!(saved.crossfade_secs, 3);
        assert!(saved.blocked_artists.is_empty());

        // Test stream quality names
        assert_eq!(StreamQuality::High.name(), "High Quality (160 kbps Opus)");
        assert_eq!(StreamQuality::Low.name(), "Data Saver (70 kbps Opus)");

        // Test blocked artists filter
        saved.blocked_artists.push("Disliked Band".into());
        let track1 = Item {
            video_id: "t1".into(),
            title: "Great Song".into(),
            subtitle: "Favorite Artist".into(),
            ..Item::default()
        };
        let track2 = Item {
            video_id: "t2".into(),
            title: "Bad Song".into(),
            subtitle: "Disliked Band ft. Someone".into(),
            ..Item::default()
        };

        let is_t1_blocked = saved.blocked_artists.iter().any(|b| track1.subtitle.to_lowercase().contains(&b.to_lowercase()));
        let is_t2_blocked = saved.blocked_artists.iter().any(|b| track2.subtitle.to_lowercase().contains(&b.to_lowercase()));
        assert!(!is_t1_blocked);
        assert!(is_t2_blocked);

        // Test unblock
        saved.blocked_artists.retain(|b| !b.eq_ignore_ascii_case("disliked band"));
        assert!(saved.blocked_artists.is_empty());
    }

    #[test]
    fn test_artwork_bg_variant_and_defaults() {
        assert_eq!(ArtworkBgVariant::ALL.len(), 6);
        assert_eq!(ArtworkBgVariant::CanvasTint.name(), "Canvas Tint");
        assert_eq!(ArtworkBgVariant::BlurredBackdrop.name(), "Frosted Blur");
        assert_eq!(ArtworkBgVariant::FrostedDark.name(), "Frosted Dark");
        assert_eq!(ArtworkBgVariant::FrostedBright.name(), "Frosted Bright");
        assert_eq!(ArtworkBgVariant::AmbientRadialGlow.name(), "Radial Glow");
        assert_eq!(ArtworkBgVariant::MinimalEdgeGlow.name(), "Edge Glow");

        let saved = Saved::default();
        assert_eq!(saved.artwork_bg_variant, ArtworkBgVariant::BlurredBackdrop);
        assert!((saved.artwork_bg_opacity - 0.50).abs() < 0.01);
        assert!((saved.artwork_bg_blur - 0.60).abs() < 0.01);
    }

    #[test]
    fn test_extract_join_code() {
        assert_eq!(extract_join_code("K7QX-9M2T-B4"), Some("K7QX-9M2T-B4".to_string()));
        assert_eq!(extract_join_code("k7qx-9m2t-b4"), Some("K7QX-9M2T-B4".to_string()));
        assert_eq!(extract_join_code("auri://join/K7QX-9M2T-B4"), Some("K7QX-9M2T-B4".to_string()));
        assert_eq!(extract_join_code("auri://join/K7QX-9M2T-B4/"), Some("K7QX-9M2T-B4".to_string()));
        assert_eq!(extract_join_code("auri://join?room=K7QX-9M2T-B4"), Some("K7QX-9M2T-B4".to_string()));
        assert_eq!(extract_join_code("auri://K7QX-9M2T-B4"), Some("K7QX-9M2T-B4".to_string()));
        assert_eq!(extract_join_code("discord-1558230893519306802://join?secret=K7QX-9M2T-B4"), Some("K7QX-9M2T-B4".to_string()));
        assert_eq!(extract_join_code("discord-1558230893519306802://K7QX-9M2T-B4"), Some("K7QX-9M2T-B4".to_string()));
        assert_eq!(extract_join_code("https://suryakiranmk.github.io/AURI/join?room=K7QX-9M2T-B4"), Some("K7QX-9M2T-B4".to_string()));
        assert_eq!(extract_join_code("chill-room-123"), Some("CHILL-ROOM-123".to_string()));
        assert_eq!(extract_join_code(""), None);
        assert_eq!(extract_join_code("invalid string with spaces"), None);
    }

    #[test]
    fn test_close_to_game_mode_and_gaming_settings() {
        let saved = Saved::default();
        assert!(saved.close_to_game_mode);
        assert!(saved.close_to_tray);
        assert_eq!(saved.game_hud_position, GameHudPosition::TopRight);
        assert_eq!(saved.game_hud_custom_pos, None);
        assert_eq!(saved.game_hud_variant, GameHudVariant::ClassicCard);
        assert_eq!(saved.game_hud_scale, 1.0);
        assert_eq!(saved.game_hud_font_scale, 1.0);
        assert_eq!(saved.game_hud_opacity, 0.95);
        assert_eq!(saved.game_hud_background, MiniBackground::Obsidian);
        assert_eq!(saved.game_hud_corner_radius, 14.0);
        assert!(saved.game_hud_show_volume);
        assert!(saved.game_hud_show_audio_picker);
        assert!(saved.game_hud_show_heart);
        assert!(saved.auto_cache_songs);
        assert_eq!(saved.cache_limit_mb, 200);

        // Deserializing empty JSON should default close_to_game_mode and HUD fields
        let empty_json = "{}";
        let deserialized: Saved = serde_json::from_str(empty_json).unwrap();
        assert!(deserialized.close_to_game_mode);
        assert!(deserialized.close_to_tray);
        assert_eq!(deserialized.game_hud_position, GameHudPosition::TopRight);
        assert_eq!(deserialized.game_hud_custom_pos, None);
        assert_eq!(deserialized.game_hud_variant, GameHudVariant::ClassicCard);
        assert_eq!(deserialized.game_hud_scale, 1.0);
        assert_eq!(deserialized.game_hud_font_scale, 1.0);
        assert_eq!(deserialized.game_hud_opacity, 0.95);
        assert_eq!(deserialized.game_hud_background, MiniBackground::Obsidian);
        assert_eq!(deserialized.game_hud_corner_radius, 14.0);
        assert!(deserialized.game_hud_show_volume);
        assert!(deserialized.game_hud_show_audio_picker);
        assert!(deserialized.game_hud_show_heart);
        assert!(deserialized.auto_cache_songs);
        assert_eq!(deserialized.cache_limit_mb, 200);

        // Deserializing explicit custom values
        let custom_json = r#"{"close_to_game_mode": false, "game_hud_position": "Custom", "game_hud_custom_pos": [120.0, 240.0], "game_hud_variant": "CompactPill", "game_hud_scale": 1.15, "game_hud_font_scale": 1.25, "game_hud_opacity": 0.85, "game_hud_background": "SlateCarbon", "game_hud_corner_radius": 18.5, "game_hud_show_volume": false, "auto_cache_songs": false, "cache_limit_mb": 500}"#;
        let deserialized_custom: Saved = serde_json::from_str(custom_json).unwrap();
        assert!(!deserialized_custom.close_to_game_mode);
        assert_eq!(deserialized_custom.game_hud_position, GameHudPosition::Custom);
        assert_eq!(deserialized_custom.game_hud_custom_pos, Some([120.0, 240.0]));
        assert_eq!(deserialized_custom.game_hud_variant, GameHudVariant::CompactPill);
        assert_eq!(deserialized_custom.game_hud_scale, 1.15);
        assert_eq!(deserialized_custom.game_hud_font_scale, 1.25);
        assert_eq!(deserialized_custom.game_hud_opacity, 0.85);
        assert_eq!(deserialized_custom.game_hud_background, MiniBackground::SlateCarbon);
        assert_eq!(deserialized_custom.game_hud_corner_radius, 18.5);
        assert!(!deserialized_custom.game_hud_show_volume);
        assert!(deserialized_custom.game_hud_show_audio_picker);
        assert!(deserialized_custom.game_hud_show_heart);
        assert!(!deserialized_custom.auto_cache_songs);
        assert_eq!(deserialized_custom.cache_limit_mb, 500);

        // Test position labels
        assert_eq!(GameHudPosition::ALL.len(), 8);
        assert_eq!(GameHudPosition::TopRight.label(), "Top-Right");
        assert_eq!(GameHudPosition::TopCenter.label(), "Top-Center");
        assert_eq!(GameHudPosition::TopLeft.label(), "Top-Left");
        assert_eq!(GameHudPosition::BottomRight.label(), "Bottom-Right");
        assert_eq!(GameHudPosition::BottomCenter.label(), "Bottom-Center");
        assert_eq!(GameHudPosition::BottomLeft.label(), "Bottom-Left");
        assert_eq!(GameHudPosition::Center.label(), "Center");
        assert_eq!(GameHudPosition::Custom.label(), "Custom");

        // Test variant labels & sizes
        assert_eq!(GameHudVariant::ClassicCard.label(), "Classic Card");
        assert_eq!(GameHudVariant::CompactPill.label(), "Compact Pill");
        assert_eq!(GameHudVariant::CyberpunkBevel.label(), "Cyberpunk Bevel");
        assert_eq!(GameHudVariant::StreamerBanner.label(), "Streamer Banner");
        assert_eq!(GameHudVariant::MiniTicker.label(), "Mini Ticker");
        assert_eq!(GameHudVariant::GlassmorphismHud.label(), "Glass HUD");
        assert_eq!(GameHudVariant::ClassicCard.base_size(false), (380.0, 144.0));
        assert_eq!(GameHudVariant::ClassicCard.base_size(true), (380.0, 350.0));
        assert_eq!(GameHudVariant::CompactPill.base_size(false), (320.0, 58.0));
        assert_eq!(GameHudVariant::CompactPill.base_size(true), (320.0, 240.0));
        assert_eq!(GameHudVariant::MiniTicker.base_size(false), (280.0, 44.0));
        assert_eq!(GameHudVariant::GlassmorphismHud.base_size(false), (360.0, 136.0));
    }

    #[test]
    fn test_listen_history_recording_and_removal() {
        let mut saved = Saved::default();
        let make_song = |id: &str, title: &str| Item {
            video_id: id.into(),
            title: title.into(),
            subtitle: "Artist".into(),
            ..Item::default()
        };

        let s1 = make_song("vid_a", "Song A");
        let s2 = make_song("vid_b", "Song B");

        saved.record_play(s1.clone(), 1_000);
        assert_eq!(saved.recent.len(), 1);
        assert_eq!(saved.listen_history.len(), 1);
        assert_eq!(saved.listen_history[0].played_at, 1_000);

        // Replaying the same song within the 30s debounce window updates timestamp instead of duplicating
        saved.record_play(s1.clone(), 1_015);
        assert_eq!(saved.listen_history.len(), 1);
        assert_eq!(saved.listen_history[0].played_at, 1_015);

        // Playing another song adds to both lists at index 0
        saved.record_play(s2.clone(), 1_040);
        assert_eq!(saved.recent.len(), 2);
        assert_eq!(saved.recent[0].video_id, "vid_b");
        assert_eq!(saved.listen_history.len(), 2);
        assert_eq!(saved.listen_history[0].item.video_id, "vid_b");

        // Replaying Song A after debounce adds a new timeline entry while deduplicating `recent`
        saved.record_play(s1.clone(), 1_100);
        assert_eq!(saved.recent.len(), 2);
        assert_eq!(saved.recent[0].video_id, "vid_a");
        assert_eq!(saved.listen_history.len(), 3);
        assert_eq!(saved.listen_history[0].item.video_id, "vid_a");

        // Pausing history stops recording
        saved.history_enabled = false;
        saved.record_play(make_song("vid_c", "Song C"), 1_200);
        assert_eq!(saved.recent.len(), 2);
        assert_eq!(saved.listen_history.len(), 3);

        // Removing one timeline occurrence of Song A keeps Song A in `recent` until no timeline entry remains
        assert!(saved.remove_history_entry(0).is_some());
        assert_eq!(saved.listen_history.len(), 2);
        assert!(saved.recent.iter().any(|s| s.video_id == "vid_a"));

        // Removing the remaining entry of Song A also clears it from `recent`
        assert!(saved.remove_history_entry(1).is_some());
        assert!(!saved.recent.iter().any(|s| s.video_id == "vid_a"));

        // Removing by song removes remaining Song B everywhere
        assert!(saved.remove_recent_song("vid_b").is_some());
        assert!(saved.recent.is_empty());
        assert!(saved.listen_history.is_empty());
    }
}
