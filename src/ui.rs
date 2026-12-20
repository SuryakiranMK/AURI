use crate::app::{
    Action, App, BarLayout, Covers, CustomPlaylist, GameHudVariant, HistoryEntry, Load, MiniBackground, MiniPalette, MiniVariant, PerfProfile, Repeat, Route, SettingsTab, SidebarBrandStyle, StreamQuality, ThemeMode, ThemePreset, TitleBarBrandStyle, Words,
};
use crate::art::Art;
#[allow(unused_imports)]
use crate::discord::Headline;
use crate::hotkeys::{self, Command};
use crate::ytm::{Item, Layout, QUICK_PICKS};
use eframe::egui::ecolor::Hsva;
use eframe::egui::epaint::{RectShape, Shadow};
use eframe::egui::style::ScrollStyle;
use eframe::egui::text::{CCursor, LayoutJob, TextFormat, TextWrapping};
use eframe::egui::{
    self, Align, Align2, Color32, ColorImage, FontData, FontDefinitions, FontFamily, FontId, Frame, Galley, Id, Key, Margin, Painter, Pos2, Rect, Response,
    RichText, Sense, Shape, Stroke, StrokeKind, TextStyle, TextureHandle, TextureId, TextureOptions, Ui, UiBuilder, Vec2, WidgetInfo, WidgetType, pos2, vec2,
};
use egui_phosphor::regular as icon;
use std::ops::Range;
use std::sync::{Arc, LazyLock};
use std::time::Duration;

const BASE: Color32 = rgb(0x0A0B0E);
const PANEL: Color32 = rgb(0x07080A);
const RAISED: Color32 = rgb(0x13151D);
const TEXT: Color32 = rgb(0xECEDEF);
const MUTED: Color32 = Color32::from_rgba_premultiplied(166, 166, 166, 166);
const FAINT: Color32 = Color32::from_rgba_premultiplied(122, 122, 122, 122);
const ACCENT: Color32 = rgb(0x8B5CF6);
const ON_ACCENT: Color32 = rgb(0xFFFFFF);
const FLOATING: Color32 = rgb(0x181A24);

const SIDEBAR_WIDTH: f32 = 244.0;
const QUEUE_WIDTH: f32 = 336.0;
const BAR_HEIGHT: f32 = 84.0;
const UPDATE_HEIGHT: f32 = 50.0;
const AMBIENT_HEIGHT: f32 = 380.0;
const HERO_ART: f32 = 216.0;
const BAR_ART: f32 = 52.0;
const ROW_HEIGHT: f32 = 56.0;
const ROW_RADIUS: f32 = 8.0;
const ART_RADIUS: f32 = 8.0;
const CARD_MIN: f32 = 164.0;
const CARD_GAP: f32 = 20.0;
const CARD_TEXT: f32 = 62.0;
const COMPACT_MIN: f32 = 320.0;
const COMPACT_ROWS: usize = 3;
const PAGE_MARGIN: i8 = 32;
const HOVER_TIME: f32 = 0.1;
const MENU_WIDTH: f32 = 248.0;
const QUEUE_ROW: f32 = 52.0;
const QUEUE_ART: f32 = 76.0;
const STAGE_ART: f32 = 512.0;
const STAGE_LUMINANCE: f32 = 0.14;
const STAGE_BLUR: u8 = 84;
const PAGE_FADE: f64 = 0.12;
const SETTINGS_WIDTH: f32 = 740.0;
const SETTING_ROW: f32 = 52.0;
const HOTKEY_ROW: f32 = 56.0;
const CARD_RADIUS: f32 = 12.0;

const fn rgb(hex: u32) -> Color32 {
    Color32::from_rgb((hex >> 16) as u8, (hex >> 8) as u8, hex as u8)
}

fn veil(opacity: f32) -> Color32 {
    Color32::from_white_alpha((opacity.clamp(0.0, 1.0) * 255.0) as u8)
}

fn shade(opacity: f32) -> Color32 {
    Color32::from_black_alpha((opacity.clamp(0.0, 1.0) * 255.0) as u8)
}

fn contrast_text_for(bg: Color32) -> Color32 {
    let lum = 0.299 * bg.r() as f32 + 0.587 * bg.g() as f32 + 0.114 * bg.b() as f32;
    if lum > 155.0 {
        Color32::from_rgb(18, 18, 22)
    } else {
        Color32::WHITE
    }
}

fn is_light_color(color: Color32) -> bool {
    0.299 * color.r() as f32 + 0.587 * color.g() as f32 + 0.114 * color.b() as f32 > 155.0
}

static FAMILIES: LazyLock<[FontFamily; 5]> =
    LazyLock::new(|| ["medium", "bold", "display", "icons", "icons-fill"].map(|name| FontFamily::Name(name.into())));

fn sans(size: f32) -> FontId {
    FontId::new(size, FontFamily::Proportional)
}

fn medium(size: f32) -> FontId {
    FontId::new(size, FAMILIES[0].clone())
}

fn bold(size: f32) -> FontId {
    FontId::new(size, FAMILIES[1].clone())
}

fn display(size: f32) -> FontId {
    FontId::new(size, FAMILIES[2].clone())
}

fn glyph(size: f32) -> FontId {
    FontId::new(size, FAMILIES[3].clone())
}

fn solid(size: f32) -> FontId {
    FontId::new(size, FAMILIES[4].clone())
}

fn system_font(file: &str) -> Option<&'static [u8]> {
    let fonts = if cfg!(target_os = "macos") {
        std::path::PathBuf::from("/System/Library/Fonts")
    } else {
        std::path::Path::new(&std::env::var_os("WINDIR")?).join("Fonts")
    };
    mapped(&fonts.join(file))
}

fn mapped(path: &std::path::Path) -> Option<&'static [u8]> {
    let file = std::fs::File::open(path).ok()?;
    let map = unsafe { memmap2::Mmap::map(&file) }.ok()?;
    Some(&Box::leak(Box::new(map))[..])
}

/// Fonts each system ships for the scripts the fonts above lack, in fallback order. Every Noto font follows them, the sans ones first.
const FALLBACK_FONTS: [&str; 43] = [
    // Linux
    "NotoSansCJK-Regular.ttc",
    "NotoSansCJK-VF.ttc",
    "DroidSansFallbackFull.ttf",
    "wqy-microhei.ttc",
    "NanumGothic.ttf",
    "Loma.ttf",
    "Lohit-Devanagari.ttf",
    "DejaVuSans.ttf",
    "FreeSans.ttf",
    // macOS
    "SFArabic.ttf",
    "GeezaPro.ttc",
    "SFHebrew.ttf",
    "SFArmenian.ttf",
    "SFGeorgian.ttf",
    "KohinoorBangla.ttc",
    "KohinoorGujarati.ttc",
    "KohinoorTelugu.ttc",
    "MuktaMahee.ttc",
    "Tamil Sangam MN.ttc",
    "Kannada Sangam MN.ttc",
    "Malayalam Sangam MN.ttc",
    "Oriya Sangam MN.ttc",
    "Sinhala Sangam MN.ttc",
    "Khmer Sangam MN.ttf",
    "Lao Sangam MN.ttf",
    "Myanmar Sangam MN.ttc",
    "KefaIII.ttf",
    "Kailasa.ttc",
    "Arial Unicode.ttf",
    // Windows
    "msjh.ttc",
    "YuGothR.ttc",
    "ebrima.ttf",
    "mmrtext.ttf",
    "himalaya.ttf",
    "monbaiti.ttf",
    "gadugi.ttf",
    "javatext.ttf",
    "msyi.ttf",
    "taile.ttf",
    "ntailu.ttf",
    "phagspa.ttf",
    "seguihis.ttf",
    "simsunb.ttf",
];

fn fallback_fonts() -> Vec<(String, &'static [u8])> {
    let mut dirs: Vec<std::path::PathBuf> = [
        "/usr/share/fonts",
        "/usr/local/share/fonts",
        "/System/Library/Fonts",
        "/Library/Fonts",
    ]
    .map(Into::into)
    .into();
    for (var, below) in [
        ("HOME", ".local/share/fonts"),
        ("HOME", ".fonts"),
        ("HOME", "Library/Fonts"),
        ("WINDIR", "Fonts"),
    ] {
        dirs.extend(std::env::var_os(var).map(|root| std::path::Path::new(&root).join(below)));
    }
    let mut found = Vec::new();
    while let Some(dir) = dirs.pop() {
        for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            let noto = name.starts_with("Noto")
                && !name.contains("Italic")
                && ["-Regular.ttf", "-Regular.otf", "[wght].ttf"].iter().any(|end| name.ends_with(end));
            let listed = FALLBACK_FONTS.iter().position(|font| name.eq_ignore_ascii_case(font));
            if entry.file_type().is_ok_and(|kind| kind.is_dir()) {
                dirs.push(entry.path());
            } else if listed.is_some() || noto {
                let rank = listed.unwrap_or(FALLBACK_FONTS.len() + usize::from(!name.starts_with("NotoSans")));
                found.push((rank, name.to_lowercase(), entry.path()));
            }
        }
    }
    found.sort();
    found.dedup_by(|a, b| a.1 == b.1);
    found
        .into_iter()
        .filter_map(|(_, name, path)| Some((name, mapped(&path)?)))
        .collect()
}

pub fn install(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    let embedded: [(&str, &'static [u8]); 8] = [
        ("onest-400", include_bytes!("../assets/fonts/onest-latin-400.ttf")),
        ("onest-400-ext", include_bytes!("../assets/fonts/onest-latin-ext-400.ttf")),
        ("onest-500", include_bytes!("../assets/fonts/onest-latin-500.ttf")),
        ("onest-500-ext", include_bytes!("../assets/fonts/onest-latin-ext-500.ttf")),
        ("onest-600", include_bytes!("../assets/fonts/onest-latin-600.ttf")),
        ("onest-600-ext", include_bytes!("../assets/fonts/onest-latin-ext-600.ttf")),
        (
            "shoulders-800",
            include_bytes!("../assets/fonts/big-shoulders-display-latin-800.ttf"),
        ),
        (
            "shoulders-800-ext",
            include_bytes!("../assets/fonts/big-shoulders-display-latin-ext-800.ttf"),
        ),
    ];
    for (name, bytes) in embedded {
        fonts.font_data.insert(name.to_owned(), Arc::new(FontData::from_static(bytes)));
    }
    fonts
        .font_data
        .insert("phosphor".to_owned(), Arc::new(egui_phosphor::Variant::Regular.font_data()));
    fonts
        .font_data
        .insert("phosphor-fill".to_owned(), Arc::new(egui_phosphor::Variant::Fill.font_data()));
    let system: &[_] = if cfg!(target_os = "macos") {
        &[
            ("segoe", "SFNS.ttf"),
            ("segoe-bold", "SFNS.ttf"),
            ("yahei", "Hiragino Sans GB.ttc"),
            ("malgun", "AppleSDGothicNeo.ttc"),
            ("thai", "ThonburiUI.ttc"),
            ("indic", "Kohinoor.ttc"),
            ("symbols", "Apple Symbols.ttf"),
            ("emoji", "Apple Color Emoji.ttc"),
        ]
    } else {
        &[
            ("segoe", "segoeui.ttf"),
            ("segoe-bold", "segoeuib.ttf"),
            ("yahei", "msyh.ttc"),
            ("malgun", "malgun.ttf"),
            ("thai", "leelawui.ttf"),
            ("indic", "Nirmala.ttc"),
            ("indic-legacy", "Nirmala.ttf"),
            ("symbols", "seguisym.ttf"),
            ("emoji", "seguiemj.ttf"),
        ]
    };
    for &(name, file) in system {
        if let Some(bytes) = system_font(file) {
            fonts.font_data.insert(name.to_owned(), Arc::new(FontData::from_static(bytes)));
        }
    }
    let fallback = fallback_fonts();
    for (name, bytes) in &fallback {
        fonts.font_data.insert(name.clone(), Arc::new(FontData::from_static(bytes)));
    }
    let known = fonts.font_data.clone();
    let stack = |own: [&str; 2], system: &str| -> Vec<String> {
        let fallbacks = [
            system,
            "yahei",
            "malgun",
            "thai",
            "indic",
            "indic-legacy",
            "symbols",
            "emoji",
            "NotoEmoji-Regular",
            "emoji-icon-font",
            "Ubuntu-Light",
        ];
        own.into_iter()
            .chain(fallbacks)
            .chain(fallback.iter().map(|(name, _)| name.as_str()))
            .filter(|name| known.contains_key(*name))
            .map(str::to_owned)
            .collect()
    };
    fonts
        .families
        .insert(FontFamily::Proportional, stack(["onest-400", "onest-400-ext"], "segoe"));
    fonts
        .families
        .insert(FAMILIES[0].clone(), stack(["onest-500", "onest-500-ext"], "segoe"));
    fonts
        .families
        .insert(FAMILIES[1].clone(), stack(["onest-600", "onest-600-ext"], "segoe-bold"));
    fonts
        .families
        .insert(FAMILIES[2].clone(), stack(["shoulders-800", "shoulders-800-ext"], "segoe-bold"));
    fonts.families.insert(FAMILIES[3].clone(), vec!["phosphor".to_owned()]);
    fonts.families.insert(FAMILIES[4].clone(), vec!["phosphor-fill".to_owned()]);
    ctx.set_fonts(fonts);

    ctx.style_mut(|style| {
        let visuals = &mut style.visuals;
        *visuals = egui::Visuals::dark();
        visuals.panel_fill = BASE;
        visuals.window_fill = FLOATING;
        visuals.extreme_bg_color = PANEL;
        visuals.override_text_color = Some(TEXT);
        visuals.window_stroke = Stroke::new(1.0_f32, veil(0.08));
        visuals.window_corner_radius = 10.into();
        visuals.menu_corner_radius = 13.into();
        visuals.popup_shadow = Shadow {
            offset: [0, 10],
            blur: 28,
            spread: 0,
            color: shade(0.5),
        };
        visuals.selection.bg_fill = ACCENT.gamma_multiply(0.45);
        visuals.selection.stroke = Stroke::new(1.0_f32, TEXT);
        visuals.text_cursor.stroke = Stroke::new(1.5_f32, ACCENT);
        visuals.interact_cursor = Some(egui::CursorIcon::PointingHand);
        for (widget, fill) in [
            (&mut visuals.widgets.inactive, Color32::TRANSPARENT),
            (&mut visuals.widgets.hovered, veil(0.08)),
            (&mut visuals.widgets.active, veil(0.12)),
            (&mut visuals.widgets.open, veil(0.08)),
        ] {
            widget.bg_fill = fill;
            widget.weak_bg_fill = fill;
            widget.bg_stroke = Stroke::NONE;
            widget.fg_stroke = Stroke::new(1.0_f32, TEXT);
            widget.corner_radius = 6.into();
            widget.expansion = 0.0;
        }
        style.spacing.item_spacing = Vec2::ZERO;
        style.spacing.button_padding = vec2(12.0, 8.0);
        style.spacing.menu_margin = Margin::same(6);
        style.spacing.scroll = ScrollStyle {
            bar_width: 8.0,
            floating_width: 4.0,
            dormant_handle_opacity: 0.0,
            ..ScrollStyle::floating()
        };
        style.interaction.selectable_labels = false;
        style.animation_time = HOVER_TIME;
        style.text_styles = [
            (TextStyle::Body, sans(14.0)),
            (TextStyle::Button, medium(13.5)),
            (TextStyle::Small, sans(12.0)),
            (TextStyle::Heading, bold(20.0)),
            (TextStyle::Monospace, FontId::monospace(13.0)),
        ]
        .into();
    });
}

pub fn app_icon() -> egui::IconData {
    if let Ok(img) = image::load_from_memory(include_bytes!("../assets/brand_64.png")) {
        let rgba = img.to_rgba8();
        let (width, height) = rgba.dimensions();
        return egui::IconData {
            rgba: rgba.into_raw(),
            width,
            height,
        };
    }
    const SIZE: usize = 128;
    const SAMPLES: usize = 3;
    let mut rgba = Vec::with_capacity(SIZE * SIZE * 4);
    for pixel in 0..SIZE * SIZE {
        let (mut covered, mut sum) = (0.0, [0.0; 3]);
        for sample in 0..SAMPLES * SAMPLES {
            let x = (pixel % SIZE) as f32 + ((sample % SAMPLES) as f32 + 0.5) / SAMPLES as f32;
            let y = (pixel / SIZE) as f32 + ((sample / SAMPLES) as f32 + 0.5) / SAMPLES as f32;
            let radius = (x / SIZE as f32 * 2.0 - 1.0).hypot(y / SIZE as f32 * 2.0 - 1.0);
            if radius < 0.96 {
                let color = if radius < 0.17 || (0.53..0.57).contains(&radius) {
                    PANEL
                } else {
                    ACCENT
                };
                covered += 1.0;
                sum = [sum[0] + color.r() as f32, sum[1] + color.g() as f32, sum[2] + color.b() as f32];
            }
        }
        let alpha = covered / (SAMPLES * SAMPLES) as f32 * 255.0;
        rgba.extend(sum.map(|channel| (channel / f32::max(covered, 1.0)) as u8));
        rgba.push(alpha as u8);
    }
    egui::IconData {
        rgba,
        width: SIZE as u32,
        height: SIZE as u32,
    }
}

struct Cx<'a> {
    art: &'a Art,
    covers: &'a Covers,
    playing: &'a str,
    paused: bool,
    liked: &'a [Item],
    single: bool,
    playlists: &'a [CustomPlaylist],
    blocked_artists: &'a [String],
    active_playlists: &'a std::collections::HashSet<String>,
    out: &'a mut Vec<Action>,
}

impl Cx<'_> {
    fn is_liked(&self, item: &Item) -> bool {
        item.is_song() && self.liked.iter().any(|liked| liked.video_id == item.video_id)
    }

    fn is_playing(&self, item: &Item) -> bool {
        item.is_song() && item.video_id == self.playing
    }

    fn activate(&mut self, items: &[Item], index: usize) {
        let item = &items[index];
        if self.is_playing(item) {
            self.out.push(Action::Toggle);
        } else if item.is_song() {
            let (queue, at) = if self.single {
                (vec![item.clone()], 0)
            } else {
                (items.to_vec(), index)
            };
            self.out.push(Action::Play(queue, at));
        } else if !item.browse_id.is_empty() {
            self.out.push(Action::Go(Route::Browse(item.browse_id.clone())));
        }
    }
}

struct Scrub {
    played: f32,
    buffered: f32,
    hover: f32,
}

#[cfg(windows)]
pub struct TitleBar {
    pub window: isize,
    painted: Option<Color32>,
}


#[cfg(windows)]
impl TitleBar {
    pub fn new(cc: &eframe::CreationContext<'_>) -> Self {
        use raw_window_handle::{HasWindowHandle, RawWindowHandle};
        let window = match cc.window_handle().map(|handle| handle.as_raw()) {
            Ok(RawWindowHandle::Win32(window)) => window.hwnd.get(),
            _ => 0,
        };
        Self { window, painted: None }
    }

    fn paint(&mut self, color: Color32) {
        use windows_sys::Win32::Graphics::Dwm::{
            DWMWA_CAPTION_COLOR, DWMWA_TEXT_COLOR, DWMWA_USE_IMMERSIVE_DARK_MODE, DwmSetWindowAttribute,
        };
        if self.window == 0 || self.painted == Some(color) {
            return;
        }
        self.painted = Some(color);
        let packed = |color: Color32| color.r() as u32 | (color.g() as u32) << 8 | (color.b() as u32) << 16;
        let attributes = [
            (DWMWA_USE_IMMERSIVE_DARK_MODE, 1),
            (DWMWA_CAPTION_COLOR, packed(color)),
            (DWMWA_TEXT_COLOR, packed(TEXT)),
        ];
        for (attribute, value) in attributes {
            unsafe { DwmSetWindowAttribute(self.window as _, attribute as u32, (&raw const value).cast(), 4) };
        }
    }



    /// Default resting spot for the mini HUD: the bottom-right of the
    /// monitor's work area, clear of the taskbar. Entering mini mode from a
    /// maximized window otherwise keeps the un-maximized top-left anchor,
    /// which parks the HUD in the screen corner right over the main window.
    /// `size` is in egui points, `points_per_pixel` converts to physical px.
    pub fn mini_anchor(&self, size: egui::Vec2, points_per_pixel: f32) -> egui::Pos2 {
        #[cfg(windows)]
        {
            use windows_sys::Win32::Foundation::RECT;
            use windows_sys::Win32::Graphics::Gdi::{
                GetMonitorInfoW, MonitorFromWindow, MONITORINFO, MONITOR_DEFAULTTONEAREST,
            };
            if self.window != 0 && points_per_pixel > 0.0 {
                let monitor = unsafe { MonitorFromWindow(self.window as _, MONITOR_DEFAULTTONEAREST) };
                let mut info: MONITORINFO = unsafe { std::mem::zeroed() };
                info.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
                if unsafe { GetMonitorInfoW(monitor, &mut info) } != 0 {
                    let work: RECT = info.rcWork;
                    let margin = (24.0 * points_per_pixel) as i32;
                    let w_px = (size.x * points_per_pixel) as i32;
                    let h_px = (size.y * points_per_pixel) as i32;
                    let x = (work.right - w_px - margin).max(work.left + margin);
                    let y = (work.bottom - h_px - margin).max(work.top + margin);
                    return egui::pos2(x as f32 / points_per_pixel, y as f32 / points_per_pixel);
                }
            }
        }
        egui::pos2(120.0, 120.0)
    }
}

fn paint_glass_grain(painter: &egui::Painter, rect: Rect, rounding: f32, strength: f32) {
    if strength <= 0.01 {
        return;
    }
    let step = 6.0;
    let mut y = rect.top() + 3.0;
    let max_y = rect.bottom() - 3.0;
    let max_x = rect.right() - 3.0;
    let base_a = (strength * 75.0).clamp(3.0, 50.0) as u8;

    let est_rows = ((max_y - y) / step).max(1.0) as usize;
    let est_cols = ((max_x - (rect.left() + 3.0)) / step).max(1.0) as usize;
    let est_dots = (est_rows * est_cols * 6 / 10).max(16);

    let mut mesh = egui::Mesh::default();
    mesh.vertices.reserve(est_dots * 4);
    mesh.indices.reserve(est_dots * 6);

    while y < max_y {
        let mut x = rect.left() + 3.0;
        let yi = (y * 4.0) as u32;
        while x < max_x {
            if rounding > 0.0 && !inside_rounded_rect(pos2(x, y), rect, rounding) {
                x += step;
                continue;
            }
            // Fast integer pseudo-random hash (replaces expensive transcendental sin() trig)
            let xi = (x * 4.0) as u32;
            let mut n = xi.wrapping_mul(0x1e35a7bd) ^ yi.wrapping_mul(0x9e3779b9);
            n = (n ^ (n >> 15)).wrapping_mul(0x85ebca6b);
            n = (n ^ (n >> 13)).wrapping_mul(0xc2b2ae35);
            let h = ((n ^ (n >> 16)) & 0xFFFF) as f32 / 65535.0;

            if h > 0.42 {
                let dot_alpha = ((h - 0.42) * 1.7 * base_a as f32) as u8;
                let col = if h > 0.70 {
                    Color32::from_rgba_unmultiplied(255, 255, 255, dot_alpha)
                } else {
                    Color32::from_rgba_unmultiplied(0, 0, 0, dot_alpha)
                };
                let v_idx = mesh.vertices.len() as u32;
                let p0 = pos2(x, y);
                let p1 = pos2(x + 1.5, y);
                let p2 = pos2(x + 1.5, y + 1.5);
                let p3 = pos2(x, y + 1.5);
                mesh.vertices.push(egui::epaint::Vertex { pos: p0, uv: Pos2::ZERO, color: col });
                mesh.vertices.push(egui::epaint::Vertex { pos: p1, uv: Pos2::ZERO, color: col });
                mesh.vertices.push(egui::epaint::Vertex { pos: p2, uv: Pos2::ZERO, color: col });
                mesh.vertices.push(egui::epaint::Vertex { pos: p3, uv: Pos2::ZERO, color: col });
                mesh.indices.extend_from_slice(&[v_idx, v_idx + 1, v_idx + 2, v_idx, v_idx + 2, v_idx + 3]);
            }
            x += step;
        }
        y += step;
    }

    if !mesh.is_empty() {
        painter.add(Shape::mesh(mesh));
    }
}

fn paint_rounded_gradient(painter: &Painter, rect: Rect, rounding: f32, col_left: Color32, col_right: Color32) {
    let r = rounding.min(rect.width() * 0.5).min(rect.height() * 0.5);
    let mut mesh = egui::Mesh::default();
    let center = rect.center();
    let col_center = col_left.lerp_to_gamma(col_right, 0.5);
    mesh.vertices.push(egui::epaint::Vertex { pos: center, uv: Pos2::ZERO, color: col_center });

    let mut perimeter = Vec::with_capacity(36);
    let steps = 6;
    let add_arc = |pts: &mut Vec<Pos2>, arc_center: Pos2, start_ang: f32, end_ang: f32| {
        for s in 0..=steps {
            let t = s as f32 / steps as f32;
            let ang = start_ang + t * (end_ang - start_ang);
            pts.push(pos2(arc_center.x + r * ang.cos(), arc_center.y + r * ang.sin()));
        }
    };

    // Top-right arc (-PI/2 to 0)
    add_arc(&mut perimeter, pos2(rect.right() - r, rect.top() + r), -std::f32::consts::FRAC_PI_2, 0.0);
    // Bottom-right arc (0 to PI/2)
    add_arc(&mut perimeter, pos2(rect.right() - r, rect.bottom() - r), 0.0, std::f32::consts::FRAC_PI_2);
    // Bottom-left arc (PI/2 to PI)
    add_arc(&mut perimeter, pos2(rect.left() + r, rect.bottom() - r), std::f32::consts::FRAC_PI_2, std::f32::consts::PI);
    // Top-left arc (PI to 3*PI/2)
    add_arc(&mut perimeter, pos2(rect.left() + r, rect.top() + r), std::f32::consts::PI, std::f32::consts::PI * 1.5);

    for pt in &perimeter {
        let frac = ((pt.x - rect.left()) / rect.width()).clamp(0.0, 1.0);
        let color = col_left.lerp_to_gamma(col_right, frac);
        mesh.vertices.push(egui::epaint::Vertex { pos: *pt, uv: Pos2::ZERO, color });
    }

    let n = perimeter.len() as u32;
    for i in 1..=n {
        let next = if i == n { 1 } else { i + 1 };
        mesh.indices.extend_from_slice(&[0, i, next]);
    }

    painter.add(Shape::mesh(mesh));
}

#[cfg(not(windows))]
pub struct TitleBar;

#[cfg(not(windows))]
impl TitleBar {
    pub fn new(_cc: &eframe::CreationContext<'_>) -> Self {
        Self
    }

    fn paint(&mut self, _color: Color32) {}


    pub fn mini_anchor(&self, _size: egui::Vec2, _points_per_pixel: f32) -> egui::Pos2 {
        egui::pos2(120.0, 120.0)
    }
}

fn panel_bg_color(saved: &crate::app::Saved) -> Color32 {
    if saved.theme_mode == ThemeMode::Light {
        Color32::from_rgb(255, 255, 255)
    } else {
        saved.theme_preset.panel_color()
    }
}

fn base_bg_color(saved: &crate::app::Saved) -> Color32 {
    if saved.theme_mode == ThemeMode::Light {
        Color32::from_rgb(245, 246, 250)
    } else {
        match saved.theme_preset {
            ThemePreset::Default => saved.theme_base.color(),
            preset => preset.base_color(),
        }
    }
}

pub fn device_icon(device_name: Option<&str>) -> &'static str {
    let Some(name) = device_name else { return icon::SPEAKER_HIGH };
    let lower = name.to_lowercase();
    if lower.contains("headphone")
        || lower.contains("headset")
        || lower.contains("arctis")
        || lower.contains("cloud")
        || lower.contains("buds")
        || lower.contains("earphone")
        || lower.contains("airpod")
    {
        icon::HEADPHONES
    } else if lower.contains("bluetooth") || lower.contains("wireless") {
        icon::BLUETOOTH
    } else if lower.contains("hdmi")
        || lower.contains("display")
        || lower.contains("tv")
        || lower.contains("monitor")
    {
        icon::TELEVISION
    } else {
        icon::SPEAKER_HIGH
    }
}

fn topbar_tooltip(response: &Response, hint: &str) {
    describe(response, hint);
    response.clone().on_hover_text(hint);
}

fn top_window_bar(app: &mut App, ui: &mut Ui, out: &mut Vec<Action>) {
    let bar = ui.max_rect();
    let mid = bar.center().y;
    let pal_color = app.saved.theme_palette.color();
    let is_light = app.saved.theme_mode == ThemeMode::Light;
    let t_color = if is_light { Color32::from_rgb(24, 28, 36) } else { TEXT };
    let m_color = if is_light { Color32::from_rgb(100, 110, 125) } else { MUTED };

    // Bottom subtle line separator
    ui.painter().hline(bar.x_range(), bar.bottom() - 0.5, Stroke::new(1.0_f32, veil(if is_light { 0.12 } else { 0.06 })));

    // Left: Navigation (< > ⟳)
    let mut left = bar.left() + 12.0;
    let can_back = app.at > 0;
    let can_fwd = app.at + 1 < app.history.len();

    let back_rect = Rect::from_center_size(pos2(left + 14.0, mid), Vec2::splat(28.0));
    let back_resp = ui.interact(back_rect, Id::new("win-back"), Sense::click());
    let back_hov = hover_of(ui, &back_resp);
    if can_back {
        ui.painter().rect_filled(back_rect, 6.0, veil(0.04 * back_hov));
        ui.painter().text(back_rect.center(), Align2::CENTER_CENTER, icon::CARET_LEFT, solid(16.0), if back_hov > 0.1 { t_color } else { m_color });
        topbar_tooltip(&back_resp, "Back");
        if back_resp.clicked() {
            out.push(Action::Back);
        }
    } else {
        ui.painter().text(back_rect.center(), Align2::CENTER_CENTER, icon::CARET_LEFT, solid(16.0), FAINT.gamma_multiply(0.4));
    }
    left += 32.0;

    let fwd_rect = Rect::from_center_size(pos2(left + 14.0, mid), Vec2::splat(28.0));
    let fwd_resp = ui.interact(fwd_rect, Id::new("win-fwd"), Sense::click());
    let fwd_hov = hover_of(ui, &fwd_resp);
    if can_fwd {
        ui.painter().rect_filled(fwd_rect, 6.0, veil(0.04 * fwd_hov));
        ui.painter().text(fwd_rect.center(), Align2::CENTER_CENTER, icon::CARET_RIGHT, solid(16.0), if fwd_hov > 0.1 { t_color } else { m_color });
        topbar_tooltip(&fwd_resp, "Forward");
        if fwd_resp.clicked() {
            out.push(Action::Forward);
        }
    } else {
        ui.painter().text(fwd_rect.center(), Align2::CENTER_CENTER, icon::CARET_RIGHT, solid(16.0), FAINT.gamma_multiply(0.4));
    }
    left += 32.0;

    let reload_rect = Rect::from_center_size(pos2(left + 14.0, mid), Vec2::splat(28.0));
    let r_resp = ui.interact(reload_rect, Id::new("win-reload"), Sense::click());
    let r_hov = hover_of(ui, &r_resp);
    ui.painter().rect_filled(reload_rect, 6.0, veil(0.04 * r_hov));
    ui.painter().text(reload_rect.center(), Align2::CENTER_CENTER, icon::ARROW_CLOCKWISE, glyph(15.0), if r_hov > 0.1 { t_color } else { m_color });
    topbar_tooltip(&r_resp, "Reload");
    if r_resp.clicked() {
        out.push(Action::Reload);
    }
    left += 38.0;

    // Right Controls
    let right_edge = bar.right();
    let win_btn_w = 42.0;
    let win_controls_w = win_btn_w * 3.0; // min, max, close

    // Window controls on far right:
    // Close button
    let close_rect = Rect::from_min_size(pos2(right_edge - win_btn_w, bar.top()), vec2(win_btn_w, bar.height()));
    let close_resp = ui.interact(close_rect, Id::new("win-cmd-close"), Sense::click());
    let close_hov = hover_of(ui, &close_resp);
    if close_hov > 0.0 {
        ui.painter().rect_filled(close_rect, 0.0, Color32::from_rgb(232, 17, 35));
        ui.painter().text(close_rect.center(), Align2::CENTER_CENTER, icon::X, glyph(15.0), Color32::WHITE);
    } else {
        ui.painter().text(close_rect.center(), Align2::CENTER_CENTER, icon::X, glyph(15.0), m_color);
    }
    describe(&close_resp, "Close");
    if close_resp.clicked() {
        if app.saved.close_to_tray {
            if app.saved.close_to_game_mode && (app.playing() || app.player.loading() || app.in_game_mode) {
                ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
            } else {
                out.push(Action::HideToTray);
            }
        } else {
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }

    // Maximize / Restore button
    let is_max = ui.ctx().input(|i| i.viewport().maximized.unwrap_or(false));
    let max_rect = Rect::from_min_size(pos2(right_edge - win_btn_w * 2.0, bar.top()), vec2(win_btn_w, bar.height()));
    let max_resp = ui.interact(max_rect, Id::new("win-cmd-max"), Sense::click());
    let max_hov = hover_of(ui, &max_resp);
    ui.painter().rect_filled(max_rect, 0.0, veil(0.06 * max_hov));
    let max_sym = if is_max { icon::SQUARES_FOUR } else { icon::SQUARE };
    ui.painter().text(max_rect.center(), Align2::CENTER_CENTER, max_sym, glyph(14.0), if max_hov > 0.1 { t_color } else { m_color });
    describe(&max_resp, if is_max { "Restore" } else { "Maximize" });
    if max_resp.clicked() {
        ui.ctx().send_viewport_cmd(egui::ViewportCommand::Maximized(!is_max));
    }

    // Minimize button
    let min_rect = Rect::from_min_size(pos2(right_edge - win_btn_w * 3.0, bar.top()), vec2(win_btn_w, bar.height()));
    let min_resp = ui.interact(min_rect, Id::new("win-cmd-min"), Sense::click());
    let min_hov = hover_of(ui, &min_resp);
    ui.painter().rect_filled(min_rect, 0.0, veil(0.06 * min_hov));
    ui.painter().text(min_rect.center(), Align2::CENTER_CENTER, icon::MINUS, glyph(14.0), if min_hov > 0.1 { t_color } else { m_color });
    describe(&min_resp, "Minimize");
    if min_resp.clicked() {
        ui.ctx().send_viewport_cmd(egui::ViewportCommand::Minimized(true));
    }

    // Divider between window controls and action tools
    let sep_x = right_edge - win_controls_w - 6.0;
    ui.painter().vline(sep_x, bar.y_range().shrink(8.0), Stroke::new(1.0_f32, veil(0.08)));

    let mut tool_right = sep_x - 8.0;

    // Gaming Mode Icon Button
    let is_game = app.in_game_mode;
    let game_rect = Rect::from_center_size(pos2(tool_right - 14.0, mid), Vec2::splat(28.0));
    let game_resp = ui.interact(game_rect, Id::new("win-tool-gamemode"), Sense::click());
    let game_hov = hover_of(ui, &game_resp);
    ui.painter().rect_filled(game_rect, 6.0, if is_game { pal_color.gamma_multiply(0.20) } else { veil(0.04 * game_hov) });
    if is_game {
        ui.painter().rect_stroke(game_rect, 6.0, Stroke::new(1.0_f32, pal_color), StrokeKind::Inside);
    }
    let game_color = if is_game || game_hov > 0.1 { pal_color } else { m_color };
    ui.painter().text(game_rect.center(), Align2::CENTER_CENTER, icon::GAME_CONTROLLER, solid(16.0), game_color);
    topbar_tooltip(&game_resp, "Gaming Mode");
    if game_resp.clicked() {
        out.push(Action::ToggleGameMode);
    }
    tool_right -= 34.0;

    // Mini Mode Icon Button
    let mini_rect = Rect::from_center_size(pos2(tool_right - 14.0, mid), Vec2::splat(28.0));
    let mini_resp = ui.interact(mini_rect, Id::new("win-tool-mini"), Sense::click());
    let mini_hov = hover_of(ui, &mini_resp);
    ui.painter().rect_filled(mini_rect, 6.0, veil(0.04 * mini_hov));
    ui.painter().text(mini_rect.center(), Align2::CENTER_CENTER, icon::PICTURE_IN_PICTURE, solid(16.0), if mini_hov > 0.1 { pal_color } else { m_color });
    topbar_tooltip(&mini_resp, "Mini Player");
    if mini_resp.clicked() {
        out.push(Action::ToggleMiniMode);
    }
    tool_right -= 34.0;

    // Diagnostics & Live Logs Button
    let is_diag = app.diagnostics_open;
    let diag_rect = Rect::from_center_size(pos2(tool_right - 14.0, mid), Vec2::splat(28.0));
    let diag_resp = ui.interact(diag_rect, Id::new("win-tool-diag"), Sense::click());
    let diag_hov = hover_of(ui, &diag_resp);
    ui.painter().rect_filled(diag_rect, 6.0, if is_diag { pal_color.gamma_multiply(0.20) } else { veil(0.04 * diag_hov) });
    if is_diag {
        ui.painter().rect_stroke(diag_rect, 6.0, Stroke::new(1.0_f32, pal_color), StrokeKind::Inside);
    }
    let diag_color = if is_diag || diag_hov > 0.1 { pal_color } else { m_color };
    ui.painter().text(diag_rect.center(), Align2::CENTER_CENTER, icon::TERMINAL_WINDOW, solid(16.0), diag_color);
    topbar_tooltip(&diag_resp, "Diagnostics");
    if diag_resp.clicked() {
        out.push(Action::ToggleDiagnostics);
    }
    tool_right -= 34.0;

    // Audio Output Source Selector Button & Flyout
    let cur_dev_name = app.player.device_name();
    let dev_icon = device_icon(cur_dev_name.as_deref());
    let dev_rect = Rect::from_center_size(pos2(tool_right - 14.0, mid), Vec2::splat(28.0));
    let dev_resp = ui.interact(dev_rect, Id::new("win-tool-audio-dev"), Sense::click());
    let dev_hov = hover_of(ui, &dev_resp);
    let dev_open = egui::Popup::menu(&dev_resp).is_open();
    ui.painter().rect_filled(dev_rect, 6.0, if dev_open { pal_color.gamma_multiply(0.20) } else { veil(0.04 * dev_hov) });
    if dev_open {
        ui.painter().rect_stroke(dev_rect, 6.0, Stroke::new(1.0_f32, pal_color), StrokeKind::Inside);
    }
    let dev_color = if dev_open || dev_hov > 0.1 { pal_color } else { m_color };
    ui.painter().text(dev_rect.center(), Align2::CENTER_CENTER, dev_icon, solid(16.0), dev_color);
    topbar_tooltip(&dev_resp, "Audio Output");

    egui::Popup::menu(&dev_resp)
        .gap(6.0)
        .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
        .show(|ui| {
            let popup_frame = Frame::new()
                .fill(Color32::from_rgb(20, 22, 28))
                .stroke(Stroke::new(1.0_f32, veil(0.18)))
                .corner_radius(12.0)
                .shadow(Shadow {
                    offset: [0, 8],
                    blur: 24,
                    spread: 0,
                    color: shade(0.70),
                })
                .inner_margin(Margin::same(12));

            popup_frame.show(ui, |ui| {
                let panel_w = 310.0;
                ui.set_width(panel_w);

                // Header
                let (header_rect, _) = ui.allocate_exact_size(vec2(panel_w, 32.0), Sense::hover());
                ui.painter().text(
                    pos2(header_rect.left(), header_rect.top() + 7.0),
                    Align2::LEFT_CENTER,
                    "Audio Output Source",
                    bold(13.5),
                    TEXT,
                );
                let active_name = app.player.device_name().unwrap_or_else(|| "System Default".to_string());
                let active_sub = format!("Active: {active_name}");
                label(
                    ui,
                    pos2(header_rect.left(), header_rect.bottom() - 6.0),
                    Align2::LEFT_CENTER,
                    &active_sub,
                    sans(10.5),
                    FAINT,
                    panel_w - 36.0,
                );

                // Refresh button in top right of header
                let ref_rect = Rect::from_center_size(pos2(header_rect.right() - 12.0, header_rect.center().y), Vec2::splat(24.0));
                let ref_resp = ui.interact(ref_rect, Id::new("flyout-dev-refresh"), Sense::click());
                let ref_hov = hover_of(ui, &ref_resp);
                if ref_hov > 0.05 {
                    ui.painter().circle_filled(ref_rect.center(), 12.0, veil(0.08 * ref_hov));
                }
                ui.painter().text(
                    ref_rect.center(),
                    Align2::CENTER_CENTER,
                    icon::ARROWS_CLOCKWISE,
                    glyph(14.0),
                    if ref_hov > 0.1 { pal_color } else { MUTED },
                );
                describe(&ref_resp, "Refresh audio devices");
                if ref_resp.clicked() {
                    out.push(Action::RefreshAudioDevices);
                }

                ui.add_space(8.0);
                let (div1, _) = ui.allocate_exact_size(vec2(panel_w, 1.0), Sense::hover());
                ui.painter().hline(div1.x_range(), div1.top(), Stroke::new(1.0_f32, veil(0.08)));
                ui.add_space(6.0);

                // Device Cards List
                egui::ScrollArea::vertical().max_height(210.0).show(ui, |ui| {
                    ui.set_width(panel_w);

                    // Option: System Default
                    let is_default_selected = app.saved.audio_device.is_none();
                    let (def_rect, def_resp) = ui.allocate_exact_size(vec2(panel_w, 46.0), Sense::click());
                    let def_hov = hover_of(ui, &def_resp);
                    let def_bg = if is_default_selected {
                        pal_color.gamma_multiply(0.18)
                    } else if def_hov > 0.05 {
                        veil(0.05 * def_hov)
                    } else {
                        veil(0.02)
                    };
                    ui.painter().rect_filled(def_rect, 8.0, def_bg);
                    if is_default_selected {
                        ui.painter().rect_stroke(def_rect, 8.0, Stroke::new(1.0_f32, pal_color.gamma_multiply(0.65)), StrokeKind::Inside);
                    } else if def_hov > 0.05 {
                        ui.painter().rect_stroke(def_rect, 8.0, Stroke::new(1.0_f32, veil(0.10 * def_hov)), StrokeKind::Inside);
                    }

                    // Device icon circle
                    let icon_center = pos2(def_rect.left() + 20.0, def_rect.center().y);
                    let icon_bg = if is_default_selected { pal_color.gamma_multiply(0.25) } else { veil(0.05) };
                    ui.painter().circle_filled(icon_center, 13.0, icon_bg);
                    ui.painter().text(
                        icon_center,
                        Align2::CENTER_CENTER,
                        icon::SPEAKER_SIMPLE_HIGH,
                        glyph(15.0),
                        if is_default_selected { pal_color } else { MUTED },
                    );

                    // Title & subtitle
                    let text_w = panel_w - 72.0;
                    label(
                        ui,
                        pos2(def_rect.left() + 40.0, def_rect.center().y - 7.0),
                        Align2::LEFT_CENTER,
                        "System Default",
                        bold(12.0),
                        if is_default_selected { pal_color } else { TEXT },
                        text_w,
                    );
                    label(
                        ui,
                        pos2(def_rect.left() + 40.0, def_rect.center().y + 8.0),
                        Align2::LEFT_CENTER,
                        "Follows Windows default device",
                        sans(10.5),
                        if is_default_selected { pal_color.gamma_multiply(0.85) } else { FAINT },
                        text_w,
                    );

                    // Active checkmark
                    if is_default_selected {
                        let chk_center = pos2(def_rect.right() - 18.0, def_rect.center().y);
                        ui.painter().circle_filled(chk_center, 9.0, pal_color);
                        ui.painter().text(chk_center, Align2::CENTER_CENTER, icon::CHECK, glyph(11.0), contrast_text_for(pal_color));
                    }

                    describe(&def_resp, "Use Windows default audio device");
                    if def_resp.clicked() {
                        out.push(Action::SetAudioDevice(None));
                        ui.close();
                    }

                    ui.add_space(4.0);

                    // Detected devices
                    for dev in &app.audio_devices {
                        let is_selected = app.saved.audio_device.as_deref() == Some(dev.as_str());
                        let (dev_row_rect, dev_row_resp) = ui.allocate_exact_size(vec2(panel_w, 46.0), Sense::click());
                        let dhov = hover_of(ui, &dev_row_resp);
                        let dbg = if is_selected {
                            pal_color.gamma_multiply(0.18)
                        } else if dhov > 0.05 {
                            veil(0.05 * dhov)
                        } else {
                            veil(0.02)
                        };
                        ui.painter().rect_filled(dev_row_rect, 8.0, dbg);
                        if is_selected {
                            ui.painter().rect_stroke(dev_row_rect, 8.0, Stroke::new(1.0_f32, pal_color.gamma_multiply(0.65)), StrokeKind::Inside);
                        } else if dhov > 0.05 {
                            ui.painter().rect_stroke(dev_row_rect, 8.0, Stroke::new(1.0_f32, veil(0.10 * dhov)), StrokeKind::Inside);
                        }

                        // Device icon circle
                        let dev_icon_center = pos2(dev_row_rect.left() + 20.0, dev_row_rect.center().y);
                        let dev_icon_bg = if is_selected { pal_color.gamma_multiply(0.25) } else { veil(0.05) };
                        ui.painter().circle_filled(dev_icon_center, 13.0, dev_icon_bg);
                        ui.painter().text(
                            dev_icon_center,
                            Align2::CENTER_CENTER,
                            device_icon(Some(dev.as_str())),
                            glyph(15.0),
                            if is_selected { pal_color } else { MUTED },
                        );

                        // Device title & endpoint subtitle
                        let dtext_w = panel_w - 72.0;
                        label(
                            ui,
                            pos2(dev_row_rect.left() + 40.0, dev_row_rect.center().y - 7.0),
                            Align2::LEFT_CENTER,
                            dev,
                            bold(12.0),
                            if is_selected { pal_color } else { TEXT },
                            dtext_w,
                        );
                        label(
                            ui,
                            pos2(dev_row_rect.left() + 40.0, dev_row_rect.center().y + 8.0),
                            Align2::LEFT_CENTER,
                            "WASAPI Endpoint",
                            sans(10.5),
                            if is_selected { pal_color.gamma_multiply(0.85) } else { FAINT },
                            dtext_w,
                        );

                        // Active checkmark
                        if is_selected {
                            let chk_center = pos2(dev_row_rect.right() - 18.0, dev_row_rect.center().y);
                            ui.painter().circle_filled(chk_center, 9.0, pal_color);
                            ui.painter().text(chk_center, Align2::CENTER_CENTER, icon::CHECK, glyph(11.0), contrast_text_for(pal_color));
                        }

                        describe(&dev_row_resp, dev);
                        if dev_row_resp.clicked() {
                            out.push(Action::SetAudioDevice(Some(dev.clone())));
                            ui.close();
                        }

                        ui.add_space(4.0);
                    }
                });

                ui.add_space(6.0);
                let (div2, _) = ui.allocate_exact_size(vec2(panel_w, 1.0), Sense::hover());
                ui.painter().hline(div2.x_range(), div2.top(), Stroke::new(1.0_f32, veil(0.08)));
                ui.add_space(8.0);

                // Quick Volume Bar
                let (vol_bar_rect, _) = ui.allocate_exact_size(vec2(panel_w, 28.0), Sense::hover());
                let vol_mid_y = vol_bar_rect.center().y;

                let mute_rect = Rect::from_center_size(pos2(vol_bar_rect.left() + 14.0, vol_mid_y), Vec2::splat(26.0));
                let mute_resp = ui.interact(mute_rect, Id::new("flyout-vol-mute"), Sense::click());
                let mute_hov = hover_of(ui, &mute_resp);
                if mute_hov > 0.05 {
                    ui.painter().circle_filled(mute_rect.center(), 12.0, veil(0.08 * mute_hov));
                }
                let vol_sym = if app.saved.volume <= 0.001 {
                    icon::SPEAKER_X
                } else if app.saved.volume < 0.5 {
                    icon::SPEAKER_LOW
                } else {
                    icon::SPEAKER_HIGH
                };
                ui.painter().text(
                    mute_rect.center(),
                    Align2::CENTER_CENTER,
                    vol_sym,
                    glyph(16.0),
                    if mute_hov > 0.1 || app.saved.volume <= 0.001 { pal_color } else { MUTED },
                );
                describe(&mute_resp, if app.saved.volume <= 0.001 { "Unmute" } else { "Mute" });
                if mute_resp.clicked() {
                    let memory = Id::new("flyout-vol-before-mute");
                    let restored = ui.data(|d| d.get_temp::<f32>(memory)).unwrap_or(0.8);
                    ui.data_mut(|d| d.insert_temp(memory, if app.saved.volume > 0.001 { app.saved.volume } else { 0.8 }));
                    out.push(Action::Volume(if app.saved.volume > 0.001 { 0.0 } else { restored }));
                }

                let vol_pct_w = 38.0;
                let track_left = vol_bar_rect.left() + 34.0;
                let track_right = vol_bar_rect.right() - vol_pct_w - 4.0;
                let track_rect = Rect::from_min_max(pos2(track_left, vol_mid_y - 8.0), pos2(track_right, vol_mid_y + 8.0));
                let slider_resp = ui.interact(track_rect, Id::new("flyout-vol-slider"), Sense::click_and_drag());
                point_at(&slider_resp);
                let slider_grip = ui.ctx().animate_bool_with_time(slider_resp.id, slider_resp.hovered() || slider_resp.dragged(), HOVER_TIME);

                if let (true, Some(pointer)) = (slider_resp.dragged() || slider_resp.is_pointer_button_down_on(), slider_resp.interact_pointer_pos()) {
                    let fraction = ((pointer.x - track_rect.left()) / track_rect.width()).clamp(0.0, 1.0);
                    out.push(Action::Volume(fraction));
                }
                let wheel = ui.input(|i| i.smooth_scroll_delta.y);
                if slider_resp.hovered() && wheel != 0.0 {
                    let delta = wheel * 0.002;
                    out.push(Action::Volume((app.saved.volume + delta).clamp(0.0, 1.0)));
                }

                let line = Rect::from_center_size(track_rect.center(), vec2(track_rect.width(), 4.0));
                let level = Rect::from_min_size(line.min, vec2(line.width() * app.saved.volume.clamp(0.0, 1.0), 4.0));
                ui.painter().rect_filled(line, 2.0, veil(0.14));
                ui.painter().rect_filled(level, 2.0, TEXT.lerp_to_gamma(pal_color, slider_grip));
                ui.painter().circle_filled(pos2(level.right(), vol_mid_y), 5.0 + 1.0 * slider_grip, TEXT);

                let vol_pct = (app.saved.volume * 100.0).round() as u32;
                ui.painter().text(
                    pos2(vol_bar_rect.right() - 2.0, vol_mid_y),
                    Align2::RIGHT_CENTER,
                    format!("{vol_pct}%"),
                    medium(11.5),
                    TEXT,
                );
            });
        });
    tool_right -= 34.0;

    // Extreme Performance Mode Pill (⚡ Perf)
    let perf_on = app.saved.performance_mode;
    let perf_w = 76.0;
    let perf_rect = Rect::from_min_size(pos2(tool_right - perf_w, mid - 13.0), vec2(perf_w, 26.0));
    let perf_resp = ui.interact(perf_rect, Id::new("win-tool-perf"), Sense::click());
    let perf_hov = hover_of(ui, &perf_resp);
    if perf_on {
        ui.painter().rect_filled(perf_rect, 13.0, pal_color.gamma_multiply(0.20));
        ui.painter().rect_stroke(perf_rect, 13.0, Stroke::new(1.0_f32, pal_color), StrokeKind::Inside);
        ui.painter().text(perf_rect.center(), Align2::CENTER_CENTER, "⚡ Perf", bold(11.5), pal_color);
    } else {
        ui.painter().rect_filled(perf_rect, 13.0, veil(0.04 + 0.04 * perf_hov));
        ui.painter().rect_stroke(perf_rect, 13.0, Stroke::new(1.0_f32, veil(0.08)), StrokeKind::Inside);
        ui.painter().text(perf_rect.center(), Align2::CENTER_CENTER, "⚡ Perf", medium(11.5), m_color);
    }
    topbar_tooltip(&perf_resp, "Performance Mode");
    if perf_resp.clicked() {
        out.push(Action::TogglePerformanceMode);
    }
    tool_right -= perf_w + 8.0;

    // Discord Presence Toggle (clean glyph + green/red status dot)
    let disc_on = app.saved.discord;
    let disc_rect = Rect::from_center_size(pos2(tool_right - 14.0, mid), Vec2::splat(28.0));
    let disc_resp = ui.interact(disc_rect, Id::new("win-tool-discord"), Sense::click());
    let disc_hov = hover_of(ui, &disc_resp);
    if disc_hov > 0.05 {
        ui.painter().rect_filled(disc_rect, 6.0, veil(0.06 * disc_hov));
    }
    let disc_icon_color = if disc_hov > 0.1 || disc_on { TEXT } else { m_color };
    ui.painter().text(disc_rect.center(), Align2::CENTER_CENTER, icon::DISCORD_LOGO, solid(16.0), disc_icon_color);

    // Top-right status dot
    let dot_center = pos2(disc_rect.center().x + 7.0, disc_rect.center().y - 6.5);
    let dot_color = if disc_on {
        Color32::from_rgb(16, 185, 129) // emerald green
    } else {
        Color32::from_rgb(239, 68, 68)  // red
    };
    ui.painter().circle_filled(dot_center, 3.5, dot_color);
    ui.painter().circle_stroke(dot_center, 3.5, Stroke::new(1.0_f32, Color32::from_rgb(20, 21, 26)));

    topbar_tooltip(&disc_resp, "Discord Presence");
    if disc_resp.clicked() {
        out.push(Action::ShowOnDiscord(!disc_on));
    }
    tool_right -= 34.0;

    // Listen Together (Team) Button: hosts/joins a room; the blue dot shows
    // an active session, just like the Discord status dot.
    let in_room = app.sync_mode != crate::sync::SyncMode::Disconnected;
    let team_rect = Rect::from_center_size(pos2(tool_right - 14.0, mid), Vec2::splat(28.0));
    let team_resp = ui.interact(team_rect, Id::new("win-tool-team"), Sense::click());
    let team_hov = hover_of(ui, &team_resp);
    if in_room {
        ui.painter().rect_filled(team_rect, 6.0, pal_color.gamma_multiply(0.18));
    } else if team_hov > 0.05 {
        ui.painter().rect_filled(team_rect, 6.0, veil(0.06 * team_hov));
    }
    ui.painter().text(
        team_rect.center(),
        Align2::CENTER_CENTER,
        icon::USERS,
        if in_room { solid(16.0) } else { glyph(16.0) },
        if in_room || team_hov > 0.1 { pal_color } else { m_color },
    );
    if in_room {
        let team_dot = pos2(team_rect.center().x + 7.0, team_rect.center().y - 6.5);
        ui.painter().circle_filled(team_dot, 3.5, Color32::from_rgb(96, 165, 250));
        ui.painter().circle_stroke(team_dot, 3.5, Stroke::new(1.0_f32, Color32::from_rgb(20, 21, 26)));
    }
    topbar_tooltip(&team_resp, "Listen Together");
    if team_resp.clicked() {
        out.push(Action::CheckClipboardSync);
    }
    egui::Popup::menu(&team_resp)
        .gap(6.0)
        .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
        .show(|ui| {
            let popup_frame = Frame::new()
                .fill(Color32::from_rgb(20, 22, 28))
                .stroke(Stroke::new(1.0_f32, veil(0.18)))
                .corner_radius(12.0)
                .shadow(Shadow {
                    offset: [0, 8],
                    blur: 24,
                    spread: 0,
                    color: shade(0.70),
                })
                .inner_margin(Margin::same(14));

            popup_frame.show(ui, |ui| {
                let panel_w = 310.0;
                ui.set_width(panel_w);
                let accent = pal_color;
                let red = Color32::from_rgb(244, 63, 94);

                match app.sync_mode {
                    crate::sync::SyncMode::Host | crate::sync::SyncMode::Guest => {
                        let hosting = app.sync_mode == crate::sync::SyncMode::Host;

                        // Header with status indicator
                        let (header_rect, _) = ui.allocate_exact_size(vec2(panel_w, 36.0), Sense::hover());
                        let status_dot_color = if hosting {
                            Color32::from_rgb(34, 197, 94)
                        } else {
                            Color32::from_rgb(96, 165, 250)
                        };
                        let dot_center = pos2(header_rect.left() + 10.0, header_rect.center().y);
                        ui.painter().circle_filled(dot_center, 5.0, status_dot_color);
                        ui.painter().circle_stroke(dot_center, 5.0, Stroke::new(1.0_f32, Color32::from_rgb(20, 21, 26)));

                        label(
                            ui,
                            pos2(header_rect.left() + 24.0, header_rect.center().y - 8.0),
                            Align2::LEFT_CENTER,
                            if hosting { "Broadcasting Session" } else { "Listening in Room" },
                            bold(13.0),
                            TEXT,
                            panel_w - (if app.sync_is_p2p { 110.0 } else { 30.0 }),
                        );
                        if app.sync_is_p2p {
                            let p2p_badge = Rect::from_min_size(pos2(header_rect.right() - 74.0, header_rect.center().y - 17.0), vec2(74.0, 18.0));
                            ui.painter().rect_filled(p2p_badge, 9.0, Color32::from_rgb(34, 197, 94).gamma_multiply(0.20));
                            ui.painter().text(p2p_badge.center(), Align2::CENTER_CENTER, "⚡ Direct P2P", bold(9.5), Color32::from_rgb(34, 197, 94));
                        }
                        let sub_text = if hosting {
                            if app.sync_is_p2p { "Direct P2P UDP (<15ms) active" } else { "You control playback & shared queue" }
                        } else {
                            if app.sync_is_p2p { "Direct P2P UDP (<15ms) synced" } else { "Playback is locked to host" }
                        };
                        label(
                            ui,
                            pos2(header_rect.left() + 24.0, header_rect.center().y + 8.5),
                            Align2::LEFT_CENTER,
                            sub_text,
                            sans(10.5),
                            FAINT,
                            panel_w - 30.0,
                        );
                        ui.add_space(8.0);

                        // Room code chip: click to copy instantly
                        let copied_id = Id::new("team-code-copied");
                        let copied_until = ui.ctx().data(|d| d.get_temp::<f64>(copied_id)).unwrap_or(0.0);
                        let now = ui.ctx().input(|i| i.time);
                        let copied = now < copied_until;

                        let (chip, chip_resp) = ui.allocate_exact_size(vec2(panel_w, 46.0), Sense::click());
                        let chip_hov = hover_of(ui, &chip_resp);
                        let fill = if copied {
                            accent.gamma_multiply(0.24)
                        } else {
                            accent.gamma_multiply(0.10 + 0.08 * chip_hov)
                        };
                        ui.painter().rect_filled(chip, 10.0, fill);
                        ui.painter().rect_stroke(
                            chip,
                            10.0,
                            Stroke::new(1.0_f32, accent.gamma_multiply(if chip_hov > 0.1 || copied { 0.85 } else { 0.40 })),
                            StrokeKind::Inside,
                        );

                        if copied {
                            ui.painter().text(chip.center(), Align2::CENTER_CENTER, "✓ Copied to clipboard", bold(12.5), TEXT);
                        } else {
                            label(
                                ui,
                                pos2(chip.left() + 12.0, chip.top() + 12.0),
                                Align2::LEFT_CENTER,
                                "ROOM CODE · CLICK TO COPY",
                                bold(8.5),
                                accent,
                                chip.width() - 40.0,
                            );
                            label(
                                ui,
                                pos2(chip.left() + 12.0, chip.bottom() - 14.0),
                                Align2::LEFT_CENTER,
                                &app.sync_room,
                                bold(14.0),
                                TEXT,
                                chip.width() - 48.0,
                            );
                            ui.painter().text(pos2(chip.right() - 18.0, chip.center().y), Align2::CENTER_CENTER, icon::COPY, glyph(15.0), accent);
                        }
                        if chip_resp.clicked() {
                            ui.ctx().copy_text(app.sync_room.clone());
                            ui.ctx().data_mut(|d| d.insert_temp(copied_id, now + 2.0));
                            out.push(Action::Notify("Room code copied to clipboard".to_owned()));
                        }
                        describe(&chip_resp, "Click to copy room code");
                        ui.add_space(8.0);

                        // Listeners or track status
                        if hosting {
                            let mut names: Vec<&str> = app
                                .sync_listeners
                                .values()
                                .filter(|(_, seen)| seen.elapsed() < Duration::from_secs(45))
                                .map(|(name, _)| name.as_str())
                                .collect();
                            names.sort_unstable();

                            let (l_head, _) = ui.allocate_exact_size(vec2(panel_w, 16.0), Sense::hover());
                            ui.painter().text(
                                pos2(l_head.left() + 2.0, l_head.center().y),
                                Align2::LEFT_CENTER,
                                &format!("ACTIVE LISTENERS ({})", names.len()),
                                bold(9.0),
                                FAINT,
                            );

                            if names.is_empty() {
                                let (empty_rect, _) = ui.allocate_exact_size(vec2(panel_w, 30.0), Sense::hover());
                                ui.painter().rect_filled(empty_rect, 6.0, veil(0.04));
                                ui.painter().text(
                                    pos2(empty_rect.left() + 10.0, empty_rect.center().y),
                                    Align2::LEFT_CENTER,
                                    "No one listening yet · Share code with friends",
                                    sans(11.0),
                                    MUTED,
                                );
                            } else {
                                for name in names {
                                    let (l_row, _) = ui.allocate_exact_size(vec2(panel_w, 28.0), Sense::hover());
                                    ui.painter().text(pos2(l_row.left() + 6.0, l_row.center().y), Align2::CENTER_CENTER, icon::USER, glyph(14.0), MUTED);
                                    label(ui, pos2(l_row.left() + 24.0, l_row.center().y), Align2::LEFT_CENTER, name, medium(12.0), TEXT, panel_w - 90.0);
                                    let badge = Rect::from_min_size(pos2(l_row.right() - 58.0, l_row.center().y - 9.0), vec2(54.0, 18.0));
                                    ui.painter().rect_filled(badge, 9.0, Color32::from_rgb(34, 197, 94).gamma_multiply(0.18));
                                    ui.painter().text(badge.center(), Align2::CENTER_CENTER, "Active", sans(9.5), Color32::from_rgb(34, 197, 94));
                                }
                            }
                        } else {
                            if let Some(cur) = app.saved.current.and_then(|c| app.saved.queue.get(c)) {
                                let (track_rect, _) = ui.allocate_exact_size(vec2(panel_w, 36.0), Sense::hover());
                                ui.painter().rect_filled(track_rect, 8.0, veil(0.04));
                                label(ui, pos2(track_rect.left() + 10.0, track_rect.top() + 10.0), Align2::LEFT_CENTER, &cur.title, bold(11.5), TEXT, panel_w - 20.0);
                                label(ui, pos2(track_rect.left() + 10.0, track_rect.bottom() - 10.0), Align2::LEFT_CENTER, &cur.subtitle, sans(10.0), MUTED, panel_w - 20.0);
                            }
                        }
                        ui.add_space(10.0);

                        // Leave button
                        let (leave_rect, leave_resp) = ui.allocate_exact_size(vec2(panel_w, 32.0), Sense::click());
                        let lhov = hover_of(ui, &leave_resp);
                        ui.painter().rect_filled(leave_rect, 8.0, red.gamma_multiply(0.12 + 0.12 * lhov));
                        ui.painter().rect_stroke(
                            leave_rect,
                            8.0,
                            Stroke::new(1.0_f32, red.gamma_multiply(if lhov > 0.1 { 0.85 } else { 0.45 })),
                            StrokeKind::Inside,
                        );
                        ui.painter().text(
                            leave_rect.center(),
                            Align2::CENTER_CENTER,
                            "Leave Session",
                            bold(12.0),
                            if lhov > 0.1 { TEXT } else { red },
                        );
                        describe(&leave_resp, "Leave this Listen Together session");
                        if leave_resp.clicked() {
                            out.push(Action::StopSync);
                            ui.close();
                        }
                    }
                    crate::sync::SyncMode::Disconnected => {
                        // Header: beautifully centered icon badge & typography
                        let (header_rect, _) = ui.allocate_exact_size(vec2(panel_w, 36.0), Sense::hover());
                        let icon_center = pos2(header_rect.left() + 16.0, header_rect.center().y);
                        ui.painter().circle_filled(icon_center, 15.0, accent.gamma_multiply(0.20));
                        ui.painter().text(icon_center, Align2::CENTER_CENTER, icon::USERS, solid(15.0), accent);

                        label(ui, pos2(header_rect.left() + 38.0, header_rect.center().y - 8.0), Align2::LEFT_CENTER, "Listen Together", bold(13.5), TEXT, panel_w - 44.0);
                        label(ui, pos2(header_rect.left() + 38.0, header_rect.center().y + 8.5), Align2::LEFT_CENTER, "Stream synchronized audio with friends", sans(10.5), FAINT, panel_w - 44.0);

                        ui.add_space(10.0);

                        // Host action card: sleek card matching audio device cards
                        let (card_rect, card_resp) = ui.allocate_exact_size(vec2(panel_w, 52.0), Sense::click());
                        let chov = hover_of(ui, &card_resp);
                        let card_bg = if chov > 0.05 { veil(0.06 * chov) } else { veil(0.02) };
                        ui.painter().rect_filled(card_rect, 8.0, card_bg);
                        ui.painter().rect_stroke(
                            card_rect,
                            8.0,
                            Stroke::new(1.0_f32, accent.gamma_multiply(if chov > 0.1 { 0.65 } else { 0.22 })),
                            StrokeKind::Inside,
                        );

                        // Broadcast icon badge
                        let b_icon_center = pos2(card_rect.left() + 22.0, card_rect.center().y);
                        ui.painter().circle_filled(b_icon_center, 13.0, accent.gamma_multiply(0.20));
                        ui.painter().text(b_icon_center, Align2::CENTER_CENTER, icon::BROADCAST, glyph(15.0), accent);

                        // Card text
                        let text_w = panel_w - 110.0;
                        label(ui, pos2(card_rect.left() + 44.0, card_rect.center().y - 7.5), Align2::LEFT_CENTER, "Host a Room", bold(12.5), TEXT, text_w);
                        label(ui, pos2(card_rect.left() + 44.0, card_rect.center().y + 8.5), Align2::LEFT_CENTER, "Get a shareable room code", sans(10.5), FAINT, text_w);

                        // Host pill button
                        let host_btn = Rect::from_center_size(pos2(card_rect.right() - 38.0, card_rect.center().y), vec2(56.0, 28.0));
                        ui.painter().rect_filled(host_btn, 14.0, accent.gamma_multiply(0.22 + 0.14 * chov));
                        ui.painter().rect_stroke(host_btn, 14.0, Stroke::new(1.0_f32, accent), StrokeKind::Inside);
                        ui.painter().text(host_btn.center(), Align2::CENTER_CENTER, "Host", bold(11.5), if chov > 0.1 { TEXT } else { accent });

                        describe(&card_resp, "Host a new Listen Together room");
                        if card_resp.clicked() {
                            out.push(Action::StartSyncHost(host_room_code(app)));
                        }

                        ui.add_space(10.0);

                        // Section divider with "OR JOIN WITH CODE" rule
                        let (div_rect, _) = ui.allocate_exact_size(vec2(panel_w, 16.0), Sense::hover());
                        let mid_y = div_rect.center().y;
                        let tag = "OR JOIN WITH CODE";
                        let font = bold(8.5);
                        let tag_galley = fit(ui, tag, font.clone(), FAINT, 120.0, 1);
                        let tag_w = tag_galley.size().x;
                        ui.painter().text(pos2(div_rect.left(), mid_y), Align2::LEFT_CENTER, tag, font, FAINT);
                        ui.painter().hline(
                            (div_rect.left() + tag_w + 10.0)..=div_rect.right(),
                            mid_y,
                            Stroke::new(1.0_f32, veil(0.08)),
                        );

                        ui.add_space(6.0);

                        // Join row: text field + join button perfectly aligned
                        let row_h = 36.0;
                        let (join_row, _) = ui.allocate_exact_size(vec2(panel_w, row_h), Sense::hover());
                        let btn_w = 64.0;
                        let gap = 8.0;
                        let field = Rect::from_min_max(join_row.min, pos2(join_row.right() - btn_w - gap, join_row.bottom()));
                        let join_btn = Rect::from_min_max(pos2(join_row.right() - btn_w, join_row.min.y), join_row.max);

                        let join_id = Id::new("topbar-team-join-code");
                        let mut buffer = ui.data(|d| d.get_temp::<String>(join_id)).unwrap_or_default();
                        if buffer.is_empty() {
                            if let Ok(mut cb) = arboard::Clipboard::new() {
                                if let Ok(text) = cb.get_text() {
                                    if let Some(code) = crate::app::extract_join_code(&text) {
                                        if app.sync_room != code && app.dismissed_sync_code.as_deref() != Some(&code) {
                                            buffer = code.clone();
                                            ui.data_mut(|d| d.insert_temp(join_id, buffer.clone()));
                                        }
                                    }
                                }
                            }
                        }

                        let edit = egui::TextEdit::singleline(&mut buffer)
                            .hint_text(egui::WidgetText::from("Enter join code...").color(veil(0.32)))
                            .font(medium(12.0))
                            .frame(false)
                            .margin(Margin::symmetric(10, 9));
                        let edit_resp = ui.put(field, edit);
                        let is_focused = edit_resp.has_focus();
                        let field_hov = hover_of(ui, &edit_resp);

                        ui.painter().rect_filled(field, 8.0, veil(0.06 + 0.04 * field_hov));
                        ui.painter().rect_stroke(
                            field,
                            8.0,
                            Stroke::new(1.0_f32, if is_focused { accent } else { veil(0.12 + 0.10 * field_hov) }),
                            StrokeKind::Inside,
                        );

                        if edit_resp.changed() {
                            ui.data_mut(|d| d.insert_temp(join_id, buffer.clone()));
                        }
                        let join_clicked = edit_resp.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) && !buffer.trim().is_empty();

                        let has_code = !buffer.trim().is_empty();
                        let join_resp = ui.interact(join_btn, Id::new("topbar-team-join-btn"), Sense::click());
                        let jhov = hover_of(ui, &join_resp);
                        let j_fill = if has_code {
                            accent.gamma_multiply(0.24 + 0.16 * jhov)
                        } else {
                            veil(0.04 + 0.04 * jhov)
                        };
                        let j_stroke = if has_code {
                            accent.gamma_multiply(0.85)
                        } else {
                            veil(0.12)
                        };
                        let j_text_color = if has_code {
                            if jhov > 0.1 { TEXT } else { accent }
                        } else {
                            MUTED
                        };
                        ui.painter().rect_filled(join_btn, 8.0, j_fill);
                        ui.painter().rect_stroke(join_btn, 8.0, Stroke::new(1.0_f32, j_stroke), StrokeKind::Inside);
                        ui.painter().text(join_btn.center(), Align2::CENTER_CENTER, "Join", bold(12.0), j_text_color);

                        describe(&join_resp, "Join room using the entered code");
                        if (join_resp.clicked() || join_clicked) && has_code {
                            out.push(Action::StartSyncJoin(buffer.trim().to_uppercase()));
                            ui.data_mut(|d| d.remove_temp::<String>(join_id));
                        }
                    }
                }
            });
        });
    tool_right -= 34.0;

    // Account Avatar Button (icon-only; opens the account & profiles menu)
    let acc_rect = Rect::from_center_size(pos2(tool_right - 14.0, mid), Vec2::splat(28.0));
    let acc_resp = ui.interact(acc_rect, Id::new("win-tool-account"), Sense::click());
    let acc_hov = hover_of(ui, &acc_resp);
    ui.painter().rect_filled(acc_rect, 14.0, veil(0.04 + 0.05 * acc_hov));
    let av_center = acc_rect.center();
    if let Some(ref account) = app.saved.account {
        if !account.photo.is_empty() {
            let av_rect = Rect::from_center_size(av_center, Vec2::splat(20.0));
            artwork(ui, &app.art, &account.photo, av_rect, 10.0);
        } else {
            ui.painter().circle_filled(av_center, 10.0, pal_color.gamma_multiply(0.25));
            ui.painter().text(av_center, Align2::CENTER_CENTER, icon::USER, glyph(12.0), pal_color);
        }
    } else {
        ui.painter().circle_filled(av_center, 10.0, pal_color.gamma_multiply(0.25));
        ui.painter().text(av_center, Align2::CENTER_CENTER, icon::USER, glyph(12.0), pal_color);
    }
    topbar_tooltip(&acc_resp, "Account");

    egui::Popup::menu(&acc_resp).gap(6.0).show(|ui| {
        let popup_frame = Frame::new()
            .fill(Color32::from_rgb(24, 25, 30))
            .stroke(Stroke::new(1.0_f32, veil(0.18)))
            .corner_radius(12.0)
            .shadow(Shadow {
                offset: [0, 8],
                blur: 24,
                spread: 0,
                color: shade(0.70),
            })
            .inner_margin(Margin::same(14));

        popup_frame.show(ui, |ui| {
            ui.set_width(MENU_WIDTH);
            if let Some(ref account) = app.saved.account {
                // Profile card header
                ui.horizontal(|ui| {
                    let (av_rect, _) = ui.allocate_exact_size(Vec2::splat(34.0), Sense::hover());
                    if !account.photo.is_empty() {
                        artwork(ui, &app.art, &account.photo, av_rect, 17.0);
                    } else {
                        ui.painter().circle_filled(av_rect.center(), 17.0, pal_color.gamma_multiply(0.25));
                        ui.painter().text(av_rect.center(), Align2::CENTER_CENTER, icon::USER, glyph(16.0), pal_color);
                    }
                    ui.add_space(8.0);
                    ui.vertical(|ui| {
                        label(ui, pos2(ui.cursor().left(), ui.cursor().top() + 6.0), Align2::LEFT_CENTER, &account.name, bold(13.5), TEXT, MENU_WIDTH - 54.0);
                        label(ui, pos2(ui.cursor().left(), ui.cursor().top() + 20.0), Align2::LEFT_CENTER, "YouTube Music Connected", sans(11.0), MUTED, MENU_WIDTH - 54.0);
                    });
                });
                ui.add_space(8.0);
                ui.painter().hline(ui.available_rect_before_wrap().x_range(), ui.cursor().top(), Stroke::new(1.0_f32, veil(0.12)));
                ui.add_space(8.0);

                if app.accounts.len() > 1 {
                    ui.label(RichText::new("Channels / Profiles").size(11.0).color(MUTED));
                    for channel in &app.accounts {
                        let chosen = channel.page == account.page;
                        let symbol = if chosen { icon::CHECK } else { "" };
                        let row = menu_row(ui, symbol, glyph(13.0), pal_color, &channel.name);
                        if row.clicked() && !chosen {
                            out.push(Action::SwitchAccount(channel.clone()));
                        }
                    }
                    ui.add_space(6.0);
                    ui.painter().hline(ui.available_rect_before_wrap().x_range(), ui.cursor().top(), Stroke::new(1.0_f32, veil(0.12)));
                    ui.add_space(6.0);
                }

                if menu_row(ui, icon::USER_SWITCH, glyph(14.0), TEXT, "Switch Account").clicked() {
                    out.push(Action::OpenSignIn);
                }

                ui.add_space(4.0);
                let out_id = Id::new("profile-signout-confirm");
                let out_armed = is_confirm_armed(ui, out_id);
                let (out_lbl, out_col) = if out_armed {
                    ("Confirm Log Out?", Color32::from_rgb(239, 68, 68))
                } else {
                    ("Log Out", Color32::from_rgb(239, 68, 68))
                };
                let out_resp = menu_row(ui, if out_armed { icon::CHECK } else { icon::SIGN_OUT }, glyph(14.0), out_col, out_lbl);
                if confirm_step_clicked(ui, out_id, &out_resp, out_armed) {
                    out.push(Action::SignOut);
                }
            } else {
                ui.label(RichText::new("Not Signed In").strong().color(TEXT));
                ui.label(RichText::new("Connect your Google/YouTube Music account to access your playlists, liked tracks, and personalized recommendations.").size(11.0).color(MUTED));
                ui.add_space(8.0);
                if menu_row(ui, icon::SIGN_IN, glyph(14.0), pal_color, "Sign In with YouTube Music").clicked() {
                    out.push(Action::OpenSignIn);
                }
            }
        });
    });
    tool_right -= 40.0;

    // Center draggable title area: spans from `left` to `tool_right`
    let center_rect = Rect::from_min_max(pos2(left, bar.top()), pos2(tool_right, bar.bottom()));
    let drag_resp = ui.interact(center_rect, Id::new("win-title-drag-zone"), Sense::click_and_drag());
    if drag_resp.drag_started() {
        ui.ctx().send_viewport_cmd(egui::ViewportCommand::StartDrag);
    }
    if drag_resp.double_clicked() {
        let is_max = ui.ctx().input(|i| i.viewport().maximized.unwrap_or(false));
        ui.ctx().send_viewport_cmd(egui::ViewportCommand::Maximized(!is_max));
    }
    let bg_cutout = if is_light { Color32::from_rgb(240, 241, 246) } else { panel_bg_color(&app.saved) };
    let is_playing = app.playing();
    let brand_rect = Rect::from_center_size(pos2(bar.center().x, bar.center().y), bar.size());
    paint_titlebar_brand(ui, brand_rect, app.saved.titlebar_brand, t_color, pal_color, is_playing, is_light, bg_cutout);
}

fn paint_titlebar_brand(
    ui: &Ui,
    center_rect: Rect,
    style: TitleBarBrandStyle,
    t_color: Color32,
    pal_color: Color32,
    is_playing: bool,
    is_light: bool,
    bg_cutout: Color32,
) {
    let center = center_rect.center();
    match style {
        TitleBarBrandStyle::CapsulePill => {
            let pill_size = vec2(88.0, 24.0);
            let pill_rect = Rect::from_center_size(center, pill_size);
            let pill_fill = if is_light { shade(0.05) } else { veil(0.04) };
            let pill_stroke = if is_light { shade(0.10) } else { veil(0.08) };
            ui.painter().rect_filled(pill_rect, 12.0, pill_fill);
            ui.painter().rect_stroke(pill_rect, 12.0, Stroke::new(1.0_f32, pill_stroke), StrokeKind::Inside);

            let time = ui.input(|i| i.time) as f32;
            let bars = [
                if is_playing { 3.5 + 2.5 * (time * 4.2).sin().abs() } else { 4.5 },
                if is_playing { 5.0 + 3.5 * (time * 5.1 + 1.2).sin().abs() } else { 8.0 },
                if is_playing { 3.5 + 2.5 * (time * 3.8 + 2.4).sin().abs() } else { 5.0 },
            ];

            let text_galley = ui.painter().layout_no_wrap("AURI".to_string(), bold(11.0), t_color.gamma_multiply(0.95));
            let text_w = text_galley.size().x;

            // Elements: Equalizer (3 bars = 8.2px span) -> 6px gap -> "AURI" text -> 7px gap -> Live status dot (4.4px)
            let bar_span = 8.2_f32;
            let gap1 = 6.0_f32;
            let gap2 = 7.0_f32;
            let dot_dia = 4.4_f32;
            let total_w = bar_span + gap1 + text_w + gap2 + dot_dia;
            let start_x = center.x - total_w / 2.0;

            // Dynamic audio equalizer bars
            let wave_start_x = start_x + 0.9;
            for (i, &bh) in bars.iter().enumerate() {
                let bx = wave_start_x + (i as f32 * 3.2);
                let bar_r = Rect::from_center_size(pos2(bx, center.y), vec2(1.8, bh));
                ui.painter().rect_filled(bar_r, 0.9, pal_color.gamma_multiply(0.85));
            }
            if is_playing {
                ui.ctx().request_repaint_after(Duration::from_millis(50));
            }

            // "AURI" bold text
            let text_pos = pos2(start_x + bar_span + gap1, center.y - text_galley.size().y / 2.0);
            ui.painter().galley(text_pos, text_galley, t_color.gamma_multiply(0.95));

            // Live status indicator dot
            let dot_x = start_x + bar_span + gap1 + text_w + gap2 + 2.2;
            let dot_col = if is_playing { Color32::from_rgb(52, 211, 153) } else { pal_color.gamma_multiply(0.4) };
            ui.painter().circle_filled(pos2(dot_x, center.y), 2.2, dot_col);
        }
        TitleBarBrandStyle::BrandLockup => {
            let lockup_w = 64.0;
            let left_x = center.x - lockup_w * 0.5;

            let apex_x = left_x + 8.0;
            let p1 = pos2(apex_x, center.y - 7.0);
            let p2 = pos2(apex_x - 5.5, center.y + 6.0);
            let p3 = pos2(apex_x + 5.5, center.y + 6.0);
            ui.painter().add(Shape::convex_polygon(vec![p1, p2, p3], t_color, Stroke::NONE));
            let c1 = pos2(apex_x, center.y - 2.5);
            let c2 = pos2(apex_x - 3.0, center.y + 6.0);
            let c3 = pos2(apex_x + 3.0, center.y + 6.0);
            ui.painter().add(Shape::convex_polygon(vec![c1, c2, c3], bg_cutout, Stroke::NONE));

            let wb1 = Rect::from_center_size(pos2(apex_x - 1.8, center.y + 2.5), vec2(1.2, 4.0));
            let wb2 = Rect::from_center_size(pos2(apex_x, center.y + 2.0), vec2(1.2, 5.5));
            let wb3 = Rect::from_center_size(pos2(apex_x + 1.8, center.y + 2.5), vec2(1.2, 4.0));
            ui.painter().rect_filled(wb1, 0.6, pal_color);
            ui.painter().rect_filled(wb2, 0.6, pal_color);
            ui.painter().rect_filled(wb3, 0.6, pal_color);

            ui.painter().text(
                pos2(apex_x + 9.0, center.y),
                Align2::LEFT_CENTER,
                "URI",
                bold(14.0),
                t_color,
            );
        }
        TitleBarBrandStyle::TrackedMonogram => {
            ui.painter().circle_filled(pos2(center.x - 38.0, center.y), 2.5, pal_color);
            ui.painter().text(
                pos2(center.x - 30.0, center.y),
                Align2::LEFT_CENTER,
                "A  U  R  I",
                bold(12.0),
                t_color.gamma_multiply(0.9),
            );
            let badge_rect = Rect::from_min_size(pos2(center.x + 28.0, center.y - 7.0), vec2(34.0, 14.0));
            ui.painter().rect_filled(badge_rect, 3.0, pal_color.gamma_multiply(0.15));
            ui.painter().rect_stroke(badge_rect, 3.0, Stroke::new(1.0_f32, pal_color.gamma_multiply(0.3)), StrokeKind::Inside);
            ui.painter().text(badge_rect.center(), Align2::CENTER_CENTER, "MUSIC", medium(8.5), pal_color);
        }
        TitleBarBrandStyle::SimpleText => {
            ui.painter().text(center, Align2::CENTER_CENTER, "AURI", bold(13.0), t_color.gamma_multiply(0.85));
        }
    }
}

fn paint_sidebar_brand(
    ui: &Ui,
    rect: Rect,
    style: SidebarBrandStyle,
    t_color: Color32,
    pal_color: Color32,
    m_color: Color32,
    is_playing: bool,
    is_light: bool,
    bg_cutout: Color32,
) {
    match style {
        SidebarBrandStyle::SpectrumVisualizer => {
            // Option 3 (User Favorite & Default): Large bold AURI + dynamic multi-bar equalizer spectrum!
            let text_y = rect.top() + 14.0;
            ui.painter().text(
                pos2(rect.left(), text_y),
                Align2::LEFT_CENTER,
                "AURI",
                bold(25.0),
                t_color,
            );

            let text_w = 68.0;
            let dot_x = rect.left() + text_w;
            let dot_col = if is_playing {
                Color32::from_rgb(52, 211, 153)
            } else {
                pal_color.gamma_multiply(0.45)
            };
            ui.painter().circle_filled(pos2(dot_x, text_y), 3.0, dot_col);

            let wave_y = rect.top() + 38.0;
            let time = ui.input(|i| i.time) as f32;
            let bar_count = 9;
            let bar_w = 3.2_f32;
            let bar_gap = 2.4_f32;

            for i in 0..bar_count {
                let bx = rect.left() + (i as f32 * (bar_w + bar_gap));
                let phase = i as f32 * 0.45;
                let h = if is_playing {
                    4.0 + 13.0 * ((time * 4.8 + phase).sin().abs() * 0.7 + (time * 2.2 + phase * 1.5).cos().abs() * 0.3)
                } else {
                    match i {
                        0 | 8 => 4.0,
                        1 | 7 => 7.0,
                        2 | 6 => 11.0,
                        3 | 5 => 14.0,
                        4 => 16.0,
                        _ => 8.0,
                    }
                };
                let bar_r = Rect::from_center_size(pos2(bx + bar_w * 0.5, wave_y), vec2(bar_w, h));
                let bar_shade = pal_color.gamma_multiply(0.65 + 0.35 * (i as f32 / bar_count as f32));
                ui.painter().rect_filled(bar_r, 1.2, bar_shade);
            }
            if is_playing {
                ui.ctx().request_repaint_after(Duration::from_millis(50));
            }
        }
        SidebarBrandStyle::GrandMarquee => {
            let apex_x = rect.left() + 16.0;
            let apex_y = rect.top() + 18.0;
            let p1 = pos2(apex_x, apex_y - 14.0);
            let p2 = pos2(apex_x - 12.0, apex_y + 13.0);
            let p3 = pos2(apex_x + 12.0, apex_y + 13.0);
            ui.painter().add(Shape::convex_polygon(vec![p1, p2, p3], t_color, Stroke::NONE));

            let c1 = pos2(apex_x, apex_y - 4.5);
            let c2 = pos2(apex_x - 6.0, apex_y + 13.0);
            let c3 = pos2(apex_x + 6.0, apex_y + 13.0);
            ui.painter().add(Shape::convex_polygon(vec![c1, c2, c3], bg_cutout, Stroke::NONE));

            let bars = [
                (apex_x - 3.5, 6.0_f32),
                (apex_x, 10.0_f32),
                (apex_x + 3.5, 6.0_f32),
            ];
            for (bx, bh) in bars {
                let br = Rect::from_center_size(pos2(bx, apex_y + 6.0), vec2(1.8, bh));
                ui.painter().rect_filled(br, 0.9, pal_color);
            }

            ui.painter().text(
                pos2(apex_x + 16.0, apex_y),
                Align2::LEFT_CENTER,
                "URI",
                bold(25.0),
                t_color,
            );

            let sub_y = rect.top() + 42.0;
            ui.painter().text(
                pos2(rect.left(), sub_y),
                Align2::LEFT_CENTER,
                "STUDIO EDITION",
                bold(9.0),
                pal_color.gamma_multiply(0.85),
            );
        }
        SidebarBrandStyle::SoundwaveCrest => {
            let crest_rect = Rect::from_min_size(pos2(rect.left(), rect.top() + 4.0), vec2(40.0, 40.0));
            let crest_bg = pal_color.gamma_multiply(if is_light { 0.10 } else { 0.14 });
            let crest_border = pal_color.gamma_multiply(if is_light { 0.35 } else { 0.40 });
            ui.painter().rect_filled(crest_rect, 10.0, crest_bg);
            ui.painter().rect_stroke(crest_rect, 10.0, Stroke::new(1.0_f32, crest_border), StrokeKind::Inside);

            let cx = crest_rect.center().x;
            let cy = crest_rect.center().y;
            let p1 = pos2(cx, cy - 10.0);
            let p2 = pos2(cx - 8.5, cy + 9.0);
            let p3 = pos2(cx + 8.5, cy + 9.0);
            ui.painter().add(Shape::convex_polygon(vec![p1, p2, p3], t_color, Stroke::NONE));
            let c1 = pos2(cx, cy - 3.0);
            let c2 = pos2(cx - 4.5, cy + 9.0);
            let c3 = pos2(cx + 4.5, cy + 9.0);
            ui.painter().add(Shape::convex_polygon(vec![c1, c2, c3], crest_bg, Stroke::NONE));

            let wb = Rect::from_center_size(pos2(cx, cy + 4.0), vec2(2.0, 7.0));
            ui.painter().rect_filled(wb, 1.0, pal_color);

            let tx = crest_rect.right() + 10.0;
            ui.painter().text(
                pos2(tx, cy - 8.0),
                Align2::LEFT_CENTER,
                "AURI",
                bold(20.0),
                t_color,
            );

            let pro_rect = Rect::from_min_size(pos2(tx + 54.0, cy - 15.0), vec2(26.0, 14.0));
            ui.painter().rect_filled(pro_rect, 3.0, pal_color.gamma_multiply(0.20));
            ui.painter().text(pro_rect.center(), Align2::CENTER_CENTER, "PRO", bold(8.5), pal_color);

            ui.painter().text(
                pos2(tx, cy + 10.0),
                Align2::LEFT_CENTER,
                "HIGH-FIDELITY AUDIO",
                medium(8.0),
                m_color,
            );
        }
        SidebarBrandStyle::NeonGlassShield => {
            let shield_rect = Rect::from_min_size(pos2(rect.left(), rect.top() + 6.0), vec2(36.0, 36.0));
            let shield_fill = if is_light { shade(0.04) } else { veil(0.03) };
            ui.painter().circle_filled(shield_rect.center(), 22.0, pal_color.gamma_multiply(0.12));
            ui.painter().rect_filled(shield_rect, 8.0, shield_fill);
            ui.painter().rect_stroke(shield_rect, 8.0, Stroke::new(1.2_f32, pal_color.gamma_multiply(0.70)), StrokeKind::Inside);
            ui.painter().text(shield_rect.center(), Align2::CENTER_CENTER, icon::PLAY, solid(16.0), pal_color);

            let tx = shield_rect.right() + 10.0;
            ui.painter().text(
                pos2(tx, rect.top() + 16.0),
                Align2::LEFT_CENTER,
                "A U R I",
                bold(18.0),
                t_color,
            );
            ui.painter().text(
                pos2(tx, rect.top() + 34.0),
                Align2::LEFT_CENTER,
                "IMMERSIVE DSP",
                bold(8.5),
                pal_color,
            );
        }
        SidebarBrandStyle::ClassicText => {
            label(ui, pos2(rect.left(), rect.center().y), Align2::LEFT_CENTER, "AURI", bold(22.0), t_color, 100.0);
        }
    }
}

pub fn draw(app: &mut App, ctx: &egui::Context) -> Vec<Action> {
    let mut out = Vec::new();
    let plain = |fill: Color32| Frame::new().fill(fill);
    let p_col = panel_bg_color(&app.saved);
    let b_col = base_bg_color(&app.saved);
    let pal_color = app.saved.theme_palette.color();

    ctx.data_mut(|d| d.insert_temp(Id::new("app-theme-accent"), pal_color));
    ctx.style_mut(|s| {
        s.visuals.selection.bg_fill = pal_color.gamma_multiply(0.45);
        s.visuals.text_cursor.stroke = Stroke::new(1.5_f32, pal_color);
    });

    let top_bar_h = 38.0;
    egui::TopBottomPanel::top("top_window_bar")
        .exact_height(top_bar_h)
        .show_separator_line(false)
        .frame(Frame::new().fill(if app.saved.theme_mode == ThemeMode::Light {
            Color32::from_rgb(240, 241, 246)
        } else {
            p_col
        }))
        .show(ctx, |ui| top_window_bar(app, ui, &mut out));

    if app.saved.bar_layout == BarLayout::Docked {
        let bar_frame = match app.saved.bar_backdrop {
            crate::app::PanelBackdrop::Solid => plain(p_col),
            // Unified melts the deck into the page canvas: same base, no plate.
            crate::app::PanelBackdrop::Unified => plain(b_col),
            _ => Frame::new().fill(Color32::TRANSPARENT),
        };
        egui::TopBottomPanel::bottom("player")
            .exact_height(BAR_HEIGHT)
            .show_separator_line(false)
            .frame(bar_frame)
            .show(ctx, |ui| { player_bar(app, ui, &mut out); });
    }
    let mut frame = p_col;
    let mut bar_sidebar_w = 0.0_f32;
    let mut bar_queue_w = 0.0_f32;
    if let Some(story) = app.wrap_story.clone() {
        frame = egui::CentralPanel::default()
            .frame(plain(p_col))
            .show(ctx, |ui| wrap_story_stage(app, ui, &story, &mut out))
            .inner;
    } else if app.expanded && app.now_playing().is_some() {
        frame = egui::CentralPanel::default()
            .frame(plain(p_col))
            .show(ctx, |ui| now_playing(app, ui, &mut out))
            .inner;
    } else {
        let target_sidebar_w = if app.saved.sidebar_open { SIDEBAR_WIDTH } else { 60.0 };
        let anim_sidebar_w = ctx.animate_value_with_time(Id::new("anim-sidebar-w"), target_sidebar_w, 0.22);
        bar_sidebar_w = anim_sidebar_w;
        egui::SidePanel::left("sidebar")
            .exact_width(anim_sidebar_w)
            .resizable(false)
            .show_separator_line(false)
            .frame(plain(p_col))
            .show(ctx, |ui| sidebar(app, ui, anim_sidebar_w, &mut out));
        let preview_route = app.settings_preview_open
            && matches!(
                app.route(),
                Route::Settings(SettingsTab::Discord | SettingsTab::Appearance | SettingsTab::GamingMode)
            );
        let is_gaming_preview = matches!(app.route(), Route::Settings(SettingsTab::GamingMode));
        let preview_side_w = if is_gaming_preview { 480.0_f32.min(ctx.content_rect().width() * 0.42).max(360.0) } else { QUEUE_WIDTH };
        bar_queue_w = if app.saved.queue_open { QUEUE_WIDTH } else if preview_route { preview_side_w } else { 0.0 };
        if app.saved.queue_open {
            egui::SidePanel::right("queue")
                .exact_width(QUEUE_WIDTH)
                .resizable(false)
                .show_separator_line(false)
                .frame(plain(match app.saved.queue_backdrop {
                    crate::app::PanelBackdrop::Unified => b_col,
                    // Sheer glass: the canvas behind the panel shows through.
                    crate::app::PanelBackdrop::Translucent => Color32::TRANSPARENT,
                    _ => p_col,
                }))
                .show(ctx, |ui| queue_panel(app, ui, &mut out));
        } else if preview_route {
            // The live preview and the queue share the same rail slot, so
            // opening one closes the other. The top spacer keeps the preview
            // aligned with the settings content, not the page title.
            // Gaming Mode preview gets a wider side panel to prevent congestion.
            let is_gaming_preview = matches!(app.route(), Route::Settings(SettingsTab::GamingMode));
            let side_w = if is_gaming_preview { 480.0_f32.min(ctx.content_rect().width() * 0.42).max(360.0) } else { QUEUE_WIDTH };
            let preview_w = side_w - 24.0;
            egui::SidePanel::right("settings-preview")
                .exact_width(side_w)
                .resizable(false)
                .show_separator_line(false)
                .frame(plain(b_col))
                .show(ctx, |ui| {
                    ui.add_space(156.0);
                    match app.route() {
                        Route::Settings(SettingsTab::Discord) => render_discord_preview(ui, app, &mut out, preview_w),
                        Route::Settings(SettingsTab::Appearance) => render_appearance_preview(ui, app, &mut out, preview_w),
                        Route::Settings(SettingsTab::GamingMode) => render_gaming_preview(ui, app, &mut out, preview_w),
                        _ => unreachable!(),
                    }
                });
        }
        egui::CentralPanel::default()
            .frame(plain(b_col))
            .show(ctx, |ui| content(app, ui, &mut out));

        if app.saved.queue_retractable && !app.saved.queue_open && !app.settings_preview_open {
            let screen = ctx.content_rect();
            let tab_y = screen.center().y - 28.0;
            egui::Area::new(Id::new("queue-expand-tab"))
                .order(egui::Order::Foreground)
                .fixed_pos(pos2(screen.right() - 22.0, tab_y))
                .show(ctx, |ui| {
                    let (tab_rect, resp) = ui.allocate_exact_size(vec2(22.0, 56.0), Sense::click());
                    let hover = hover_of(ui, &resp);
                    let pal_color = app.saved.theme_palette.color();
                    ui.painter().rect_filled(tab_rect, 8.0, veil(0.12 + 0.10 * hover));
                    ui.painter().rect_stroke(tab_rect, 8.0, Stroke::new(1.0_f32, veil(0.18 + 0.12 * hover)), StrokeKind::Inside);
                    ui.painter().text(tab_rect.center(), Align2::CENTER_CENTER, icon::CARET_LEFT, solid(15.0), if hover > 0.1 { pal_color } else { MUTED });
                    describe(&resp, "Expand song queue");
                    if resp.clicked() {
                        out.push(Action::ToggleQueue);
                    }
                });
        }
    }

    if app.wrap_story.is_none() && app.saved.bar_layout != BarLayout::Docked {
        let screen = ctx.content_rect();
        let center_x = (bar_sidebar_w + (screen.right() - bar_queue_w)) / 2.0;

        let (deck_w, deck_h) = if app.saved.bar_layout == BarLayout::MiniCapsule {
            (520.0_f32.min(screen.width() - bar_sidebar_w - bar_queue_w - 32.0), 56.0_f32)
        } else {
            let max_w = (screen.width() - bar_sidebar_w - bar_queue_w - 48.0).clamp(640.0, 1080.0);
            (max_w.min(screen.width() - 32.0), 80.0_f32)
        };
        let deck_bottom = screen.bottom() - 14.0;
        let deck_rect = Rect::from_center_size(pos2(center_x, deck_bottom - deck_h / 2.0), vec2(deck_w, deck_h));

        egui::Area::new(Id::new("floating-player-bar"))
            .order(egui::Order::Foreground)
            .fixed_pos(deck_rect.min)
            .show(ctx, |ui| {
                ui.scope_builder(egui::UiBuilder::new().max_rect(deck_rect), |ui| {
                    player_bar(app, ui, &mut out);
                });
            });
    }
    app.title_bar.paint(frame);
    sign_in_dialog(app, ctx, &mut out);
    update_dialog(app, ctx, &mut out);
    sync_invite_dialog(app, ctx, &mut out);
    create_playlist_dialog(app, ctx, &mut out);
    diagnostics_modal(app, ctx, &mut out);
    notice(app, ctx, &mut out);
    create_playlist_dialog(app, ctx, &mut out);
    out
}

fn fit(ui: &Ui, text: &str, font: FontId, color: Color32, width: f32, rows: usize) -> Arc<Galley> {
    crate::emoji::layout_text(
        ui,
        text,
        font,
        color,
        Align::LEFT,
        TextWrapping {
            max_width: width.max(1.0),
            max_rows: rows,
            break_anywhere: rows == 1,
            overflow_character: Some('…'),
        },
    )
}

fn label(ui: &Ui, at: Pos2, anchor: Align2, text: &str, font: FontId, color: Color32, width: f32) -> Rect {
    let galley = fit(ui, text, font, color, width, 1);
    let rect = anchor.anchor_size(at, galley.size());
    crate::emoji::paint_galley(ui.painter(), rect.min, galley, color, text);
    rect
}

fn artist_spans(item: &Item) -> Vec<(Range<usize>, &str)> {
    let subtitle = item.subtitle.as_str();
    if item.artists.is_empty() && !item.artist_id.is_empty() {
        return vec![(0..subtitle.chars().count(), &item.artist_id)];
    }
    let mut searched = 0;
    let mut spans = Vec::new();
    for (name, browse_id) in &item.artists {
        let later = subtitle[searched..].find(name.as_str()).map(|at| searched + at);
        let Some(start) = later.or_else(|| subtitle.find(name.as_str())) else {
            continue;
        };
        searched = start + name.len();
        let first = subtitle[..start].chars().count();
        spans.push((first..first + name.chars().count(), browse_id.as_str()));
    }
    spans
}

fn artist_links(ui: &Ui, out: &mut Vec<Action>, item: &Item, id: Id, origin: Pos2, galley: &Arc<Galley>) {
    if item.is_artist {
        return;
    }
    for (index, (chars, browse_id)) in artist_spans(item).into_iter().enumerate() {
        let start = crate::emoji::compacted_char_index(&item.subtitle, chars.start);
        let end = crate::emoji::compacted_char_index(&item.subtitle, chars.end);
        let edge = |at: usize| galley.pos_from_cursor(CCursor::new(at));
        let rect = Rect::from_min_max(edge(start).min, edge(end).max).translate(origin.to_vec2() + galley.rect.min.to_vec2());
        if rect.width() < 1.0 {
            continue;
        }
        let response = ui.interact(rect, id.with(index), Sense::click());
        let hover = hover_of(ui, &response);
        if hover > 0.0 {
            let clipped = ui.painter().with_clip_rect(rect);
            crate::emoji::paint_galley_override(
                &clipped,
                origin,
                galley.clone(),
                MUTED.lerp_to_gamma(TEXT, hover),
                &item.subtitle,
            );
            let line = Stroke::new(1.0_f32, TEXT.gamma_multiply(hover));
            ui.painter().hline(rect.x_range(), rect.bottom() - 1.0, line);
        }
        describe(&response, "Go to artist");
        if response.clicked() {
            out.push(Action::Go(Route::Browse(browse_id.to_owned())));
        }
    }
}

fn byline(ui: &Ui, out: &mut Vec<Action>, item: &Item, id: Id, at: Pos2, font: FontId, width: f32) -> Rect {
    let galley = fit(ui, &item.subtitle, font, MUTED, width, 1);
    let rect = Align2::LEFT_CENTER.anchor_size(at, galley.size());
    crate::emoji::paint_galley(ui.painter(), rect.min, galley.clone(), MUTED, &item.subtitle);
    artist_links(ui, out, item, id, rect.min, &galley);
    rect
}

fn paragraph(ui: &mut Ui, text: &str, font: FontId, color: Color32, rows: usize) {
    let galley = fit(ui, text, font, color, ui.available_width(), rows);
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), galley.size().y), Sense::hover());
    crate::emoji::paint_galley(ui.painter(), rect.min, galley, color, text);
}

fn eyebrow(ui: &mut Ui, text: &str, inset: f32) {
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 30.0), Sense::hover());
    let format = TextFormat {
        font_id: bold(11.0),
        color: FAINT,
        extra_letter_spacing: 1.3,
        ..TextFormat::default()
    };
    let mut job = LayoutJob::default();
    job.append(&text.to_uppercase(), 0.0, format);
    let galley = ui.painter().layout_job(job);
    ui.painter()
        .galley(pos2(rect.left() + inset, rect.center().y - galley.size().y / 2.0), galley, FAINT);
}

fn hover_of(ui: &Ui, response: &Response) -> f32 {
    ui.ctx()
        .animate_bool_with_time(response.id, response.hovered() || response.has_focus(), HOVER_TIME)
}

fn describe(response: &Response, name: &str) {
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, name));
    point_at(response);
}

fn point_at(response: &Response) {
    if response.hovered() {
        response.ctx.set_cursor_icon(egui::CursorIcon::PointingHand);
    }
}

fn icon_button(ui: &Ui, rect: Rect, id: Id, symbol: &str, font: FontId, color: Color32, hint: &str) -> Response {
    let response = ui.interact(rect, id, Sense::click());
    let hover = hover_of(ui, &response);
    let pressed = if response.is_pointer_button_down_on() { 1.0 } else { 0.0 };
    ui.painter()
        .circle_filled(rect.center(), rect.width() / 2.0 - pressed, veil(0.09 * hover));
    let tone = if color == MUTED || color == FAINT {
        color.lerp_to_gamma(TEXT, hover)
    } else {
        color
    };
    ui.painter().text(rect.center(), Align2::CENTER_CENTER, symbol, font, tone);
    describe(&response, hint);
    response.on_hover_text(hint)
}

fn text_button(ui: &Ui, right_center: Pos2, id: Id, text: &str) -> Response {
    let galley = fit(ui, text, medium(13.0), MUTED, 120.0, 1);
    let slot = Align2::RIGHT_CENTER
        .anchor_size(right_center, galley.size())
        .expand2(vec2(10.0, 6.0));
    let response = ui.interact(slot, id, Sense::click());
    let hover = hover_of(ui, &response);
    ui.painter().rect_filled(slot, 14.0, veil(0.07 * hover));
    crate::emoji::paint_galley_override(
        ui.painter(),
        slot.shrink2(vec2(10.0, 6.0)).min,
        galley,
        MUTED.lerp_to_gamma(TEXT, hover),
        text,
    );
    describe(&response, text);
    response
}

fn pill(ui: &Ui, at: Pos2, id: Id, symbol: &str, text: &str, primary: bool) -> Response {
    let accent = ui.ctx().data(|d| d.get_temp(Id::new("app-theme-accent"))).unwrap_or(ACCENT);
    let ink = if primary { contrast_text_for(accent) } else { TEXT };
    // The ink must be baked into the galley; a light accent (e.g. Monochrome)
    // fills the pill near-white and white text would vanish on it.
    let galley = fit(ui, text, bold(14.0), ink, 240.0, 1);
    let rect = Rect::from_min_size(at, vec2(galley.size().x + 62.0, 42.0));
    let response = ui.interact(rect, id, Sense::click());
    let hover = hover_of(ui, &response);
    let body = if response.is_pointer_button_down_on() {
        rect.shrink(1.0)
    } else {
        rect
    };
    let fill = if primary {
        accent.lerp_to_gamma(Color32::WHITE, 0.12 * hover)
    } else {
        veil(0.09 + 0.05 * hover)
    };
    ui.painter().rect_filled(body, 21.0, fill);
    ui.painter().text(
        pos2(rect.left() + 28.0, rect.center().y),
        Align2::CENTER_CENTER,
        symbol,
        solid(16.0),
        ink,
    );
    crate::emoji::paint_galley(
        ui.painter(),
        pos2(rect.left() + 42.0, rect.center().y - galley.size().y / 2.0),
        galley,
        ink,
        text,
    );
    describe(&response, text);
    response
}

fn artwork(ui: &Ui, art: &Art, url: &str, rect: Rect, radius: f32) {
    match art.get(ui.ctx(), url, rect.width()) {
        Some(picture) => egui::Image::from_texture((picture.id, rect.size()))
            .corner_radius(radius)
            .paint_at(ui, rect),
        None => paint_shimmer_wave(ui.painter(), ui.ctx(), rect, radius),
    }
}

fn paint_shimmer_wave(painter: &egui::Painter, ctx: &egui::Context, rect: Rect, radius: f32) {
    let minimized = ctx.input(|i| i.viewport().minimized == Some(true));
    if minimized {
        painter.rect_filled(rect, radius, RAISED);
        return;
    }
    ctx.request_repaint_after(Duration::from_millis(50));
    let time = ctx.input(|i| i.time);
    painter.rect_filled(rect, radius, RAISED);

    // Traveling wave shimmer pulse across the card
    let phase = (time * 1.2).fract() as f32;
    let wave_cx = rect.left() + (rect.width() + 100.0) * phase - 50.0;
    let wave_w = (rect.width() * 0.45).max(35.0);
    let wave_rect = Rect::from_min_max(
        pos2((wave_cx - wave_w).max(rect.left()), rect.top()),
        pos2((wave_cx + wave_w).min(rect.right()), rect.bottom()),
    );
    if wave_rect.is_positive() {
        let alpha = ((time * 3.0).sin().abs() as f32 * 0.08 + 0.08).clamp(0.04, 0.20);
        painter.rect_filled(wave_rect, radius, Color32::from_white_alpha((alpha * 255.0) as u8));
    }

    // Subtle pulsing wave equalizer bars in the center
    let pulse = (time * 4.0).sin().abs() as f32;
    let accent = ctx.data(|d| d.get_temp(Id::new("app-theme-accent"))).unwrap_or(ACCENT);
    let bar_color = accent.gamma_multiply(0.25 + 0.20 * pulse);
    let cy = rect.center().y;
    let cx = rect.center().x;
    for (i, h_factor) in [0.6, 1.0, 0.75, 0.4].iter().enumerate() {
        let x = cx + (i as f32 - 1.5) * 6.0;
        let h = (rect.height() * 0.25).min(16.0) * h_factor * (0.6 + 0.4 * pulse);
        painter.rect_filled(Rect::from_center_size(pos2(x, cy), vec2(2.5, h)), 1.25, bar_color);
    }
}

fn rotating_circular_artwork(ui: &Ui, art: &Art, url: &str, center: Pos2, radius: f32, angle: f32, pal_color: Color32) {
    if let Some(picture) = art.get(ui.ctx(), url, radius * 2.0) {
        let segments = 32;
        let mut mesh = egui::Mesh::with_texture(picture.id);
        mesh.vertices.push(egui::epaint::Vertex {
            pos: center,
            uv: pos2(0.5, 0.5),
            color: Color32::WHITE,
        });

        for i in 0..segments {
            let theta = i as f32 * std::f32::consts::TAU / segments as f32;
            let pos = pos2(center.x + radius * theta.cos(), center.y + radius * theta.sin());
            let uv_theta = theta + angle;
            let uv = pos2(0.5 + 0.5 * uv_theta.cos(), 0.5 + 0.5 * uv_theta.sin());
            mesh.vertices.push(egui::epaint::Vertex {
                pos,
                uv,
                color: Color32::WHITE,
            });
        }

        for i in 1..segments {
            mesh.indices.extend_from_slice(&[0, i as u32, (i + 1) as u32]);
        }
        mesh.indices.extend_from_slice(&[0, segments as u32, 1]);

        ui.painter().add(Shape::mesh(mesh));

        // Vinyl center spindle hole & groove rings
        ui.painter().circle_filled(center, 3.5, Color32::BLACK);
        ui.painter().circle_stroke(center, 3.5, Stroke::new(1.0_f32, veil(0.35)));
        ui.painter().circle_stroke(center, radius * 0.55, Stroke::new(1.0_f32, veil(0.08)));
        ui.painter().circle_stroke(center, radius, Stroke::new(1.0_f32, veil(0.18)));
    } else {
        ui.painter().circle_filled(center, radius, veil(0.06));
        ui.painter().text(center, Align2::CENTER_CENTER, icon::VINYL_RECORD, glyph(20.0), pal_color);
        ui.painter().circle_stroke(center, radius, Stroke::new(1.0_f32, pal_color.gamma_multiply(0.40)));
    }
}

fn inside_rounded_rect(p: Pos2, rect: Rect, r: f32) -> bool {
    if p.x < rect.left() || p.x > rect.right() || p.y < rect.top() || p.y > rect.bottom() {
        return false;
    }
    let rx = if p.x < rect.left() + r {
        rect.left() + r - p.x
    } else if p.x > rect.right() - r {
        p.x - (rect.right() - r)
    } else {
        0.0
    };
    let ry = if p.y < rect.top() + r {
        rect.top() + r - p.y
    } else if p.y > rect.bottom() - r {
        p.y - (rect.bottom() - r)
    } else {
        0.0
    };
    rx * rx + ry * ry <= r * r
}

fn get_embedded_mood_texture(ctx: &egui::Context, name: &str) -> Option<TextureHandle> {
    let bytes: &'static [u8] = match name {
        "Chill" => include_bytes!("../assets/moods/chill.jpg"),
        "Commute" => include_bytes!("../assets/moods/commute.jpg"),
        "Diwali" => include_bytes!("../assets/moods/diwali.jpg"),
        "Energize" => include_bytes!("../assets/moods/energize.jpg"),
        "Feel good" => include_bytes!("../assets/moods/feel_good.jpg"),
        "Focus" => include_bytes!("../assets/moods/focus.jpg"),
        "Gaming" => include_bytes!("../assets/moods/gaming.jpg"),
        "Party" => include_bytes!("../assets/moods/party.jpg"),
        "Romance" => include_bytes!("../assets/moods/romance.jpg"),
        "Sad" => include_bytes!("../assets/moods/sad.jpg"),
        "Sleep" => include_bytes!("../assets/moods/sleep.jpg"),
        "Workout" => include_bytes!("../assets/moods/workout.jpg"),
        _ => return None,
    };
    let id = Id::new(("embedded-mood-tex", name));
    ctx.data(|d| d.get_temp::<TextureHandle>(id)).or_else(|| {
        let img = image::load_from_memory(bytes).ok()?.to_rgba8();
        let size = [img.width() as usize, img.height() as usize];
        let color_image = ColorImage::from_rgba_unmultiplied(size, &img.into_raw());
        let handle = ctx.load_texture(format!("mood-{name}"), color_image, TextureOptions::LINEAR);
        ctx.data_mut(|d| d.insert_temp(id, handle.clone()));
        Some(handle)
    })
}

fn get_embedded_genre_texture(ctx: &egui::Context, name: &str) -> Option<TextureHandle> {
    let bytes: &'static [u8] = match name {
        "African" => include_bytes!("../assets/moods/african.jpg"),
        "Arabic" => include_bytes!("../assets/moods/arabic.jpg"),
        "Bengali" | "Gujarati" | "Hindi" | "Marathi" => include_bytes!("../assets/moods/bengali.jpg"),
        "Bhojpuri" => include_bytes!("../assets/moods/diwali.jpg"),
        "Carnatic classical" | "Classical" | "Hindustani classical" => include_bytes!("../assets/moods/focus.jpg"),
        "Country & Americana" => include_bytes!("../assets/moods/party.jpg"),
        "Dance & electronic" | "Indian pop" => include_bytes!("../assets/moods/energize.jpg"),
        "Decades" | "Kannada" | "Malayalam" => include_bytes!("../assets/moods/decades.jpg"),
        "Desi hip-hop" | "Haryanvi" | "Hip-hop" => include_bytes!("../assets/moods/commute.jpg"),
        "Devotional" => include_bytes!("../assets/moods/devotional.jpg"),
        "Family" => include_bytes!("../assets/moods/family.jpg"),
        "Folk & acoustic" => include_bytes!("../assets/moods/folk.jpg"),
        "Ghazal/sufi" => include_bytes!("../assets/moods/chill.jpg"),
        "Indian indie" | "Indie & alternative" => include_bytes!("../assets/moods/indian_indie.jpg"),
        "J-Pop" => include_bytes!("../assets/moods/jpop.jpg"),
        "Jazz" => include_bytes!("../assets/moods/jazz.jpg"),
        "K-Pop" => include_bytes!("../assets/moods/kpop.jpg"),
        "Latin" => include_bytes!("../assets/moods/latin.jpg"),
        "Metal" => include_bytes!("../assets/moods/metal.jpg"),
        _ => return None,
    };
    let id = Id::new(("embedded-genre-tex", name));
    ctx.data(|d| d.get_temp::<TextureHandle>(id)).or_else(|| {
        let img = image::load_from_memory(bytes).ok()?.to_rgba8();
        let size = [img.width() as usize, img.height() as usize];
        let color_image = ColorImage::from_rgba_unmultiplied(size, &img.into_raw());
        let handle = ctx.load_texture(format!("genre-{name}"), color_image, TextureOptions::LINEAR);
        ctx.data_mut(|d| d.insert_temp(id, handle.clone()));
        Some(handle)
    })
}

fn draw_mood_peeking_vinyl(
    ui: &Ui,
    art: &Art,
    url: &str,
    embedded_tex_id: Option<TextureId>,
    disc_center: Pos2,
    radius: f32,
    angle: f32,
    c_rect: Rect,
    rounding: f32,
    mood_color: Color32,
) {
    let bbox_min = pos2(
        (disc_center.x - radius).max(c_rect.left()),
        (disc_center.y - radius).max(c_rect.top()),
    );
    let bbox_max = pos2(
        (disc_center.x + radius).min(c_rect.right()),
        (disc_center.y + radius).min(c_rect.bottom()),
    );
    if bbox_min.x >= bbox_max.x || bbox_min.y >= bbox_max.y {
        return;
    }

    let cols = 22;
    let rows = 22;
    let cos_a = angle.cos();
    let sin_a = angle.sin();
    let fade_start = disc_center.x - radius * 0.95;
    let fade_end = disc_center.x + radius * 0.15;

    let pic_id = if let Some(tid) = embedded_tex_id {
        Some(tid)
    } else if !url.is_empty() {
        art.get(ui.ctx(), url, radius * 2.0).map(|p| p.id)
    } else {
        None
    };

    let mut mesh = if let Some(tid) = pic_id {
        egui::Mesh::with_texture(tid)
    } else {
        egui::Mesh::default()
    };

    let mut verts = Vec::with_capacity((cols + 1) * (rows + 1));
    for iy in 0..=rows {
        let ty = iy as f32 / rows as f32;
        let y = bbox_min.y + (bbox_max.y - bbox_min.y) * ty;
        for ix in 0..=cols {
            let tx = ix as f32 / cols as f32;
            let x = bbox_min.x + (bbox_max.x - bbox_min.x) * tx;
            let p = pos2(x, y);

            let d = (p - disc_center).length();
            let inside = inside_rounded_rect(p, c_rect, rounding) && d <= radius;

            let alpha = if inside {
                let fade = ((p.x - fade_start) / (fade_end - fade_start)).clamp(0.0, 1.0).powf(1.3);
                let edge_aa = ((radius - d) / 1.5).clamp(0.0, 1.0);
                fade * edge_aa
            } else {
                0.0
            };

            let rx = (p.x - disc_center.x) * cos_a - (p.y - disc_center.y) * sin_a;
            let ry = (p.x - disc_center.x) * sin_a + (p.y - disc_center.y) * cos_a;
            let uv = pos2(
                (0.5 + 0.5 * (rx / radius)).clamp(0.0, 1.0),
                (0.5 + 0.5 * (ry / radius)).clamp(0.0, 1.0),
            );

            let col = if pic_id.is_some() {
                Color32::from_white_alpha((alpha * 255.0) as u8)
            } else {
                mood_color.gamma_multiply(alpha * 0.55)
            };

            verts.push((p, uv, col, alpha > 0.001));
        }
    }

    let base_idx = mesh.vertices.len() as u32;
    for (p, uv, col, _) in &verts {
        mesh.vertices.push(egui::epaint::Vertex {
            pos: *p,
            uv: *uv,
            color: *col,
        });
    }

    let stride = (cols + 1) as u32;
    for iy in 0..rows {
        for ix in 0..cols {
            let i0 = base_idx + (iy as u32) * stride + (ix as u32);
            let i1 = i0 + 1;
            let i2 = i0 + stride;
            let i3 = i2 + 1;

            let v_idx0 = (iy * (cols + 1) + ix) as usize;
            let v_idx1 = v_idx0 + 1;
            let v_idx2 = v_idx0 + (cols + 1);
            let v_idx3 = v_idx2 + 1;

            if verts[v_idx0].3 || verts[v_idx1].3 || verts[v_idx2].3 || verts[v_idx3].3 {
                mesh.indices.extend_from_slice(&[i0, i1, i3, i0, i3, i2]);
            }
        }
    }

    let painter = ui.painter().with_clip_rect(c_rect);
    painter.add(Shape::mesh(mesh));

    // Vinyl center spindle hole (only if inside c_rect)
    if inside_rounded_rect(disc_center, c_rect, rounding) {
        painter.circle_filled(disc_center, 4.0, Color32::from_rgb(18, 19, 24));
        painter.circle_stroke(disc_center, 4.0, Stroke::new(1.0_f32, veil(0.35)));
    }
}

fn draw_tilted_artwork(
    ui: &Ui,
    art: &Art,
    url: &str,
    embedded_tex_id: Option<TextureId>,
    center: Pos2,
    size: f32,
    angle: f32,
    border_color: Option<Color32>,
) {
    let half = size * 0.5;
    let cos_a = angle.cos();
    let sin_a = angle.sin();
    let rot = |dx: f32, dy: f32| -> Pos2 {
        pos2(center.x + dx * cos_a - dy * sin_a, center.y + dx * sin_a + dy * cos_a)
    };

    let p0 = rot(-half, -half);
    let p1 = rot(half, -half);
    let p2 = rot(half, half);
    let p3 = rot(-half, half);

    let pic_id = if let Some(tid) = embedded_tex_id {
        Some(tid)
    } else if !url.is_empty() {
        art.get(ui.ctx(), url, size).map(|p| p.id)
    } else {
        None
    };

    if let Some(tid) = pic_id {
        let mut mesh = egui::Mesh::with_texture(tid);
        mesh.vertices.push(egui::epaint::Vertex { pos: p0, uv: pos2(0.0, 0.0), color: Color32::WHITE });
        mesh.vertices.push(egui::epaint::Vertex { pos: p1, uv: pos2(1.0, 0.0), color: Color32::WHITE });
        mesh.vertices.push(egui::epaint::Vertex { pos: p2, uv: pos2(1.0, 1.0), color: Color32::WHITE });
        mesh.vertices.push(egui::epaint::Vertex { pos: p3, uv: pos2(0.0, 1.0), color: Color32::WHITE });
        mesh.indices.extend_from_slice(&[0, 1, 2, 0, 2, 3]);
        ui.painter().add(Shape::mesh(mesh));
    } else {
        let mut mesh = egui::Mesh::default();
        let bg = border_color.unwrap_or(Color32::from_rgb(60, 60, 75)).gamma_multiply(0.3);
        mesh.vertices.push(egui::epaint::Vertex { pos: p0, uv: Pos2::ZERO, color: bg });
        mesh.vertices.push(egui::epaint::Vertex { pos: p1, uv: Pos2::ZERO, color: bg });
        mesh.vertices.push(egui::epaint::Vertex { pos: p2, uv: Pos2::ZERO, color: bg });
        mesh.vertices.push(egui::epaint::Vertex { pos: p3, uv: Pos2::ZERO, color: bg });
        mesh.indices.extend_from_slice(&[0, 1, 2, 0, 2, 3]);
        ui.painter().add(Shape::mesh(mesh));
    }

    if let Some(stroke_col) = border_color {
        let stroke = Stroke::new(1.2_f32, stroke_col);
        ui.painter().line_segment([p0, p1], stroke);
        ui.painter().line_segment([p1, p2], stroke);
        ui.painter().line_segment([p2, p3], stroke);
        ui.painter().line_segment([p3, p0], stroke);
    }
}

fn bars(ui: &Ui, center: Pos2, moving: bool) {
    let accent = ui.ctx().data(|d| d.get_temp(Id::new("app-theme-accent"))).unwrap_or(ACCENT);
    let time = if moving { ui.input(|input| input.time) } else { 0.9 };
    for bar in 0..3 {
        let wave = (time * (5.2 + bar as f64 * 1.9) + bar as f64 * 2.1).sin() as f32;
        let x = center.x + (bar as f32 - 1.0) * 5.0;
        let top = center.y + 7.0 - (4.0 + 5.0 * (1.0 + wave));
        ui.painter()
            .rect_filled(Rect::from_min_max(pos2(x - 1.5, top), pos2(x + 1.5, center.y + 7.0)), 1.0, accent);
    }
    if moving && ui.input(|input| input.focused) {
        ui.ctx().request_repaint_after(Duration::from_millis(66));
    }
}

fn clock(ms: u64) -> String {
    format!("{}:{:02}", ms / 60_000, ms / 1000 % 60)
}

fn menu_row(ui: &mut Ui, symbol: &str, font: FontId, tint: Color32, text: &str) -> Response {
    wide_row(ui, vec2(MENU_WIDTH, 38.0), symbol, font, tint, text)
}

fn wide_row(ui: &mut Ui, size: Vec2, symbol: &str, font: FontId, tint: Color32, text: &str) -> Response {
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    let hover = hover_of(ui, &response);
    ui.painter().rect_filled(rect, 7.0, veil(0.08 * hover));
    let tone = tint.lerp_to_gamma(TEXT, hover * 0.5);
    ui.painter()
        .text(pos2(rect.left() + 22.0, rect.center().y), Align2::CENTER_CENTER, symbol, font, tone);
    label(
        ui,
        pos2(rect.left() + 46.0, rect.center().y),
        Align2::LEFT_CENTER,
        text,
        medium(13.5),
        TEXT,
        rect.width() - 58.0,
    );
    describe(&response, text);
    response
}

fn menu_divider(ui: &mut Ui) {
    let (rect, _) = ui.allocate_exact_size(vec2(MENU_WIDTH, 11.0), Sense::hover());
    ui.painter().hline(
        rect.shrink2(vec2(8.0, 0.0)).x_range(),
        rect.center().y,
        Stroke::new(1.0_f32, veil(0.08)),
    );
}

fn song_actions(ui: &mut Ui, cx: &mut Cx, item: &Item) {
    ui.set_width(MENU_WIDTH);
    let (head, _) = ui.allocate_exact_size(vec2(MENU_WIDTH, 56.0), Sense::hover());
    let art = Rect::from_min_size(pos2(head.left() + 8.0, head.center().y - 20.0), Vec2::splat(40.0));
    artwork(ui, cx.art, cx.covers.of(item), art, 5.0);
    let (left, width) = (art.right() + 12.0, head.right() - art.right() - 20.0);
    label(
        ui,
        pos2(left, head.center().y - 9.0),
        Align2::LEFT_CENTER,
        &item.title,
        medium(13.5),
        TEXT,
        width,
    );
    label(
        ui,
        pos2(left, head.center().y + 9.0),
        Align2::LEFT_CENTER,
        &item.subtitle,
        sans(12.5),
        MUTED,
        width,
    );
    menu_divider(ui);

    let mut choice = None;
    let accent = ui.ctx().data(|d| d.get_temp(Id::new("app-theme-accent"))).unwrap_or(ACCENT);
    if menu_row(ui, icon::BROADCAST, glyph(17.0), accent, "Start radio").clicked() {
        choice = Some(Action::StartRadio(item.clone()));
    }
    if menu_row(ui, icon::ARROW_BEND_DOWN_RIGHT, glyph(17.0), MUTED, "Play next").clicked() {
        choice = Some(Action::PlayNext(item.clone()));
    }
    if menu_row(ui, icon::LIST_PLUS, glyph(17.0), MUTED, "Add to queue").clicked() {
        choice = Some(Action::Enqueue(item.clone()));
    }
    let (font, tint, text) = if cx.is_liked(item) {
        (solid(17.0), accent, "Remove from Liked songs")
    } else {
        (glyph(17.0), MUTED, "Add to Liked songs")
    };
    if menu_row(ui, icon::HEART, font, tint, text).clicked() {
        choice = Some(Action::Like(item.clone()));
    }
    if menu_row(ui, icon::THUMBS_DOWN, glyph(17.0), MUTED, "Dislike song").clicked() {
        choice = Some(Action::Dislike(item.clone()));
    }
    let is_local = crate::offline::is_local_id(&item.video_id);
    if crate::offline::is_track_offline(&item.video_id) {
        if !is_local {
            let rm_id = ui.id().with(("menu-rm-off", &item.video_id));
            let rm_armed = is_confirm_armed(ui, rm_id);
            let rm_lbl = if rm_armed { "Confirm remove offline?" } else { "Remove offline download" };
            let rm_col = if rm_armed { Color32::from_rgb(239, 68, 68) } else { Color32::from_rgb(248, 113, 113) };
            let rm_resp = menu_row(ui, if rm_armed { icon::CHECK } else { icon::TRASH }, glyph(17.0), rm_col, rm_lbl);
            if confirm_step_clicked(ui, rm_id, &rm_resp, rm_armed) {
                choice = Some(Action::RemoveOfflineTrack(item.video_id.clone()));
            }
        }
    } else if !crate::offline::is_offline_mode() && menu_row(ui, icon::DOWNLOAD_SIMPLE, glyph(17.0), MUTED, "Download for offline").clicked() {
        choice = Some(Action::DownloadSong(item.clone()));
    }
    if !is_local && menu_row(ui, icon::SHARE_NETWORK, glyph(17.0), MUTED, "Share").clicked() {
        choice = Some(Action::Share(item.clone()));
    }
    if !item.subtitle.is_empty() {
        let is_blocked = cx.blocked_artists.iter().any(|b| b.eq_ignore_ascii_case(&item.subtitle));
        let (icon_sym, tint, lbl) = if is_blocked {
            (icon::PROHIBIT, Color32::from_rgb(52, 211, 153), format!("Unblock artist ({})", item.subtitle))
        } else {
            (icon::PROHIBIT, Color32::from_rgb(239, 68, 68), format!("Block artist ({})", item.subtitle))
        };
        if menu_row(ui, icon_sym, glyph(17.0), tint, &lbl).clicked() {
            choice = Some(if is_blocked {
                Action::UnblockArtist(item.subtitle.clone())
            } else {
                Action::BlockArtist(item.subtitle.clone())
            });
        }
    }
    menu_divider(ui);
    if menu_row(ui, icon::PLUS, glyph(17.0), accent, "New playlist with song...").clicked() {
        choice = Some(Action::PromptCreatePlaylistWithSong(item.clone()));
    }
    for pl in cx.playlists {
        let already_in = pl.songs.iter().any(|s| s.video_id == item.video_id);
        let (p_icon, p_label, p_color) = if already_in {
            (icon::CHECK, format!("In: {}", pl.name), accent)
        } else {
            (icon::PLAYLIST, format!("Add to: {}", pl.name), MUTED)
        };
        if menu_row(ui, p_icon, glyph(17.0), p_color, &p_label).clicked() {
            if already_in {
                choice = Some(Action::RemoveFromPlaylist(pl.id.clone(), item.video_id.clone()));
            } else {
                choice = Some(Action::AddToPlaylist(pl.id.clone(), item.clone()));
            }
        }
    }
    if !item.artist_id.is_empty() || !item.subtitle.is_empty() || !item.album_id.is_empty() {
        menu_divider(ui);
    }
    if !is_local {
        if !item.artist_id.is_empty() {
            if menu_row(ui, icon::MICROPHONE_STAGE, glyph(17.0), MUTED, "Go to artist").clicked() {
                choice = Some(Action::Go(Route::Browse(item.artist_id.clone())));
            }
        } else if !item.subtitle.is_empty() {
            if menu_row(ui, icon::MICROPHONE_STAGE, glyph(17.0), MUTED, "Go to artist").clicked() {
                choice = Some(Action::Go(Route::Search(item.subtitle.clone())));
            }
        }
    }
    if !item.album_id.is_empty() && menu_row(ui, icon::VINYL_RECORD, glyph(17.0), MUTED, "Go to album").clicked() {
        choice = Some(Action::Go(Route::Browse(item.album_id.clone())));
    }
    if let Some(action) = choice {
        cx.out.push(action);
        ui.close();
    }
}

fn song_menu(response: &Response, cx: &mut Cx, item: &Item) {
    if item.is_song() {
        response.context_menu(|ui| song_actions(ui, cx, item));
    }
}

fn track_row(ui: &mut Ui, cx: &mut Cx, items: &[Item], index: usize, number: Option<usize>) {
    track_row_with_meta(ui, cx, items, index, number, None);
}

fn track_row_with_meta(
    ui: &mut Ui,
    cx: &mut Cx,
    items: &[Item],
    index: usize,
    number: Option<usize>,
    history_meta: Option<(Option<&str>, Action)>,
) {
    let item = &items[index];
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), ROW_HEIGHT), Sense::click());
    if !ui.is_rect_visible(rect) {
        return;
    }
    let more_slot = Rect::from_center_size(pos2(rect.right() - 24.0, rect.center().y), Vec2::splat(30.0));
    let more = item
        .is_song()
        .then(|| ui.interact(more_slot, response.id.with("more"), Sense::click()));
    let more_open = more.as_ref().is_some_and(|more| egui::Popup::menu(more).is_open());
    let more_hov = more.as_ref().is_some_and(|m| m.hovered());
    let more_clicked = more.as_ref().is_some_and(|m| m.clicked());
    let pointer_in_row = ui.input(|i| i.pointer.hover_pos().is_some_and(|pos| rect.contains(pos)));
    let engaged = pointer_in_row || response.hovered() || more_hov || response.context_menu_opened() || more_open;
    let hover = ui.ctx().animate_bool_with_time(response.id, engaged, HOVER_TIME);
    let playing = cx.is_playing(item);
    let mid = rect.center().y;
    ui.painter().rect_filled(rect, ROW_RADIUS, veil(0.06 * hover));
    if response.has_focus() {
        ui.painter()
            .rect_stroke(rect, ROW_RADIUS, Stroke::new(1.0_f32, MUTED), StrokeKind::Inside);
    }

    let mut left = rect.left() + 12.0;
    match number {
        Some(number) => {
            let slot = pos2(left + 12.0, mid);
            if playing {
                bars(ui, slot, !cx.paused);
            } else {
                ui.painter()
                    .text(slot, Align2::CENTER_CENTER, number.to_string(), sans(13.5), FAINT);
            }
            left += 40.0;
        }
        None => {
            let art = Rect::from_min_size(pos2(left, mid - 20.0), Vec2::splat(40.0));
            artwork(ui, cx.art, cx.covers.of(item), art, if item.is_artist { 20.0 } else { 5.0 });
            if playing {
                ui.painter().rect_filled(art, 5.0, shade(0.6));
                bars(ui, art.center(), !cx.paused);
            }
            left += 54.0;
        }
    }

    let mut right = rect.right() - 14.0;
    let accent = ui.ctx().data(|d| d.get_temp(Id::new("app-theme-accent"))).unwrap_or(ACCENT);
    let mut like_clicked = false;
    let mut remove_clicked = false;
    let history_time = history_meta.as_ref().and_then(|(ts, _)| *ts);
    if let Some(more) = &more {
        if hover > 0.0 {
            let lift = hover_of(ui, more);
            ui.painter().circle_filled(more_slot.center(), 15.0, veil(0.09 * lift));
            ui.painter().text(
                more_slot.center(),
                Align2::CENTER_CENTER,
                icon::DOTS_THREE,
                glyph(19.0),
                MUTED.gamma_multiply(hover).lerp_to_gamma(TEXT, lift),
            );
        }
        describe(more, "More");
        egui::Popup::menu(more).gap(4.0).show(|ui| song_actions(ui, cx, item));
        right -= 36.0;
        if let Some((_, remove_action)) = history_meta {
            if hover > 0.0 {
                let rm_slot = Rect::from_center_size(pos2(right - 14.0, mid), Vec2::splat(28.0));
                let rm_resp = icon_button(
                    ui,
                    rm_slot,
                    response.id.with("rm-hist"),
                    icon::X,
                    glyph(14.0),
                    MUTED.gamma_multiply(hover),
                    "Remove from history",
                );
                if rm_resp.clicked() {
                    remove_clicked = true;
                    cx.out.push(remove_action);
                }
            }
            right -= 32.0;
        }
        label(ui, pos2(right, mid), Align2::RIGHT_CENTER, &item.duration, sans(13.0), MUTED, 60.0);
        right -= 52.0;
        if crate::offline::is_flac_track(&item.video_id) {
            let pill_r = Rect::from_center_size(pos2(right - 18.0, mid), vec2(34.0, 16.0));
            ui.painter().rect_filled(pill_r, 4.0, Color32::from_rgb(56, 189, 248).gamma_multiply(0.18));
            ui.painter().rect_stroke(pill_r, 4.0, Stroke::new(1.0_f32, Color32::from_rgb(56, 189, 248).gamma_multiply(0.45)), StrokeKind::Inside);
            ui.painter().text(pill_r.center(), Align2::CENTER_CENTER, "FLAC", bold(8.5), Color32::from_rgb(125, 211, 252));
            let f_resp = ui.interact(pill_r, response.id.with("flac-pill"), Sense::hover());
            describe(&f_resp, "Lossless FLAC audio");
            right -= 40.0;
        }
        if crate::offline::is_track_offline(&item.video_id) {
            let is_local = crate::offline::is_local_id(&item.video_id);
            let badge_col = if is_local { accent } else { Color32::from_rgb(74, 222, 128) };
            let badge_sym = if is_local { icon::FOLDER } else { icon::ARROW_DOWN };
            let badge_rect = Rect::from_center_size(pos2(right - 10.0, mid), vec2(20.0, 20.0));
            ui.painter().circle_filled(badge_rect.center(), 9.0, badge_col.gamma_multiply(0.16));
            ui.painter().text(badge_rect.center(), Align2::CENTER_CENTER, badge_sym, glyph(10.5), badge_col);
            let b_resp = ui.interact(badge_rect, response.id.with("off-badge"), Sense::hover());
            describe(&b_resp, if is_local { "Local audio file" } else { "Available offline" });
            right -= 24.0;
        }
        let liked = cx.is_liked(item);
        if liked || hover > 0.0 {
            let slot = Rect::from_center_size(pos2(right - 14.0, mid), Vec2::splat(30.0));
            let (font, color) = if liked {
                (solid(16.0), accent)
            } else {
                (glyph(16.0), MUTED.gamma_multiply(hover))
            };
            let hint = if liked { "Remove from Liked songs" } else { "Add to Liked songs" };
            let like_resp = icon_button(ui, slot, response.id.with("like"), icon::HEART, font, color, hint);
            if like_resp.clicked() {
                like_clicked = true;
                cx.out.push(Action::Like(item.clone()));
            }
        }
        right -= 40.0;
        if let Some(ts) = history_time {
            if rect.width() > 540.0 {
                let ts_w = 136.0;
                label(ui, pos2(right - 8.0, mid), Align2::RIGHT_CENTER, ts, sans(12.0), FAINT, ts_w);
                right -= ts_w + 14.0;
            }
        }
    } else {
        ui.painter()
            .text(pos2(right - 6.0, mid), Align2::CENTER_CENTER, icon::CARET_RIGHT, glyph(14.0), FAINT);
        right -= 28.0;
    }
    if rect.width() > 700.0 && !item.extra.is_empty() {
        let column = (rect.width() * 0.24).min((right - left - 180.0).max(0.0));
        if column > 70.0 {
            label(
                ui,
                pos2(right - column, mid),
                Align2::LEFT_CENTER,
                &item.extra,
                sans(13.0),
                MUTED,
                column - 12.0,
            );
            right -= column + 20.0;
        }
    }

    let title = if playing { accent } else { TEXT };
    label(
        ui,
        pos2(left, mid - 10.0),
        Align2::LEFT_CENTER,
        &item.title,
        medium(14.0),
        title,
        right - left,
    );
    let artist = response.id.with("artist");
    byline(ui, cx.out, item, artist, pos2(left, mid + 10.0), sans(13.0), right - left);

    describe(&response, &item.title);
    if response.clicked() && !more_clicked && !like_clicked && !remove_clicked && !more_open {
        cx.activate(items, index);
    }
    song_menu(&response, cx, item);
}

fn card(ui: &Ui, cx: &mut Cx, items: &[Item], index: usize, cell: Rect, id: Id) {
    let item = &items[index];
    let accent = ui.ctx().data(|d| d.get_temp(Id::new("app-theme-accent"))).unwrap_or(ACCENT);
    let response = ui.interact(cell, id, Sense::click());
    let hover = ui.ctx().animate_bool_with_time(
        id,
        response.hovered() || response.has_focus() || response.context_menu_opened(),
        0.14,
    );
    let playing = cx.is_playing(item);
    let art = Rect::from_min_size(cell.min, Vec2::splat(cell.width()));
    let radius = if item.is_artist { art.width() / 2.0 } else { ART_RADIUS };
    artwork(ui, cx.art, cx.covers.of(item), art, radius);
    if hover > 0.0 || playing {
        let lit = if playing { 1.0 } else { hover };
        ui.painter().rect_filled(art, radius, shade(0.28 * lit));
        if item.is_song() {
            let badge = pos2(art.right() - 32.0, art.bottom() - 26.0 - 6.0 * lit);
            ui.painter().circle_filled(badge, 22.0, accent.gamma_multiply(lit));
            let symbol = if playing && !cx.paused { icon::PAUSE } else { icon::PLAY };
            let icon_color = contrast_text_for(accent);
            ui.painter()
                .text(badge, Align2::CENTER_CENTER, symbol, solid(19.0), icon_color.gamma_multiply(lit));
        }
    }
    if response.has_focus() {
        ui.painter().rect_stroke(art, radius, Stroke::new(1.5_f32, TEXT), StrokeKind::Inside);
    }
    let title = if playing { accent } else { TEXT };
    label(
        ui,
        pos2(cell.left(), art.bottom() + 22.0),
        Align2::LEFT_CENTER,
        &item.title,
        medium(14.0),
        title,
        cell.width(),
    );
    let below = pos2(cell.left(), art.bottom() + 42.0);
    byline(ui, cx.out, item, id.with("artist"), below, sans(13.0), cell.width());
    describe(&response, &item.title);
    if response.clicked() {
        cx.activate(items, index);
    }
    song_menu(&response, cx, item);
}

fn compact(ui: &Ui, cx: &mut Cx, items: &[Item], index: usize, cell: Rect, id: Id) {
    let item = &items[index];
    let accent = ui.ctx().data(|d| d.get_temp(Id::new("app-theme-accent"))).unwrap_or(ACCENT);
    let response = ui.interact(cell, id, Sense::click());
    let hover = ui.ctx().animate_bool_with_time(
        id,
        response.hovered() || response.has_focus() || response.context_menu_opened(),
        HOVER_TIME,
    );
    let playing = cx.is_playing(item);
    ui.painter().rect_filled(cell, ROW_RADIUS, veil(0.06 * hover));
    let art = Rect::from_min_size(pos2(cell.left() + 8.0, cell.center().y - 24.0), Vec2::splat(48.0));
    artwork(ui, cx.art, cx.covers.of(item), art, if item.is_artist { 24.0 } else { 6.0 });
    if playing {
        ui.painter().rect_filled(art, 6.0, shade(0.6));
        bars(ui, art.center(), !cx.paused);
    }
    let (left, width) = (art.right() + 14.0, cell.right() - art.right() - 26.0);
    let title = if playing { accent } else { TEXT };
    label(
        ui,
        pos2(left, cell.center().y - 10.0),
        Align2::LEFT_CENTER,
        &item.title,
        medium(14.0),
        title,
        width,
    );
    let below = pos2(left, cell.center().y + 10.0);
    byline(ui, cx.out, item, id.with("artist"), below, sans(13.0), width);
    describe(&response, &item.title);
    if response.clicked() {
        cx.activate(items, index);
    }
    song_menu(&response, cx, item);
}

fn columns(width: f32, minimum: f32, gap: f32) -> (usize, f32) {
    let count = (((width + gap) / (minimum + gap)).floor() as usize).max(1);
    (count, ((width - gap * (count - 1) as f32) / count as f32).floor())
}

fn grid(ui: &mut Ui, count: usize, columns: usize, cell: Vec2, gap: Vec2, mut paint: impl FnMut(&Ui, usize, Rect)) {
    let rows = count.div_ceil(columns);
    let height = rows as f32 * cell.y + rows.saturating_sub(1) as f32 * gap.y;
    let (area, _) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover());
    for index in 0..count {
        let offset = vec2(
            (index % columns) as f32 * (cell.x + gap.x),
            (index / columns) as f32 * (cell.y + gap.y),
        );
        let rect = Rect::from_min_size(area.min + offset, cell);
        if ui.is_rect_visible(rect) {
            paint(ui, index, rect);
        }
    }
}

fn section_view(ui: &mut Ui, cx: &mut Cx, title: &str, layout: Layout, items: &[Item], id: Id, numbered: bool) {
    let width = ui.available_width();
    let (cards, card_width) = columns(width, CARD_MIN, CARD_GAP);
    let (cells, cell_width) = columns(width, COMPACT_MIN, 12.0);
    let visible = match layout {
        Layout::Cards => cards,
        Layout::Compact => cells * COMPACT_ROWS,
        Layout::Tracks | Layout::Top => usize::MAX,
    };
    let foldable = items.len() > visible;
    let mut open = ui.data(|data| data.get_temp::<bool>(id)).unwrap_or(false);
    if !title.is_empty() || foldable {
        let (row, _) = ui.allocate_exact_size(vec2(width, 32.0), Sense::hover());
        label(ui, row.left_center(), Align2::LEFT_CENTER, title, bold(20.0), TEXT, width - 120.0);
        if foldable {
            let text = if open { "Show less" } else { "Show all" };
            if text_button(ui, row.right_center(), id.with("fold"), text).clicked() {
                open = !open;
                ui.data_mut(|data| data.insert_temp(id, open));
            }
        }
        ui.add_space(12.0);
    }
    let shown = if open { items.len() } else { items.len().min(visible) };
    match layout {
        Layout::Cards => {
            let cell = vec2(card_width, card_width + CARD_TEXT);
            grid(ui, shown, cards, cell, vec2(CARD_GAP, 14.0), |ui, index, rect| {
                card(ui, cx, items, index, rect, id.with(index))
            });
        }
        Layout::Compact => {
            let is_quick_picks = title.eq_ignore_ascii_case("quick picks") || title == QUICK_PICKS;
            if is_quick_picks {
                let pad_x = 10.0;
                let pad_y = 10.0;
                let inner_w = width - pad_x * 2.0;
                let (inner_cells, inner_cell_width) = columns(inner_w, COMPACT_MIN, 12.0);
                let rows = (shown + inner_cells.max(1) - 1) / inner_cells.max(1);
                let total_h = rows as f32 * 64.0 + (rows.saturating_sub(1)) as f32 * 2.0 + pad_y * 2.0;
                let (box_rect, _) = ui.allocate_exact_size(vec2(width, total_h), Sense::hover());
                ui.painter().rect_filled(box_rect, 14.0, veil(0.04));
                ui.painter().rect_stroke(box_rect, 14.0, Stroke::new(1.0_f32, veil(0.08)), StrokeKind::Inside);
                let cell = vec2(inner_cell_width, 64.0);
                let start = box_rect.min + vec2(pad_x, pad_y);
                for index in 0..shown {
                    let col = index % inner_cells.max(1);
                    let row = index / inner_cells.max(1);
                    let x = start.x + col as f32 * (inner_cell_width + 12.0);
                    let y = start.y + row as f32 * (64.0 + 2.0);
                    let rect = Rect::from_min_size(pos2(x, y), cell);
                    compact(ui, cx, items, index, rect, id.with(index));
                }
            } else {
                let cell = vec2(cell_width, 64.0);
                grid(ui, shown, cells, cell, vec2(12.0, 2.0), |ui, index, rect| {
                    compact(ui, cx, items, index, rect, id.with(index))
                });
            }
        }
        Layout::Tracks => {
            for index in 0..shown {
                track_row(ui, cx, items, index, numbered.then_some(index + 1));
            }
        }
        Layout::Top => {
            top_result(ui, cx, items, id);
            for index in 1..shown {
                track_row(ui, cx, items, index, None);
            }
        }
    }
}

fn top_result(ui: &mut Ui, cx: &mut Cx, items: &[Item], id: Id) {
    let item = &items[0];
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), 128.0), Sense::click());
    let hover = hover_of(ui, &response);
    ui.painter().rect_filled(rect, 12.0, veil(0.045 + 0.035 * hover));
    let art = Rect::from_min_size(rect.min + vec2(16.0, 16.0), Vec2::splat(96.0));
    artwork(ui, cx.art, cx.covers.of(item), art, if item.is_artist { 48.0 } else { ART_RADIUS });
    let left = art.right() + 22.0;
    let width = rect.right() - left - 150.0;
    label(
        ui,
        pos2(left, rect.center().y - 16.0),
        Align2::LEFT_CENTER,
        &item.title,
        display(38.0),
        TEXT,
        width,
    );
    let below = pos2(left, rect.center().y + 20.0);
    byline(ui, cx.out, item, id.with("artist"), below, sans(14.0), width);
    let (symbol, text) = if item.is_song() {
        (icon::PLAY, "Play")
    } else {
        (icon::CARET_RIGHT, "Open")
    };
    let button = pill(
        ui,
        pos2(rect.right() - 128.0, rect.center().y - 21.0),
        id.with("top"),
        symbol,
        text,
        item.is_song(),
    );
    describe(&response, &item.title);
    if response.clicked() || button.clicked() {
        cx.activate(items, 0);
    }
    song_menu(&response, cx, item);
    ui.add_space(8.0);
}

/// Paints a 2x2 cover mosaic from real track thumbnails, replacing the baked
/// composite YouTube serves for playlists (which contains placeholder tiles
/// for tracks whose artwork is unavailable).
fn paint_hero_mosaic(ui: &Ui, art: &Art, cells: &[String], rect: Rect) {
    fn tile(ui: &Ui, art: &Art, url: &str, cell: Rect, nw: u8, ne: u8, sw: u8, se: u8) {
        match art.get(ui.ctx(), url, cell.width()) {
            Some(picture) => egui::Image::from_texture((picture.id, cell.size()))
                .corner_radius(egui::CornerRadius { nw, ne, sw, se })
                .paint_at(ui, cell),
            None => paint_shimmer_wave(ui.painter(), ui.ctx(), cell, 0.0),
        }
    }
    let r: u8 = 12;
    let half_w = rect.width() / 2.0;
    let half_h = rect.height() / 2.0;
    match cells.len() {
        2 => {
            let left = Rect::from_min_max(rect.min, pos2(rect.left() + half_w, rect.bottom()));
            let right = Rect::from_min_max(pos2(rect.left() + half_w, rect.top()), rect.max);
            tile(ui, art, &cells[0], left, r, 0, r, 0);
            tile(ui, art, &cells[1], right, 0, r, 0, r);
        }
        3 => {
            let tl = Rect::from_min_max(rect.min, pos2(rect.left() + half_w, rect.top() + half_h));
            let tr = Rect::from_min_max(pos2(rect.left() + half_w, rect.top()), pos2(rect.right(), rect.top() + half_h));
            let bottom = Rect::from_min_max(pos2(rect.left(), rect.top() + half_h), rect.max);
            tile(ui, art, &cells[0], tl, r, 0, 0, 0);
            tile(ui, art, &cells[1], tr, 0, r, 0, 0);
            tile(ui, art, &cells[2], bottom, 0, 0, r, r);
        }
        _ => {
            let tl = Rect::from_min_max(rect.min, pos2(rect.left() + half_w, rect.top() + half_h));
            let tr = Rect::from_min_max(pos2(rect.left() + half_w, rect.top()), pos2(rect.right(), rect.top() + half_h));
            let bl = Rect::from_min_max(pos2(rect.left(), rect.top() + half_h), pos2(rect.left() + half_w, rect.bottom()));
            let br = Rect::from_min_max(pos2(rect.left() + half_w, rect.top() + half_h), rect.max);
            tile(ui, art, &cells[0], tl, r, 0, 0, 0);
            tile(ui, art, &cells[1], tr, 0, r, 0, 0);
            tile(ui, art, &cells[2], bl, 0, 0, r, 0);
            tile(ui, art, &cells[3], br, 0, 0, 0, r);
        }
    }
}

struct HeroDownload {
    id: String,
    title: String,
    author: String,
    art_url: String,
    is_album: bool,
    off_done: usize,
    off_total: usize,
    is_downloading: bool,
}

struct HeroMenu<'a> {
    songs: &'a [Item],
    find_key: Id,
    pinned: Option<bool>,
    allow_share: bool,
    download: Option<HeroDownload>,
}

fn playlist_menu_actions(ui: &mut Ui, cx: &mut Cx, header: &Item, menu: &HeroMenu<'_>) {
    ui.set_width(MENU_WIDTH);
    let accent = ui.ctx().data(|d| d.get_temp(Id::new("app-theme-accent"))).unwrap_or(ACCENT);
    let mut choice: Option<Action> = None;
    let mut close = false;
    let has_songs = menu.songs.iter().any(Item::is_song);

    if has_songs && menu_row(ui, icon::SHUFFLE, glyph(17.0), accent, "Shuffle play").clicked() {
        choice = Some(Action::ShufflePlay(menu.songs.to_vec()));
    }
    if menu_row(ui, icon::MAGNIFYING_GLASS, glyph(17.0), MUTED, "Find in playlist").clicked() {
        ui.ctx().data_mut(|d| {
            d.insert_temp(menu.find_key.with("open"), true);
            d.insert_temp(menu.find_key.with("focus"), true);
        });
        close = true;
    }
    if let Some(seed) = menu.songs.iter().find(|s| s.is_song()) {
        if menu_row(ui, icon::BROADCAST, glyph(17.0), accent, "Start mix").clicked() {
            choice = Some(Action::StartRadio(seed.clone()));
        }
    }
    if has_songs && menu_row(ui, icon::ARROW_BEND_DOWN_RIGHT, glyph(17.0), MUTED, "Play next").clicked() {
        choice = Some(Action::PlayNextBatch(menu.songs.to_vec()));
    }
    if has_songs && menu_row(ui, icon::LIST_PLUS, glyph(17.0), MUTED, "Add to queue").clicked() {
        choice = Some(Action::EnqueueBatch(menu.songs.to_vec()));
    }
    if menu.allow_share || menu.pinned.is_some() {
        menu_divider(ui);
    }
    if menu.allow_share && menu_row(ui, icon::SHARE_NETWORK, glyph(17.0), MUTED, "Share").clicked() {
        choice = Some(Action::Share(header.clone()));
    }
    if let Some(is_pinned) = menu.pinned {
        let (pin_font, pin_tint, pin_label) = if is_pinned {
            (solid(17.0), accent, "Unpin from Listen again")
        } else {
            (glyph(17.0), MUTED, "Pin to Listen again")
        };
        if menu_row(ui, icon::PUSH_PIN, pin_font, pin_tint, pin_label).clicked() {
            choice = Some(Action::Pin(header.clone()));
        }
    }

    if let Some(action) = choice {
        cx.out.push(action);
        close = true;
    }
    if close {
        ui.close();
    }
}

fn playlist_find_bar(ui: &mut Ui, key: Id) -> String {
    let open_id = key.with("open");
    let query_id = key.with("query");
    let focus_id = key.with("focus");
    let is_open = ui.data(|d| d.get_temp::<bool>(open_id).unwrap_or(false));
    if !is_open {
        return String::new();
    }

    let mut query = ui.data(|d| d.get_temp::<String>(query_id).unwrap_or_default());
    let wants_focus = ui.data(|d| d.get_temp::<bool>(focus_id).unwrap_or(false));
    if wants_focus {
        ui.data_mut(|d| d.insert_temp(focus_id, false));
    }

    let width = ui.available_width().min(420.0);
    let (bar_rect, _) = ui.allocate_exact_size(vec2(width, 36.0), Sense::hover());
    ui.painter().rect_filled(bar_rect, 18.0, veil(0.05));
    ui.painter().rect_stroke(bar_rect, 18.0, Stroke::new(1.0_f32, veil(0.09)), StrokeKind::Inside);
    ui.painter().text(
        pos2(bar_rect.left() + 16.0, bar_rect.center().y),
        Align2::CENTER_CENTER,
        icon::MAGNIFYING_GLASS,
        glyph(14.0),
        MUTED,
    );
    let inner = Rect::from_min_max(
        pos2(bar_rect.left() + 34.0, bar_rect.top()),
        pos2(bar_rect.right() - 32.0, bar_rect.bottom()),
    );
    ui.scope_builder(
        UiBuilder::new()
            .max_rect(inner)
            .layout(egui::Layout::left_to_right(Align::Center)),
        |ui| {
            let te = egui::TextEdit::singleline(&mut query)
                .id(key.with("input"))
                .frame(false)
                .margin(Margin::ZERO)
                .font(sans(13.0))
                .text_color(TEXT)
                .hint_text(RichText::new("Find in playlist...").color(FAINT))
                .desired_width(inner.width());
            let resp = ui.add(te);
            if wants_focus {
                resp.request_focus();
            }
            if resp.changed() {
                ui.data_mut(|d| d.insert_temp(query_id, query.clone()));
            }
            if resp.has_focus() && ui.input(|i| i.key_pressed(Key::Escape)) {
                ui.data_mut(|d| {
                    d.insert_temp(query_id, String::new());
                    d.insert_temp(open_id, false);
                });
                query.clear();
            }
        },
    );
    let close_rect = Rect::from_center_size(pos2(bar_rect.right() - 16.0, bar_rect.center().y), Vec2::splat(22.0));
    let hint = if query.is_empty() { "Close search" } else { "Clear search" };
    if icon_button(ui, close_rect, key.with("close"), icon::X, glyph(12.0), MUTED, hint).clicked() {
        if query.is_empty() {
            ui.data_mut(|d| d.insert_temp(open_id, false));
        } else {
            query.clear();
            ui.data_mut(|d| d.insert_temp(query_id, String::new()));
        }
    }
    query.trim().to_lowercase()
}

fn item_matches_query(item: &Item, query_lower: &str) -> bool {
    if query_lower.is_empty() {
        return true;
    }
    item.title.to_lowercase().contains(query_lower)
        || item.subtitle.to_lowercase().contains(query_lower)
        || item.extra.to_lowercase().contains(query_lower)
}

fn hero(
    ui: &mut Ui,
    cx: &mut Cx,
    item: &Item,
    symbol: Option<&str>,
    playable: bool,
    pinned: Option<bool>,
    mosaic: &[String],
    menu: Option<HeroMenu<'_>>,
) -> bool {
    let accent = ui.ctx().data(|d| d.get_temp(Id::new("app-theme-accent"))).unwrap_or(ACCENT);
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), HERO_ART), Sense::hover());
    let art = Rect::from_min_size(rect.min, Vec2::splat(HERO_ART));
    match symbol {
        Some(symbol) => {
            ui.painter().rect_filled(art, 12.0, veil(0.06));
            ui.painter().text(art.center(), Align2::CENTER_CENTER, symbol, solid(84.0), accent);
        }
        None => {
            if !item.is_artist && mosaic.len() >= 2 {
                paint_hero_mosaic(ui, cx.art, mosaic, art);
            } else {
                artwork(ui, cx.art, &item.thumb, art, if item.is_artist { HERO_ART / 2.0 } else { 12.0 });
            }
        }
    }
    let left = art.right() + 30.0;
    let width = (rect.right() - left).max(120.0);
    let mut bottom = rect.bottom();

    let mut at = pos2(left, bottom - 42.0);
    let mut play_clicked = false;
    if playable {
        let play = pill(ui, at, ui.id().with("hero-play"), icon::PLAY, "Play", true);
        at.x = play.rect.right() + 10.0;
        play_clicked = play.clicked();
    }
    if let Some(pinned) = pinned {
        let slot = Rect::from_min_size(at, Vec2::splat(42.0));
        let (font, color, hint) = if pinned {
            (solid(19.0), accent, "Remove from library")
        } else {
            (glyph(19.0), MUTED, "Save to library")
        };
        if icon_button(ui, slot, ui.id().with("hero-pin"), icon::BOOKMARK_SIMPLE, font, color, hint).clicked() {
            cx.out.push(Action::Pin(item.clone()));
        }
        at.x = slot.right() + 10.0;
    }
    if let Some(menu) = menu {
        if let Some(dl) = &menu.download {
            let dl_slot = Rect::from_min_size(at, Vec2::splat(42.0));
            let all_done = dl.off_total > 0 && dl.off_done == dl.off_total;
            if all_done {
                let resp = ui.interact(dl_slot, ui.id().with("hero-dl-done"), Sense::hover());
                ui.painter().text(
                    dl_slot.center(),
                    Align2::CENTER_CENTER,
                    icon::CHECK,
                    bold(19.0),
                    Color32::from_rgb(74, 222, 128),
                );
                describe(&resp, &format!("Downloaded offline ({}/{})", dl.off_done, dl.off_total));
            } else if dl.is_downloading {
                ui.ctx().request_repaint();
                let t = ui.input(|i| i.time) as f32;
                let center = dl_slot.center();
                let r = 11.5;
                let a0 = t * 5.0;
                let sweep = std::f32::consts::PI * 1.25;
                let segs = 18;
                let pts: Vec<Pos2> = (0..=segs)
                    .map(|k| {
                        let a = a0 + (k as f32 / segs as f32) * sweep;
                        pos2(center.x + a.cos() * r, center.y + a.sin() * r)
                    })
                    .collect();
                ui.painter().add(egui::Shape::line(pts, Stroke::new(1.8_f32, accent)));
                let bounce_y = (t * 6.0).sin() * 1.8;
                ui.painter().text(
                    pos2(center.x, center.y + bounce_y),
                    Align2::CENTER_CENTER,
                    icon::ARROW_DOWN,
                    glyph(13.5),
                    accent,
                );
                let resp = ui.interact(dl_slot, ui.id().with("hero-dl-busy"), Sense::hover());
                let hint = if dl.off_done > 0 {
                    format!("Downloading ({}/{})...", dl.off_done, dl.off_total)
                } else {
                    "Downloading playlist...".to_owned()
                };
                describe(&resp, &hint);
            } else {
                let hint = if dl.off_done > 0 {
                    format!("Download remaining ({}/{})", dl.off_done, dl.off_total)
                } else {
                    format!("Download all ({})", dl.off_total)
                };
                if icon_button(
                    ui,
                    dl_slot,
                    ui.id().with("hero-dl"),
                    icon::ARROW_DOWN,
                    glyph(19.0),
                    MUTED,
                    &hint,
                )
                .clicked()
                {
                    cx.out.push(Action::DownloadPlaylist {
                        id: dl.id.clone(),
                        title: dl.title.clone(),
                        author: dl.author.clone(),
                        art_url: dl.art_url.clone(),
                        is_album: dl.is_album,
                        items: menu.songs.to_vec(),
                    });
                }
            }
            at.x = dl_slot.right() + 6.0;
        }
        let more_slot = Rect::from_min_size(at, Vec2::splat(42.0));
        let more_resp = icon_button(
            ui,
            more_slot,
            ui.id().with("hero-more"),
            icon::DOTS_THREE_VERTICAL,
            glyph(19.0),
            MUTED,
            "More options",
        );
        egui::Popup::menu(&more_resp)
            .gap(6.0)
            .show(|ui| playlist_menu_actions(ui, cx, item, &menu));
    } else if symbol.is_none() {
        let share = Rect::from_min_size(at, Vec2::splat(42.0));
        if icon_button(
            ui,
            share,
            ui.id().with("hero-share"),
            icon::SHARE_NETWORK,
            glyph(19.0),
            MUTED,
            "Copy link",
        )
        .clicked()
        {
            cx.out.push(Action::Share(item.clone()));
        }
    }
    bottom -= 60.0;

    for (text, font, color) in [(&item.subtitle, sans(14.0), MUTED), (&item.extra, medium(15.0), TEXT)] {
        if !text.is_empty() {
            let line = label(ui, pos2(left, bottom), Align2::LEFT_BOTTOM, text, font, color, width);
            bottom = line.top() - 5.0;
        }
    }
    let size = match item.title.chars().count() {
        0..=16 => 68.0,
        17..=34 => 50.0,
        _ => 38.0,
    };
    let title = fit(ui, &item.title, display(size), TEXT, width, 2);
    crate::emoji::paint_galley(ui.painter(), pos2(left, bottom - title.size().y), title, TEXT, &item.title);
    play_clicked
}

fn skeleton(ui: &mut Ui) {
    let pulse = veil(0.05 + 0.025 * (ui.input(|input| input.time) * 3.2).sin() as f32);
    ui.ctx().request_repaint_after(Duration::from_millis(60));
    let (count, side) = columns(ui.available_width(), CARD_MIN, CARD_GAP);
    for _ in 0..2 {
        let (heading, _) = ui.allocate_exact_size(vec2(ui.available_width(), 32.0), Sense::hover());
        ui.painter()
            .rect_filled(Rect::from_min_size(heading.min + vec2(0.0, 5.0), vec2(190.0, 22.0)), 6.0, pulse);
        ui.add_space(12.0);
        grid(
            ui,
            count,
            count,
            vec2(side, side + CARD_TEXT),
            vec2(CARD_GAP, 0.0),
            |ui, _, cell| {
                ui.painter()
                    .rect_filled(Rect::from_min_size(cell.min, Vec2::splat(side)), ART_RADIUS, pulse);
                ui.painter().rect_filled(
                    Rect::from_min_size(cell.min + vec2(0.0, side + 14.0), vec2(side * 0.7, 13.0)),
                    4.0,
                    pulse,
                );
                ui.painter().rect_filled(
                    Rect::from_min_size(cell.min + vec2(0.0, side + 35.0), vec2(side * 0.45, 12.0)),
                    4.0,
                    pulse,
                );
            },
        );
        ui.add_space(32.0);
    }
}

fn message(ui: &mut Ui, symbol: &str, title: &str, hint: &str) -> Rect {
    ui.add_space(72.0);
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 132.0), Sense::hover());
    let center = rect.center_top();
    ui.painter().circle_filled(center + vec2(0.0, 34.0), 34.0, veil(0.06));
    ui.painter()
        .text(center + vec2(0.0, 34.0), Align2::CENTER_CENTER, symbol, glyph(30.0), MUTED);
    label(
        ui,
        center + vec2(0.0, 92.0),
        Align2::CENTER_CENTER,
        title,
        bold(18.0),
        TEXT,
        rect.width(),
    );
    label(
        ui,
        center + vec2(0.0, 118.0),
        Align2::CENTER_CENTER,
        hint,
        sans(14.0),
        MUTED,
        rect.width(),
    );
    rect
}

fn local(ui: &mut Ui, cx: &mut Cx, title: &str, symbol: &str, items: &[Item], empty: [&str; 2], clearable: bool) {
    let count = if items.len() == 1 {
        "1 song".to_owned()
    } else {
        format!("{} songs", items.len())
    };
    let header = Item {
        title: title.to_owned(),
        subtitle: count,
        ..Item::default()
    };
    let play_row_end = pos2(ui.max_rect().right(), ui.cursor().top() + HERO_ART - 21.0);
    if hero(ui, cx, &header, Some(symbol), !items.is_empty(), None, &[], None) {
        cx.out.push(Action::Play(items.to_vec(), 0));
    }
    if clearable && !items.is_empty() && text_button(ui, play_row_end, ui.id().with("clear"), "Clear history").clicked() {
        cx.out.push(Action::ClearHistory);
    }
    ui.add_space(28.0);
    if items.is_empty() {
        message(ui, symbol, empty[0], empty[1]);
    }
    for index in 0..items.len() {
        track_row(ui, cx, items, index, None);
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum HistoryDayBucket {
    Today,
    Yesterday,
    ThisWeek,
    Older,
    Earlier,
}

impl HistoryDayBucket {
    fn title(self) -> &'static str {
        match self {
            Self::Today => "TODAY",
            Self::Yesterday => "YESTERDAY",
            Self::ThisWeek => "EARLIER THIS WEEK",
            Self::Older => "OLDER",
            Self::Earlier => "EARLIER",
        }
    }
}

/// Howard Hinnant's civil-from-days conversion (days since 1970-01-01 -> (year, month 1..=12, day 1..=31)).
fn civil_from_days(z: i64) -> (i32, u32, u32) {
    let z = z + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = (z - era * 146097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = (yoe as i64) + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = (y + if m <= 2 { 1 } else { 0 }) as i32;
    (year, m as u32, d as u32)
}

/// Converts a civil date (year, month 1..=12, day 1..=31) to days since 1970-01-01.
fn days_from_civil(y: i32, m: u32, d: u32) -> i64 {
    let y = y as i64 - if m <= 2 { 1 } else { 0 };
    let m = m as i64;
    let d = d as i64;
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let doy = (153 * (m + if m > 2 { -3 } else { 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}

fn local_utc_offset_secs() -> i64 {
    #[cfg(windows)]
    {
        use std::mem::MaybeUninit;
        use windows_sys::Win32::Foundation::SYSTEMTIME;
        use windows_sys::Win32::System::SystemInformation::{GetLocalTime, GetSystemTime};
        unsafe {
            let mut local = MaybeUninit::<SYSTEMTIME>::zeroed();
            let mut utc = MaybeUninit::<SYSTEMTIME>::zeroed();
            GetLocalTime(local.as_mut_ptr());
            GetSystemTime(utc.as_mut_ptr());
            let l = local.assume_init();
            let u = utc.assume_init();
            let l_secs = days_from_civil(l.wYear as i32, l.wMonth as u32, l.wDay as u32) * 86400
                + (l.wHour as i64) * 3600
                + (l.wMinute as i64) * 60
                + (l.wSecond as i64);
            let u_secs = days_from_civil(u.wYear as i32, u.wMonth as u32, u.wDay as u32) * 86400
                + (u.wHour as i64) * 3600
                + (u.wMinute as i64) * 60
                + (u.wSecond as i64);
            l_secs - u_secs
        }
    }
    #[cfg(not(windows))]
    {
        0
    }
}

fn format_clock_12h(secs_in_day: i64) -> String {
    let total_mins = secs_in_day.rem_euclid(86400) / 60;
    let h24 = (total_mins / 60) as u32;
    let min = (total_mins % 60) as u32;
    let ampm = if h24 < 12 { "AM" } else { "PM" };
    let h12 = match h24 % 12 {
        0 => 12,
        h => h,
    };
    format!("{h12}:{min:02} {ampm}")
}

fn month_abbr(month: u32) -> &'static str {
    const MONTHS: [&str; 12] = ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"];
    MONTHS.get(month.saturating_sub(1) as usize).copied().unwrap_or("Jan")
}

fn history_bucket_and_label(played_at: u64, now_secs: u64, offset_secs: i64) -> (HistoryDayBucket, String) {
    if played_at == 0 {
        return (HistoryDayBucket::Earlier, "Earlier".to_owned());
    }
    let now_local = now_secs as i64 + offset_secs;
    let played_local = played_at as i64 + offset_secs;
    let today_day = now_local.div_euclid(86400);
    let played_day = played_local.div_euclid(86400);
    let day_diff = today_day - played_day;
    let clock = format_clock_12h(played_local.rem_euclid(86400));

    let (now_year, _, _) = civil_from_days(today_day);
    let (year, month, day) = civil_from_days(played_day);

    if day_diff <= 0 {
        let elapsed = now_secs.saturating_sub(played_at);
        let label = if elapsed < 60 {
            "Just now".to_owned()
        } else if elapsed < 3600 {
            format!("{}m ago", elapsed / 60)
        } else {
            format!("Today · {clock}")
        };
        (HistoryDayBucket::Today, label)
    } else if day_diff == 1 {
        (HistoryDayBucket::Yesterday, format!("Yesterday · {clock}"))
    } else if day_diff <= 6 {
        (HistoryDayBucket::ThisWeek, format!("{} {day} · {clock}", month_abbr(month)))
    } else if year == now_year {
        (HistoryDayBucket::Older, format!("{} {day} · {clock}", month_abbr(month)))
    } else {
        (HistoryDayBucket::Older, format!("{} {day}, {year}", month_abbr(month)))
    }
}

fn history_matches(item: &Item, needle: &str) -> bool {
    if needle.is_empty() {
        return true;
    }
    item.title.to_lowercase().contains(needle)
        || item.subtitle.to_lowercase().contains(needle)
        || item.extra.to_lowercase().contains(needle)
}

fn is_confirm_armed(ui: &Ui, id: Id) -> bool {
    let now = ui.input(|i| i.time);
    let armed = now < ui.data(|d| d.get_temp::<f64>(id)).unwrap_or(0.0);
    if armed {
        ui.ctx().request_repaint_after(Duration::from_millis(120));
    }
    armed
}

fn confirm_step_clicked(ui: &Ui, id: Id, resp: &Response, armed: bool) -> bool {
    let now = ui.input(|i| i.time);
    if resp.clicked() {
        if armed {
            ui.data_mut(|d| d.insert_temp(id, 0.0_f64));
            return true;
        }
        ui.data_mut(|d| d.insert_temp(id, now + 4.0));
    } else if armed && ui.input(|i| i.pointer.any_click()) && !resp.hovered() {
        ui.data_mut(|d| d.insert_temp(id, 0.0_f64));
    }
    false
}

fn history_status_pill(
    ui: &mut Ui,
    rect: Rect,
    id: Id,
    symbol: &str,
    text: &str,
    icon_col: Color32,
    text_col: Color32,
    fill: Color32,
) -> Response {
    let resp = ui.interact(rect, id, Sense::hover());
    ui.painter().rect_filled(rect, 16.0, fill);
    ui.painter().rect_stroke(rect, 16.0, Stroke::new(1.0_f32, veil(0.10)), StrokeKind::Inside);
    ui.painter().text(pos2(rect.left() + 15.0, rect.center().y), Align2::CENTER_CENTER, symbol, glyph(13.5), icon_col);
    label(ui, pos2(rect.left() + 28.0, rect.center().y), Align2::LEFT_CENTER, text, medium(12.5), text_col, rect.width() - 34.0);
    resp
}

fn history_action_pill(
    ui: &mut Ui,
    rect: Rect,
    id: Id,
    symbol: &str,
    text: &str,
    icon_col: Color32,
    text_col: Color32,
    fill_base: Color32,
    fill_hover: Color32,
) -> Response {
    let resp = ui.interact(rect, id, Sense::click());
    let hov = hover_of(ui, &resp);
    ui.painter().rect_filled(rect, 16.0, fill_base.lerp_to_gamma(fill_hover, hov));
    ui.painter().rect_stroke(rect, 16.0, Stroke::new(1.0_f32, veil(0.10 + 0.10 * hov)), StrokeKind::Inside);
    ui.painter().text(pos2(rect.left() + 15.0, rect.center().y), Align2::CENTER_CENTER, symbol, glyph(13.5), icon_col);
    label(ui, pos2(rect.left() + 28.0, rect.center().y), Align2::LEFT_CENTER, text, medium(12.5), text_col, rect.width() - 34.0);
    describe(&resp, text);
    resp
}

fn history_view(ui: &mut Ui, cx: &mut Cx, saved: &crate::app::Saved) {
    Frame::NONE.inner_margin(Margin::symmetric(24, 16)).show(ui, |ui| {
        let width = ui.available_width();
    let is_light = saved.theme_mode == ThemeMode::Light;
    let t_color = if is_light { Color32::from_rgb(24, 28, 36) } else { TEXT };
    let m_color = if is_light { Color32::from_rgb(100, 110, 125) } else { MUTED };
    let pal_color = saved.theme_palette.color();

    let filter_id = Id::new("history-search-filter");
    let mut filter_text: String = ui.data(|d| d.get_temp(filter_id)).unwrap_or_default();

    let needle = filter_text.trim().to_lowercase();
    let has_any = !saved.listen_history.is_empty() || !saved.recent.is_empty();

    let now_secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let offset_secs = local_utc_offset_secs();

    // Unified Timeline deduplicated per day bucket (latest play first, earlier duplicates removed)
    let mut seen_per_day: std::collections::HashSet<(HistoryDayBucket, String)> = std::collections::HashSet::new();
    let entries: Vec<(usize, &HistoryEntry, HistoryDayBucket, String)> = saved
        .listen_history
        .iter()
        .enumerate()
        .filter(|(_, entry)| history_matches(&entry.item, &needle))
        .filter_map(|(orig_idx, entry)| {
            let (bucket, ts_label) = history_bucket_and_label(entry.played_at, now_secs, offset_secs);
            let dedup_key = if !entry.item.video_id.is_empty() {
                entry.item.video_id.clone()
            } else {
                format!("{}::{}", entry.item.title.to_lowercase(), entry.item.subtitle.to_lowercase())
            };
            if seen_per_day.insert((bucket, dedup_key)) {
                Some((orig_idx, entry, bucket, ts_label))
            } else {
                None
            }
        })
        .collect();
    let visible_items: Vec<Item> = entries.iter().map(|(_, entry, _, _)| entry.item.clone()).collect();

    // 1. Header Row: Clean heading (no leading icon) + generous padding, Play all + Clear history on right
    let (head_rect, _) = ui.allocate_exact_size(vec2(width, 72.0), Sense::hover());
    label(
        ui,
        pos2(head_rect.left(), head_rect.top() + 24.0),
        Align2::LEFT_CENTER,
        "Listening history",
        bold(34.0),
        t_color,
        (width - 280.0).max(160.0),
    );
    let sub = if saved.history_enabled {
        format!(
            "{} unique tracks · {} plays stored locally",
            saved.recent.len(),
            saved.listen_history.len()
        )
    } else {
        format!(
            "History tracking paused · {} unique tracks kept on this device",
            saved.recent.len()
        )
    };
    label(
        ui,
        pos2(head_rect.left() + 2.0, head_rect.bottom() - 8.0),
        Align2::LEFT_CENTER,
        &sub,
        sans(13.0),
        if saved.history_enabled { m_color } else { Color32::from_rgb(245, 158, 11) },
        (width - 280.0).max(180.0),
    );

    let mut rx = head_rect.right();
    let action_y = head_rect.top() + 24.0 - 16.0;
    if has_any {
        let confirm_id = Id::new("hist-clear-confirm-until");
        let armed = is_confirm_armed(ui, confirm_id);

        let clear_w = if armed { 114.0 } else { 124.0 };
        let clear_rect = Rect::from_min_size(pos2(rx - clear_w, action_y), vec2(clear_w, 32.0));
        let (lbl, accent_col, bg_col, hover_col, txt_col) = if armed {
            (
                "Confirm?",
                Color32::WHITE,
                Color32::from_rgb(239, 68, 68),
                Color32::from_rgb(248, 113, 113),
                Color32::WHITE,
            )
        } else {
            (
                "Clear history",
                Color32::from_rgb(248, 113, 113),
                veil(0.05),
                veil(0.12),
                t_color,
            )
        };
        let clr_resp = history_action_pill(
            ui,
            clear_rect,
            Id::new("hist-clear-btn"),
            if armed { icon::CHECK } else { icon::TRASH },
            lbl,
            accent_col,
            txt_col,
            bg_col,
            hover_col,
        );
        describe(
            &clr_resp,
            if armed {
                "Click again to permanently clear listening history"
            } else {
                "Clear listening history (asks to confirm)"
            },
        );
        if confirm_step_clicked(ui, confirm_id, &clr_resp, armed) {
            cx.out.push(Action::ClearHistory);
        }
        rx -= clear_w + 12.0;
    }
    if !visible_items.is_empty() {
        let play_w = 100.0;
        let play_rect = Rect::from_min_size(pos2(rx - play_w, action_y), vec2(play_w, 32.0));
        let p_resp = ui.interact(play_rect, Id::new("hist-play-all"), Sense::click());
        let p_hov = hover_of(ui, &p_resp);
        ui.painter().rect_filled(play_rect, 16.0, pal_color.lerp_to_gamma(Color32::WHITE, 0.14 * p_hov));
        let ink = contrast_text_for(pal_color);
        ui.painter().text(pos2(play_rect.left() + 18.0, play_rect.center().y), Align2::CENTER_CENTER, icon::PLAY, solid(13.0), ink);
        label(ui, pos2(play_rect.left() + 31.0, play_rect.center().y), Align2::LEFT_CENTER, "Play all", bold(12.5), ink, play_w - 36.0);
        if p_resp.clicked() {
            cx.out.push(Action::Play(visible_items.clone(), 0));
        }
    }

    ui.add_space(32.0);

    // 2. Full-width Search Bar Row
    let (tool_rect, _) = ui.allocate_exact_size(vec2(width, 40.0), Sense::hover());
    let search_rect = Rect::from_min_size(tool_rect.min, vec2(tool_rect.width(), 40.0));
    ui.painter().rect_filled(search_rect, 20.0, veil(0.05));
    ui.painter().rect_stroke(search_rect, 20.0, Stroke::new(1.0_f32, veil(0.09)), StrokeKind::Inside);
    ui.painter().text(
        pos2(search_rect.left() + 18.0, search_rect.center().y),
        Align2::CENTER_CENTER,
        icon::MAGNIFYING_GLASS,
        glyph(14.5),
        m_color,
    );
    let inner_search = Rect::from_min_max(
        pos2(search_rect.left() + 38.0, search_rect.top()),
        pos2(search_rect.right() - if filter_text.is_empty() { 16.0 } else { 34.0 }, search_rect.bottom()),
    );
    ui.scope_builder(
        UiBuilder::new()
            .max_rect(inner_search)
            .layout(egui::Layout::left_to_right(Align::Center)),
        |ui| {
            let te = egui::TextEdit::singleline(&mut filter_text)
                .frame(false)
                .margin(Margin::ZERO)
                .font(sans(13.0))
                .text_color(t_color)
                .hint_text(RichText::new("Filter song, artist, album...").color(FAINT))
                .desired_width(inner_search.width());
            if ui.add(te).changed() {
                ui.data_mut(|d| d.insert_temp(filter_id, filter_text.clone()));
            }
        },
    );
    if !filter_text.is_empty() {
        let clr_rect = Rect::from_center_size(pos2(search_rect.right() - 16.0, search_rect.center().y), Vec2::splat(22.0));
        let clr_resp = icon_button(ui, clr_rect, Id::new("hist-clr-filter"), icon::X, glyph(12.0), m_color, "Clear filter");
        if clr_resp.clicked() {
            ui.data_mut(|d| d.insert_temp(filter_id, String::new()));
        }
    }

    ui.add_space(24.0);

    if !has_any {
        message(
            ui,
            icon::CLOCK_COUNTER_CLOCKWISE,
            "No listening history yet",
            "Songs you play appear here with timestamps so you can always pick up where you left off.",
        );
        return;
    }

    if entries.is_empty() {
        message(
            ui,
            icon::MAGNIFYING_GLASS,
            &format!("Nothing found for \"{}\"", filter_text.trim()),
            "Try another song title, artist, or clear the search box.",
        );
        return;
    }

    let mut idx = 0usize;
    while idx < entries.len() {
        let bucket = entries[idx].2;
        let mut end = idx + 1;
        while end < entries.len() && entries[end].2 == bucket {
            end += 1;
        }
        let group_count = end - idx;
        let (sec_rect, _) = ui.allocate_exact_size(vec2(width, 32.0), Sense::hover());
        let sec_text = format!("{} · {}", bucket.title(), group_count);
        let sec_galley = ui.painter().layout_no_wrap(sec_text, bold(11.5), FAINT);
        let sec_w = sec_galley.rect.width();
        let sec_h = sec_galley.rect.height();
        ui.painter().galley(pos2(sec_rect.left() + 6.0, sec_rect.center().y - sec_h * 0.5), sec_galley, FAINT);
        ui.painter().hline(
            (sec_rect.left() + 6.0 + sec_w + 14.0)..=sec_rect.right(),
            sec_rect.center().y,
            Stroke::new(1.0_f32, veil(0.06)),
        );
        ui.add_space(6.0);

        for pos in idx..end {
            let (orig_idx, entry, _, ref ts_label) = entries[pos];
            ui.push_id(("hist-tl", orig_idx, entry.played_at), |ui| {
                track_row_with_meta(
                    ui,
                    cx,
                    &visible_items,
                    pos,
                    None,
                    Some((Some(ts_label.as_str()), Action::RemoveHistoryEntry(orig_idx))),
                );
            });
        }
        ui.add_space(18.0);
        idx = end;
    }
    });
}

fn custom_playlist_page(ui: &mut Ui, cx: &mut Cx, pl: &CustomPlaylist) {
    let count = if pl.songs.len() == 1 {
        "1 song".to_owned()
    } else {
        format!("{} songs", pl.songs.len())
    };
    let header = Item {
        title: pl.name.clone(),
        subtitle: count,
        ..Item::default()
    };
    let pl_track_ids: Vec<String> = pl.songs.iter().map(|s| s.video_id.clone()).collect();
    let (off_done, off_total) = crate::offline::playlist_offline_counts(&pl_track_ids);
    let dl_all_done = off_total > 0 && off_done == off_total;
    let is_downloading = cx.active_playlists.contains(&pl.id);
    let find_key = Id::new(("pl-find", &pl.id));
    let menu = (!pl.songs.is_empty()).then_some(HeroMenu {
        songs: &pl.songs,
        find_key,
        pinned: None,
        allow_share: false,
        download: Some(HeroDownload {
            id: pl.id.clone(),
            title: pl.name.clone(),
            author: "Custom Playlist".to_owned(),
            art_url: pl.songs.first().map(|s| s.thumb.clone()).unwrap_or_default(),
            is_album: false,
            off_done,
            off_total,
            is_downloading,
        }),
    });
    if hero(ui, cx, &header, Some(icon::PLAYLIST), !pl.songs.is_empty(), None, &[], menu) {
        cx.out.push(Action::Play(pl.songs.clone(), 0));
    }
    ui.add_space(6.0);
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(8.0, 8.0);
        if !pl.songs.is_empty() && dl_all_done {
            let rm_id = Id::new(("rm-custom-off-pl", &pl.id));
            let rm_armed = is_confirm_armed(ui, rm_id);
            let (rm_r, _) = ui.allocate_exact_size(vec2(132.0, 32.0), Sense::hover());
            let rm_resp = history_action_pill(
                ui,
                rm_r,
                Id::new(("rm_custom_off_pl_btn", &pl.id)),
                if rm_armed { icon::CHECK } else { icon::TRASH },
                if rm_armed { "Confirm?" } else { "Remove offline" },
                if rm_armed { Color32::WHITE } else { Color32::from_rgb(248, 113, 113) },
                if rm_armed { Color32::WHITE } else { MUTED },
                if rm_armed { Color32::from_rgb(239, 68, 68) } else { veil(0.04) },
                if rm_armed { Color32::from_rgb(248, 113, 113) } else { veil(0.10) },
            );
            if confirm_step_clicked(ui, rm_id, &rm_resp, rm_armed) {
                cx.out.push(Action::RemoveOfflinePlaylist(pl.id.clone()));
            }
        }
        let del_id = Id::new(("del-pl-confirm", &pl.id));
        let del_armed = is_confirm_armed(ui, del_id);
        let (del_rect, _) = ui.allocate_exact_size(vec2(132.0, 32.0), Sense::hover());
        let del_resp = history_action_pill(
            ui,
            del_rect,
            Id::new(("delete_pl", &pl.id)),
            if del_armed { icon::CHECK } else { icon::TRASH },
            if del_armed { "Confirm?" } else { "Delete playlist" },
            if del_armed { Color32::WHITE } else { Color32::from_rgb(248, 113, 113) },
            if del_armed { Color32::WHITE } else { TEXT },
            if del_armed { Color32::from_rgb(239, 68, 68) } else { veil(0.05) },
            if del_armed { Color32::from_rgb(248, 113, 113) } else { veil(0.12) },
        );
        if confirm_step_clicked(ui, del_id, &del_resp, del_armed) {
            cx.out.push(Action::DeletePlaylist(pl.id.clone()));
        }
    });
    ui.add_space(16.0);
    let find_query = playlist_find_bar(ui, find_key);
    ui.add_space(12.0);
    if pl.songs.is_empty() {
        message(
            ui,
            icon::PLAYLIST,
            "Playlist is empty",
            "Right-click any track and choose 'Add to: <Playlist>' to build your mix.",
        );
    } else if !find_query.is_empty() {
        let filtered: Vec<Item> = pl
            .songs
            .iter()
            .filter(|s| item_matches_query(s, &find_query))
            .cloned()
            .collect();
        if filtered.is_empty() {
            message(ui, icon::MAGNIFYING_GLASS, "No matching tracks", "Try a different keyword or clear the search.");
        } else {
            for index in 0..filtered.len() {
                track_row(ui, cx, &filtered, index, None);
            }
        }
    } else {
        for index in 0..pl.songs.len() {
            track_row(ui, cx, &pl.songs, index, None);
        }
    }
}

fn page(ui: &mut Ui, cx: &mut Cx, load: Option<&Load>, pinned: &[Item], query: Option<&str>) {
    match load {
        Some(Load::Ready(page)) => {
            let page_songs = page.songs();
            let find_key = page
                .header
                .as_ref()
                .map(|h| Id::new(("browse-find", h.browse_id.as_str())));
            if let Some(header) = &page.header {
                let saved = pinned.iter().any(|item| item.browse_id == header.browse_id);
                let playable = page.sections.iter().flat_map(|section| &section.items).any(Item::is_song);
                // Rebuild playlist covers locally from real track thumbnails;
                // YouTube's served composite bakes in placeholder tiles for
                // tracks whose artwork is unavailable. Cells that simply reuse
                // the header art (albums, singles) are skipped so those pages
                // keep their single cover.
                let mut mosaic: Vec<String> = Vec::new();
                if !header.is_artist {
                    for item in page.sections.iter().flat_map(|section| &section.items) {
                        let thumb = &item.thumb;
                        if !thumb.is_empty() && thumb != &header.thumb && !mosaic.contains(thumb) {
                            mosaic.push(thumb.clone());
                            if mosaic.len() == 4 {
                                break;
                            }
                        }
                    }
                    if mosaic.len() < 2 {
                        mosaic.clear();
                    }
                }
                let can_dl = playable && !header.is_artist && !page_songs.is_empty() && !header.browse_id.is_empty();
                let (off_done, off_total, all_done, is_downloading) = if can_dl {
                    let track_ids: Vec<String> = page_songs.iter().map(|s| s.video_id.clone()).collect();
                    let (d, t) = crate::offline::playlist_offline_counts(&track_ids);
                    (d, t, t > 0 && d == t, cx.active_playlists.contains(&header.browse_id))
                } else {
                    (0, 0, false, false)
                };
                let is_album = header.browse_id.starts_with("MPRE")
                    || header.subtitle.to_lowercase().contains("album");
                let menu = (playable && !header.is_artist).then(|| HeroMenu {
                    songs: &page_songs,
                    find_key: find_key.unwrap(),
                    pinned: Some(saved),
                    allow_share: true,
                    download: can_dl.then(|| HeroDownload {
                        id: header.browse_id.clone(),
                        title: header.title.clone(),
                        author: header.subtitle.clone(),
                        art_url: header.thumb.clone(),
                        is_album,
                        off_done,
                        off_total,
                        is_downloading,
                    }),
                });
                if hero(ui, cx, header, None, playable, Some(saved), &mosaic, menu) {
                    cx.out.push(Action::Play(page_songs.clone(), 0));
                }
                if can_dl && all_done {
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        let rm_id = Id::new(("rm-off-pl", &header.browse_id));
                        let rm_armed = is_confirm_armed(ui, rm_id);
                        let (rm_r, _) = ui.allocate_exact_size(vec2(132.0, 32.0), Sense::hover());
                        let rm_resp = history_action_pill(
                            ui,
                            rm_r,
                            Id::new(("rm_browse_pl", &header.browse_id)),
                            if rm_armed { icon::CHECK } else { icon::TRASH },
                            if rm_armed { "Confirm?" } else { "Remove offline" },
                            if rm_armed { Color32::WHITE } else { Color32::from_rgb(248, 113, 113) },
                            if rm_armed { Color32::WHITE } else { MUTED },
                            if rm_armed { Color32::from_rgb(239, 68, 68) } else { veil(0.04) },
                            if rm_armed { Color32::from_rgb(248, 113, 113) } else { veil(0.10) },
                        );
                        if confirm_step_clicked(ui, rm_id, &rm_resp, rm_armed) {
                            cx.out.push(Action::RemoveOfflinePlaylist(header.browse_id.clone()));
                        }
                    });
                }
                ui.add_space(8.0);
            }
            let find_query = find_key.map(|k| playlist_find_bar(ui, k)).unwrap_or_default();
            if let (true, Some(query)) = (page.sections.is_empty(), query) {
                message(
                    ui,
                    icon::MAGNIFYING_GLASS,
                    &format!("Nothing found for \"{query}\""),
                    "Check the spelling or try fewer words.",
                );
            }
            let mut any_match = false;
            for (index, section) in page.sections.iter().enumerate() {
                let filtered: Vec<Item>;
                let section_items: &[Item] = if find_query.is_empty() {
                    &section.items
                } else {
                    filtered = section
                        .items
                        .iter()
                        .filter(|item| item_matches_query(item, &find_query))
                        .cloned()
                        .collect();
                    if filtered.is_empty() {
                        continue;
                    }
                    &filtered
                };
                any_match = true;
                ui.add_space(if index == 0 && page.header.is_none() { 4.0 } else { 30.0 });
                let numbered = section.layout == Layout::Tracks
                    && page
                        .header
                        .as_ref()
                        .is_some_and(|header| !header.is_artist && section.items.iter().all(|item| item.thumb == header.thumb));
                let id = ui.id().with(index);
                section_view(ui, cx, &section.title, section.layout, section_items, id, numbered);
            }
            if !find_query.is_empty() && !any_match {
                ui.add_space(16.0);
                message(ui, icon::MAGNIFYING_GLASS, "No matching tracks", "Try a different keyword or clear the search.");
            }
            if page.partial {
                ui.add_space(30.0);
                skeleton(ui);
            }
        }
        Some(Load::Failed(error)) => {
            let rect = message(ui, icon::WARNING_CIRCLE, "This page did not load", error);
            ui.add_space(12.0);
            let (row, _) = ui.allocate_exact_size(vec2(rect.width(), 42.0), Sense::hover());
            if pill(
                ui,
                pos2(row.center().x - 70.0, row.top()),
                ui.id().with("retry"),
                icon::ARROW_CLOCKWISE,
                "Try again",
                false,
            )
            .clicked()
            {
                cx.out.push(Action::Reload);
            }
        }
        _ => skeleton(ui),
    }
}

fn mood(ui: &Ui, name: &str, tint: Option<Color32>, floor: Color32, brightness: f32) -> Color32 {
    let target = tint.map_or(floor, |tint| {
        let mut color = Hsva::from(tint);
        color.s = (color.s * 1.5).min(0.8);
        color.v = brightness;
        floor.lerp_to_gamma(Color32::from(color), 0.8)
    });
    let channel = |index: usize, value: u8| ui.ctx().animate_value_with_time(Id::new((name, index)), value as f32, 0.6) as u8;
    Color32::from_rgb(channel(0, target.r()), channel(1, target.g()), channel(2, target.b()))
}

fn luminance(color: Color32) -> f32 {
    let linear = egui::Rgba::from(color);
    0.2126 * linear.r() + 0.7152 * linear.g() + 0.0722 * linear.b()
}

fn dimmed(color: Color32, limit: f32) -> Color32 {
    let scale = limit / luminance(color);
    if scale >= 1.0 {
        return color;
    }
    let linear = egui::Rgba::from(color);
    Color32::from(egui::Rgba::from_rgb(linear.r() * scale, linear.g() * scale, linear.b() * scale))
}

fn wash(painter: &egui::Painter, rect: Rect, top: Color32, bottom: Color32) {
    if top == bottom {
        return;
    }
    let mut mesh = egui::Mesh::default();
    mesh.colored_vertex(rect.left_top(), top);
    mesh.colored_vertex(rect.right_top(), top);
    mesh.colored_vertex(rect.left_bottom(), bottom);
    mesh.colored_vertex(rect.right_bottom(), bottom);
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(1, 2, 3);
    painter.add(Shape::mesh(mesh));
}

fn horizontal_wash_3(painter: &egui::Painter, rect: Rect, left: Color32, mid: Color32, right: Color32) {
    let mut mesh = egui::Mesh::default();
    let mid_x = rect.left() + rect.width() * 0.38;
    mesh.colored_vertex(rect.left_top(), left);
    mesh.colored_vertex(pos2(mid_x, rect.top()), mid);
    mesh.colored_vertex(rect.left_bottom(), left);
    mesh.colored_vertex(pos2(mid_x, rect.bottom()), mid);
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(1, 2, 3);

    mesh.colored_vertex(rect.right_top(), right);
    mesh.colored_vertex(rect.right_bottom(), right);
    mesh.add_triangle(1, 4, 3);
    mesh.add_triangle(4, 3, 5);
    painter.add(Shape::mesh(mesh));
}

fn entrance(ui: &Ui, scene: Id) -> f32 {
    let now = ui.input(|input| input.time);
    let started = ui.data_mut(|data| {
        let shown = data.get_temp_mut_or_insert_with(Id::new("entrance"), || (scene, f64::NEG_INFINITY));
        if shown.0 != scene {
            *shown = (scene, now);
        }
        shown.1
    });
    let progress = ((now - started) / PAGE_FADE).min(1.0) as f32;
    if progress < 1.0 {
        ui.ctx().request_repaint();
    }
    progress * (2.0 - progress)
}

fn home_page_view(ui: &mut Ui, cx: &mut Cx, saved: &crate::app::Saved, home_load: Option<&Load>) {
    let width = ui.available_width();
    let is_light = saved.theme_mode == ThemeMode::Light;
    let t_color = if is_light { Color32::from_rgb(24, 28, 36) } else { TEXT };
    let m_color = if is_light { Color32::from_rgb(100, 110, 125) } else { MUTED };
    let pal_color = saved.theme_palette.color();

    #[cfg(windows)]
    let hour = {
        let mut st = std::mem::MaybeUninit::<windows_sys::Win32::Foundation::SYSTEMTIME>::zeroed();
        unsafe {
            windows_sys::Win32::System::SystemInformation::GetLocalTime(st.as_mut_ptr());
            st.assume_init().wHour
        }
    };
    #[cfg(not(windows))]
    let hour = {
        let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
        ((secs / 3600) % 24) as u16
    };
    let greeting = if hour >= 5 && hour < 12 {
        "Good morning"
    } else if hour >= 12 && hour < 17 {
        "Good afternoon"
    } else {
        "Good evening"
    };

    ui.add_space(4.0);
    let (greet_row, _) = ui.allocate_exact_size(vec2(width, 58.0), Sense::hover());
    label(ui, pos2(greet_row.left(), greet_row.center().y), Align2::LEFT_CENTER, greeting, bold(44.0), t_color, width - 180.0);
    let is_offline = crate::offline::is_offline_mode();
    if is_offline {
        let badge_r = Rect::from_min_size(pos2(greet_row.right() - 148.0, greet_row.center().y - 15.0), vec2(148.0, 30.0));
        let b_resp = ui.interact(badge_r, Id::new("home-offline-badge"), Sense::click());
        let b_hov = hover_of(ui, &b_resp);
        ui.painter().rect_filled(badge_r, 15.0, Color32::from_rgba_unmultiplied(245, 158, 11, (38.0 + 18.0 * b_hov) as u8));
        ui.painter().rect_stroke(badge_r, 15.0, Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(245, 158, 11, 140)), StrokeKind::Inside);
        ui.painter().text(badge_r.center(), Align2::CENTER_CENTER, "Offline Mode", bold(12.0), Color32::from_rgb(252, 211, 77));
        describe(&b_resp, "Offline Mode active — click to open Offline & Local");
        if b_resp.clicked() {
            cx.out.push(Action::Go(Route::Offline));
        }
    }
    ui.add_space(16.0);

    const CATEGORIES: [&str; 11] = [
        "All", "Podcasts", "Workout", "Feel good", "Energize", "Relax", "Romance", "Sad", "Party", "Commute", "Sleep",
    ];
    let offline_mood_id = Id::new("home-offline-mood");
    let offline_mood: String = ui.data(|d| d.get_temp(offline_mood_id)).unwrap_or_else(|| "All".to_owned());
    let active_filter = if is_offline { offline_mood.as_str() } else { saved.home_filter.as_str() };

    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(8.0, 8.0);
        for &cat in &CATEGORIES {
            let is_active = active_filter.eq_ignore_ascii_case(cat) || (active_filter.is_empty() && cat == "All");
            let text_w = 16.0 + cat.len() as f32 * 7.5;
            let (chip_rect, resp) = ui.allocate_exact_size(vec2(text_w, 30.0), Sense::click());
            let hover = hover_of(ui, &resp);

            if is_active {
                let active_text_col = contrast_text_for(pal_color);
                ui.painter().rect_filled(chip_rect, 15.0, pal_color);
                if active_text_col != Color32::WHITE {
                    ui.painter().rect_stroke(chip_rect, 15.0, Stroke::new(1.0_f32, Color32::from_rgb(160, 160, 170)), StrokeKind::Inside);
                }
                ui.painter().text(chip_rect.center(), Align2::CENTER_CENTER, cat, bold(12.5), active_text_col);
            } else {
                ui.painter().rect_filled(chip_rect, 15.0, veil(if is_light { 0.08 + 0.05 * hover } else { 0.05 + 0.05 * hover }));
                ui.painter().rect_stroke(chip_rect, 15.0, Stroke::new(1.0_f32, veil(0.08)), StrokeKind::Inside);
                ui.painter().text(chip_rect.center(), Align2::CENTER_CENTER, cat, medium(12.5), if hover > 0.1 { t_color } else { m_color });
            }

            if resp.clicked() {
                if is_offline {
                    ui.data_mut(|d| d.insert_temp(offline_mood_id, cat.to_owned()));
                } else {
                    cx.out.push(Action::SetHomeFilter(cat.to_owned()));
                }
            }
        }
    });
    ui.add_space(22.0);

    draw_scheduled_wrap_banner(ui, cx, saved, 0.0, width, pal_color, is_light, true);

    if is_offline {
        let filter_q = if active_filter.eq_ignore_ascii_case("All") { "" } else { active_filter };
        let recent_filtered: Vec<Item> = saved
            .recent
            .iter()
            .filter(|s| filter_q.is_empty() || item_matches_query(s, filter_q))
            .cloned()
            .collect();
        if !recent_filtered.is_empty() {
            let (cards_count, card_w) = columns(width, CARD_MIN, CARD_GAP);
            let shown = recent_filtered.len().min(cards_count.max(1));
            let (head_row, _) = ui.allocate_exact_size(vec2(width, 32.0), Sense::hover());
            label(ui, head_row.left_center(), Align2::LEFT_CENTER, "Jump back in", bold(20.0), t_color, width - 120.0);
            if text_button(ui, head_row.right_center(), ui.id().with("home-recent-all"), "See all").clicked() {
                cx.out.push(Action::Go(Route::Recent));
            }
            ui.add_space(12.0);
            let cell = vec2(card_w, card_w + CARD_TEXT);
            let recent_slice = &recent_filtered[..shown];
            grid(ui, shown, cards_count.max(1), cell, vec2(CARD_GAP, 14.0), |ui, index, rect| {
                card(ui, cx, recent_slice, index, rect, ui.id().with(("home-recent-off", index)));
            });
            ui.add_space(28.0);
        }

        let off_tracks: Vec<Item> = crate::offline::snapshot_tracks()
            .into_iter()
            .map(|t| t.to_item())
            .filter(|s| filter_q.is_empty() || item_matches_query(s, filter_q))
            .collect();
        if off_tracks.is_empty() {
            message(
                ui,
                icon::ARROW_DOWN,
                if filter_q.is_empty() { "You're in Offline Mode" } else { "No matching offline tracks" },
                if filter_q.is_empty() {
                    "Download songs or import local audio files in Offline & Local to listen without internet."
                } else {
                    "Try selecting 'All' or another mood."
                },
            );
        } else {
            section_view(ui, cx, "Offline & Local", Layout::Tracks, &off_tracks, ui.id().with("home-off-tracks"), false);
        }
        return;
    }

    if (active_filter.is_empty() || active_filter.eq_ignore_ascii_case("All")) && !saved.recent.is_empty() {
        let (cards_count, card_w) = columns(width, CARD_MIN, CARD_GAP);
        let shown = saved.recent.len().min(cards_count.max(1));
        if shown > 0 {
            let (head_row, _) = ui.allocate_exact_size(vec2(width, 32.0), Sense::hover());
            label(ui, head_row.left_center(), Align2::LEFT_CENTER, "Jump back in", bold(20.0), t_color, width - 120.0);
            if text_button(ui, head_row.right_center(), ui.id().with("home-recent-all"), "See all").clicked() {
                cx.out.push(Action::Go(Route::Recent));
            }
            ui.add_space(12.0);
            let cell = vec2(card_w, card_w + CARD_TEXT);
            let recent_slice = &saved.recent[..shown];
            grid(ui, shown, cards_count.max(1), cell, vec2(CARD_GAP, 14.0), |ui, index, rect| {
                card(ui, cx, recent_slice, index, rect, ui.id().with(("home-recent", index)));
            });
            ui.add_space(28.0);
        }
    }

    page(ui, cx, home_load, &saved.pinned, None);
}

/// The search bar plus its live dropdown: recent searches on focus, live
/// results while typing (prefetched silently by the debounce in drain());
/// Enter still opens the full results page.
fn search_bar_with_live_results(
    query: &mut String,
    focus_search: &mut bool,
    saved: &crate::app::Saved,
    pages: &std::collections::HashMap<Route, Load>,
    suggestions: &[String],
    suggestions_for: &str,
    ui: &mut Ui,
    cx: &mut Cx,
) {
    let width = ui.available_width();
    let is_light = saved.theme_mode == ThemeMode::Light;
    let t_color = if is_light { Color32::from_rgb(24, 28, 36) } else { TEXT };
    let m_color = if is_light { Color32::from_rgb(100, 110, 125) } else { MUTED };
    let pal_color = saved.theme_palette.color();

    ui.add_space(4.0);
    let search_bar_h = 46.0;
    let (bar_rect, _) = ui.allocate_exact_size(vec2(width, search_bar_h), Sense::hover());
    let field = bar_rect.shrink2(vec2(2.0, 1.0));
    let mid = field.center().y;

    let background = ui.painter().add(Shape::Noop);
    ui.painter().text(pos2(field.left() + 22.0, mid), Align2::CENTER_CENTER, icon::MAGNIFYING_GLASS, glyph(18.0), m_color);

    let input_rect = Rect::from_min_max(pos2(field.left() + 46.0, field.top()), pos2(field.right() - 80.0, field.bottom()));
    let response = ui.scope_builder(UiBuilder::new().max_rect(input_rect).layout(egui::Layout::left_to_right(Align::Center)), |ui| {
        let edit = egui::TextEdit::singleline(query)
            .id(Id::new("discovery-search-edit"))
            .frame(false)
            .margin(Margin::ZERO)
            .desired_width(input_rect.width())
            .font(sans(15.0))
            .text_color(t_color)
            .hint_text("Search songs, albums, artists, playlists...");
        ui.add(edit)
    }).inner;

    // Clicking anywhere on the bar focuses the input (and opens the dropdown).
    let bar_resp = ui.interact(bar_rect, Id::new("search-bar-hit"), Sense::click());
    if bar_resp.clicked() {
        response.request_focus();
    }

    if std::mem::take(focus_search) {
        response.request_focus();
    }
    // Live search: every edit arms the debounce timer, which silently
    // prefetches results for the dropdown (drain()).
    let flac_id = Id::new("search-flac-toggle");
    let mut flac_mode: bool = ui.data(|d| d.get_temp(flac_id)).unwrap_or(false);
    if response.changed() && !flac_mode {
        cx.out.push(Action::TypeSearch);
    }

    let drop_id = Id::new("search-live-drop-open");
    let mut open = ui.data(|d| d.get_temp::<bool>(drop_id)).unwrap_or(false);
    if response.gained_focus() && !flac_mode {
        open = true;
    }

    let query_trimmed = query.trim().to_owned();
    if response.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) && !query_trimmed.is_empty() {
        if flac_mode {
            cx.out.push(Action::ArchiveSearch(query_trimmed.clone()));
        } else {
            cx.out.push(Action::Go(Route::Search(query_trimmed.clone())));
        }
        open = false;
    }
    if open && ui.input(|i| i.key_pressed(Key::Escape)) {
        open = false;
        response.surrender_focus();
    }

    let focus = ui.ctx().animate_bool_with_time(Id::new("search-disc-focus"), response.has_focus(), 0.12);
    let flac_accent = Color32::from_rgb(56, 189, 248);
    let stroke_col = veil(if is_light { 0.14 } else { 0.08 })
        .lerp_to_gamma(if flac_mode { flac_accent } else { pal_color }, focus.max(if flac_mode { 0.65 } else { 0.0 }));
    ui.painter().set(
        background,
        RectShape::new(field, 23.0, veil(if is_light { 0.08 + 0.03 * focus } else { 0.06 + 0.03 * focus }), Stroke::new(1.0 + 0.5 * focus, stroke_col), StrokeKind::Inside),
    );
    if query.is_empty() {
        ui.painter().text(pos2(field.right() - 20.0, mid), Align2::RIGHT_CENTER, "Ctrl K", sans(12.0), FAINT);
    } else if icon_button(ui, Rect::from_center_size(pos2(field.right() - 24.0, mid), Vec2::splat(26.0)), Id::new("clear-disc-search"), icon::X, glyph(13.0), m_color, "Clear").clicked() {
        query.clear();
        response.request_focus();
    }

    // Compact FLAC search toggle pill right-aligned directly below the search bar
    ui.add_space(6.0);
    let mut toggle_rect = Rect::NOTHING;
    ui.horizontal(|ui| {
        let toggle_w = 108.0;
        let spacer = (width - toggle_w - 2.0).max(0.0);
        ui.add_space(spacer);
        let (tr, tresp) = ui.allocate_exact_size(vec2(toggle_w, 24.0), Sense::click());
        toggle_rect = tr;
        let thov = hover_of(ui, &tresp);
        if flac_mode {
            ui.painter().rect_filled(tr, 12.0, flac_accent.gamma_multiply(0.20 + 0.08 * thov));
            ui.painter().rect_stroke(tr, 12.0, Stroke::new(1.0_f32, flac_accent.gamma_multiply(0.75)), StrokeKind::Inside);
            ui.painter().circle_filled(pos2(tr.left() + 13.0, tr.center().y), 3.5, flac_accent);
            ui.painter().text(pos2(tr.center().x + 6.0, tr.center().y), Align2::CENTER_CENTER, "FLAC Search", bold(11.0), Color32::from_rgb(186, 230, 253));
        } else {
            ui.painter().rect_filled(tr, 12.0, veil(0.05 + 0.05 * thov));
            ui.painter().rect_stroke(tr, 12.0, Stroke::new(1.0_f32, veil(0.10 + 0.08 * thov)), StrokeKind::Inside);
            ui.painter().circle_filled(pos2(tr.left() + 13.0, tr.center().y), 3.0, m_color.gamma_multiply(0.55));
            ui.painter().text(pos2(tr.center().x + 6.0, tr.center().y), Align2::CENTER_CENTER, "FLAC Search", medium(11.0), if thov > 0.1 { t_color } else { m_color });
        }
        describe(&tresp, "Search Internet Archive for lossless .flac albums");
        if tresp.clicked() {
            flac_mode = !flac_mode;
            ui.data_mut(|d| d.insert_temp(flac_id, flac_mode));
            if flac_mode {
                open = false;
                if !query_trimmed.is_empty() {
                    cx.out.push(Action::ArchiveSearch(query_trimmed.clone()));
                }
            }
        }
    });

    // The dropdown: recents on an empty query, live results while typing.
    // Disabled when FLAC Search mode is active so YT and Archive stay separate.
    let mut drop_rect = Rect::NOTHING;
    let show = open && !flac_mode && if query_trimmed.is_empty() { !saved.recent_searches.is_empty() } else { true };
    if show {
        enum DropEntry<'a> {
            Hint(&'static str),
            Recent(&'a String),
            Submit,
            Suggestion(&'a String),
            Result(&'a Item),
        }
        let offline_hits: Vec<Item>;
        let mut entries: Vec<DropEntry> = Vec::new();
        if query_trimmed.is_empty() {
            entries.push(DropEntry::Hint("Recent searches"));
            entries.extend(saved.recent_searches.iter().map(DropEntry::Recent));
        } else if crate::offline::is_offline_mode() || matches!(pages.get(&Route::Search(query_trimmed.clone())), Some(Load::Failed(_))) {
            entries.push(DropEntry::Submit);
            let q_low = query_trimmed.to_lowercase();
            offline_hits = crate::offline::snapshot_tracks()
                .into_iter()
                .filter(|t| {
                    t.title.to_lowercase().contains(&q_low)
                        || t.artist.to_lowercase().contains(&q_low)
                        || t.album.to_lowercase().contains(&q_low)
                })
                .take(6)
                .map(|t| t.to_item())
                .collect();
            if offline_hits.is_empty() {
                entries.push(DropEntry::Hint("No matching offline or local tracks."));
            } else {
                entries.push(DropEntry::Hint("Offline & Local matches"));
                entries.extend(offline_hits.iter().map(DropEntry::Result));
            }
        } else {
            entries.push(DropEntry::Submit);
            if suggestions_for == query_trimmed {
                entries.extend(suggestions.iter().filter(|text| text.as_str() != query_trimmed).map(DropEntry::Suggestion));
            }
            match pages.get(&Route::Search(query_trimmed.clone())) {
                Some(Load::Ready(page)) => {
                    let items: Vec<&Item> = page.sections.iter().flat_map(|section| &section.items).take(6).collect();
                    entries.extend(items.iter().map(|item| DropEntry::Result(item)));
                    if items.is_empty() {
                        entries.push(DropEntry::Hint("No quick results — press Enter for the full page."));
                    }
                }
                Some(Load::Failed(_)) => entries.push(DropEntry::Hint("No offline matches.")),
                _ => entries.push(DropEntry::Hint("Searching…")),
            }
        }
        let visible = entries.len().min(10);
        let row_h_for = |e: &DropEntry| if matches!(e, DropEntry::Hint(_)) { 28.0 } else { 36.0 };
        let total_h: f32 = entries.iter().take(visible).map(row_h_for).sum::<f32>() + 10.0;
        let drop_width = bar_rect.width() - 4.0;
        let pos = pos2(bar_rect.left() + 2.0, bar_rect.bottom() + 6.0);
        drop_rect = Rect::from_min_size(pos, vec2(drop_width, total_h));
        let fill_color = if is_light {
            Color32::from_rgb(250, 250, 253)
        } else {
            Color32::from_rgb(20, 22, 29)
        };
        let (art, out) = (cx.art, &mut cx.out);
        egui::Area::new(Id::new("search-live-drop"))
            .order(egui::Order::Foreground)
            .fixed_pos(pos)
            .show(ui.ctx(), |ui| {
                ui.scope_builder(egui::UiBuilder::new().max_rect(drop_rect), |ui| {
                    // Clean soft drop shadow + elevated sleek rounded surface
                    ui.painter().rect_filled(drop_rect.translate(vec2(0.0, 6.0)), 14.0, Color32::from_black_alpha(72));
                    ui.painter().rect_filled(drop_rect, 12.0, fill_color);
                    ui.painter().rect_stroke(drop_rect, 12.0, Stroke::new(1.0_f32, veil(if is_light { 0.14 } else { 0.12 })), StrokeKind::Inside);
                    let mut cur_y = drop_rect.top() + 5.0;
                    for (index, entry) in entries.iter().take(visible).enumerate() {
                        let rh = row_h_for(entry);
                        let row = Rect::from_min_size(
                            pos2(drop_rect.left() + 5.0, cur_y),
                            vec2(drop_rect.width() - 10.0, rh - 2.0),
                        );
                        cur_y += rh;
                        match entry {
                            DropEntry::Hint(text) => {
                                ui.painter().text(pos2(row.left() + 10.0, row.center().y), Align2::LEFT_CENTER, *text, bold(10.5), m_color);
                            }
                            DropEntry::Submit | DropEntry::Suggestion(_) | DropEntry::Recent(_) => {
                                let (text, tint, id, hint) = match entry {
                                    DropEntry::Submit => (format!("Search \u{201C}{query_trimmed}\u{201D}"), pal_color, "submit", "Run the full search"),
                                    DropEntry::Suggestion(text) => ((*text).clone(), m_color, "sugg", "Run this suggestion"),
                                    DropEntry::Recent(text) => ((*text).clone(), m_color, "recent", "Run this recent search"),
                                    _ => unreachable!(),
                                };
                                let resp = ui.interact(row, Id::new(("search-drop", id, index)), Sense::click());
                                let hov = hover_of(ui, &resp);
                                ui.painter().rect_filled(row, 8.0, veil(0.08 * hov));
                                ui.painter().text(pos2(row.left() + 22.0, row.center().y), Align2::CENTER_CENTER, icon::MAGNIFYING_GLASS, glyph(13.0), tint.lerp_to_gamma(TEXT, hov * 0.5));
                                label(ui, pos2(row.left() + 46.0, row.center().y), Align2::LEFT_CENTER, &text, medium(12.5), if hov > 0.1 { TEXT } else { t_color }, row.width() - 58.0);
                                describe(&resp, hint);
                                if resp.clicked() {
                                    *query = text.clone();
                                    out.push(Action::Go(Route::Search(text.clone())));
                                    open = false;
                                }
                            }
                            DropEntry::Result(item) => {
                                let resp = ui.interact(row, Id::new(("search-drop", "result", index)), Sense::click());
                                let hov = hover_of(ui, &resp);
                                ui.painter().rect_filled(row, 8.0, veil(0.08 * hov));
                                let art_rect = Rect::from_min_size(row.min + vec2(6.0, 3.0), Vec2::splat(32.0));
                                artwork(ui, art, &item.thumb, art_rect, 6.0);
                                label(ui, pos2(art_rect.right() + 10.0, row.top() + 14.0), Align2::LEFT_CENTER, &item.title, medium(12.0), t_color, row.width() - 62.0);
                                label(ui, pos2(art_rect.right() + 10.0, row.bottom() - 12.0), Align2::LEFT_CENTER, &item.subtitle, sans(10.5), m_color, row.width() - 62.0);
                                describe(&resp, &item.title);
                                if resp.clicked() {
                                    if !item.video_id.is_empty() {
                                        out.push(Action::Play(vec![(*item).clone()], 0));
                                    } else if !item.browse_id.is_empty() {
                                        out.push(Action::Go(Route::Browse(item.browse_id.clone())));
                                    }
                                    open = false;
                                }
                            }
                        }
                    }
                });
            });
    }

    // Clicking anywhere outside the bar, toggle, or dropdown dismisses it AND surrenders focus
    // so it won't immediately reopen on the next frame.
    if open && ui.input(|i| i.pointer.any_pressed()) {
        if let Some(pointer) = ui.input(|i| i.pointer.latest_pos()) {
            if !bar_rect.contains(pointer) && !toggle_rect.contains(pointer) && !drop_rect.contains(pointer) {
                open = false;
                response.surrender_focus();
            }
        }
    }
    ui.data_mut(|d| d.insert_temp(drop_id, open));
}

fn search_discovery_view(query: &mut String, focus_search: &mut bool, saved: &crate::app::Saved, pages: &std::collections::HashMap<Route, Load>, suggestions: &[String], suggestions_for: &str, ui: &mut Ui, cx: &mut Cx) {
    let width = ui.available_width();
    let is_light = saved.theme_mode == ThemeMode::Light;
    let t_color = if is_light { Color32::from_rgb(24, 28, 36) } else { TEXT };
    let pal_color = saved.theme_palette.color();

    search_bar_with_live_results(query, focus_search, saved, pages, suggestions, suggestions_for, ui, cx);
    ui.add_space(24.0);

    if crate::offline::is_offline_mode() {
        let off_items: Vec<Item> = crate::offline::snapshot_tracks().into_iter().map(|t| t.to_item()).collect();
        if off_items.is_empty() {
            message(
                ui,
                icon::ARROW_DOWN,
                "Offline Search",
                "No offline or local tracks yet. Import local files or download music while online.",
            );
        } else {
            section_view(ui, cx, "Offline & Local Library", Layout::Tracks, &off_items, ui.id().with("search-disc-off"), false);
        }
        return;
    }

    let (m_head, _) = ui.allocate_exact_size(vec2(width, 32.0), Sense::hover());
    ui.painter().text(pos2(m_head.left() + 10.0, m_head.center().y), Align2::CENTER_CENTER, icon::HEART, solid(18.0), pal_color);
    label(ui, pos2(m_head.left() + 26.0, m_head.center().y), Align2::LEFT_CENTER, "Moods & moments", bold(19.0), t_color, width - 40.0);
    ui.add_space(10.0);

    struct MoodDef {
        name: &'static str,
        color: Color32,
        thumb: &'static str,
    }
    const MOODS: [MoodDef; 12] = [
        MoodDef { name: "Chill", color: Color32::from_rgb(56, 189, 248), thumb: "rAuzuLfViDJUshG4WU2sHbQv6hFX6ZCnGpI-_ucalfi9RGDoZisfPx9iESN1--HSyeCmTc2YKfJO4wM" },
        MoodDef { name: "Commute", color: Color32::from_rgb(217, 119, 6), thumb: "SMpT_3hW0yjMrAoiZ3EhiGP45ettuyjdSxJ2dHShO1N8hg1EOkBtv0sBRApF4bsSmIZw-w4BGilxMc8" },
        MoodDef { name: "Diwali", color: Color32::from_rgb(168, 85, 247), thumb: "Ey-p72hOgNHfU0NxW6Ai1CD67kaxKeOll7agJg7G25BMcPlRNrkVpUn1rmFK_psiNdIAjueXype4o2WG" },
        MoodDef { name: "Energize", color: Color32::from_rgb(249, 115, 22), thumb: "eHXeI8ZwBw_VIoPjnmKuCs2TBuWMfLe2x3zrLQcnGsC1tfO5uzHBFD2dCi7ZhpcUlW8tS0NbE04hgUsU" },
        MoodDef { name: "Feel good", color: Color32::from_rgb(16, 185, 129), thumb: "5F28fEHuZr_xIDxhhrku9zYos278p9jDrxGs_OGHqRMVxmqmRRnqtOZkl9cuymSCOwx_ymD7pky-BQ" },
        MoodDef { name: "Focus", color: Color32::from_rgb(234, 179, 8), thumb: "Ql0IVQFj5EjQdzn4FJpbjnXlPMlmSWYtudKxhl_E_ZeCNDLPX7gHzBTk0tQQlDFGoxjrcVN53uWWf_8" },
        MoodDef { name: "Gaming", color: Color32::from_rgb(236, 72, 153), thumb: "falgLCbx514wdlBjaNsulnyLw0pPPP3tqoceRUKoI4RLcezgilNjc1L294fNRO0R1TvldgGWv20ggA" },
        MoodDef { name: "Party", color: Color32::from_rgb(139, 92, 246), thumb: "WhhEXIUv8zXrDDLaZmT1tOMmlls8JPOvu_mzwC5a1QNBEwOrBI-sFambyKy5lF4SpInsRDXbrYLB9Q" },
        MoodDef { name: "Romance", color: Color32::from_rgb(244, 63, 94), thumb: "NTW2SQcwpsRpnY5S6pyymw82zlXebkeTsfly0h_RHEZG6DO1FPWT7buULrkPNtAtwxJMkyLWIRw-p_4" },
        MoodDef { name: "Sad", color: Color32::from_rgb(99, 102, 241), thumb: "0K0J7aA-vQaLqc71ZqSoDsZR5x0dIvjzJYLQfCoYSiCH18dvLXnwFJ9UYmQ1nLyUSXGPglupcHBhBqid" },
        MoodDef { name: "Sleep", color: Color32::from_rgb(129, 140, 248), thumb: "uABch78iXzNqPW5ot6KpF6cqrVqhx1c3L7VGRGqZDoV-0ZkjkodzE2nZH5sk7hRK59dHNWvdv7eSkhbW" },
        MoodDef { name: "Workout", color: Color32::from_rgb(239, 68, 68), thumb: "vccnCaZw3ie3ITUhRsRxOUwikeMmlL_xWIA5ilyx3A1ydiLt54tCc2hCJ_h0EkHgwSbImiX_XhMC-g" },
    ];

    let cols = if width > 1150.0 { 5 } else if width > 880.0 { 4 } else if width > 620.0 { 3 } else { 2 };
    let gap = 16.0;
    let card_w = (width - gap * (cols as f32 - 1.0)) / cols as f32;
    let card_h = 96.0;
    let rounding = card_h * 0.5;

    let rows = (MOODS.len() + cols - 1) / cols;
    let (grid_rect, _) = ui.allocate_exact_size(vec2(width, rows as f32 * (card_h + gap)), Sense::hover());

    for (i, mood) in MOODS.iter().enumerate() {
        let col = i % cols;
        let row = i / cols;
        let c_rect = Rect::from_min_size(
            pos2(grid_rect.left() + col as f32 * (card_w + gap), grid_rect.top() + row as f32 * (card_h + gap)),
            vec2(card_w, card_h),
        );
        let resp = ui.interact(c_rect, Id::new(("mood-card", i)), Sense::click());
        let hover = hover_of(ui, &resp);

        // Pre-bundled offline embedded texture for zero latency and offline support
        let embedded_tex = get_embedded_mood_texture(ui.ctx(), mood.name);

        // Radiant gradient background tinted by mood cover's dominant color
        let col_left = mood.color.gamma_multiply(if is_light { 0.16 + 0.10 * hover } else { 0.15 + 0.12 * hover });
        let col_right = mood.color.gamma_multiply(if is_light { 0.35 + 0.16 * hover } else { 0.42 + 0.20 * hover });

        // Draw rounded background filled with smoothly blended horizontal gradient
        paint_rounded_gradient(ui.painter(), c_rect, rounding, col_left, col_right);

        label(ui, pos2(c_rect.left() + 24.0, c_rect.top() + 30.0), Align2::LEFT_CENTER, mood.name, bold(19.0), t_color, card_w - 110.0);
        let dash_rect = Rect::from_min_size(pos2(c_rect.left() + 24.0, c_rect.bottom() - 26.0), vec2(32.0, 4.0));
        ui.painter().rect_filled(dash_rect, 2.0, mood.color);

        // Enlarged vinyl disk positioned cleanly inside the right hemisphere of the capsule
        let vinyl_center = pos2(c_rect.right() - rounding, c_rect.center().y);
        let vinyl_radius = rounding - 2.0;

        // Smooth rotation state starting at 0.0 (upright) and only advancing when hovered
        let rot_id = Id::new(("mood-card-rot", i));
        let mut angle: f32 = ui.ctx().data(|d| d.get_temp(rot_id).unwrap_or(0.0));
        if hover > 0.0 {
            ui.ctx().request_repaint_after(Duration::from_millis(16));
            let dt = ui.input(|inp| inp.stable_dt).min(0.05);
            angle += dt * 0.70;
            if angle >= std::f32::consts::TAU {
                angle -= std::f32::consts::TAU;
            }
            ui.ctx().data_mut(|d| d.insert_temp(rot_id, angle));
        }

        if saved.perf_placeholder_mood_art {
            draw_mood_peeking_vinyl(ui, cx.art, "", None, vinyl_center, vinyl_radius, angle, c_rect, rounding, mood.color);
        } else {
            let img_url = format!("https://lh3.googleusercontent.com/{}={}", mood.thumb, "w120-h120-l75-rj");
            let tex_id = embedded_tex.as_ref().map(|t| t.id());
            draw_mood_peeking_vinyl(ui, cx.art, &img_url, tex_id, vinyl_center, vinyl_radius, angle, c_rect, rounding, mood.color);
        }

        // Draw capsule stroke with matching corner radius for a clean, unbroken capsule
        let stroke_col = if hover > 0.0 { mood.color } else { mood.color.gamma_multiply(0.28) };
        ui.painter().rect_stroke(c_rect, rounding, Stroke::new(if hover > 0.0 { 1.5_f32 } else { 1.0_f32 }, stroke_col), StrokeKind::Inside);

        if resp.clicked() {
            cx.out.push(Action::Go(Route::Search(format!("{} music", mood.name))));
        }
    }
    ui.add_space(28.0);

    let (g_head, _) = ui.allocate_exact_size(vec2(width, 32.0), Sense::hover());
    ui.painter().text(pos2(g_head.left() + 10.0, g_head.center().y), Align2::CENTER_CENTER, icon::GUITAR, solid(18.0), pal_color);
    label(ui, pos2(g_head.left() + 26.0, g_head.center().y), Align2::LEFT_CENTER, "Genres", bold(19.0), t_color, width - 40.0);
    ui.add_space(10.0);

    struct GenreDef {
        name: &'static str,
        color: Color32,
        thumb: &'static str,
    }
    const GENRES: [GenreDef; 30] = [
        GenreDef { name: "African", color: Color32::from_rgb(16, 185, 129), thumb: "5iEV4BXK_LQvlOnb4fiS_6mn9ux0nmS3MSkYoG7kePZjPXNxDQOGFTZBU707BIK78rk4TyPWt2k1swo" },
        GenreDef { name: "Arabic", color: Color32::from_rgb(249, 115, 22), thumb: "Ox_xJNYqzLkHYdPcmtdCAhnsmAXkgKTNuhM2HGcfaXEq3hnkQAVK7rhV7ZerPCcIQ4tpVIzBIL2YFmo" },
        GenreDef { name: "Bengali", color: Color32::from_rgb(234, 179, 8), thumb: "twtZoAVWxJUgUk62bPEPDuxqXPEkReKeIc_31xi2jNRagPLYzBG356LUbBMB_xHJfbWWphbLWaIcsRA" },
        GenreDef { name: "Bhojpuri", color: Color32::from_rgb(236, 72, 153), thumb: "Ey-p72hOgNHfU0NxW6Ai1CD67kaxKeOll7agJg7G25BMcPlRNrkVpUn1rmFK_psiNdIAjueXype4o2WG" },
        GenreDef { name: "Carnatic classical", color: Color32::from_rgb(217, 119, 6), thumb: "Ql0IVQFj5EjQdzn4FJpbjnXlPMlmSWYtudKxhl_E_ZeCNDLPX7gHzBTk0tQQlDFGoxjrcVN53uWWf_8" },
        GenreDef { name: "Classical", color: Color32::from_rgb(148, 163, 184), thumb: "Ql0IVQFj5EjQdzn4FJpbjnXlPMlmSWYtudKxhl_E_ZeCNDLPX7gHzBTk0tQQlDFGoxjrcVN53uWWf_8" },
        GenreDef { name: "Country & Americana", color: Color32::from_rgb(59, 130, 246), thumb: "WhhEXIUv8zXrDDLaZmT1tOMmlls8JPOvu_mzwC5a1QNBEwOrBI-sFambyKy5lF4SpInsRDXbrYLB9Q" },
        GenreDef { name: "Dance & electronic", color: Color32::from_rgb(6, 182, 212), thumb: "eHXeI8ZwBw_VIoPjnmKuCs2TBuWMfLe2x3zrLQcnGsC1tfO5uzHBFD2dCi7ZhpcUlW8tS0NbE04hgUsU" },
        GenreDef { name: "Decades", color: Color32::from_rgb(16, 185, 129), thumb: "NPNY9n7Klaje5alEv_toJoRrjG-vaD2T9hdsiZKIA23kDU0jKQHZBI66-geguNEGtVp-ZwXTYdV7gLw" },
        GenreDef { name: "Desi hip-hop", color: Color32::from_rgb(168, 85, 247), thumb: "SMpT_3hW0yjMrAoiZ3EhiGP45ettuyjdSxJ2dHShO1N8hg1EOkBtv0sBRApF4bsSmIZw-w4BGilxMc8" },
        GenreDef { name: "Devotional", color: Color32::from_rgb(245, 158, 11), thumb: "WlWKWCVEhM2Tn6oZuY69QLCtU6J6rC0r5gWLuRLXeMNqWha9yYJXV9frC3-SSVvBvHr9TdtYIb7HJQ" },
        GenreDef { name: "Family", color: Color32::from_rgb(56, 189, 248), thumb: "R3LjYWeO4nKV-3BvqP4ESUFndRuyEVD68DLOKX2KpY-VW-Ran80TCeo10TEjUESONK0MbbhgrroE7v1J" },
        GenreDef { name: "Folk & acoustic", color: Color32::from_rgb(34, 197, 94), thumb: "J0m3mhwQYktptEg8IouqUm8EuO3u_sm0drLpNQCdA1PHmLkdfVsZY64Qi15_uqyIAbh1Fp6ixgLZAOz8" },
        GenreDef { name: "Ghazal/sufi", color: Color32::from_rgb(14, 165, 233), thumb: "rAuzuLfViDJUshG4WU2sHbQv6hFX6ZCnGpI-_ucalfi9RGDoZisfPx9iESN1--HSyeCmTc2YKfJO4wM" },
        GenreDef { name: "Gujarati", color: Color32::from_rgb(249, 115, 22), thumb: "twtZoAVWxJUgUk62bPEPDuxqXPEkReKeIc_31xi2jNRagPLYzBG356LUbBMB_xHJfbWWphbLWaIcsRA" },
        GenreDef { name: "Haryanvi", color: Color32::from_rgb(59, 130, 246), thumb: "SMpT_3hW0yjMrAoiZ3EhiGP45ettuyjdSxJ2dHShO1N8hg1EOkBtv0sBRApF4bsSmIZw-w4BGilxMc8" },
        GenreDef { name: "Hindi", color: Color32::from_rgb(245, 158, 11), thumb: "twtZoAVWxJUgUk62bPEPDuxqXPEkReKeIc_31xi2jNRagPLYzBG356LUbBMB_xHJfbWWphbLWaIcsRA" },
        GenreDef { name: "Hindustani classical", color: Color32::from_rgb(236, 72, 153), thumb: "Ql0IVQFj5EjQdzn4FJpbjnXlPMlmSWYtudKxhl_E_ZeCNDLPX7gHzBTk0tQQlDFGoxjrcVN53uWWf_8" },
        GenreDef { name: "Hip-hop", color: Color32::from_rgb(239, 68, 68), thumb: "SMpT_3hW0yjMrAoiZ3EhiGP45ettuyjdSxJ2dHShO1N8hg1EOkBtv0sBRApF4bsSmIZw-w4BGilxMc8" },
        GenreDef { name: "Indian indie", color: Color32::from_rgb(139, 92, 246), thumb: "Kz_AUVlrDSAEQ405NwMs94RMNe_65iiEpuw1P5xJe1-cuOirWXMw_LLLeCRUlKH5xaFbSfwVp7r6-A" },
        GenreDef { name: "Indian pop", color: Color32::from_rgb(16, 185, 129), thumb: "eHXeI8ZwBw_VIoPjnmKuCs2TBuWMfLe2x3zrLQcnGsC1tfO5uzHBFD2dCi7ZhpcUlW8tS0NbE04hgUsU" },
        GenreDef { name: "Indie & alternative", color: Color32::from_rgb(20, 184, 166), thumb: "Kz_AUVlrDSAEQ405NwMs94RMNe_65iiEpuw1P5xJe1-cuOirWXMw_LLLeCRUlKH5xaFbSfwVp7r6-A" },
        GenreDef { name: "J-Pop", color: Color32::from_rgb(244, 63, 94), thumb: "Vry7iLCt6cTHbTEEKH4t3-_WgRqkSFvqHjRn0j3vY2VbFMUPfpzvoEWBK3XdlBB_aBm3OmKOdzUi-8A" },
        GenreDef { name: "Jazz", color: Color32::from_rgb(59, 130, 246), thumb: "vtO-yvOzP9gdAIxfReYHTP-cICOzdEidVbt34vYpAmLGwZJTJJTzrn64YYoO2Ll33MLP--e1ZSwfEOV2" },
        GenreDef { name: "K-Pop", color: Color32::from_rgb(168, 85, 247), thumb: "Bse0tDvaNbxhbcxhprmh-0KEs04SgHG4rDwqqIeaWVSL9bDcvTKi6RVMJvUUDSzSBQ_5DZN76NwkX3I" },
        GenreDef { name: "Kannada", color: Color32::from_rgb(245, 158, 11), thumb: "NPNY9n7Klaje5alEv_toJoRrjG-vaD2T9hdsiZKIA23kDU0jKQHZBI66-geguNEGtVp-ZwXTYdV7gLw" },
        GenreDef { name: "Latin", color: Color32::from_rgb(234, 179, 8), thumb: "gxO4oCQCYLwC2jMivZ9nLqEvWOoc73U8hPYt4ejSOk5gXmBgevuyYFCoODBOa754Yt65BeRE0oiqK5Q" },
        GenreDef { name: "Malayalam", color: Color32::from_rgb(16, 185, 129), thumb: "NPNY9n7Klaje5alEv_toJoRrjG-vaD2T9hdsiZKIA23kDU0jKQHZBI66-geguNEGtVp-ZwXTYdV7gLw" },
        GenreDef { name: "Marathi", color: Color32::from_rgb(236, 72, 153), thumb: "twtZoAVWxJUgUk62bPEPDuxqXPEkReKeIc_31xi2jNRagPLYzBG356LUbBMB_xHJfbWWphbLWaIcsRA" },
        GenreDef { name: "Metal", color: Color32::from_rgb(148, 163, 184), thumb: "9Q3Bg10TTEpckT8loX0eSPzkxAGiD8mIAw6MgKHI92MNHvSQk2KtbGjwIrNOMKpp5Qw1QHoen8WvO5ct" },
    ];

    let g_cols = if width > 980.0 { 5 } else if width > 760.0 { 4 } else if width > 520.0 { 3 } else { 2 };
    let g_gap = 12.0;
    let g_card_w = (width - g_gap * (g_cols as f32 - 1.0)) / g_cols as f32;
    let g_card_h = 74.0;

    let g_rows = (GENRES.len() + g_cols - 1) / g_cols;
    let (g_grid, _) = ui.allocate_exact_size(vec2(width, g_rows as f32 * (g_card_h + g_gap)), Sense::hover());

    for (i, genre) in GENRES.iter().enumerate() {
        let col = i % g_cols;
        let row = i / g_cols;
        let c_rect = Rect::from_min_size(
            pos2(g_grid.left() + col as f32 * (g_card_w + g_gap), g_grid.top() + row as f32 * (g_card_h + g_gap)),
            vec2(g_card_w, g_card_h),
        );
        let resp = ui.interact(c_rect, Id::new(("genre-capsule", i)), Sense::click());
        let hover = hover_of(ui, &resp);

        let hover_anim = ui.ctx().animate_value_with_time(Id::new(("genre-hover-tilt", i)), if hover > 0.0 { 1.0 } else { 0.0 }, 0.20);
        if hover > 0.0 || hover_anim > 0.01 {
            ui.ctx().request_repaint();
        }

        // Pre-bundled offline embedded texture for genre
        let embedded_g_tex = get_embedded_genre_texture(ui.ctx(), genre.name);

        let bg_tint = genre.color.gamma_multiply(if is_light { 0.08 + 0.06 * hover_anim } else { 0.07 + 0.07 * hover_anim });
        ui.painter().rect_filled(c_rect, 14.0, bg_tint);
        let stroke_col = if hover_anim > 0.05 { genre.color.gamma_multiply(0.40 + 0.60 * hover_anim) } else { veil(0.10) };
        ui.painter().rect_stroke(c_rect, 14.0, Stroke::new(if hover > 0.0 { 1.5_f32 } else { 1.0_f32 }, stroke_col), StrokeKind::Inside);

        ui.painter().circle_filled(pos2(c_rect.left() + 18.0, c_rect.center().y), 4.5, genre.color);
        label(ui, pos2(c_rect.left() + 30.0, c_rect.center().y), Align2::LEFT_CENTER, genre.name, medium(13.5), t_color, g_card_w - 95.0);

        let thumb_size = 50.0;
        let thumb_center = pos2(c_rect.right() - 34.0, c_rect.center().y);
        // Continuously tilted with subtle wobble on hover
        let tilt_angle = 0.20 + 0.08 * hover_anim;

        if saved.perf_placeholder_mood_art {
            let half = thumb_size * 0.5;
            let cos_a = tilt_angle.cos();
            let sin_a = tilt_angle.sin();
            let rot = |dx: f32, dy: f32| -> Pos2 {
                pos2(thumb_center.x + dx * cos_a - dy * sin_a, thumb_center.y + dx * sin_a + dy * cos_a)
            };
            let p0 = rot(-half, -half);
            let p1 = rot(half, -half);
            let p2 = rot(half, half);
            let p3 = rot(-half, half);
            let mut mesh = egui::Mesh::default();
            let bg = genre.color.gamma_multiply(0.20 + 0.20 * hover_anim);
            mesh.vertices.push(egui::epaint::Vertex { pos: p0, uv: Pos2::ZERO, color: bg });
            mesh.vertices.push(egui::epaint::Vertex { pos: p1, uv: Pos2::ZERO, color: bg });
            mesh.vertices.push(egui::epaint::Vertex { pos: p2, uv: Pos2::ZERO, color: bg });
            mesh.vertices.push(egui::epaint::Vertex { pos: p3, uv: Pos2::ZERO, color: bg });
            mesh.indices.extend_from_slice(&[0, 1, 2, 0, 2, 3]);
            ui.painter().add(Shape::mesh(mesh));
            ui.painter().text(thumb_center, Align2::CENTER_CENTER, icon::MUSIC_NOTE, glyph(15.0), genre.color);
        } else {
            let img_url = format!("https://lh3.googleusercontent.com/{}={}", genre.thumb, "w120-h120-l75-rj");
            let border = if hover_anim > 0.05 { Some(genre.color) } else { Some(veil(0.20)) };
            let tex_id = embedded_g_tex.as_ref().map(|t| t.id());
            draw_tilted_artwork(ui, cx.art, &img_url, tex_id, thumb_center, thumb_size, tilt_angle, border);
        }

        if resp.clicked() {
            cx.out.push(Action::Go(Route::Search(genre.name.to_owned())));
        }
    }
}

fn library_page_view(ui: &mut Ui, cx: &mut Cx, saved: &crate::app::Saved, library_items: &[Item], archive: &ArchiveView<'_>) {
    let width = ui.available_width();
    let is_light = saved.theme_mode == ThemeMode::Light;
    let t_color = if is_light { Color32::from_rgb(24, 28, 36) } else { TEXT };
    let m_color = if is_light { Color32::from_rgb(100, 110, 125) } else { MUTED };
    let pal_color = saved.theme_palette.color();

    // 1. Top Header Row: "Library" title on left, "Import (EXPERIMENTAL)" & "+ New Playlist" on right
    let (btn_bg, btn_hov) = (veil(0.06), veil(0.11));
    let draw_new_pl = |ui: &mut Ui, rect: Rect| -> bool {
        let resp = ui.interact(rect, Id::new("lib-new-playlist-btn"), Sense::click());
        let hov = hover_of(ui, &resp);
        ui.painter().rect_filled(rect, 16.0, btn_bg.lerp_to_gamma(btn_hov, hov));
        ui.painter().rect_stroke(rect, 16.0, Stroke::new(1.0_f32, veil(0.12 + 0.08 * hov)), StrokeKind::Inside);
        ui.painter().text(pos2(rect.left() + 16.0, rect.center().y), Align2::CENTER_CENTER, icon::PLUS, solid(13.0), t_color);
        label(ui, pos2(rect.left() + 28.0, rect.center().y), Align2::LEFT_CENTER, "New Playlist", medium(12.5), t_color, 85.0);
        resp.clicked()
    };
    let draw_import = |ui: &mut Ui, rect: Rect| -> bool {
        let resp = ui.interact(rect, Id::new("lib-import-btn"), Sense::click());
        let hov = hover_of(ui, &resp);
        ui.painter().rect_filled(rect, 16.0, btn_bg.lerp_to_gamma(btn_hov, hov));
        ui.painter().rect_stroke(rect, 16.0, Stroke::new(1.0_f32, veil(0.12 + 0.08 * hov)), StrokeKind::Inside);
        ui.painter().text(pos2(rect.left() + 16.0, rect.center().y), Align2::CENTER_CENTER, icon::VINYL_RECORD, glyph(13.0), t_color);
        label(ui, pos2(rect.left() + 28.0, rect.center().y), Align2::LEFT_CENTER, "Import", medium(12.5), t_color, 52.0);
        let exp_badge_rect = Rect::from_center_size(pos2(rect.right() - 44.0, rect.center().y), vec2(74.0, 18.0));
        ui.painter().rect_filled(exp_badge_rect, 9.0, Color32::from_rgba_unmultiplied(220, 38, 38, 36));
        ui.painter().rect_stroke(exp_badge_rect, 9.0, Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(220, 38, 38, 120)), StrokeKind::Inside);
        ui.painter().text(exp_badge_rect.center(), Align2::CENTER_CENTER, "EXPERIMENTAL", bold(9.0), Color32::from_rgb(248, 113, 113));
        resp.clicked()
    };

    if width >= 530.0 {
        let (head_rect, _) = ui.allocate_exact_size(vec2(width, 48.0), Sense::hover());
        label(ui, pos2(head_rect.left(), head_rect.center().y), Align2::LEFT_CENTER, "Library", bold(32.0), t_color, 200.0);
        let mut right_x = head_rect.right();
        let new_pl_w = 118.0;
        let new_pl_rect = Rect::from_min_size(pos2(right_x - new_pl_w, head_rect.center().y - 16.0), vec2(new_pl_w, 32.0));
        right_x -= new_pl_w + 10.0;
        if draw_new_pl(ui, new_pl_rect) {
            cx.out.push(Action::PromptCreatePlaylist);
        }
        let import_w = 184.0;
        let import_rect = Rect::from_min_size(pos2(right_x - import_w, head_rect.center().y - 16.0), vec2(import_w, 32.0));
        if draw_import(ui, import_rect) {
            cx.out.push(Action::ImportLocalFolder);
        }
    } else {
        let (head_rect, _) = ui.allocate_exact_size(vec2(width, 42.0), Sense::hover());
        label(ui, pos2(head_rect.left(), head_rect.center().y), Align2::LEFT_CENTER, "Library", bold(30.0), t_color, width);
        ui.add_space(6.0);
        ui.horizontal_wrapped(|ui| {
            let (imp_r, _) = ui.allocate_exact_size(vec2(184.0, 32.0), Sense::hover());
            if draw_import(ui, imp_r) {
                cx.out.push(Action::ImportLocalFolder);
            }
            let (new_r, _) = ui.allocate_exact_size(vec2(118.0, 32.0), Sense::hover());
            if draw_new_pl(ui, new_r) {
                cx.out.push(Action::PromptCreatePlaylist);
            }
        });
    }

    ui.add_space(14.0);

    // 2. Filter Chips: All, Playlists, Albums, Artists, Songs, Uploads, Local
    let filter_id = Id::new("library-active-filter-chip");
    let cur_filter_idx: usize = ui.data(|d| d.get_temp(filter_id)).unwrap_or(0);

    let filters: [(&str, &str); 7] = [
        (icon::SPARKLE, "All"),
        (icon::LIST, "Playlists"),
        (icon::VINYL_RECORD, "Albums"),
        (icon::USER, "Artists"),
        (icon::MUSIC_NOTE, "Songs"),
        (icon::CLOUD_ARROW_UP, "Uploads"),
        (icon::FOLDER, "Local"),
    ];

    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(8.0, 8.0);
        for (idx, (sym, name)) in filters.iter().enumerate() {
            let is_active = idx == cur_filter_idx;
            let pill_w = 26.0 + name.len() as f32 * 7.5 + 16.0;
            let (pill_rect, resp) = ui.allocate_exact_size(vec2(pill_w, 32.0), Sense::click());
            let hover = hover_of(ui, &resp);

            if is_active {
                let on_pal = contrast_text_for(pal_color);
                ui.painter().rect_filled(pill_rect, 16.0, pal_color);
                ui.painter().text(pos2(pill_rect.left() + 14.0, pill_rect.center().y), Align2::CENTER_CENTER, *sym, glyph(12.5), on_pal);
                label(ui, pos2(pill_rect.left() + 26.0, pill_rect.center().y), Align2::LEFT_CENTER, *name, bold(12.0), on_pal, pill_w - 30.0);
            } else {
                ui.painter().rect_filled(pill_rect, 16.0, veil(0.04 + 0.04 * hover));
                ui.painter().rect_stroke(pill_rect, 16.0, Stroke::new(1.0_f32, veil(0.06)), StrokeKind::Inside);
                ui.painter().text(pos2(pill_rect.left() + 14.0, pill_rect.center().y), Align2::CENTER_CENTER, *sym, glyph(12.5), m_color);
                label(ui, pos2(pill_rect.left() + 26.0, pill_rect.center().y), Align2::LEFT_CENTER, *name, medium(12.0), if hover > 0.1 { t_color } else { m_color }, pill_w - 30.0);
            }

            if resp.clicked() {
                ui.data_mut(|d| d.insert_temp(filter_id, idx));
            }
        }
    });
    ui.add_space(20.0);

    // 3. Filtered Content
    match cur_filter_idx {
        0 | 1 | 2 => {
            enum LibCardTarget {
                Songs,
                Recent,
                Offline,
                CustomPlaylist(String),
                Browse(String),
            }
            struct LibCard {
                title: String,
                subtitle: String,
                bg: Color32,
                cover: Option<String>,
                target: LibCardTarget,
                icon_sym: &'static str,
            }

            let card_size = 160.0;
            let card_gap = 18.0;
            let cols = ((width + card_gap) / (card_size + card_gap)).floor().max(2.0) as usize;

            let mut all_cards: Vec<LibCard> = Vec::new();
            if cur_filter_idx == 0 {
                all_cards.push(LibCard {
                    title: "On Repeat".into(),
                    subtitle: format!("{} songs", saved.liked.len()),
                    bg: Color32::from_rgb(45, 24, 34),
                    cover: None,
                    target: LibCardTarget::Songs,
                    icon_sym: icon::ARROWS_CLOCKWISE,
                });

                let recent_sub = if saved.recent.is_empty() {
                    "No tracks yet".to_owned()
                } else {
                    format!("{} tracks", saved.recent.len())
                };
                let recent_cover = saved
                    .recent
                    .first()
                    .map(|s| saved.covers.of(s).to_string())
                    .filter(|c| !c.is_empty());
                all_cards.push(LibCard {
                    title: "Recently Played".into(),
                    subtitle: recent_sub,
                    bg: Color32::from_rgb(24, 34, 48),
                    cover: recent_cover,
                    target: LibCardTarget::Recent,
                    icon_sym: icon::CLOCK_COUNTER_CLOCKWISE,
                });

                let (dl_cnt, loc_cnt, _) = crate::offline::offline_counts();
                let off_total = dl_cnt + loc_cnt;
                let off_sub = if off_total == 0 {
                    "Downloads & Local".to_owned()
                } else {
                    format!("{off_total} tracks")
                };
                all_cards.push(LibCard {
                    title: "Offline & Local".into(),
                    subtitle: off_sub,
                    bg: Color32::from_rgb(22, 40, 34),
                    cover: None,
                    target: LibCardTarget::Offline,
                    icon_sym: icon::ARROW_DOWN,
                });
            }

            if cur_filter_idx == 0 || cur_filter_idx == 1 {
                for pl in &saved.playlists {
                    let cover = pl.songs.first().map(|s| saved.covers.of(s).to_string());
                    all_cards.push(LibCard {
                        title: pl.name.clone(),
                        subtitle: format!("{} songs", pl.songs.len()),
                        bg: Color32::from_rgb(26, 27, 36),
                        cover,
                        target: LibCardTarget::CustomPlaylist(pl.id.clone()),
                        icon_sym: icon::LIST,
                    });
                }
            }

            // Saved & pinned items from YouTube Music library, filtered strictly per tab
            let mut seen_browse: std::collections::HashSet<String> = std::collections::HashSet::new();
            for item in saved.pinned.iter().chain(library_items.iter()) {
                if item.browse_id.is_empty() || item.is_artist {
                    continue;
                }
                let is_album = item.browse_id.starts_with("MPRE")
                    || item.subtitle.to_lowercase().contains("album")
                    || item.subtitle.to_lowercase().contains("ep")
                    || item.subtitle.to_lowercase().contains("single");
                match cur_filter_idx {
                    1 if is_album => continue,
                    2 if !is_album => continue,
                    _ => {}
                }
                if !seen_browse.insert(item.browse_id.clone()) {
                    continue;
                }
                let sub = if item.subtitle.is_empty() {
                    if is_album { "Album" } else { "Playlist" }.to_owned()
                } else {
                    item.subtitle.clone()
                };
                let cover = if item.thumb.is_empty() { None } else { Some(item.thumb.clone()) };
                all_cards.push(LibCard {
                    title: item.title.clone(),
                    subtitle: sub,
                    bg: Color32::from_rgb(26, 27, 36),
                    cover,
                    target: LibCardTarget::Browse(item.browse_id.clone()),
                    icon_sym: if is_album { icon::VINYL_RECORD } else { icon::LIST },
                });
            }

            if all_cards.is_empty() {
                let (head, sub) = if cur_filter_idx == 1 {
                    ("No playlists yet", "Create a playlist with '+ New Playlist' or save one from YouTube Music.")
                } else {
                    ("No saved albums yet", "Albums you pin or save to your YouTube Music library appear here.")
                };
                message(ui, if cur_filter_idx == 1 { icon::LIST } else { icon::VINYL_RECORD }, head, sub);
            } else {
                let rows = (all_cards.len() + cols - 1) / cols;
                let (grid_rect, _) = ui.allocate_exact_size(vec2(width, rows as f32 * (card_size + 48.0 + card_gap)), Sense::hover());

                for (i, card) in all_cards.iter().enumerate() {
                    let col = i % cols;
                    let row = i / cols;
                    let c_x = grid_rect.left() + col as f32 * (card_size + card_gap);
                    let c_y = grid_rect.top() + row as f32 * (card_size + 48.0 + card_gap);
                    let img_rect = Rect::from_min_size(pos2(c_x, c_y), Vec2::splat(card_size));
                    let entire_card_rect = Rect::from_min_size(pos2(c_x, c_y), vec2(card_size, card_size + 44.0));
                    let resp = ui.interact(entire_card_rect, Id::new(("lib-card", cur_filter_idx, i)), Sense::click());
                    let hover = hover_of(ui, &resp);

                    ui.painter().rect_filled(img_rect, 14.0, card.bg);
                    ui.painter().rect_stroke(img_rect, 14.0, Stroke::new(if hover > 0.0 { 1.5_f32 } else { 1.0_f32 }, if hover > 0.0 { pal_color } else { veil(0.08) }), StrokeKind::Inside);

                    if let Some(c_url) = &card.cover {
                        if !c_url.is_empty() {
                            artwork(ui, cx.art, c_url, img_rect, 14.0);
                        }
                    } else {
                        let ic_col = if card.icon_sym == icon::ARROWS_CLOCKWISE {
                            Color32::from_rgb(244, 63, 94)
                        } else {
                            pal_color
                        };
                        ui.painter().text(img_rect.center(), Align2::CENTER_CENTER, card.icon_sym, glyph(40.0), ic_col);
                    }

                    label(ui, pos2(c_x + 2.0, img_rect.bottom() + 12.0), Align2::LEFT_CENTER, &card.title, bold(14.5), t_color, card_size - 4.0);
                    label(ui, pos2(c_x + 2.0, img_rect.bottom() + 28.0), Align2::LEFT_CENTER, &card.subtitle, sans(12.0), m_color, card_size - 4.0);

                    if resp.clicked() {
                        match &card.target {
                            LibCardTarget::Songs => ui.data_mut(|d| d.insert_temp(filter_id, 4usize)),
                            LibCardTarget::Recent => cx.out.push(Action::Go(Route::Recent)),
                            LibCardTarget::Offline => cx.out.push(Action::Go(Route::Offline)),
                            LibCardTarget::CustomPlaylist(pl_id) => cx.out.push(Action::Go(Route::CustomPlaylist(pl_id.clone()))),
                            LibCardTarget::Browse(browse_id) => cx.out.push(Action::Go(Route::Browse(browse_id.clone()))),
                        }
                    }
                }
            }
        }
        4 => {
            // Songs Table (Liked tracks)
            let empty = ["No liked songs yet", "Tap the heart on any track to keep it here."];
            local(ui, cx, "Liked songs", icon::HEART, &saved.liked, empty, false);
        }
        3 => {
            // Artists View
            let mut artist_counts: std::collections::BTreeMap<String, usize> = std::collections::BTreeMap::new();
            for s in &saved.liked {
                for (artist_name, _) in &s.artists {
                    *artist_counts.entry(artist_name.clone()).or_insert(0) += 1;
                }
                if s.artists.is_empty() && !s.subtitle.is_empty() {
                    *artist_counts.entry(s.subtitle.clone()).or_insert(0) += 1;
                }
            }
            if artist_counts.is_empty() {
                let empty = ["No artists in library", "Like some tracks to see your favorite artists here."];
                local(ui, cx, "Artists", icon::USER, &[], empty, false);
            } else {
                for (artist, count) in artist_counts {
                    let (row, r_resp) = ui.allocate_exact_size(vec2(width, 42.0), Sense::click());
                    let r_hov = hover_of(ui, &r_resp);
                    if r_hov > 0.0 {
                        ui.painter().rect_filled(row, 6.0, veil(0.06 * r_hov));
                    }
                    ui.painter().text(pos2(row.left() + 20.0, row.center().y), Align2::CENTER_CENTER, icon::USER, glyph(16.0), pal_color);
                    label(ui, pos2(row.left() + 44.0, row.center().y), Align2::LEFT_CENTER, &artist, bold(14.0), t_color, width - 120.0);
                    label(ui, pos2(row.right() - 20.0, row.center().y), Align2::RIGHT_CENTER, &format!("{} songs", count), sans(12.0), m_color, 80.0);
                    if r_resp.clicked() {
                        cx.out.push(Action::Go(Route::Search(artist)));
                    }
                }
            }
        }
        5 => {
            message(
                ui,
                icon::CLOUD_ARROW_UP,
                "No uploaded tracks",
                "Uploaded tracks synced from your YouTube Music account will appear here.",
            );
        }
        _ => {
            offline_library_body(ui, cx, saved, archive, false);
        }
    }
}

struct ArchiveView<'a> {
    query: &'a str,
    results: &'a [crate::archive::ArchiveItem],
    loading: bool,
    error: Option<&'a str>,
    selected: Option<&'a crate::archive::ArchiveItem>,
    tracks: &'a [crate::archive::ArchiveTrack],
    tracks_loading: bool,
}

fn format_secs_mmss(secs: u64) -> String {
    if secs == 0 {
        return "—".to_owned();
    }
    let m = secs / 60;
    let s = secs % 60;
    format!("{m}:{s:02}")
}

fn archive_flac_view(
    ui: &mut Ui,
    cx: &mut Cx,
    archive: &ArchiveView<'_>,
    width: f32,
    t_color: Color32,
    m_color: Color32,
    pal_color: Color32,
    show_search_bar: bool,
) {
    let q_id = Id::new("archive-flac-search-input");
    let mut input: String = ui.data(|d| d.get_temp(q_id)).unwrap_or_else(|| archive.query.to_owned());

    if show_search_bar {
        // Search bar + Search button
        let btn_w = 88.0;
        let gap = 8.0;
        let bar_w = (width - btn_w - gap).max(120.0);
        let mut trigger_search = false;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing = vec2(gap, 0.0);
            let (search_rect, _) = ui.allocate_exact_size(vec2(bar_w, 38.0), Sense::hover());
            ui.painter().rect_filled(search_rect, 19.0, veil(0.05));
            ui.painter().rect_stroke(search_rect, 19.0, Stroke::new(1.0_f32, veil(0.09)), StrokeKind::Inside);
            ui.painter().text(
                pos2(search_rect.left() + 16.0, search_rect.center().y),
                Align2::CENTER_CENTER,
                icon::MAGNIFYING_GLASS,
                glyph(14.0),
                m_color,
            );
            let inner = Rect::from_min_max(
                pos2(search_rect.left() + 36.0, search_rect.top()),
                pos2(search_rect.right() - if input.is_empty() { 14.0 } else { 32.0 }, search_rect.bottom()),
            );
            ui.scope_builder(
                UiBuilder::new()
                    .max_rect(inner)
                    .layout(egui::Layout::left_to_right(Align::Center)),
                |ui| {
                    let te = egui::TextEdit::singleline(&mut input)
                        .frame(false)
                        .margin(Margin::ZERO)
                        .font(sans(13.0))
                        .text_color(t_color)
                        .hint_text(RichText::new("Search Internet Archive for lossless FLAC (e.g. bollywood, album, artist)...").color(FAINT))
                        .desired_width(inner.width());
                    let resp = ui.add(te);
                    if resp.changed() {
                        ui.data_mut(|d| d.insert_temp(q_id, input.clone()));
                    }
                    if resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                        trigger_search = true;
                    }
                },
            );
            if !input.is_empty() {
                let clr_r = Rect::from_center_size(pos2(search_rect.right() - 16.0, search_rect.center().y), Vec2::splat(22.0));
                if icon_button(ui, clr_r, Id::new("archive-clr-q"), icon::X, glyph(12.0), m_color, "Clear search").clicked() {
                    input.clear();
                    ui.data_mut(|d| d.insert_temp(q_id, String::new()));
                }
            }
            let (btn_r, _) = ui.allocate_exact_size(vec2(btn_w, 38.0), Sense::hover());
            let on_pal = contrast_text_for(pal_color);
            if history_action_pill(
                ui,
                btn_r,
                Id::new("archive-search-btn"),
                icon::MAGNIFYING_GLASS,
                "Search",
                on_pal,
                on_pal,
                pal_color,
                pal_color.lerp_to_gamma(Color32::WHITE, 0.14),
            ).clicked() {
                trigger_search = true;
            }
        });

        if trigger_search && !input.trim().is_empty() {
            cx.out.push(Action::ArchiveSearch(input.trim().to_owned()));
        }
    }

    ui.add_space(6.0);
    let flac_dir = crate::offline::get_offline_flac_dir();
    label(
        ui,
        ui.cursor().left_top() + vec2(0.0, 8.0),
        Align2::LEFT_CENTER,
        &format!("Saved separately to {}", flac_dir.display()),
        sans(11.0),
        FAINT,
        width,
    );
    ui.add_space(22.0);

    if crate::offline::is_offline_mode() {
        message(
            ui,
            icon::CLOUD_ARROW_UP,
            "Offline Mode is active",
            "Turn off Offline Mode to search and download lossless FLAC tracks from Internet Archive.",
        );
        return;
    }

    // Selected album / item detail view
    if let Some(item) = archive.selected {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing = vec2(8.0, 0.0);
            let (back_r, _) = ui.allocate_exact_size(vec2(82.0, 30.0), Sense::hover());
            if history_action_pill(
                ui,
                back_r,
                Id::new("archive-back-btn"),
                icon::CARET_LEFT,
                "Back",
                t_color,
                t_color,
                veil(0.06),
                veil(0.12),
            ).clicked() {
                cx.out.push(Action::ArchiveBack);
            }
            if !archive.tracks_loading && !archive.tracks.is_empty() {
                let dl_lbl = format!("Download all ({})", archive.tracks.len());
                let dl_w = (44.0 + dl_lbl.len() as f32 * 7.2).max(140.0);
                let (dl_all_r, _) = ui.allocate_exact_size(vec2(dl_w, 30.0), Sense::hover());
                let on_pal = contrast_text_for(pal_color);
                if history_action_pill(
                    ui,
                    dl_all_r,
                    Id::new("archive-dl-all"),
                    icon::ARROW_DOWN,
                    &dl_lbl,
                    on_pal,
                    on_pal,
                    pal_color,
                    pal_color.lerp_to_gamma(Color32::WHITE, 0.14),
                ).clicked() {
                    cx.out.push(Action::ArchiveDownloadAll(archive.tracks.to_vec()));
                }
            }
        });
        ui.add_space(10.0);

        let (hdr, _) = ui.allocate_exact_size(vec2(width, 68.0), Sense::hover());
        let art_r = Rect::from_min_size(hdr.min, Vec2::splat(60.0));
        artwork(ui, cx.art, &item.thumb_url, art_r, 8.0);
        let txt_x = art_r.right() + 14.0;
        let txt_w = (width - 80.0).max(80.0);
        label(ui, pos2(txt_x, hdr.top() + 16.0), Align2::LEFT_CENTER, &item.title, bold(18.0), t_color, txt_w);
        let meta = format!(
            "{}{}{}{} downloads",
            if item.creator.is_empty() { "Internet Archive" } else { &item.creator },
            if item.year.is_empty() { "" } else { " · " },
            item.year,
            if item.downloads > 0 { format!(" · {}", item.downloads) } else { String::new() }
        );
        label(ui, pos2(txt_x, hdr.top() + 38.0), Align2::LEFT_CENTER, &meta, sans(12.0), m_color, txt_w);
        ui.add_space(10.0);

        if archive.tracks_loading {
            message(ui, icon::ARROWS_CLOCKWISE, "Loading tracks...", "Fetching FLAC tracklist from Internet Archive.");
        } else if let Some(err) = archive.error {
            message(ui, icon::WARNING, "Failed to load tracks", err);
        } else if archive.tracks.is_empty() {
            message(ui, icon::MUSIC_NOTE, "No FLAC files found", "This Archive item does not expose direct .flac audio files.");
        } else {
            // Inner search bar to filter tracks inside this Archive collection
            let f_id = Id::new(("archive-inner-filter", &item.identifier));
            let mut inner_q: String = ui.data(|d| d.get_temp(f_id)).unwrap_or_default();
            let (f_rect, _) = ui.allocate_exact_size(vec2(width, 34.0), Sense::hover());
            ui.painter().rect_filled(f_rect, 17.0, veil(0.05));
            ui.painter().rect_stroke(f_rect, 17.0, Stroke::new(1.0_f32, veil(0.09)), StrokeKind::Inside);
            ui.painter().text(
                pos2(f_rect.left() + 14.0, f_rect.center().y),
                Align2::CENTER_CENTER,
                icon::MAGNIFYING_GLASS,
                glyph(13.0),
                m_color,
            );
            let f_inner = Rect::from_min_max(
                pos2(f_rect.left() + 32.0, f_rect.top()),
                pos2(f_rect.right() - if inner_q.is_empty() { 14.0 } else { 32.0 }, f_rect.bottom()),
            );
            ui.scope_builder(
                UiBuilder::new()
                    .max_rect(f_inner)
                    .layout(egui::Layout::left_to_right(Align::Center)),
                |ui| {
                    let te = egui::TextEdit::singleline(&mut inner_q)
                        .frame(false)
                        .margin(Margin::ZERO)
                        .font(sans(12.5))
                        .text_color(t_color)
                        .hint_text(RichText::new("Search inside this collection (song, artist, filename)...").color(FAINT))
                        .desired_width(f_inner.width());
                    if ui.add(te).changed() {
                        ui.data_mut(|d| d.insert_temp(f_id, inner_q.clone()));
                    }
                },
            );
            if !inner_q.is_empty() {
                let clr_r = Rect::from_center_size(pos2(f_rect.right() - 16.0, f_rect.center().y), Vec2::splat(20.0));
                if icon_button(ui, clr_r, Id::new(("archive-inner-clr", &item.identifier)), icon::X, glyph(11.5), m_color, "Clear filter").clicked() {
                    inner_q.clear();
                    ui.data_mut(|d| d.insert_temp(f_id, String::new()));
                }
            }
            ui.add_space(6.0);

            let q_low = inner_q.trim().to_lowercase();
            let filtered: Vec<(usize, &crate::archive::ArchiveTrack)> = archive
                .tracks
                .iter()
                .enumerate()
                .filter(|(_, t)| {
                    q_low.is_empty()
                        || t.title.to_lowercase().contains(&q_low)
                        || t.artist.to_lowercase().contains(&q_low)
                        || t.filename.to_lowercase().contains(&q_low)
                })
                .collect();
            if !q_low.is_empty() {
                label(
                    ui,
                    ui.cursor().left_top() + vec2(4.0, 6.0),
                    Align2::LEFT_CENTER,
                    &format!("{} of {} tracks", filtered.len(), archive.tracks.len()),
                    sans(11.0),
                    FAINT,
                    width,
                );
                ui.add_space(16.0);
            }
            let all_same_num = archive.tracks.len() > 1
                && archive.tracks.iter().all(|t| t.track_num == archive.tracks[0].track_num);

            if filtered.is_empty() {
                message(ui, icon::MAGNIFYING_GLASS, "No matching tracks", "Try a different keyword inside this collection.");
            }
            for (idx, t) in filtered {
                let tid = crate::offline::archive_track_id(&t.identifier, &t.filename);
                let is_saved = crate::offline::is_track_offline(&tid);
                let (row, _) = ui.allocate_exact_size(vec2(width, 48.0), Sense::hover());
                let row_hov = ui.input(|i| i.pointer.hover_pos().is_some_and(|p| row.contains(p)));
                if row_hov {
                    ui.painter().rect_filled(row, 8.0, veil(0.05));
                }
                let num_s = if all_same_num || t.track_num == 0 {
                    (idx + 1).to_string()
                } else {
                    t.track_num.to_string()
                };
                label(ui, pos2(row.left() + 18.0, row.center().y), Align2::CENTER_CENTER, &num_s, sans(12.5), FAINT, 28.0);
                let title_w = (width - 260.0).max(80.0);
                label(ui, pos2(row.left() + 40.0, row.center().y - 8.0), Align2::LEFT_CENTER, &t.title, bold(13.5), t_color, title_w);
                label(ui, pos2(row.left() + 40.0, row.center().y + 9.0), Align2::LEFT_CENTER, &t.artist, sans(11.5), m_color, title_w);

                // Format pill
                let fmt_text = if t.format_label.is_empty() { "FLAC" } else { &t.format_label };
                let pill_w = (fmt_text.len() as f32 * 6.5 + 14.0).clamp(40.0, 90.0);
                let pill_r = Rect::from_center_size(pos2(row.right() - 165.0, row.center().y), vec2(pill_w, 18.0));
                ui.painter().rect_filled(pill_r, 4.0, Color32::from_rgb(56, 189, 248).gamma_multiply(0.16));
                ui.painter().text(pill_r.center(), Align2::CENTER_CENTER, fmt_text, bold(9.0), Color32::from_rgb(125, 211, 252));

                let mb = t.size_bytes as f64 / (1024.0 * 1024.0);
                let size_s = if mb > 0.05 { format!("{mb:.1} MB") } else { String::new() };
                label(ui, pos2(row.right() - 88.0, row.center().y), Align2::RIGHT_CENTER, &size_s, sans(11.5), FAINT, 56.0);
                label(ui, pos2(row.right() - 44.0, row.center().y), Align2::RIGHT_CENTER, &format_secs_mmss(t.duration_secs), sans(12.0), m_color, 44.0);

                let act_r = Rect::from_center_size(pos2(row.right() - 18.0, row.center().y), Vec2::splat(28.0));
                if is_saved {
                    ui.painter().circle_filled(act_r.center(), 11.0, Color32::from_rgb(74, 222, 128).gamma_multiply(0.18));
                    ui.painter().text(act_r.center(), Align2::CENTER_CENTER, icon::CHECK, bold(12.0), Color32::from_rgb(74, 222, 128));
                } else if icon_button(
                    ui,
                    act_r,
                    Id::new(("archive-dl-track", &t.identifier, &t.filename)),
                    icon::ARROW_DOWN,
                    glyph(13.0),
                    t_color,
                    "Download FLAC",
                ).clicked() {
                    cx.out.push(Action::ArchiveDownloadTrack(t.clone()));
                }
            }
        }
        return;
    }

    // Search results list
    if archive.loading {
        message(ui, icon::ARROWS_CLOCKWISE, "Searching Internet Archive...", "Looking for lossless FLAC releases.");
    } else if let Some(err) = archive.error {
        message(ui, icon::WARNING, "Archive search error", err);
    } else if archive.results.is_empty() {
        message(
            ui,
            icon::MUSIC_NOTE,
            "Search lossless FLAC on Internet Archive",
            "Type an album, artist, or soundtrack above and press Enter. Downloads are saved directly as .flac files in offline\\flac\\.",
        );
    } else {
        for item in archive.results {
            let (row, resp) = ui.allocate_exact_size(vec2(width, 58.0), Sense::click());
            let hov = hover_of(ui, &resp);
            if hov > 0.0 {
                ui.painter().rect_filled(row, 8.0, veil(0.06 * hov));
            }
            let art_r = Rect::from_center_size(pos2(row.left() + 28.0, row.center().y), Vec2::splat(44.0));
            artwork(ui, cx.art, &item.thumb_url, art_r, 6.0);
            let txt_x = art_r.right() + 12.0;
            let txt_w = (width - 150.0).max(80.0);
            label(ui, pos2(txt_x, row.center().y - 9.0), Align2::LEFT_CENTER, &item.title, bold(13.5), t_color, txt_w);
            let sub = format!(
                "{}{}{}",
                if item.creator.is_empty() { "Internet Archive" } else { &item.creator },
                if item.year.is_empty() { "" } else { " · " },
                item.year
            );
            label(ui, pos2(txt_x, row.center().y + 9.0), Align2::LEFT_CENTER, &sub, sans(12.0), m_color, txt_w);
            if item.downloads > 0 {
                label(
                    ui,
                    pos2(row.right() - 18.0, row.center().y),
                    Align2::RIGHT_CENTER,
                    &format!("{} dl", item.downloads),
                    sans(11.5),
                    FAINT,
                    80.0,
                );
            }
            if resp.clicked() {
                cx.out.push(Action::ArchiveOpenItem(item.clone()));
            }
        }
    }
}

fn offline_library_body(ui: &mut Ui, cx: &mut Cx, saved: &crate::app::Saved, archive: &ArchiveView<'_>, show_header: bool) {
    let width = ui.available_width();
    let is_light = saved.theme_mode == ThemeMode::Light;
    let t_color = if is_light { Color32::from_rgb(24, 28, 36) } else { TEXT };
    let m_color = if is_light { Color32::from_rgb(100, 110, 125) } else { MUTED };
    let pal_color = saved.theme_palette.color();

    let (dl_cnt, loc_cnt, pl_cnt) = crate::offline::offline_counts();
    let vault_mb = crate::offline::vault_size_bytes() as f64 / (1024.0 * 1024.0);
    let tracks = crate::offline::snapshot_tracks();
    let playlists = crate::offline::snapshot_playlists();

    if show_header {
        ui.add_space(6.0);
        let (head_r, _) = ui.allocate_exact_size(vec2(width, 46.0), Sense::hover());
        label(ui, pos2(head_r.left(), head_r.top() + 14.0), Align2::LEFT_CENTER, "Offline & Local", bold(30.0), t_color, width - 160.0);
        let sub = format!("{dl_cnt} downloaded · {loc_cnt} local files · {pl_cnt} playlists · {vault_mb:.1} MB");
        label(ui, pos2(head_r.left(), head_r.top() + 38.0), Align2::LEFT_CENTER, &sub, sans(12.5), m_color, width);
        ui.add_space(14.0);
    }

    // Action toolbar
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(8.0, 8.0);
        let (f_r, _) = ui.allocate_exact_size(vec2(126.0, 30.0), Sense::hover());
        if history_action_pill(
            ui,
            f_r,
            Id::new("offline-import-folder"),
            icon::FOLDER_OPEN,
            "Import Folder",
            t_color,
            t_color,
            veil(0.06),
            veil(0.12),
        ).clicked() {
            cx.out.push(Action::ImportLocalFolder);
        }
        let (fl_r, _) = ui.allocate_exact_size(vec2(118.0, 30.0), Sense::hover());
        if history_action_pill(
            ui,
            fl_r,
            Id::new("offline-import-files"),
            icon::PLUS,
            "Import Files",
            t_color,
            t_color,
            veil(0.06),
            veil(0.12),
        ).clicked() {
            cx.out.push(Action::ImportLocalFiles);
        }
        let (rs_r, _) = ui.allocate_exact_size(vec2(92.0, 30.0), Sense::hover());
        if history_action_pill(
            ui,
            rs_r,
            Id::new("offline-rescan-local"),
            icon::ARROWS_CLOCKWISE,
            "Rescan",
            t_color,
            t_color,
            veil(0.06),
            veil(0.12),
        ).clicked() {
            cx.out.push(Action::RescanLocalLibrary);
        }
        if !tracks.is_empty() {
            let play_items: Vec<Item> = tracks.iter().map(|t| t.to_item()).collect();
            let (p_r, _) = ui.allocate_exact_size(vec2(96.0, 30.0), Sense::hover());
            let on_pal = contrast_text_for(pal_color);
            let p_resp = history_action_pill(
                ui,
                p_r,
                Id::new("offline-play-all"),
                icon::PLAY,
                "Play all",
                on_pal,
                on_pal,
                pal_color,
                pal_color.lerp_to_gamma(Color32::WHITE, 0.14),
            );
            if p_resp.clicked() {
                cx.out.push(Action::Play(play_items, 0));
            }
        }
        if dl_cnt > 0 {
            let clr_id = Id::new("offline-clear-all");
            let clr_armed = is_confirm_armed(ui, clr_id);
            let (c_r, _) = ui.allocate_exact_size(vec2(126.0, 30.0), Sense::hover());
            let c_resp = history_action_pill(
                ui,
                c_r,
                Id::new("offline-clear-btn"),
                if clr_armed { icon::CHECK } else { icon::TRASH },
                if clr_armed { "Confirm?" } else { "Clear downloads" },
                if clr_armed { Color32::WHITE } else { Color32::from_rgb(248, 113, 113) },
                if clr_armed { Color32::WHITE } else { m_color },
                if clr_armed { Color32::from_rgb(239, 68, 68) } else { veil(0.05) },
                if clr_armed { Color32::from_rgb(248, 113, 113) } else { veil(0.12) },
            );
            if confirm_step_clicked(ui, clr_id, &c_resp, clr_armed) {
                cx.out.push(Action::ClearAllDownloads);
            }
        }
    });

    ui.add_space(12.0);

    // Filter chips: All Offline, Downloaded, Local Files, FLAC, Playlists
    let sub_id = Id::new("offline-sub-filter");
    let sub_idx: usize = ui.data(|d| d.get_temp(sub_id)).unwrap_or(0).min(4);
    let tabs = ["All Offline", "Downloaded", "Local Files", "FLAC", "Playlists"];
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
        for (idx, title) in tabs.iter().enumerate() {
            let active = idx == sub_idx;
            let w = 24.0 + title.len() as f32 * 7.5;
            let (r, resp) = ui.allocate_exact_size(vec2(w, 28.0), Sense::click());
            let hov = hover_of(ui, &resp);
            if active {
                ui.painter().rect_filled(r, 14.0, pal_color);
                ui.painter().text(r.center(), Align2::CENTER_CENTER, *title, bold(12.0), contrast_text_for(pal_color));
            } else {
                ui.painter().rect_filled(r, 14.0, veil(0.06 + 0.05 * hov));
                ui.painter().text(r.center(), Align2::CENTER_CENTER, *title, medium(12.0), if hov > 0.1 { t_color } else { m_color });
            }
            if resp.clicked() {
                ui.data_mut(|d| d.insert_temp(sub_id, idx));
            }
        }
    });

    ui.add_space(10.0);

    // Search / filter bar for offline tracks and playlists
    let filter_id = Id::new("offline-filter-text");
    let mut filter_text: String = ui.data(|d| d.get_temp(filter_id)).unwrap_or_default();
    let (search_rect, _) = ui.allocate_exact_size(vec2(width, 38.0), Sense::hover());
    ui.painter().rect_filled(search_rect, 19.0, veil(0.05));
    ui.painter().rect_stroke(search_rect, 19.0, Stroke::new(1.0_f32, veil(0.09)), StrokeKind::Inside);
    ui.painter().text(
        pos2(search_rect.left() + 16.0, search_rect.center().y),
        Align2::CENTER_CENTER,
        icon::MAGNIFYING_GLASS,
        glyph(14.0),
        m_color,
    );
    let inner_search = Rect::from_min_max(
        pos2(search_rect.left() + 36.0, search_rect.top()),
        pos2(search_rect.right() - if filter_text.is_empty() { 14.0 } else { 32.0 }, search_rect.bottom()),
    );
    ui.scope_builder(
        UiBuilder::new()
            .max_rect(inner_search)
            .layout(egui::Layout::left_to_right(Align::Center)),
        |ui| {
            let te = egui::TextEdit::singleline(&mut filter_text)
                .frame(false)
                .margin(Margin::ZERO)
                .font(sans(13.0))
                .text_color(t_color)
                .hint_text(RichText::new(if sub_idx == 4 { "Filter offline playlists..." } else { "Filter offline songs, artists, albums..." }).color(FAINT))
                .desired_width(inner_search.width());
            if ui.add(te).changed() {
                ui.data_mut(|d| d.insert_temp(filter_id, filter_text.clone()));
            }
        },
    );
    if !filter_text.is_empty() {
        let clr_rect = Rect::from_center_size(pos2(search_rect.right() - 16.0, search_rect.center().y), Vec2::splat(22.0));
        if icon_button(ui, clr_rect, Id::new("offline-clr-filter"), icon::X, glyph(12.0), m_color, "Clear filter").clicked() {
            ui.data_mut(|d| d.insert_temp(filter_id, String::new()));
            filter_text.clear();
        }
    }
    let query = filter_text.trim().to_lowercase();

    ui.add_space(12.0);

    if sub_idx == 4 {
        let filtered_playlists: Vec<_> = playlists
            .iter()
            .filter(|pl| {
                query.is_empty()
                    || pl.title.to_lowercase().contains(&query)
                    || pl.author.to_lowercase().contains(&query)
            })
            .collect();
        if playlists.is_empty() {
            message(
                ui,
                icon::LIST,
                "No offline playlists yet",
                "Open any playlist or album and click 'Download all' to save it for offline playback.",
            );
        } else if filtered_playlists.is_empty() {
            message(
                ui,
                icon::MAGNIFYING_GLASS,
                "No matching playlists",
                "Try a different search term.",
            );
        } else {
            for pl in filtered_playlists {
                let (row, _) = ui.allocate_exact_size(vec2(width, 54.0), Sense::hover());
                let click_rect = Rect::from_min_max(row.min, pos2((row.right() - 80.0).max(row.left()), row.bottom()));
                let resp = ui.interact(click_rect, Id::new(("off-pl-row", &pl.id)), Sense::click());
                let hov = hover_of(ui, &resp);
                if hov > 0.0 {
                    ui.painter().rect_filled(row, 8.0, veil(0.06 * hov));
                }
                ui.painter().text(pos2(row.left() + 24.0, row.center().y), Align2::CENTER_CENTER, icon::LIST, glyph(18.0), pal_color);
                label(ui, pos2(row.left() + 50.0, row.center().y - 8.0), Align2::LEFT_CENTER, &pl.title, bold(14.0), t_color, (width - 140.0).max(60.0));
                let info = format!("{} · {} tracks", if pl.author.is_empty() { "Playlist" } else { &pl.author }, pl.track_ids.len());
                label(ui, pos2(row.left() + 50.0, row.center().y + 10.0), Align2::LEFT_CENTER, &info, sans(12.0), m_color, (width - 140.0).max(60.0));

                let play_rect = Rect::from_center_size(pos2(row.right() - 52.0, row.center().y), Vec2::splat(28.0));
                if icon_button(ui, play_rect, Id::new(("off-pl-play", &pl.id)), icon::PLAY, solid(13.0), pal_color, "Play offline playlist").clicked() {
                    let pl_items: Vec<Item> = pl
                        .track_ids
                        .iter()
                        .filter_map(|tid| tracks.iter().find(|t| t.id == *tid).map(|t| t.to_item()))
                        .collect();
                    if !pl_items.is_empty() {
                        cx.out.push(Action::Play(pl_items, 0));
                    }
                }
                let del_rect = Rect::from_center_size(pos2(row.right() - 20.0, row.center().y), Vec2::splat(28.0));
                if icon_button(ui, del_rect, Id::new(("off-pl-del", &pl.id)), icon::TRASH, glyph(13.0), Color32::from_rgb(248, 113, 113), "Remove offline playlist").clicked() {
                    cx.out.push(Action::RemoveOfflinePlaylist(pl.id.clone()));
                }

                if resp.clicked() {
                    if saved.playlists.iter().any(|p| p.id == pl.id) {
                        cx.out.push(Action::Go(Route::CustomPlaylist(pl.id.clone())));
                    } else {
                        cx.out.push(Action::Go(Route::Browse(pl.id.clone())));
                    }
                }
            }
        }
        return;
    }

    let items: Vec<Item> = tracks
        .iter()
        .filter(|t| match sub_idx {
            1 => t.source == crate::offline::OfflineSource::Downloaded,
            2 => t.source == crate::offline::OfflineSource::LocalFile,
            3 => t.ext.eq_ignore_ascii_case("flac"),
            _ => true,
        })
        .filter(|t| {
            query.is_empty()
                || t.title.to_lowercase().contains(&query)
                || t.artist.to_lowercase().contains(&query)
                || t.album.to_lowercase().contains(&query)
        })
        .map(|t| t.to_item())
        .collect();

    if tracks.is_empty() || (items.is_empty() && query.is_empty()) {
        message(
            ui,
            icon::MUSIC_NOTE,
            "No offline or local tracks yet",
            "Download songs or playlists, or click 'Import Folder' to add local MP3/FLAC/WAV/Opus files.",
        );
    } else if items.is_empty() {
        message(
            ui,
            icon::MAGNIFYING_GLASS,
            "No matching tracks",
            "Try a different search term.",
        );
    } else {
        for index in 0..items.len() {
            track_row(ui, cx, &items, index, None);
        }
    }
}

/// Tonal character of the frosted (blurred artwork) backdrop variants.
#[derive(Clone, Copy, PartialEq)]
enum FrostedTone {
    Normal,
    Dark,
    Bright,
}

/// Shared painter for the three Frosted variants: the blurred cover is drawn
/// as a fading mesh, then toned with a dark or milky veil for the variants.
fn paint_frosted_artwork(
    ui: &Ui,
    app: &App,
    active_cover: Option<&str>,
    area: Rect,
    glow: Color32,
    base_color: Color32,
    tone: FrostedTone,
) {
    let mut drew_texture = false;
    if let Some(cover_str) = active_cover {
        if let Some(blur_pic) = app.art.get(ui.ctx(), cover_str, 1.0) {
            let haze_h = 560.0_f32.min(area.height());
            let haze = Rect::from_min_size(area.min, vec2(area.width(), haze_h));
            let alpha = (app.saved.artwork_bg_opacity.clamp(0.05, 0.60) * 255.0) as u8;
            let mut mesh = egui::Mesh::with_texture(blur_pic.id);
            let tint_top = Color32::from_white_alpha(alpha);
            let tint_mid = Color32::from_white_alpha((alpha as f32 * 0.45) as u8);
            let tint_bot = Color32::from_white_alpha(0);

            let mid_y = haze.top() + haze.height() * 0.60;
            mesh.vertices.push(egui::epaint::Vertex { pos: haze.left_top(), uv: pos2(0.0, 0.0), color: tint_top });
            mesh.vertices.push(egui::epaint::Vertex { pos: haze.right_top(), uv: pos2(1.0, 0.0), color: tint_top });
            mesh.vertices.push(egui::epaint::Vertex { pos: pos2(haze.left(), mid_y), uv: pos2(0.0, 0.60), color: tint_mid });
            mesh.vertices.push(egui::epaint::Vertex { pos: pos2(haze.right(), mid_y), uv: pos2(1.0, 0.60), color: tint_mid });
            mesh.vertices.push(egui::epaint::Vertex { pos: haze.left_bottom(), uv: pos2(0.0, 1.0), color: tint_bot });
            mesh.vertices.push(egui::epaint::Vertex { pos: haze.right_bottom(), uv: pos2(1.0, 1.0), color: tint_bot });

            mesh.indices.extend_from_slice(&[0, 1, 2, 1, 3, 2, 2, 3, 4, 3, 5, 4]);
            ui.painter().add(Shape::mesh(mesh));

            match tone {
                FrostedTone::Normal => {}
                // Dark veil fading downward: moody, keeps cover colors readable.
                FrostedTone::Dark => {
                    let veil_alpha = (alpha as f32 * 0.95) as u8;
                    wash(
                        ui.painter(),
                        haze,
                        Color32::from_black_alpha(veil_alpha),
                        Color32::from_black_alpha(0),
                    );
                }
                // Milky veil: brighter, airier frost with a soft glow at the top.
                FrostedTone::Bright => {
                    let veil_alpha = (alpha as f32 * 0.55) as u8;
                    wash(
                        ui.painter(),
                        haze,
                        Color32::from_white_alpha(veil_alpha),
                        Color32::from_white_alpha(0),
                    );
                }
            }
            drew_texture = true;
        }
    }
    if !drew_texture {
        let haze_h = 420.0_f32.min(area.height());
        let haze = Rect::from_min_size(area.min, vec2(area.width(), haze_h));
        wash(ui.painter(), haze, glow, base_color);
    }
}

fn draw_ambient_backdrop(
    ui: &Ui,
    app: &App,
    area: Rect,
    base_color: Color32,
    glow: Color32,
    header_thumb: Option<&str>,
    playing_cover: Option<&str>,
) {
    let disable_blurs = app.saved.performance_mode && app.saved.perf_disable_blurs;
    if disable_blurs || !app.saved.ambient_glow {
        return;
    }

    let active_cover = playing_cover.or(header_thumb);

    if app.saved.ambient_artwork_blur {
        match app.saved.artwork_bg_variant {
            crate::app::ArtworkBgVariant::CanvasTint => {
                let haze_h = 420.0_f32.min(area.height());
                let haze = Rect::from_min_size(area.min, vec2(area.width(), haze_h));
                wash(ui.painter(), haze, glow, base_color);
            }
            crate::app::ArtworkBgVariant::BlurredBackdrop => {
                paint_frosted_artwork(ui, app, active_cover, area, glow, base_color, FrostedTone::Normal);
            }
            crate::app::ArtworkBgVariant::FrostedDark => {
                paint_frosted_artwork(ui, app, active_cover, area, glow, base_color, FrostedTone::Dark);
            }
            crate::app::ArtworkBgVariant::FrostedBright => {
                paint_frosted_artwork(ui, app, active_cover, area, glow, base_color, FrostedTone::Bright);
            }
            crate::app::ArtworkBgVariant::AmbientRadialGlow => {
                let center = pos2(area.center().x, area.top() + 140.0);
                let radius = (area.width() * 0.38).clamp(240.0, 480.0);
                let pal_color = app.saved.theme_palette.color();
                let col_glow = glow.lerp_to_gamma(pal_color, 0.35);
                let col_center = Color32::from_rgba_unmultiplied(col_glow.r(), col_glow.g(), col_glow.b(), (app.saved.artwork_bg_opacity * 180.0) as u8);
                let col_edge = Color32::from_rgba_unmultiplied(base_color.r(), base_color.g(), base_color.b(), 0);

                let mut mesh = egui::Mesh::default();
                mesh.vertices.push(egui::epaint::Vertex { pos: center, uv: Pos2::ZERO, color: col_center });
                let steps = 28;
                for i in 0..=steps {
                    let angle = i as f32 * std::f32::consts::TAU / steps as f32;
                    let p = pos2(center.x + radius * 1.8 * angle.cos(), center.y + radius * 0.75 * angle.sin());
                    mesh.vertices.push(egui::epaint::Vertex { pos: p, uv: Pos2::ZERO, color: col_edge });
                }
                for i in 1..=steps {
                    mesh.indices.extend_from_slice(&[0, i, i + 1]);
                }
                ui.painter().add(Shape::mesh(mesh));
            }
            crate::app::ArtworkBgVariant::MinimalEdgeGlow => {
                let top_edge = Rect::from_min_size(area.min, vec2(area.width(), 32.0));
                let pal_color = app.saved.theme_palette.color();
                let col_top = Color32::from_rgba_unmultiplied(pal_color.r(), pal_color.g(), pal_color.b(), 55);
                let col_none = Color32::from_rgba_unmultiplied(base_color.r(), base_color.g(), base_color.b(), 0);
                wash(ui.painter(), top_edge, col_top, col_none);
                ui.painter().hline(area.x_range(), area.top(), Stroke::new(1.0_f32, pal_color.gamma_multiply(0.35)));
            }
        }
    } else {
        let haze_h = 420.0_f32.min(area.height());
        let haze = Rect::from_min_size(area.min, vec2(area.width(), haze_h));
        wash(ui.painter(), haze, glow, base_color);
    }
}

/// Same color at a fixed alpha — used by the sheer-glass panel styles.
fn sheer(color: Color32, alpha: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), alpha)
}

/// The ambient page canvas painted behind the content. Panels that opt into
/// the `Unified` backdrop call this too, so the page, queue and player deck
/// read as one continuous surface. Settings pages skip it: their content sits
/// directly on the base color.
fn paint_page_backdrop(ui: &Ui, app: &App, area: Rect) {
    if matches!(app.route(), Route::Settings(_)) {
        return;
    }
    let route = app.route().clone();
    let base_color = app.saved.theme_base.color();
    let header_thumb = match app.pages.get(&route) {
        Some(Load::Ready(page)) => page.header.as_ref().map(|header| header.thumb.clone()),
        _ => None,
    };
    let playing_cover = app.now_playing().map(|item| app.saved.covers.of(item).to_owned());
    let picture = |source: Option<&str>, size: f32| source.and_then(|thumb| app.art.get(ui.ctx(), thumb, size));
    let tint = picture(header_thumb.as_deref(), HERO_ART).or_else(|| picture(playing_cover.as_deref(), BAR_ART)).map(|picture| picture.tint);
    let glow = mood(ui, "ambient", tint, base_color, 0.36);
    draw_ambient_backdrop(ui, app, area, base_color, glow, header_thumb.as_deref(), playing_cover.as_deref());
}

fn content(app: &mut App, ui: &mut Ui, out: &mut Vec<Action>) {
    let route = app.route().clone();
    if let Route::Settings(active_tab) = route {
        settings_header_and_tabs(ui, app, active_tab, out);
        let margin = Margin {
            left: PAGE_MARGIN,
            right: PAGE_MARGIN,
            top: 8,
            bottom: if app.saved.bar_layout != BarLayout::Docked { 96 } else { 56 },
        };
        let tab_id = Id::new("last-settings-active-tab");
        let prev_tab = ui.data(|d| d.get_temp::<SettingsTab>(tab_id));
        let mut scroll = egui::ScrollArea::vertical().id_salt(("settings-scroll", active_tab)).auto_shrink(false);
        if prev_tab != Some(active_tab) {
            ui.data_mut(|d| d.insert_temp(tab_id, active_tab));
            scroll = scroll.vertical_scroll_offset(0.0);
        }
        scroll.show(ui, |ui| {
            Frame::new().inner_margin(margin).show(ui, |ui| {
                ui.set_width(ui.available_width());
                settings_body(ui, app, active_tab, out);
            });
        });
        return;
    }

    paint_page_backdrop(ui, app, ui.max_rect());

    let loading = matches!(app.pages.get(&route), Some(Load::Loading));
    let shown = entrance(ui, Id::new((&route, loading)));
    let playing_vid = app.now_playing().map(|item| item.video_id.clone()).unwrap_or_default();
    let is_single = matches!(route, Route::Search(_) | Route::Home);
    let paused = app.player.paused();
    let App {
        ref mut query,
        ref mut focus_search,
        ref art,
        ref saved,
        ref pages,
        ref suggestions,
        ref suggestions_query,
        stats_view_mode,
        wrap_month_key,
        wrap_year,
        ref archive_query,
        ref archive_results,
        archive_loading,
        ref archive_error,
        ref archive_selected,
        ref archive_tracks,
        archive_tracks_loading,
        ..
    } = *app;
    let archive_view = ArchiveView {
        query: archive_query.as_str(),
        results: archive_results.as_slice(),
        loading: archive_loading,
        error: archive_error.as_deref(),
        selected: archive_selected.as_ref(),
        tracks: archive_tracks.as_slice(),
        tracks_loading: archive_tracks_loading,
    };

    let dl_snap = app.download_manager.snapshot();
    let mut cx = Cx {
        art,
        covers: &saved.covers,
        playing: &playing_vid,
        paused,
        liked: &saved.liked,
        single: is_single,
        playlists: &saved.playlists,
        blocked_artists: &saved.blocked_artists,
        active_playlists: &dl_snap.active_playlists,
        out: &mut *out,
    };
    let margin = Margin {
        left: PAGE_MARGIN,
        right: PAGE_MARGIN,
        top: 8,
        bottom: if saved.bar_layout != BarLayout::Docked { 96 } else { 56 },
    };
    let route_id = Id::new("last-content-route");
    let prev_route = ui.data(|d| d.get_temp::<Route>(route_id));
    let route_changed = prev_route.as_ref() != Some(&route);
    if route_changed {
        ui.data_mut(|d| d.insert_temp(route_id, route.clone()));
    }
    let mut scroll_area = egui::ScrollArea::vertical().id_salt(&route).auto_shrink(false);
    if route_changed {
        scroll_area = scroll_area.vertical_scroll_offset(0.0);
    }
    scroll_area.show(ui, |ui| {
        Frame::new().inner_margin(margin).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.set_opacity(shown);
            match &route {
                Route::Liked => {
                    library_page_view(ui, &mut cx, saved, &app.library, &archive_view);
                }
                Route::Offline => {
                    offline_library_body(ui, &mut cx, saved, &archive_view, true);
                }
                Route::Recent => history_view(ui, &mut cx, saved),
                Route::CustomPlaylist(id) => {
                    if let Some(pl) = saved.playlists.iter().find(|p| &p.id == id) {
                        custom_playlist_page(ui, &mut cx, pl);
                    }
                }
                Route::Settings(_) => unreachable!(),
                Route::Search(q) => {
                    let flac_mode: bool = ui.data(|d| d.get_temp(Id::new("search-flac-toggle"))).unwrap_or(false);
                    if flac_mode {
                        let is_light = saved.theme_mode == ThemeMode::Light;
                        let t_color = if is_light { Color32::from_rgb(24, 28, 36) } else { TEXT };
                        let m_color = if is_light { Color32::from_rgb(100, 110, 125) } else { MUTED };
                        let pal_color = saved.theme_palette.color();
                        search_bar_with_live_results(query, focus_search, saved, pages, suggestions, suggestions_query, ui, &mut cx);
                        ui.add_space(8.0);
                        ui.label(RichText::new("Archive FLAC Results").font(bold(17.0)).color(t_color));
                        ui.add_space(6.0);
                        archive_flac_view(ui, &mut cx, &archive_view, ui.available_width(), t_color, m_color, pal_color, false);
                    } else if q.trim().is_empty() {
                        search_discovery_view(query, focus_search, saved, pages, suggestions, suggestions_query, ui, &mut cx);
                    } else {
                        search_bar_with_live_results(query, focus_search, saved, pages, suggestions, suggestions_query, ui, &mut cx);
                        let load = pages.get(&route);
                        if crate::offline::is_offline_mode() || matches!(load, Some(Load::Failed(_))) {
                            ui.add_space(16.0);
                            let q_low = q.trim().to_lowercase();
                            let off_tracks: Vec<Item> = crate::offline::snapshot_tracks()
                                .into_iter()
                                .filter(|t| {
                                    t.title.to_lowercase().contains(&q_low)
                                        || t.artist.to_lowercase().contains(&q_low)
                                        || t.album.to_lowercase().contains(&q_low)
                                })
                                .map(|t| t.to_item())
                                .collect();
                            if off_tracks.is_empty() {
                                message(
                                    ui,
                                    icon::MAGNIFYING_GLASS,
                                    &format!("No offline results for \"{}\"", q.trim()),
                                    "Offline search checks your downloaded songs and local audio files.",
                                );
                            } else {
                                section_view(
                                    ui,
                                    &mut cx,
                                    "Offline & Local Results",
                                    Layout::Tracks,
                                    &off_tracks,
                                    ui.id().with(("offline-search-res", q.as_str())),
                                    false,
                                );
                            }
                        } else {
                            page(ui, &mut cx, load, &saved.pinned, Some(q));
                        }
                    }
                }
                Route::Home => {
                    home_page_view(ui, &mut cx, saved, pages.get(&Route::Home));
                }
                Route::Browse(_) => page(ui, &mut cx, pages.get(&route), &saved.pinned, None),
                Route::Stats => stats_view(ui, &mut cx, saved, stats_view_mode, wrap_month_key, wrap_year),
            }
        });
    });
}

fn keycaps(ui: &Ui, right_center: Pos2, parts: &[String], tint: Color32) -> f32 {
    let mut right = right_center.x;
    for part in parts.iter().rev() {
        let galley = ui.painter().layout_no_wrap(part.clone(), bold(12.0), tint);
        let size = vec2((galley.size().x + 18.0).max(30.0), 28.0);
        let cap = Rect::from_min_size(pos2(right - size.x, right_center.y - size.y / 2.0), size);
        let (fill, edge) = if tint != TEXT && tint != MUTED && tint != FAINT {
            (tint.gamma_multiply(0.14), tint.gamma_multiply(0.6))
        } else {
            (veil(0.09), veil(0.13))
        };
        ui.painter().rect(cap, 7.0, fill, Stroke::new(1.0_f32, edge), StrokeKind::Inside);
        ui.painter().galley(cap.center() - galley.size() / 2.0, galley, tint);
        right = cap.left() - 6.0;
    }
    right + 6.0
}

fn hotkey_row(ui: &mut Ui, app: &App, command: Command, enabled: bool, out: &mut Vec<Action>) {
    let pal_color = app.saved.theme_palette.color();
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let (rect, response) = ui.allocate_exact_size(vec2(ui.available_width(), HOTKEY_ROW), sense);
    let recording = app.recording == Some(command);
    let taken = app.hotkey_taken.contains(&command);
    let hover = if enabled { hover_of(ui, &response) } else { 0.0 };
    let lit = ui
        .ctx()
        .animate_bool_with_time(response.id.with("recording"), recording, HOVER_TIME);
    ui.painter().rect_filled(rect, ROW_RADIUS, veil(0.06 * hover.max(lit)));
    let middle = rect.center().y;
    let symbol = match command {
        Command::PlayPause => icon::PLAY_PAUSE,
        Command::Next => icon::SKIP_FORWARD,
        Command::Previous => icon::SKIP_BACK,
        Command::VolumeUp => icon::SPEAKER_HIGH,
        Command::VolumeDown => icon::SPEAKER_LOW,
    };
    let tone = MUTED.lerp_to_gamma(TEXT, hover);
    ui.painter()
        .text(pos2(rect.left() + 22.0, middle), Align2::CENTER_CENTER, symbol, glyph(17.0), tone);
    let edge = pos2(rect.right() - 14.0, middle);
    let caps_left = match (recording, app.saved.hotkey_combos[command as usize]) {
        (true, _) => keycaps(ui, edge, &["Press keys\u{2026}".to_owned()], pal_color),
        (false, Some(combo)) => keycaps(ui, edge, &combo.parts(), TEXT),
        (false, None) => label(ui, edge, Align2::RIGHT_CENTER, "Not set", sans(13.0), FAINT, 120.0).left(),
    };
    let note = match (recording, taken) {
        (true, _) => "Hold Ctrl, Alt or Shift with a key. Esc cancels, Backspace clears.",
        (false, true) => "In use by another app",
        (false, false) => "",
    };
    let shown = ui
        .ctx()
        .animate_bool_with_time(response.id.with("note"), !note.is_empty(), HOVER_TIME);
    let (left, width) = (rect.left() + 46.0, caps_left - rect.left() - 58.0);
    let name = pos2(left, middle - 9.0 * shown);
    label(ui, name, Align2::LEFT_CENTER, command.name(), medium(13.5), TEXT, width);
    if shown > 0.0 {
        let color = if taken && !recording { pal_color } else { MUTED };
        let at = pos2(left, middle + 11.0);
        label(ui, at, Align2::LEFT_CENTER, note, sans(12.0), color.gamma_multiply(shown), width);
    }
    if enabled {
        describe(&response, command.name());
        if response.clicked() {
            out.push(Action::Record((!recording).then_some(command)));
        }
    }
}

// ---------- Unified settings kit: icon-first rows inside auto-height cards ----------

const ROW_PLAIN: f32 = 44.0;
const ROW_DESC: f32 = 62.0;

/// Centers settings content in the standard 740px column like the old cards did.
fn settings_column(ui: &mut Ui, body: impl FnOnce(&mut Ui)) {
    let full = ui.available_width();
    let width = full.min(SETTINGS_WIDTH);
    let pad = (full - width).max(0.0) / 2.0;
    ui.horizontal(|ui| {
        if pad > 0.0 {
            ui.add_space(pad);
        }
        ui.vertical(|ui| {
            ui.set_width(width);
            body(ui);
        });
    });
}

/// Paints the icon + title (+ description) half of a settings row and returns its rect.
fn row_base(ui: &mut Ui, sym: &str, title: &str, desc: &str) -> Rect {
    let full = ui.available_width();
    let height = if desc.is_empty() { ROW_PLAIN } else { ROW_DESC };
    let (row, _) = ui.allocate_exact_size(vec2(full, height), Sense::hover());
    let title_y = if desc.is_empty() { row.center().y } else { row.center().y - 10.0 };
    ui.painter()
        .text(pos2(row.left() + 6.0, title_y), Align2::CENTER_CENTER, sym, glyph(17.0), MUTED);
    label(ui, pos2(row.left() + 34.0, title_y), Align2::LEFT_CENTER, title, medium(13.5), TEXT, full - 320.0);
    if !desc.is_empty() {
        label(ui, pos2(row.left() + 34.0, title_y + 18.0), Align2::LEFT_CENTER, desc, sans(11.5), MUTED, full - 320.0);
    }
    row
}

/// Icon-first toggle row. Returns true when the switch flips.
fn toggle_row(ui: &mut Ui, id_salt: &str, sym: &str, title: &str, desc: &str, on: bool) -> bool {
    let accent = ui.ctx().data(|d| d.get_temp(Id::new("app-theme-accent"))).unwrap_or(ACCENT);
    let full = ui.available_width();
    let height = if desc.is_empty() { ROW_PLAIN } else { ROW_DESC };
    let (row, response) = ui.allocate_exact_size(vec2(full, height), Sense::click());
    let hover = hover_of(ui, &response);
    ui.painter().rect_filled(row, 8.0, veil(0.05 * hover));
    let title_y = if desc.is_empty() { row.center().y } else { row.center().y - 10.0 };
    ui.painter().text(
        pos2(row.left() + 6.0, title_y),
        Align2::CENTER_CENTER,
        sym,
        glyph(17.0),
        MUTED.lerp_to_gamma(TEXT, hover),
    );
    label(ui, pos2(row.left() + 34.0, title_y), Align2::LEFT_CENTER, title, medium(13.5), TEXT, full - 300.0);
    if !desc.is_empty() {
        label(ui, pos2(row.left() + 34.0, title_y + 18.0), Align2::LEFT_CENTER, desc, sans(11.5), MUTED, full - 300.0);
    }
    let lit = ui
        .ctx()
        .animate_bool_with_time(response.id.with(id_salt).with("switch"), on, HOVER_TIME);
    let track = Rect::from_center_size(pos2(row.right() - 27.0, row.center().y), vec2(30.0, 18.0));
    ui.painter().rect_filled(track, 9.0, veil(0.16).lerp_to_gamma(accent, lit));
    let knob = pos2(egui::lerp(track.left() + 9.0..=track.right() - 9.0, lit), track.center().y);
    ui.painter().circle_filled(knob, 6.0, TEXT.lerp_to_gamma(contrast_text_for(accent), lit));
    response.widget_info(|| WidgetInfo::selected(WidgetType::Checkbox, true, on, title));
    describe(&response, title);
    response.clicked()
}

/// Icon-first slider row with a visible track. Returns the value while it changes.
fn slider_row(
    ui: &mut Ui,
    id_salt: &str,
    sym: &str,
    title: &str,
    desc: &str,
    value: f32,
    range: std::ops::RangeInclusive<f32>,
    format: impl Fn(f32) -> String,
) -> Option<f32> {
    let accent = ui.ctx().data(|d| d.get_temp(Id::new("app-theme-accent"))).unwrap_or(ACCENT);
    let row = row_base(ui, sym, title, desc);
    let val_w = 58.0;
    let track_right = row.right() - val_w - 12.0;
    let track_left = (track_right - 220.0).max(row.left() + 150.0);
    if track_right - track_left < 60.0 {
        return None;
    }
    let line = Rect::from_min_max(
        pos2(track_left, row.center().y - 3.0),
        pos2(track_right, row.center().y + 3.0),
    );
    let galley = ui.painter().layout_no_wrap(format(value), bold(12.5), accent);
    ui.painter().galley(
        pos2(row.right() - galley.size().x, row.center().y - galley.size().y / 2.0),
        galley,
        accent,
    );
    let resp = ui.interact(line.expand2(vec2(0.0, 9.0)), Id::new(id_salt), Sense::click_and_drag());
    point_at(&resp);
    let min = *range.start();
    let max = *range.end();
    let frac = if max > min { ((value - min) / (max - min)).clamp(0.0, 1.0) } else { 0.0 };
    ui.painter().rect_filled(line, 3.0, Color32::from_rgb(52, 54, 66));
    let fill = Rect::from_min_max(line.min, pos2(line.left() + line.width() * frac, line.max.y));
    ui.painter().rect_filled(fill, 3.0, accent);
    let thumb = pos2(line.left() + line.width() * frac, line.center().y);
    ui.painter().circle_filled(thumb, 7.0, Color32::WHITE);
    ui.painter().circle_filled(thumb, 3.5, accent);
    describe(&resp, title);
    if let (true, Some(pointer)) = ((resp.clicked() || resp.dragged()), resp.interact_pointer_pos()) {
        let new_frac = ((pointer.x - line.left()) / line.width().max(1.0)).clamp(0.0, 1.0);
        let new_value = min + new_frac * (max - min);
        if (new_value - value).abs() > f32::EPSILON {
            return Some(new_value);
        }
    }
    None
}

/// Icon-first row whose options render as an equal-width pill group below the title.
fn segmented_row<T: Copy + PartialEq>(
    ui: &mut Ui,
    id_salt: &str,
    sym: &str,
    title: &str,
    desc: &str,
    current: T,
    options: &[(T, &str)],
) -> Option<T> {
    let accent = ui.ctx().data(|d| d.get_temp(Id::new("app-theme-accent"))).unwrap_or(ACCENT);
    row_base(ui, sym, title, desc);
    let full = ui.available_width();
    let count = options.len().max(1) as f32;
    let pill_w = (full - 6.0 * (count - 1.0)) / count;
    let (pill_row, _) = ui.allocate_exact_size(vec2(full, 32.0), Sense::hover());
    let mut picked = None;
    for (index, &(value, opt_label)) in options.iter().enumerate() {
        let rect = Rect::from_min_size(
            pos2(pill_row.left() + index as f32 * (pill_w + 6.0), pill_row.top() + 1.0),
            vec2(pill_w, 30.0),
        );
        let resp = ui.interact(rect, Id::new((id_salt, index)), Sense::click());
        let hover = hover_of(ui, &resp);
        let active = current == value;
        if active {
            ui.painter().rect_filled(rect, 9.0, accent);
            ui.painter()
                .text(rect.center(), Align2::CENTER_CENTER, opt_label, bold(12.0), contrast_text_for(accent));
        } else {
            ui.painter().rect_filled(rect, 9.0, veil(0.06 + 0.04 * hover));
            ui.painter().rect_stroke(rect, 9.0, Stroke::new(1.0_f32, veil(0.10 + 0.06 * hover)), StrokeKind::Inside);
            ui.painter().text(
                rect.center(),
                Align2::CENTER_CENTER,
                opt_label,
                medium(12.0),
                if hover > 0.1 { TEXT } else { MUTED },
            );
        }
        describe(&resp, opt_label);
        if resp.clicked() {
            picked = Some(value);
        }
    }
    ui.add_space(4.0);
    picked
}

/// Icon-first row with a trailing combo box.
fn combo_row<T: Copy + PartialEq>(
    ui: &mut Ui,
    id_salt: &str,
    sym: &str,
    title: &str,
    desc: &str,
    current: T,
    options: &[(T, &str)],
) -> Option<T> {
    let mut picked = None;
    let row = row_base(ui, sym, title, desc);
    let area = Rect::from_min_max(pos2(row.right() - 210.0, row.top()), pos2(row.right(), row.bottom()));
    let mut combo = ui.new_child(
        UiBuilder::new()
            .id_salt(id_salt)
            .max_rect(area)
            .layout(egui::Layout::right_to_left(Align::Center)),
    );
    let selected = options
        .iter()
        .find(|(value, _)| *value == current)
        .map(|(_, opt_label)| *opt_label)
        .unwrap_or("");
    egui::ComboBox::from_id_salt(id_salt)
        .selected_text(RichText::new(selected).font(sans(12.0)).color(TEXT))
        .width(200.0)
        .show_ui(&mut combo, |ui| {
            for &(value, opt_label) in options {
                if ui.selectable_label(value == current, opt_label).clicked() {
                    picked = Some(value);
                }
            }
        });
    picked
}

/// Icon-first row with a trailing pill button. `danger` renders the button in red.
fn button_row(ui: &mut Ui, id_salt: &str, sym: &str, title: &str, desc: &str, button: &str, danger: bool) -> bool {
    let accent = ui.ctx().data(|d| d.get_temp(Id::new("app-theme-accent"))).unwrap_or(ACCENT);
    let row = row_base(ui, sym, title, desc);
    let btn = Rect::from_min_size(pos2(row.right() - 110.0, row.center().y - 14.0), vec2(104.0, 28.0));
    let confirm_id = Id::new(("btn-row-confirm", id_salt));
    let armed = danger && is_confirm_armed(ui, confirm_id);
    let resp = ui.interact(btn, Id::new(id_salt), Sense::click());
    let hover = hover_of(ui, &resp);
    let tint = if danger { Color32::from_rgb(239, 68, 68) } else { accent };
    if armed {
        let bg = tint.lerp_to_gamma(Color32::from_rgb(248, 113, 113), hover);
        ui.painter().rect_filled(btn, 14.0, bg);
        ui.painter().rect_stroke(btn, 14.0, Stroke::new(1.0_f32, veil(0.20)), StrokeKind::Inside);
        ui.painter().text(btn.center(), Align2::CENTER_CENTER, "Confirm?", bold(12.0), Color32::WHITE);
    } else {
        ui.painter().rect_filled(btn, 14.0, tint.gamma_multiply(0.18 + 0.12 * hover));
        ui.painter().rect_stroke(btn, 14.0, Stroke::new(1.0_f32, tint), StrokeKind::Inside);
        ui.painter().text(
            btn.center(),
            Align2::CENTER_CENTER,
            button,
            bold(12.0),
            if hover > 0.1 { TEXT } else { tint },
        );
    }
    describe(&resp, if armed { "Click again to confirm" } else { button });
    if danger {
        confirm_step_clicked(ui, confirm_id, &resp, armed)
    } else {
        resp.clicked()
    }
}

/// Icon-first row with a visible trailing text input. Returns the text while typing.
fn input_row(
    ui: &mut Ui,
    id_salt: &str,
    sym: &str,
    title: &str,
    desc: &str,
    hint: &str,
    secret: bool,
    width: f32,
    current: &str,
) -> Option<String> {
    let row = row_base(ui, sym, title, desc);
    let field = Rect::from_min_size(pos2(row.right() - width - 8.0, row.center().y - 15.0), vec2(width, 30.0));
    ui.painter().rect_filled(field, 7.0, veil(0.07));
    ui.painter().rect_stroke(field, 7.0, Stroke::new(1.0_f32, veil(0.12)), StrokeKind::Inside);
    let mut buffer = current.to_owned();
    let edit = egui::TextEdit::singleline(&mut buffer)
        .hint_text(hint)
        .desired_width(width - 8.0)
        .font(sans(12.5))
        .password(secret)
        .frame(false);
    let resp = ui.push_id(id_salt, |ui| ui.put(field.shrink2(vec2(5.0, 2.0)), edit));
    if resp.inner.changed() {
        return Some(buffer);
    }
    None
}

fn settings_card_panel(ui: &mut Ui, id_salt: &str, title: &str, subtitle: &str, body: impl FnOnce(&mut Ui)) {
    if !title.is_empty() {
        ui.label(RichText::new(title).font(bold(12.5)).color(TEXT));
    }
    if !subtitle.is_empty() {
        ui.label(RichText::new(subtitle).font(sans(11.0)).color(MUTED));
        ui.add_space(3.0);
    }
    let frame = Frame::new()
        .fill(veil(0.05))
        .stroke(Stroke::new(1.0_f32, veil(0.08)))
        .corner_radius(CARD_RADIUS as u8)
        .inner_margin(Margin::same(12));
    ui.push_id(id_salt, |ui| {
        frame.show(ui, |ui| {
            body(ui);
        });
    });
    ui.add_space(10.0);
}

fn render_discord_preview(ui: &mut Ui, app: &App, out: &mut Vec<Action>, w: f32) {
    let pal_color = app.saved.theme_palette.color();
    ui.vertical(|ui| {
        ui.set_width(w);

        ui.label(RichText::new("DISCORD PREVIEW").font(bold(11.5)).color(MUTED));
        ui.add_space(4.0);

        let frame = Frame::new()
            .fill(veil(0.05))
            .stroke(Stroke::new(1.0_f32, veil(0.08)))
            .corner_radius(CARD_RADIUS as u8)
            .inner_margin(Margin::same(12));

        frame.show(ui, |ui| {
            // Status Badge
            ui.horizontal(|ui| {
                let (badge_txt, badge_col) = if app.playing() {
                    ("Now playing", Color32::from_rgb(225, 29, 72))
                } else {
                    ("Paused", Color32::from_rgb(100, 116, 139))
                };
                let (badge_rect, _) = ui.allocate_exact_size(vec2(80.0, 18.0), Sense::hover());
                ui.painter().rect_filled(badge_rect, 9.0, badge_col.gamma_multiply(0.20));
                ui.painter().text(badge_rect.center(), Align2::CENTER_CENTER, badge_txt, bold(10.0), badge_col);
            });
            ui.add_space(6.0);

            // Resolved sample / live song metadata
            let current_song = app.saved.current.and_then(|c| app.saved.queue.get(c));
            let live_title = current_song.map_or("Mangal Rang (From \"Ramayana\")", |s| s.title.as_str());
            let live_artist = current_song.map_or("A.R. Rahman, Arijit Singh, Shreya Ghoshal", |s| s.subtitle.as_str());
            let live_album = current_song.map_or("Mangal Rang (From \"Ramayana\")", |s| if s.extra.is_empty() { s.title.as_str() } else { s.extra.as_str() });
            let app_name_display = if app.saved.discord_app_name.is_empty() { "AURI" } else { &app.saved.discord_app_name };

            let format_prev_line = |content: crate::app::DiscordLineContent| -> &str {
                match content {
                    crate::app::DiscordLineContent::Title => live_title,
                    crate::app::DiscordLineContent::Artist => live_artist,
                    crate::app::DiscordLineContent::Album => live_album,
                    crate::app::DiscordLineContent::ArtistAlbum => live_artist,
                    crate::app::DiscordLineContent::Off => "",
                }
            };

            let card_w = w - 24.0;
            let (card_rect, _) = ui.allocate_exact_size(vec2(card_w, 195.0), Sense::hover());
            ui.painter().rect_filled(card_rect, 10.0, Color32::from_rgb(30, 31, 35));
            ui.painter().rect_stroke(card_rect, 10.0, Stroke::new(1.0_f32, Color32::from_rgb(43, 45, 52)), StrokeKind::Inside);

            // Header text: Listening to <App Name>
            let header_str = format!("Listening to {}", app_name_display);
            label(ui, pos2(card_rect.left() + 14.0, card_rect.top() + 14.0), Align2::LEFT_CENTER, &header_str, bold(11.0), Color32::from_rgb(181, 186, 193), card_w - 40.0);
            ui.painter().text(pos2(card_rect.right() - 14.0, card_rect.top() + 14.0), Align2::RIGHT_CENTER, "···", bold(14.0), MUTED);

            // Artwork & Lines Row
            let mut text_x = card_rect.left() + 14.0;
            if app.saved.discord_album_art && !app.saved.discord_hide_details {
                let art_r = Rect::from_min_size(pos2(card_rect.left() + 14.0, card_rect.top() + 32.0), vec2(54.0, 54.0));
                if let Some(it) = current_song {
                    artwork(ui, &app.art, app.saved.covers.of(it), art_r, 6.0);
                } else {
                    ui.painter().rect_filled(art_r, 6.0, Color32::from_rgb(43, 45, 52));
                    ui.painter().text(art_r.center(), Align2::CENTER_CENTER, icon::MUSIC_NOTE, glyph(24.0), pal_color);
                }
                if app.saved.discord_provider_badge {
                    let badge_pos = pos2(art_r.right() - 4.0, art_r.bottom() - 4.0);
                    ui.painter().circle_filled(badge_pos, 7.0, Color32::from_rgb(30, 31, 35));
                    ui.painter().circle_filled(badge_pos, 5.0, pal_color);
                }
                text_x = art_r.right() + 12.0;
            }

            let text_max_w = card_rect.right() - text_x - 14.0;
            if app.saved.discord_hide_details {
                label(ui, pos2(text_x, card_rect.top() + 42.0), Align2::LEFT_CENTER, "Playing music", bold(13.0), TEXT, text_max_w);
            } else {
                let l1 = format_prev_line(app.saved.discord_line1);
                let l2 = format_prev_line(app.saved.discord_line2);
                let l3 = format_prev_line(app.saved.discord_line3);

                if !l1.is_empty() {
                    let col = if app.saved.discord_line1_clickable { Color32::from_rgb(88, 166, 255) } else { TEXT };
                    label(ui, pos2(text_x, card_rect.top() + 38.0), Align2::LEFT_CENTER, l1, bold(12.5), col, text_max_w);
                }
                if !l2.is_empty() {
                    let col = if app.saved.discord_line2_clickable { Color32::from_rgb(88, 166, 255) } else { Color32::from_rgb(181, 186, 193) };
                    label(ui, pos2(text_x, card_rect.top() + 54.0), Align2::LEFT_CENTER, l2, sans(11.0), col, text_max_w);
                }
                if !l3.is_empty() {
                    label(ui, pos2(text_x, card_rect.top() + 69.0), Align2::LEFT_CENTER, l3, sans(10.0), Color32::from_rgb(148, 155, 164), text_max_w);
                }
            }

            // Progress bar
            let mut btn_y = card_rect.top() + 96.0;
            if app.saved.discord_progress_bar && !app.saved.discord_hide_details {
                let p_left = card_rect.left() + 14.0;
                let p_right = card_rect.right() - 14.0;
                label(ui, pos2(p_left, btn_y), Align2::LEFT_CENTER, "0:13", sans(10.0), MUTED, 30.0);
                let line_y = btn_y;
                let bar_x1 = p_left + 32.0;
                let bar_x2 = p_right - 32.0;
                ui.painter().hline(bar_x1..=bar_x2, line_y, Stroke::new(2.5_f32, Color32::from_rgb(60, 63, 72)));
                let fill_x = bar_x1 + (bar_x2 - bar_x1) * 0.28;
                ui.painter().hline(bar_x1..=fill_x, line_y, Stroke::new(2.5_f32, Color32::WHITE));
                ui.painter().circle_filled(pos2(fill_x, line_y), 3.5, Color32::WHITE);
                label(ui, pos2(p_right, btn_y), Align2::RIGHT_CENTER, "4:37", sans(10.0), MUTED, 30.0);
                btn_y += 18.0;
            }

            // Buttons
            let draw_btn = |label_text: &str, y: f32| {
                let b_rect = Rect::from_min_size(pos2(card_rect.left() + 14.0, y), vec2(card_w - 28.0, 24.0));
                ui.painter().rect_filled(b_rect, 5.0, Color32::from_rgb(43, 45, 52));
                ui.painter().text(b_rect.center(), Align2::CENTER_CENTER, label_text, medium(11.0), Color32::WHITE);
            };
            if !app.saved.discord_hide_details {
                if app.sync_mode != crate::sync::SyncMode::Disconnected {
                    draw_btn("Ask to Join / Join Listen Together", btn_y);
                } else {
                    if app.saved.discord_button1 != crate::app::DiscordButtonOption::None {
                        let b_label = if app.saved.discord_button1 == crate::app::DiscordButtonOption::GetApp {
                            format!("Get {}", app_name_display)
                        } else {
                            app.saved.discord_button1.label().to_string()
                        };
                        draw_btn(&b_label, btn_y);
                        btn_y += 28.0;
                    }
                    if app.saved.discord_button2 != crate::app::DiscordButtonOption::None {
                        let b_label = if app.saved.discord_button2 == crate::app::DiscordButtonOption::GetApp {
                            format!("Get {}", app_name_display)
                        } else {
                            app.saved.discord_button2.label().to_string()
                        };
                        draw_btn(&b_label, btn_y);
                    }
                }
            }

            ui.add_space(10.0);

            // Member List Mockup
            let (mem_rect, _) = ui.allocate_exact_size(vec2(card_w, 52.0), Sense::hover());
            ui.painter().rect_filled(mem_rect, 8.0, Color32::from_rgb(30, 31, 35));
            ui.painter().rect_stroke(mem_rect, 8.0, Stroke::new(1.0_f32, Color32::from_rgb(43, 45, 52)), StrokeKind::Inside);

            let av_rect = Rect::from_center_size(pos2(mem_rect.left() + 22.0, mem_rect.center().y), vec2(30.0, 30.0));
            ui.painter().circle_filled(av_rect.center(), 15.0, pal_color.gamma_multiply(0.65));
            ui.painter().text(av_rect.center(), Align2::CENTER_CENTER, "You", bold(10.5), Color32::WHITE);

            let mem_text_x = av_rect.right() + 10.0;
            label(ui, pos2(mem_text_x, mem_rect.center().y - 8.0), Align2::LEFT_CENTER, "You", bold(12.0), TEXT, card_w - 70.0);

            let member_status_str = match app.saved.discord_status_text {
                crate::app::DiscordStatusField::Line2Artist => format!("🎵 {}", live_artist),
                crate::app::DiscordStatusField::Line1Title => format!("🎵 {}", live_title),
                crate::app::DiscordStatusField::Line3Album => format!("🎵 {}", live_album),
                crate::app::DiscordStatusField::ListeningToApp => format!("🎵 Listening to {}", app_name_display),
                crate::app::DiscordStatusField::Custom => format!("🎵 {}", if app.saved.discord_name.is_empty() { live_title } else { &app.saved.discord_name }),
                crate::app::DiscordStatusField::None => "Online".to_string(),
            };
            label(ui, pos2(mem_text_x, mem_rect.center().y + 8.0), Align2::LEFT_CENTER, &member_status_str, sans(10.0), Color32::from_rgb(148, 155, 164), card_w - 70.0);

            ui.add_space(10.0);

            // Description note
            let note_str = if app.saved.discord {
                "Rich Presence is active. The preview updates live."
            } else {
                "Rich Presence is disabled. Preview follows your changes."
            };
            ui.label(RichText::new(note_str).font(sans(10.5)).color(MUTED));
            ui.add_space(8.0);

            // Reset button
            let (reset_rect, reset_resp) = ui.allocate_exact_size(vec2(card_w, 28.0), Sense::click());
            let r_hov = hover_of(ui, &reset_resp);
            ui.painter().rect_filled(reset_rect, 6.0, veil(0.06 * r_hov));
            ui.painter().text(reset_rect.center(), Align2::CENTER_CENTER, "↺ Reset to defaults", medium(11.5), if r_hov > 0.1 { pal_color } else { MUTED });
            if reset_resp.clicked() {
                out.push(Action::ResetDiscordDefaults);
            }
        });
    });
}

fn render_discord_controls(ui: &mut Ui, app: &App, out: &mut Vec<Action>, w: f32) {
    let pal_color = app.saved.theme_palette.color();
    ui.vertical(|ui| {
        ui.set_width(w);

        // Header Preview Toggle Pill
        let (preview_pill, _) = ui.allocate_exact_size(vec2(w, 28.0), Sense::hover());
        let btn_w = 140.0;
        let btn_rect = Rect::from_min_size(pos2(preview_pill.right() - btn_w, preview_pill.center().y - 13.0), vec2(btn_w, 26.0));
        let btn_resp = ui.interact(btn_rect, Id::new("settings-discord-toggle-preview-btn"), Sense::click());
        let hov = hover_of(ui, &btn_resp);
        let preview_active = app.settings_preview_open;
        ui.painter().rect_filled(btn_rect, 13.0, if preview_active { pal_color.gamma_multiply(0.20) } else { veil(0.06 + 0.04 * hov) });
        ui.painter().rect_stroke(btn_rect, 13.0, Stroke::new(1.0_f32, if preview_active { pal_color } else { veil(0.12) }), StrokeKind::Inside);
        let text = if preview_active { "✕ Close Preview" } else { "👁 Live Preview ➔" };
        ui.painter().text(btn_rect.center(), Align2::CENTER_CENTER, text, bold(11.0), if preview_active { pal_color } else { if hov > 0.1 { TEXT } else { MUTED } });
        if btn_resp.clicked() {
            out.push(Action::ToggleSettingsPreview);
        }
        ui.add_space(6.0);

        // Card 1: RICH PRESENCE & PRIVACY
        settings_card_panel(ui, "disc-card-presence", "Rich presence & privacy", "Control how music activity is shared with Discord.", |ui| {
            let (status_text, stat_color) = match app.discord_linked {
                Some(true) if app.playing() => ("Connected · Showing active track", Color32::from_rgb(34, 197, 94)),
                Some(true) => ("Connected · Shows while track plays", Color32::from_rgb(34, 197, 94)),
                Some(false) => ("Discord is not running on this PC", Color32::from_rgb(239, 68, 68)),
                None => ("Connecting to Discord RPC...", Color32::from_rgb(234, 179, 8)),
            };
            ui.horizontal(|ui| {
                let (ind, _) = ui.allocate_exact_size(vec2(12.0, 18.0), Sense::hover());
                ui.painter().circle_filled(ind.center(), 3.5, stat_color);
                ui.label(RichText::new(status_text).font(sans(11.5)).color(stat_color));
            });
            ui.add_space(6.0);

            if toggle_row(
                ui,
                "disc-rich",
                icon::DISCORD_LOGO,
                "Rich presence",
                "Show the currently playing song on your Discord profile.",
                app.saved.discord,
            ) {
                out.push(Action::ShowOnDiscord(!app.saved.discord));
            }
            if toggle_row(
                ui,
                "disc-paused",
                icon::PAUSE,
                "Show when paused",
                "Keep the card up while the track is paused without a running progress bar.",
                app.saved.discord_show_when_paused,
            ) {
                out.push(Action::SetDiscordShowWhenPaused(!app.saved.discord_show_when_paused));
            }
            if toggle_row(
                ui,
                "disc-hide",
                icon::EYE_SLASH,
                "Hide details",
                "Stealth mode: say only that music is playing, without song title, artist or artwork.",
                app.saved.discord_hide_details,
            ) {
                out.push(Action::SetDiscordHideDetails(!app.saved.discord_hide_details));
            }
        });

        // Card 2: STATUS & APP NAME
        settings_card_panel(ui, "disc-card-status", "Status & app name", "Configure the status line shown next to your name in member lists.", |ui| {
            if let Some(st) = combo_row(
                ui,
                "disc-status-text",
                icon::USER,
                "Status text",
                "What Discord shows next to your name in the member list.",
                app.saved.discord_status_text,
                &[
                    (crate::app::DiscordStatusField::Line2Artist, "Line 2 · Artist"),
                    (crate::app::DiscordStatusField::Line1Title, "Line 1 · Song title"),
                    (crate::app::DiscordStatusField::Line3Album, "Line 3 · Album"),
                    (crate::app::DiscordStatusField::ListeningToApp, "Listening to App"),
                    (crate::app::DiscordStatusField::Custom, "Custom"),
                    (crate::app::DiscordStatusField::None, "None"),
                ],
            ) {
                out.push(Action::SetDiscordStatusText(st));
            }

            if app.saved.discord_status_text == crate::app::DiscordStatusField::Custom {
                if let Some(custom) = input_row(
                    ui,
                    "disc-custom-status",
                    icon::TEXT_T,
                    "Custom status text",
                    "Shown as \"Listening to <text>\" in member lists.",
                    "Vibing on AURI",
                    false,
                    200.0,
                    &app.saved.discord_name,
                ) {
                    out.push(Action::SetDiscordCustomStatus(custom));
                }
            }

            if let Some(name) = input_row(
                ui,
                "disc-app-name",
                icon::TEXT_T,
                "App name",
                "Replaces \"AURI\" wherever the app name appears. Leave empty for default.",
                "AURI",
                false,
                200.0,
                &app.saved.discord_app_name,
            ) {
                out.push(Action::SetDiscordAppName(name));
            }
        });

        // Card 3: CARD CONTENT & BUTTONS
        settings_card_panel(ui, "disc-card-content", "Profile card content", "Lines and action buttons shown on your Discord profile card.", |ui| {
            if let Some(line) = combo_row(
                ui,
                "disc-line-1",
                icon::TEXT_T,
                "Line 1 (bold)",
                "Header line below the app title.",
                app.saved.discord_line1,
                &[
                    (crate::app::DiscordLineContent::Title, "Song title"),
                    (crate::app::DiscordLineContent::Artist, "Artist"),
                    (crate::app::DiscordLineContent::Album, "Album"),
                    (crate::app::DiscordLineContent::Off, "None"),
                ],
            ) {
                out.push(Action::SetDiscordLine1(line));
            }
            if let Some(line) = combo_row(
                ui,
                "disc-line-2",
                icon::TEXT_T,
                "Line 2",
                "Secondary line below the title.",
                app.saved.discord_line2,
                &[
                    (crate::app::DiscordLineContent::Artist, "Artist"),
                    (crate::app::DiscordLineContent::Title, "Song title"),
                    (crate::app::DiscordLineContent::ArtistAlbum, "Artist · Album"),
                    (crate::app::DiscordLineContent::Album, "Album"),
                    (crate::app::DiscordLineContent::Off, "None"),
                ],
            ) {
                out.push(Action::SetDiscordLine2(line));
            }
            if let Some(line) = combo_row(
                ui,
                "disc-line-3",
                icon::TEXT_T,
                "Line 3",
                "Album details shown on artwork hover.",
                app.saved.discord_line3,
                &[
                    (crate::app::DiscordLineContent::Album, "Album"),
                    (crate::app::DiscordLineContent::Artist, "Artist"),
                    (crate::app::DiscordLineContent::Title, "Song title"),
                    (crate::app::DiscordLineContent::Off, "None"),
                ],
            ) {
                out.push(Action::SetDiscordLine3(line));
            }

            if toggle_row(ui, "disc-l1-click", icon::LINK, "Clickable line 1", "Make line 1 link directly to the track on YouTube Music.", app.saved.discord_line1_clickable) {
                out.push(Action::SetDiscordLine1Clickable(!app.saved.discord_line1_clickable));
            }
            if toggle_row(ui, "disc-l2-click", icon::LINK, "Clickable line 2", "Make line 2 link directly to the artist on YouTube Music.", app.saved.discord_line2_clickable) {
                out.push(Action::SetDiscordLine2Clickable(!app.saved.discord_line2_clickable));
            }
            if toggle_row(ui, "disc-album-art", icon::IMAGE, "Album art", "Show cover artwork next to the track.", app.saved.discord_album_art) {
                out.push(Action::SetDiscordAlbumArt(!app.saved.discord_album_art));
            }
            if toggle_row(ui, "disc-art-click", icon::LINK, "Clickable artwork", "Make the cover art link directly to the song on YouTube Music.", app.saved.discord_art_clickable) {
                out.push(Action::SetDiscordArtClickable(!app.saved.discord_art_clickable));
            }
            if toggle_row(ui, "disc-badge", icon::STAR, "Provider badge", "Mark the artwork with a small AURI icon.", app.saved.discord_provider_badge) {
                out.push(Action::SetDiscordProviderBadge(!app.saved.discord_provider_badge));
            }
            if toggle_row(ui, "disc-progress", icon::TIMER, "Progress bar", "Show the track elapsed scrubber bar.", app.saved.discord_progress_bar) {
                out.push(Action::SetDiscordProgressBar(!app.saved.discord_progress_bar));
            }

            if let Some(button) = combo_row(
                ui,
                "disc-btn-1",
                icon::PLAY,
                "First button",
                "",
                app.saved.discord_button1,
                &[
                    (crate::app::DiscordButtonOption::ListenOnYtm, "Listen on YouTube Music"),
                    (crate::app::DiscordButtonOption::GetApp, "Get AURI"),
                    (crate::app::DiscordButtonOption::None, "None"),
                ],
            ) {
                out.push(Action::SetDiscordButton1(button));
            }
            if let Some(button) = combo_row(
                ui,
                "disc-btn-2",
                icon::PLAY,
                "Second button",
                "",
                app.saved.discord_button2,
                &[
                    (crate::app::DiscordButtonOption::GetApp, "Get AURI"),
                    (crate::app::DiscordButtonOption::ListenOnYtm, "Listen on YouTube Music"),
                    (crate::app::DiscordButtonOption::None, "None"),
                ],
            ) {
                out.push(Action::SetDiscordButton2(button));
            }
        });
    });
}

fn discord_section(ui: &mut Ui, app: &App, out: &mut Vec<Action>) {
    // The live preview renders in the right rail (the queue dock slot), so the
    // controls always keep the full 740px settings column.
    render_discord_controls(ui, app, out, ui.available_width().min(740.0));
}

fn render_gaming_preview(ui: &mut Ui, app: &App, _out: &mut Vec<Action>, w: f32) {
    let pal_color = app.saved.theme_palette.color();
    let (base_w, base_h) = app.saved.game_hud_variant.base_size(app.game_hud_queue_open);
    let scale = app.saved.game_hud_scale.clamp(0.75, 1.30);
    let card_w = (base_w * scale).round();
    let card_h = (base_h * scale).round();

    ui.vertical(|ui| {
        ui.set_width(w);

        ui.horizontal(|ui| {
            ui.label(RichText::new("1:1 LIVE QUICK HUD PREVIEW").font(bold(11.5)).color(TEXT));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let (badge_rect, _) = ui.allocate_exact_size(vec2(138.0, 18.0), Sense::hover());
                ui.painter().rect_filled(badge_rect, 9.0, pal_color.gamma_multiply(0.20));
                ui.painter().text(
                    badge_rect.center(),
                    Align2::CENTER_CENTER,
                    &format!("{} • {:.0}×{:.0}", app.saved.game_hud_variant.label(), card_w, card_h),
                    bold(9.0),
                    pal_color,
                );
            });
        });
        ui.add_space(8.0);

        let frame = Frame::new()
            .fill(veil(0.04))
            .stroke(Stroke::new(1.0_f32, veil(0.08)))
            .corner_radius(CARD_RADIUS as u8)
            .inner_margin(Margin::same(12));

        frame.show(ui, |ui| {
            ui.vertical_centered(|ui| {
                ui.label(
                    RichText::new("🔒 Interactive buttons disabled in preview to isolate playback")
                        .font(sans(10.0))
                        .color(MUTED),
                );
            });
            ui.add_space(8.0);

            egui::ScrollArea::both()
                .auto_shrink(false)
                .show(ui, |ui| {
                    ui.vertical_centered(|ui| {
                        let (card_rect, _) = ui.allocate_exact_size(vec2(card_w, card_h), Sense::hover());
                        // Pass isolated empty action vector so preview NEVER triggers player actions
                        let mut preview_actions = Vec::new();
                        render_quick_hud_card(ui, app, &mut preview_actions, card_rect, true);
                    });
                });
            ui.add_space(8.0);
            ui.label(
                RichText::new("Live 1:1 preview: dynamically reflects your selected variant, scale, opacity, background style, corner rounding, and widget toggles.")
                    .font(sans(10.5))
                    .color(MUTED),
            );
        });
    });
}

fn render_gaming_controls(ui: &mut Ui, app: &App, out: &mut Vec<Action>, w: f32) {
    let pal_color = app.saved.theme_palette.color();
    ui.vertical(|ui| {
        ui.set_width(w);

        // Header Preview Toggle Pill
        let (preview_pill, _) = ui.allocate_exact_size(vec2(w, 28.0), Sense::hover());
        let btn_w = 140.0;
        let btn_rect = Rect::from_min_size(pos2(preview_pill.right() - btn_w, preview_pill.center().y - 13.0), vec2(btn_w, 26.0));
        let btn_resp = ui.interact(btn_rect, Id::new("settings-gaming-toggle-preview-btn"), Sense::click());
        let hov = hover_of(ui, &btn_resp);
        let preview_active = app.settings_preview_open;
        ui.painter().rect_filled(btn_rect, 13.0, if preview_active { pal_color.gamma_multiply(0.20) } else { veil(0.06 + 0.04 * hov) });
        ui.painter().rect_stroke(btn_rect, 13.0, Stroke::new(1.0_f32, if preview_active { pal_color } else { veil(0.12) }), StrokeKind::Inside);
        let text = if preview_active { "✕ Close Preview" } else { "👁 Live Preview ➔" };
        ui.painter().text(btn_rect.center(), Align2::CENTER_CENTER, text, bold(11.0), if preview_active { pal_color } else { if hov > 0.1 { TEXT } else { MUTED } });
        if btn_resp.clicked() {
            out.push(Action::ToggleSettingsPreview);
        }
        ui.add_space(6.0);

        // Card 1: INSTANT ACTIVATION & CONTROLS
        settings_card_panel(ui, "game-card-activation", "Instant gaming mode", "Zero-overhead background music mode designed for competitive gaming.", |ui| {
            let btn_rect = Rect::from_min_size(ui.cursor().min, vec2(ui.available_width(), 38.0));
            let btn_resp = ui.interact(btn_rect, Id::new("enter-gaming-mode-cta"), Sense::click());
            let b_hov = hover_of(ui, &btn_resp);
            ui.painter().rect_filled(btn_rect, 8.0, pal_color.lerp_to_gamma(Color32::WHITE, 0.15 * b_hov));
            ui.painter().text(btn_rect.center(), Align2::CENTER_CENTER, "⚡ Enter Gaming Mode Now", bold(13.0), contrast_text_for(pal_color));
            ui.allocate_exact_size(vec2(ui.available_width(), 38.0), Sense::hover());
            if btn_resp.clicked() {
                out.push(Action::ToggleGameMode);
            }
            ui.add_space(6.0);
            ui.label(RichText::new("Minimizes AURI to background with 2MB RAM and 0% GPU composition. Press the hotkey in-game to summon the Quick HUD.").font(sans(11.0)).color(MUTED));
            ui.add_space(10.0);

            if toggle_row(
                ui,
                "game-close-to-game-mode",
                icon::GAME_CONTROLLER,
                "Close to Gaming Mode",
                "Closing the main window while audio is playing seamlessly enters Gaming Mode.",
                app.saved.close_to_game_mode,
            ) {
                out.push(Action::SetCloseToGameMode(!app.saved.close_to_game_mode));
            }

            if let Some(hotkey) = combo_row(
                ui,
                "game-overlay-hotkey-sel",
                icon::KEYBOARD,
                "Quick HUD hotkey",
                "Global system hotkey that summons the Quick HUD over your game.",
                app.saved.game_overlay_hotkey,
                &[
                    (crate::app::GameOverlayHotkey::CtrlShiftG, "Ctrl + Shift + G (Recommended)"),
                    (crate::app::GameOverlayHotkey::ShiftTab, "Shift + Tab (Steam style)"),
                    (crate::app::GameOverlayHotkey::F9, "F9"),
                    (crate::app::GameOverlayHotkey::F12, "F12"),
                    (crate::app::GameOverlayHotkey::CtrlF1, "Ctrl + F1"),
                ],
            ) {
                out.push(Action::SetGameOverlayHotkey(hotkey));
            }
        });

        // Card 2: QUICK HUD VARIANTS & CUSTOMIZATION
        settings_card_panel(ui, "game-card-hud-style", "Quick HUD design & customization", "Customize the variant, layout scale, opacity, and positioning of the overlay.", |ui| {
            if let Some(variant) = combo_row(
                ui,
                "game-hud-variant-picker",
                icon::LAYOUT,
                "HUD design variant",
                "Select between 6 distinct overlay layouts: Classic Card, Compact Pill, Cyberpunk, Streamer Banner, Mini Ticker, or Glass HUD.",
                app.saved.game_hud_variant,
                &[
                    (GameHudVariant::ClassicCard, "Classic Card (380×144)"),
                    (GameHudVariant::CompactPill, "Compact Pill (320×58)"),
                    (GameHudVariant::CyberpunkBevel, "Cyberpunk Bevel (380×144)"),
                    (GameHudVariant::StreamerBanner, "Streamer Banner (440×84)"),
                    (GameHudVariant::MiniTicker, "Mini Ticker (280×44)"),
                    (GameHudVariant::GlassmorphismHud, "Glass HUD (360×136)"),
                ],
            ) {
                out.push(Action::SetGameHudVariant(variant));
            }

            if let Some(scale) = slider_row(
                ui,
                "game-hud-scale",
                icon::ARROWS_OUT,
                "Overall HUD scale",
                "Scale multiplier for overlay size and layout dimensions (0.70x to 1.60x).",
                app.saved.game_hud_scale,
                0.70..=1.60,
                |v| format!("{:.2}x", v),
            ) {
                out.push(Action::SetGameHudScale(scale));
            }

            if let Some(font_scale) = slider_row(
                ui,
                "game-hud-font-scale",
                icon::TEXT_T,
                "HUD text & icon size",
                "Proportional size multiplier for track typography, metadata, and control glyphs (0.80x to 1.50x).",
                app.saved.game_hud_font_scale,
                0.80..=1.50,
                |v| format!("{:.2}x", v),
            ) {
                out.push(Action::SetGameHudFontScale(font_scale));
            }

            if let Some(op) = slider_row(
                ui,
                "game-hud-opacity",
                icon::DROP,
                "Overlay opacity",
                "Background translucency level (50% transparent to 100% solid).",
                app.saved.game_hud_opacity,
                0.50..=1.00,
                |v| format!("{:.0}%", v * 100.0),
            ) {
                out.push(Action::SetGameHudOpacity(op));
            }

            if let Some(pos) = combo_row(
                ui,
                "game-hud-pos-picker",
                icon::ARROWS_OUT_SIMPLE,
                "HUD screen position",
                "Display corner/edge where the Quick HUD card parks on the active game monitor.",
                app.saved.game_hud_position,
                &[
                    (crate::app::GameHudPosition::TopRight, "Top-Right (Default)"),
                    (crate::app::GameHudPosition::TopCenter, "Top-Center"),
                    (crate::app::GameHudPosition::TopLeft, "Top-Left"),
                    (crate::app::GameHudPosition::BottomRight, "Bottom-Right"),
                    (crate::app::GameHudPosition::BottomCenter, "Bottom-Center"),
                    (crate::app::GameHudPosition::BottomLeft, "Bottom-Left"),
                    (crate::app::GameHudPosition::Center, "Screen Center"),
                    (crate::app::GameHudPosition::Custom, "Custom (Remember Last Dragged Position)"),
                ],
            ) {
                out.push(Action::SetGameHudPosition(pos));
            }

            if let Some(bg) = segmented_row(
                ui,
                "game-hud-bg-style",
                icon::PALETTE,
                "HUD background style",
                "Material and color palette for the Quick HUD.",
                app.saved.game_hud_background,
                &[
                    (crate::app::MiniBackground::Obsidian, "Obsidian"),
                    (crate::app::MiniBackground::MidnightNavy, "Midnight"),
                    (crate::app::MiniBackground::SlateCarbon, "Carbon"),
                    (crate::app::MiniBackground::FrostedSlate, "Frosted"),
                    (crate::app::MiniBackground::PureOled, "Pure OLED"),
                    (crate::app::MiniBackground::MatchAccent, "Accent Tint"),
                ],
            ) {
                out.push(Action::SetGameHudBackground(bg));
            }

            if let Some(cr) = slider_row(
                ui,
                "game-hud-corner-radius",
                icon::SQUARE,
                "Corner rounding",
                "Curvature of the Quick HUD popup card borders (6px to 24px).",
                app.saved.game_hud_corner_radius,
                6.0..=24.0,
                |v| format!("{:.0} px", v),
            ) {
                out.push(Action::SetGameHudCornerRadius(cr));
            }

            if toggle_row(
                ui,
                "game-hud-show-scrubber",
                icon::SLIDERS_HORIZONTAL,
                "Show track progress scrubber",
                "Displays the interactive seek bar and time duration stamps.",
                app.saved.game_hud_show_scrubber,
            ) {
                out.push(Action::SetGameHudShowScrubber(!app.saved.game_hud_show_scrubber));
            }

            if toggle_row(
                ui,
                "game-hud-show-art",
                icon::IMAGE,
                "Show album artwork",
                "Displays album thumbnail on the HUD card.",
                app.saved.game_hud_show_art,
            ) {
                out.push(Action::SetGameHudShowArt(!app.saved.game_hud_show_art));
            }

            if toggle_row(
                ui,
                "game-hud-show-volume",
                icon::SPEAKER_HIGH,
                "Show volume slider & mute",
                "Displays the interactive volume bar and mute toggle in the Quick HUD controls row.",
                app.saved.game_hud_show_volume,
            ) {
                out.push(Action::SetGameHudShowVolume(!app.saved.game_hud_show_volume));
            }

            if toggle_row(
                ui,
                "game-hud-show-audio-picker",
                icon::HEADPHONES,
                "Show audio output switcher",
                "Header icon allowing instant hot-swapping between headphones and speakers.",
                app.saved.game_hud_show_audio_picker,
            ) {
                out.push(Action::SetGameHudShowAudioPicker(!app.saved.game_hud_show_audio_picker));
            }

            if toggle_row(
                ui,
                "game-hud-show-heart",
                icon::HEART,
                "Show heart / favorite button",
                "Controls button to quickly favorite or remove current track from Liked Songs.",
                app.saved.game_hud_show_heart,
            ) {
                out.push(Action::SetGameHudShowHeart(!app.saved.game_hud_show_heart));
            }
        });

        // Card 3: AUTO GAME DETECTION, WHITELIST & BLACKLIST
        settings_card_panel(ui, "game-card-detection", "Auto game detection & lists", "Automatically activates Gaming Mode when you launch a game.", |ui| {
            if toggle_row(
                ui,
                "game-auto-detect",
                icon::GAME_CONTROLLER,
                "Auto-detect full-screen games",
                "Enters zero-overhead mode when a game is in the foreground and restores AURI when done.",
                app.saved.auto_game_mode,
            ) {
                out.push(Action::SetAutoGameMode(!app.saved.auto_game_mode));
            }
            ui.add_space(8.0);

            // Whitelist subsection
            ui.label(RichText::new("Game Whitelist (Force Gaming Mode)").font(medium(12.5)).color(TEXT));
            ui.label(RichText::new("Foreground processes that immediately trigger Gaming Mode (even if windowed).").font(sans(10.5)).color(MUTED));
            ui.add_space(4.0);

            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
                for (idx, game) in app.saved.game_whitelist.iter().enumerate() {
                    let (chip_r, resp) = ui.allocate_exact_size(vec2(game.len() as f32 * 7.0 + 36.0, 24.0), Sense::click());
                    let chov = hover_of(ui, &resp);
                    ui.painter().rect_filled(chip_r, 12.0, veil(0.08 + 0.06 * chov));
                    ui.painter().rect_stroke(chip_r, 12.0, Stroke::new(1.0_f32, pal_color.gamma_multiply(0.40)), StrokeKind::Inside);
                    ui.painter().text(pos2(chip_r.left() + 10.0, chip_r.center().y), Align2::LEFT_CENTER, game, medium(11.0), TEXT);
                    let x_pos = pos2(chip_r.right() - 10.0, chip_r.center().y);
                    ui.painter().text(x_pos, Align2::CENTER_CENTER, "×", bold(13.0), if chov > 0.1 { Color32::from_rgb(239, 68, 68) } else { MUTED });
                    if resp.clicked() {
                        out.push(Action::RemoveGameWhitelist(idx));
                    }
                }
            });
            ui.add_space(6.0);

            let wl_input_id = Id::new("game-whitelist-manual-input");
            let mut wl_text = ui.data(|d| d.get_temp::<String>(wl_input_id)).unwrap_or_default();
            ui.horizontal(|ui| {
                let edit = egui::TextEdit::singleline(&mut wl_text)
                    .hint_text("Enter exe name, e.g. cs2.exe")
                    .desired_width(200.0);
                ui.add(edit);
                if ui.button("+ Add Exe").clicked() && !wl_text.trim().is_empty() {
                    out.push(Action::AddGameWhitelist(wl_text.trim().to_string()));
                    wl_text.clear();
                }
                running_app_picker(ui, app, out, true, pal_color);
            });
            ui.data_mut(|d| d.insert_temp(wl_input_id, wl_text));
            ui.add_space(14.0);

            // Blacklist subsection
            ui.label(RichText::new("App Blacklist (Never Trigger Gaming Mode)").font(medium(12.5)).color(TEXT));
            ui.label(RichText::new("Desktop apps that must NEVER trigger gaming mode (e.g. browsers, media players, IDEs).").font(sans(10.5)).color(MUTED));
            ui.add_space(4.0);

            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
                for (idx, b_app) in app.saved.game_blacklist.iter().enumerate() {
                    let (chip_r, resp) = ui.allocate_exact_size(vec2(b_app.len() as f32 * 7.0 + 36.0, 24.0), Sense::click());
                    let chov = hover_of(ui, &resp);
                    ui.painter().rect_filled(chip_r, 12.0, veil(0.08 + 0.06 * chov));
                    ui.painter().rect_stroke(chip_r, 12.0, Stroke::new(1.0_f32, veil(0.12)), StrokeKind::Inside);
                    ui.painter().text(pos2(chip_r.left() + 10.0, chip_r.center().y), Align2::LEFT_CENTER, b_app, medium(11.0), TEXT);
                    let x_pos = pos2(chip_r.right() - 10.0, chip_r.center().y);
                    ui.painter().text(x_pos, Align2::CENTER_CENTER, "×", bold(13.0), if chov > 0.1 { Color32::from_rgb(239, 68, 68) } else { MUTED });
                    if resp.clicked() {
                        out.push(Action::RemoveGameBlacklist(idx));
                    }
                }
            });
            ui.add_space(6.0);

            let bl_input_id = Id::new("game-blacklist-manual-input");
            let mut bl_text = ui.data(|d| d.get_temp::<String>(bl_input_id)).unwrap_or_default();
            ui.horizontal(|ui| {
                let edit = egui::TextEdit::singleline(&mut bl_text)
                    .hint_text("Enter exe name, e.g. discord.exe")
                    .desired_width(200.0);
                ui.add(edit);
                if ui.button("+ Add Exe").clicked() && !bl_text.trim().is_empty() {
                    out.push(Action::AddGameBlacklist(bl_text.trim().to_string()));
                    bl_text.clear();
                }
                running_app_picker(ui, app, out, false, MUTED);
            });
            ui.data_mut(|d| d.insert_temp(bl_input_id, bl_text));
        });
    });
}

/// "Pick a running app" menu for the gaming whitelist/blacklist: lists the
/// executables behind all visible top-level windows instead of making the
/// user type process names by hand.
fn running_app_picker(ui: &mut Ui, app: &App, out: &mut Vec<Action>, whitelist: bool, tint: Color32) {
    let label = if whitelist { "Pick a running game" } else { "Pick a running app" };
    let add_btn = ui.add_sized(
        [168.0, 26.0],
        egui::Button::new(RichText::new(format!("⌄ {label}")).font(medium(11.5)).color(tint)),
    );
    egui::Popup::menu(&add_btn).gap(6.0).show(|ui| {
        let apps = running_app_names();
        if apps.is_empty() {
            ui.label(RichText::new("No windowed apps detected right now.").font(sans(11.0)).color(MUTED));
        }
        egui::ScrollArea::vertical().max_height(320.0).show(ui, |ui| {
            for name in apps {
                let known = if whitelist {
                    app.saved.game_whitelist.iter().any(|g| g.eq_ignore_ascii_case(&name))
                } else {
                    app.saved.game_blacklist.iter().any(|g| g.eq_ignore_ascii_case(&name))
                };
                let row = menu_row(ui, if known { icon::CHECK } else { "" }, sans(12.5), if known { FAINT } else { TEXT }, &name);
                if known {
                    // Already on the list: show the check, do nothing.
                    continue;
                }
                if row.clicked() {
                    if whitelist {
                        out.push(Action::AddGameWhitelist(name.clone()));
                    } else {
                        out.push(Action::AddGameBlacklist(name.clone()));
                    }
                    ui.close();
                }
            }
        });
    });
}

/// Lowercase executable names of every running app that owns a visible
/// top-level window, deduplicated and sorted.
#[cfg(windows)]
fn running_app_names() -> Vec<String> {
    use std::collections::BTreeSet;
    use windows_sys::Win32::Foundation::{CloseHandle, HWND, LPARAM};
    use windows_sys::Win32::System::Threading::{
        OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
    };
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        EnumWindows, GetWindowTextLengthW, GetWindowThreadProcessId, IsWindowVisible,
    };

    unsafe extern "system" fn collect(hwnd: HWND, lparam: LPARAM) -> i32 {
        unsafe {
            let pids = &mut *(lparam as *mut Vec<u32>);
            if IsWindowVisible(hwnd) != 0 && GetWindowTextLengthW(hwnd) > 0 {
                let mut pid = 0u32;
                GetWindowThreadProcessId(hwnd, &mut pid);
                if pid != 0 {
                    pids.push(pid);
                }
            }
        }
        1
    }

    unsafe {
        let mut pids: Vec<u32> = Vec::new();
        EnumWindows(Some(collect), &mut pids as *mut _ as LPARAM);
        let mut names: BTreeSet<String> = BTreeSet::new();
        for pid in pids {
            let process = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
            if process.is_null() {
                continue;
            }
            let mut buf = [0u16; 512];
            let mut len = buf.len() as u32;
            if QueryFullProcessImageNameW(process, PROCESS_NAME_WIN32, buf.as_mut_ptr(), &mut len) != 0 {
                let path = String::from_utf16_lossy(&buf[..len as usize]);
                if let Some(name) = path.rsplit('\\').next() {
                    let lower = name.to_ascii_lowercase();
                    if lower != "auri.exe" {
                        names.insert(lower);
                    }
                }
            }
            CloseHandle(process);
        }
        names.into_iter().collect()
    }
}

#[cfg(not(windows))]
fn running_app_names() -> Vec<String> {
    Vec::new()
}

fn gaming_mode_section(ui: &mut Ui, app: &App, out: &mut Vec<Action>) {
    // The live preview renders in the right rail (the queue dock slot), so the
    // controls always keep the full 740px settings column.
    render_gaming_controls(ui, app, out, ui.available_width().min(740.0));
}

fn hotkey_section(ui: &mut Ui, app: &App, out: &mut Vec<Action>) {
    settings_card_panel(
        ui,
        "hotkeys-card",
        "Global hotkeys",
        "System-wide shortcuts that keep working while AURI is minimized or in-game.",
        |ui| {
            if !hotkeys::SUPPORTED {
                ui.label(
                    RichText::new("Global hotkeys are only available on Windows for now.")
                        .font(sans(12.5))
                        .color(MUTED),
                );
                return;
            }
            if toggle_row(ui, "hotkeys-master", icon::KEYBOARD, "Enable global hotkeys", "", app.saved.hotkeys) {
                out.push(Action::GlobalHotkeys(!app.saved.hotkeys));
            }
            let on = ui.ctx().animate_bool_with_time(Id::new("hotkeys-on"), app.saved.hotkeys, 0.16);
            ui.multiply_opacity(egui::lerp(0.4..=1.0, on));
            for command in Command::ALL {
                hotkey_row(ui, app, command, app.saved.hotkeys, out);
            }
            if app.saved.hotkey_combos != hotkeys::standard_combos()
                && button_row(
                    ui,
                    "hotkeys-reset",
                    icon::ARROWS_CLOCKWISE,
                    "Reset all hotkeys",
                    "Restore the default key bindings.",
                    "Reset",
                    true,
                )
            {
                out.push(Action::ResetHotkeys);
            }
        },
    );
    if hotkeys::SUPPORTED {
        ui.label(
            RichText::new("Each hotkey needs Ctrl, Alt or Shift as a modifier.")
                .font(sans(12.0))
                .color(FAINT),
        );
        ui.add_space(4.0);
    }
}

fn audio_dsp_section(ui: &mut Ui, app: &App, out: &mut Vec<Action>) {
    let pal_color = app.saved.theme_palette.color();
    settings_card_panel(
        ui,
        "audio-output-card",
        "Audio output device",
        "Select the physical sound endpoint or follow the Windows default device.",
        |ui| {
            let row = row_base(
                ui,
                device_icon(app.player.device_name().as_deref()),
                "Playback endpoint",
                "Choose where AURI routes all music audio.",
            );
            let combo_w = 230.0;
            let combo_rect = Rect::from_min_size(
                pos2(row.right() - combo_w - 4.0, row.center().y - 14.0),
                vec2(combo_w, 28.0),
            );
            let mut combo_ui = ui.new_child(
                egui::UiBuilder::new()
                    .id_salt("audio-device-picker-combo")
                    .max_rect(combo_rect)
                    .layout(egui::Layout::right_to_left(Align::Center)),
            );

            let current_label = match &app.saved.audio_device {
                Some(target) => target.as_str(),
                None => "System Default",
            };

            egui::ComboBox::from_id_salt("settings-audio-device-combo")
                .selected_text(RichText::new(current_label).font(sans(12.0)).color(TEXT))
                .width(combo_w)
                .show_ui(&mut combo_ui, |ui| {
                    let is_default = app.saved.audio_device.is_none();
                    if ui.selectable_label(is_default, "System Default (Follows Windows)").clicked() {
                        out.push(Action::SetAudioDevice(None));
                    }
                    for dev in &app.audio_devices {
                        let is_active = app.saved.audio_device.as_deref() == Some(dev.as_str());
                        if ui.selectable_label(is_active, dev).clicked() {
                            out.push(Action::SetAudioDevice(Some(dev.clone())));
                        }
                    }
                });
        },
    );
    settings_card_panel(ui, "eq-loudness", "Loudness & limiting", "Uniform, clipping-free volume across every track.", |ui| {
        if toggle_row(
            ui,
            "loudness-toggle",
            icon::WAVEFORM,
            "Studio loudness normalizer (-14.0 LUFS)",
            "Normalizes tracks from YouTube Music broadcast loudness metadata for uniform listening.",
            app.saved.loudness_normalizer,
        ) {
            out.push(Action::ToggleLoudness);
        }
        row_base(
            ui,
            icon::FADERS,
            "Soft-knee peak limiter (active)",
            "Prevents clipping and harsh distortion on loud transients with studio-grade brickwall limiting.",
        );
    });

    settings_card_panel(
        ui,
        "eq-card",
        "10-band graphic equalizer",
        "Precision biquad peaking filter bank (31 Hz - 16 kHz) for studio mastering and gaming audio tuning.",
        |ui| {
            if toggle_row(ui, "eq-toggle", icon::EQUALIZER, "Enable equalizer", "", app.saved.eq_enabled) {
                out.push(Action::ToggleEq(!app.saved.eq_enabled));
            }
            if app.saved.eq_enabled {
                let size = vec2(ui.available_width(), SETTING_ROW);
                ui.add_space(2.0);

                if let Some(preset) = segmented_row(
                    ui,
                    "eq-preset-seg",
                    icon::SLIDERS,
                    "Presets",
                    "",
                    app.saved.eq_preset,
                    &[
                        (crate::dsp::EqPreset::Flat, "Flat"),
                        (crate::dsp::EqPreset::FpsFootsteps, "FPS Footsteps"),
                        (crate::dsp::EqPreset::BassPunch, "Bass Punch"),
                        (crate::dsp::EqPreset::VocalClarity, "Vocal"),
                        (crate::dsp::EqPreset::Cinematic, "Cinematic"),
                        (crate::dsp::EqPreset::Custom, "Custom"),
                    ],
                ) {
                    out.push(Action::SetEqPreset(preset));
                }

                if let Some(gain) = slider_row(
                    ui,
                    "eq-preamp",
                    icon::FADERS,
                    "Preamp",
                    "Global gain applied before the equalizer filters.",
                    app.saved.eq_preamp_db,
                    -12.0..=12.0,
                    |v| format!("{:+.1} dB", (v * 2.0).round() / 2.0),
                ) {
                    out.push(Action::SetEqPreamp((gain * 2.0).round() / 2.0));
                }

            ui.add_space(12.0);

            // 3. Connected Graph Model (Image 1)
            let graph_h = 220.0;
            let (graph_rect, _) = ui.allocate_exact_size(vec2(size.x, graph_h), Sense::hover());
            ui.painter().rect_filled(graph_rect, 14.0, veil(0.03));
            ui.painter().rect_stroke(graph_rect, 14.0, Stroke::new(1.0_f32, veil(0.08)), StrokeKind::Inside);

            let g_left = graph_rect.left() + 52.0;
            let g_right = graph_rect.right() - 24.0;
            let g_width = g_right - g_left;
            let y_center = graph_rect.top() + (graph_h - 32.0) / 2.0 + 12.0;
            let y_range = 65.0_f32;

            // Y-Axis labels (+12dB, 0dB, -12dB)
            ui.painter().text(pos2(graph_rect.left() + 14.0, y_center - y_range), Align2::LEFT_CENTER, "+12dB", sans(10.5), MUTED);
            ui.painter().text(pos2(graph_rect.left() + 14.0, y_center), Align2::LEFT_CENTER, "0dB", sans(10.5), MUTED);
            ui.painter().text(pos2(graph_rect.left() + 14.0, y_center + y_range), Align2::LEFT_CENTER, "-12dB", sans(10.5), MUTED);

            // 0 dB centerline
            ui.painter().hline(g_left - 10.0..=g_right + 10.0, y_center, Stroke::new(1.0_f32, veil(0.12)));

            // 10 Frequency positions and data points
            let mut pts = [Pos2::ZERO; 10];
            for b in 0..10 {
                let bx = g_left + b as f32 * (g_width / 9.0);
                let gain = app.saved.eq_gains[b];
                let by = y_center - (gain / 12.0) * y_range;
                pts[b] = pos2(bx, by);

                // Vertical grid lines
                ui.painter().vline(bx, (y_center - y_range - 4.0)..=(graph_rect.bottom() - 32.0), Stroke::new(1.0_f32, veil(0.06)));

                // Frequency label at bottom
                let freq_label = crate::dsp::EQ_BAND_LABELS[b];
                ui.painter().text(pos2(bx, graph_rect.bottom() - 16.0), Align2::CENTER_CENTER, freq_label, sans(10.5), MUTED);
            }

            // Catmull-Rom spline curve points
            let mut curve_pts = Vec::with_capacity(120);
            for i in 0..9 {
                let p0 = if i == 0 { pts[0] - (pts[1] - pts[0]) } else { pts[i - 1] };
                let p1 = pts[i];
                let p2 = pts[i + 1];
                let p3 = if i + 2 < 10 { pts[i + 2] } else { pts[9] + (pts[9] - pts[8]) };

                let steps = 14;
                for s in 0..steps {
                    let t = s as f32 / steps as f32;
                    let t2 = t * t;
                    let t3 = t2 * t;
                    let f0 = -0.5 * t3 + t2 - 0.5 * t;
                    let f1 = 1.5 * t3 - 2.5 * t2 + 1.0;
                    let f2 = -1.5 * t3 + 2.0 * t2 + 0.5 * t;
                    let f3 = 0.5 * t3 - 0.5 * t2;
                    let px = p0.x * f0 + p1.x * f1 + p2.x * f2 + p3.x * f3;
                    let py = p0.y * f0 + p1.y * f1 + p2.y * f2 + p3.y * f3;
                    curve_pts.push(pos2(px, py));
                }
            }
            curve_pts.push(pts[9]);

            // Area fill under curve down to baseline (or bottom of graph)
            if curve_pts.len() >= 2 {
                let mut mesh = egui::Mesh::default();
                let col_top = pal_color.gamma_multiply(0.25);
                let col_bot = Color32::from_rgba_unmultiplied(pal_color.r(), pal_color.g(), pal_color.b(), 12);
                let base_y = graph_rect.bottom() - 32.0;

                for w in 0..curve_pts.len() - 1 {
                    let p_a = curve_pts[w];
                    let p_b = curve_pts[w + 1];
                    let v_idx = mesh.vertices.len() as u32;

                    mesh.vertices.push(egui::epaint::Vertex { pos: p_a, uv: Pos2::ZERO, color: col_top });
                    mesh.vertices.push(egui::epaint::Vertex { pos: p_b, uv: Pos2::ZERO, color: col_top });
                    mesh.vertices.push(egui::epaint::Vertex { pos: pos2(p_b.x, base_y), uv: Pos2::ZERO, color: col_bot });
                    mesh.vertices.push(egui::epaint::Vertex { pos: pos2(p_a.x, base_y), uv: Pos2::ZERO, color: col_bot });

                    mesh.indices.extend_from_slice(&[v_idx, v_idx + 1, v_idx + 2, v_idx, v_idx + 2, v_idx + 3]);
                }
                ui.painter().add(Shape::mesh(mesh));
            }

            // Draw smooth curve line
            ui.painter().add(Shape::line(curve_pts, Stroke::new(2.5_f32, pal_color.lerp_to_gamma(Color32::WHITE, 0.35))));

            // Interactive draggable circle nodes
            for b in 0..10 {
                let pt = pts[b];
                let hit_rect = Rect::from_center_size(pos2(pt.x, y_center), vec2((g_width / 9.0).min(38.0), y_range * 2.2));
                let resp = ui.interact(hit_rect, Id::new(("eq-graph-node", b)), Sense::click_and_drag());
                let hov = hover_of(ui, &resp);

                if let (true, Some(pos)) = (resp.clicked() || resp.dragged(), resp.interact_pointer_pos()) {
                    let frac = ((y_center - pos.y) / y_range).clamp(-1.0, 1.0);
                    let mut new_gain = frac * 12.0;
                    new_gain = (new_gain * 2.0).round() / 2.0;
                    out.push(Action::SetEqGain(b, new_gain));
                }

                let radius = 6.0 + 2.0 * hov;
                ui.painter().circle_filled(pt, radius + 2.0, veil(0.20 * hov));
                ui.painter().circle_filled(pt, radius, pal_color.lerp_to_gamma(Color32::WHITE, 0.40));
                ui.painter().circle_stroke(pt, radius, Stroke::new(1.0_f32, Color32::WHITE));

                if hov > 0.05 {
                    let sign = if app.saved.eq_gains[b] > 0.0 { "+" } else { "" };
                    describe(&resp, &format!("{}: {}{:.1} dB", crate::dsp::EQ_BAND_LABELS[b], sign, app.saved.eq_gains[b]));
                }
            }

            ui.add_space(8.0);

            if button_row(
                ui,
                "eq-reset-btn",
                icon::ARROWS_CLOCKWISE,
                "Reset equalizer",
                "Restore the Flat preset and zero the preamp and bands.",
                "Reset",
                false,
            ) {
                out.push(Action::ResetEq);
            }
        }
    });
}

fn performance_settings_section(ui: &mut Ui, app: &App, out: &mut Vec<Action>) {
    settings_card_panel(
        ui,
        "perf-engine",
        "Extreme performance engine",
        "Hardware resource limits for maximum in-game FPS and zero background lag.",
        |ui| {
            if toggle_row(
                ui,
                "perf-master",
                icon::LIGHTNING,
                "Master performance mode",
                "Enforces the resource limits below and suspends repaint-heavy animations.",
                app.saved.performance_mode,
            ) {
                out.push(Action::TogglePerformanceMode);
            }
            if let Some(profile) = segmented_row(
                ui,
                "perf-profile",
                icon::SPEEDOMETER,
                "Profile",
                "Presets retune every option on this page; Custom keeps your own choices.",
                app.saved.perf_profile,
                &[
                    (PerfProfile::CompetitiveGaming, "Competitive Gaming"),
                    (PerfProfile::Balanced, "Balanced"),
                    (PerfProfile::Audiophile, "Audiophile"),
                    (PerfProfile::Custom, "Custom"),
                ],
            ) {
                out.push(Action::SetPerfProfile(profile));
            }
        },
    );

    settings_card_panel(
        ui,
        "perf-tuning",
        "Resource tuning",
        "Fine-grained budgets. Changing any option switches the profile to Custom.",
        |ui| {
            if let Some(mb) = segmented_row(
                ui,
                "perf-audio-buffer",
                icon::DATABASE,
                "Audio stream buffer",
                "Sliding memory window used while streaming a track.",
                app.saved.perf_audio_buffer_mb,
                &[(1.5, "1.5 MB"), (4.0, "4 MB"), (8.0, "8 MB"), (16.0, "16 MB")],
            ) {
                out.push(Action::SetPerfAudioBuffer(mb));
            }
            if let Some(mb) = segmented_row(
                ui,
                "perf-art-cache",
                icon::IMAGE,
                "Cover art cache budget",
                "Texture memory reserved for album artwork.",
                app.saved.perf_art_cache_mb,
                &[(2, "2 MB"), (4, "4 MB"), (12, "12 MB"), (32, "32 MB")],
            ) {
                out.push(Action::SetPerfArtCache(mb));
            }
            if let Some(fps) = segmented_row(
                ui,
                "perf-tick-fps",
                icon::SPEEDOMETER,
                "HUD refresh rate",
                "How often the UI repaints while playing in performance mode.",
                app.saved.perf_tick_fps,
                &[(1, "1 FPS (static)"), (30, "30 FPS"), (60, "60 FPS (fluid)")],
            ) {
                out.push(Action::SetPerfTickFps(fps));
            }
            if toggle_row(
                ui,
                "perf-aggressive-ram",
                icon::BROOM,
                "Aggressive RAM purge",
                "Trims the working set every 30 seconds and on every track switch.",
                app.saved.perf_aggressive_ram,
            ) {
                out.push(Action::SetPerfAggressiveRam(!app.saved.perf_aggressive_ram));
            }
            if toggle_row(
                ui,
                "perf-purge-minimized",
                icon::BROOM,
                "Purge RAM when minimized",
                "Trims the working set whenever the window is minimized.",
                app.saved.auto_purge_ram,
            ) {
                out.push(Action::AutoPurgeRam(!app.saved.auto_purge_ram));
            }
            if toggle_row(
                ui,
                "perf-disable-blurs",
                icon::EYE_SLASH,
                "Disable ambient blurs & background glows",
                "Removes artwork-tinted washes and backdrop effects.",
                app.saved.perf_disable_blurs,
            ) {
                out.push(Action::SetPerfDisableBlurs(!app.saved.perf_disable_blurs));
            }
            if toggle_row(
                ui,
                "perf-compact-buffers",
                icon::DATABASE,
                "Compact audio & stream buffers",
                "Shrinks the sliding stream window below 2 MB.",
                app.saved.perf_compact_buffers,
            ) {
                out.push(Action::SetPerfCompactBuffers(!app.saved.perf_compact_buffers));
            }
            if toggle_row(
                ui,
                "perf-placeholder-mood",
                icon::IMAGE,
                "Lightweight vector mood art",
                "Saves RAM and network by using vector mood artwork.",
                app.saved.perf_placeholder_mood_art,
            ) {
                out.push(Action::SetPerfPlaceholderMoodArt(!app.saved.perf_placeholder_mood_art));
            }
        },
    );
}

fn mini_mode_settings_section(ui: &mut Ui, app: &App, out: &mut Vec<Action>) {
    let pal_color = app.saved.mini_palette.color();

    // 1. Live Preview Card
    let prev_height = if app.saved.mini_variant == MiniVariant::StudioCard { 230.0 } else { 160.0 };
    settings_card_panel(ui, "mini-preview", "Live mini mode preview", "Dynamically reflects your opacity, tint, accent, grain and tools.", |ui| {
        let size = vec2(ui.available_width(), prev_height);
        let (slot, _) = ui.allocate_exact_size(size, Sense::hover());

        match app.saved.mini_variant {
            MiniVariant::ClassicHud => {
                let mini_w = 340.0_f32.min(slot.width());
                let mini_h = 96.0;
                let mini_rect = Rect::from_center_size(slot.center(), vec2(mini_w, mini_h));
                let bg_color = app.saved.mini_bg.color(pal_color);
                let alpha = (app.saved.mini_opacity.clamp(0.05, 1.0) * 255.0) as u8;
                ui.painter().rect_filled(mini_rect, 14.0, Color32::from_rgba_unmultiplied(bg_color.r(), bg_color.g(), bg_color.b(), alpha));
                ui.painter().rect_stroke(mini_rect, 14.0, Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(pal_color.r(), pal_color.g(), pal_color.b(), 180)), StrokeKind::Inside);
                if app.saved.mini_grain {
                    paint_glass_grain(ui.painter(), mini_rect, 14.0, app.saved.mini_grain_strength);
                }

                // Art
                let art_rect = Rect::from_min_size(pos2(mini_rect.left() + 12.0, mini_rect.center().y - 32.0), vec2(60.0, 60.0));
                if let Some(item) = app.now_playing() {
                    artwork(ui, &app.art, app.saved.covers.of(item), art_rect, 8.0);
                } else {
                    ui.painter().rect_filled(art_rect, 8.0, veil(0.08));
                    ui.painter().text(art_rect.center(), Align2::CENTER_CENTER, icon::VINYL_RECORD, glyph(24.0), pal_color);
                }

                // Title & Subtitle
                let p_left = art_rect.right() + 10.0;
                let title_str = app.now_playing().map_or("AURI Gaming Mode", |it| it.title.as_str());
                let sub_str = app.now_playing().map_or("Ready to play", |it| it.subtitle.as_str());
                label(ui, pos2(p_left, mini_rect.top() + 15.0), Align2::LEFT_CENTER, title_str, medium(12.5), TEXT, mini_rect.width() - 170.0);
                label(ui, pos2(p_left, mini_rect.top() + 29.0), Align2::LEFT_CENTER, sub_str, sans(10.5), MUTED, mini_rect.width() - 170.0);

                // Transport Controls (Centered in card preview)
                let play_center = pos2(mini_rect.center().x, mini_rect.top() + 48.0);
                ui.painter().circle_filled(play_center, 12.0, TEXT);
                ui.painter().text(play_center, Align2::CENTER_CENTER, icon::PAUSE, solid(12.0), PANEL);
                ui.painter().text(pos2(play_center.x - 24.0, play_center.y), Align2::CENTER_CENTER, icon::SKIP_BACK, solid(12.0), TEXT);
                ui.painter().text(pos2(play_center.x + 24.0, play_center.y), Align2::CENTER_CENTER, icon::SKIP_FORWARD, solid(12.0), TEXT);
                if app.saved.mini_show_shuffle_repeat {
                    ui.painter().text(pos2(play_center.x - 48.0, play_center.y), Align2::CENTER_CENTER, icon::SHUFFLE, glyph(11.0), if app.saved.shuffle { pal_color } else { MUTED });
                    ui.painter().text(pos2(play_center.x + 48.0, play_center.y), Align2::CENTER_CENTER, icon::ARROWS_CLOCKWISE, glyph(11.0), if app.saved.repeat != Repeat::Off { pal_color } else { MUTED });
                }

                // Top-right window controls (Restore, Pin Lock, Queue)
                ui.painter().text(pos2(mini_rect.right() - 16.0, mini_rect.top() + 14.0), Align2::CENTER_CENTER, icon::ARROWS_OUT_SIMPLE, glyph(13.0), MUTED);
                let pin_tone = if app.saved.mini_locked { pal_color } else { MUTED };
                ui.painter().text(pos2(mini_rect.right() - 34.0, mini_rect.top() + 14.0), Align2::CENTER_CENTER, icon::PUSH_PIN, glyph(13.0), pin_tone);
                if app.saved.mini_show_queue {
                    ui.painter().text(pos2(mini_rect.right() - 52.0, mini_rect.top() + 14.0), Align2::CENTER_CENTER, icon::LIST, glyph(13.0), MUTED);
                }

                // Far right vertical volume slider (Moved down and left)
                if app.saved.mini_show_volume {
                    let v_track = Rect::from_min_max(pos2(mini_rect.right() - 20.0, mini_rect.top() + 32.0), pos2(mini_rect.right() - 17.0, mini_rect.top() + 78.0));
                    ui.painter().rect_filled(v_track, 1.5, veil(0.10));
                    let v_fill = Rect::from_min_max(pos2(v_track.left(), v_track.bottom() - v_track.height() * app.saved.volume), v_track.max);
                    ui.painter().rect_filled(v_fill, 1.5, pal_color);
                }

                // Bottom Edge Progression Line (Moved down, with thumb knob & timestamps)
                let p_scrub = Rect::from_min_size(pos2(mini_rect.left() + 12.0, mini_rect.top() + 80.0), vec2(mini_rect.width() - 44.0, 3.5));
                ui.painter().rect_filled(p_scrub, 1.75, veil(0.12));
                let fill_w = p_scrub.width() * 0.45;
                ui.painter().rect_filled(Rect::from_min_size(p_scrub.min, vec2(fill_w, 3.5)), 1.75, pal_color);
                let thumb_x = p_scrub.left() + fill_w;
                ui.painter().circle_filled(pos2(thumb_x, p_scrub.center().y), 4.0, pal_color);
                ui.painter().circle_filled(pos2(thumb_x, p_scrub.center().y), 2.0, Color32::WHITE);

                if app.saved.mini_show_clock {
                    ui.painter().text(pos2(mini_rect.left() + 12.0, mini_rect.top() + 85.0), Align2::LEFT_CENTER, "1:24 / 3:45", sans(9.5), FAINT);
                }
            }
            MiniVariant::CapsulePill => {
                let mini_w = 310.0_f32.min(slot.width());
                let mini_h = 54.0;
                let mini_rect = Rect::from_center_size(slot.center(), vec2(mini_w, mini_h));
                let bg_color = app.saved.mini_bg.color(pal_color);
                let alpha = (app.saved.mini_opacity.clamp(0.05, 1.0) * 255.0) as u8;
                ui.painter().rect_filled(mini_rect, 27.0, Color32::from_rgba_unmultiplied(bg_color.r(), bg_color.g(), bg_color.b(), alpha));
                ui.painter().rect_stroke(mini_rect, 27.0, Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(pal_color.r(), pal_color.g(), pal_color.b(), 180)), StrokeKind::Inside);
                if app.saved.mini_grain {
                    paint_glass_grain(ui.painter(), mini_rect, 27.0, app.saved.mini_grain_strength);
                }

                // Circular Rotating Vinyl Art Badge
                let art_center = pos2(mini_rect.left() + 27.0, mini_rect.center().y);
                let angle = (ui.input(|i| i.time) * 1.5) as f32;
                let cover = app.now_playing().map_or("", |it| app.saved.covers.of(it));
                rotating_circular_artwork(ui, &app.art, cover, art_center, 18.0, angle, pal_color);

                // Compact Title / Subtitle
                let p_left = mini_rect.left() + 52.0;
                let title_str = app.now_playing().map_or("AURI Capsule", |it| it.title.as_str());
                let sub_str = app.now_playing().map_or("Ready", |it| it.subtitle.as_str());
                label(ui, pos2(p_left, mini_rect.center().y - 8.0), Align2::LEFT_CENTER, title_str, medium(11.5), TEXT, 75.0);
                label(ui, pos2(p_left, mini_rect.center().y + 8.0), Align2::LEFT_CENTER, sub_str, sans(9.5), MUTED, 75.0);

                // Centered Transport Controls
                let cy = mini_rect.center().y;
                let play_x = mini_rect.center().x + 10.0;
                ui.painter().circle_filled(pos2(play_x, cy), 12.0, TEXT);
                ui.painter().text(pos2(play_x, cy), Align2::CENTER_CENTER, icon::PAUSE, solid(12.0), PANEL);
                ui.painter().text(pos2(play_x - 22.0, cy), Align2::CENTER_CENTER, icon::SKIP_BACK, solid(11.0), TEXT);
                ui.painter().text(pos2(play_x + 22.0, cy), Align2::CENTER_CENTER, icon::SKIP_FORWARD, solid(11.0), TEXT);

                // Volume Icon Button
                ui.painter().text(pos2(play_x + 46.0, cy), Align2::CENTER_CENTER, icon::SPEAKER_HIGH, glyph(12.0), pal_color);

                // Utilities: Lock Pin & Restore
                let pin_tone = if app.saved.mini_locked { pal_color } else { MUTED };
                ui.painter().text(pos2(mini_rect.right() - 32.0, cy), Align2::CENTER_CENTER, icon::PUSH_PIN, glyph(12.0), pin_tone);
                ui.painter().text(pos2(mini_rect.right() - 15.0, cy), Align2::CENTER_CENTER, icon::ARROWS_OUT_SIMPLE, glyph(12.0), MUTED);
                // No bottom scrubber line
            }
            MiniVariant::StudioCard => {
                let mini_w = 210.0_f32.min(slot.width());
                let mini_h = 205.0;
                let mini_rect = Rect::from_center_size(slot.center(), vec2(mini_w, mini_h));
                let bg_color = app.saved.mini_bg.color(pal_color);
                let alpha = (app.saved.mini_opacity.clamp(0.05, 1.0) * 255.0) as u8;
                ui.painter().rect_filled(mini_rect, 14.0, Color32::from_rgba_unmultiplied(bg_color.r(), bg_color.g(), bg_color.b(), alpha));
                ui.painter().rect_stroke(mini_rect, 14.0, Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(pal_color.r(), pal_color.g(), pal_color.b(), 180)), StrokeKind::Inside);
                if app.saved.mini_grain {
                    paint_glass_grain(ui.painter(), mini_rect, 14.0, app.saved.mini_grain_strength);
                }

                // Top Utilities
                ui.painter().text(pos2(mini_rect.right() - 14.0, mini_rect.top() + 14.0), Align2::CENTER_CENTER, icon::ARROWS_OUT_SIMPLE, glyph(11.0), MUTED);
                let pin_tone = if app.saved.mini_locked { pal_color } else { MUTED };
                ui.painter().text(pos2(mini_rect.right() - 30.0, mini_rect.top() + 14.0), Align2::CENTER_CENTER, icon::PUSH_PIN, glyph(11.0), pin_tone);
                if app.saved.mini_show_queue {
                    ui.painter().text(pos2(mini_rect.right() - 46.0, mini_rect.top() + 14.0), Align2::CENTER_CENTER, icon::LIST, glyph(11.0), MUTED);
                }

                // Typography Above Image
                let title_str = app.now_playing().map_or("AURI Studio", |it| it.title.as_str());
                let sub_str = app.now_playing().map_or("Ready to play", |it| it.subtitle.as_str());
                label(ui, pos2(mini_rect.left() + 12.0, mini_rect.top() + 11.0), Align2::LEFT_CENTER, title_str, bold(11.5), TEXT, mini_rect.width() - 65.0);
                label(ui, pos2(mini_rect.left() + 12.0, mini_rect.top() + 23.0), Align2::LEFT_CENTER, sub_str, sans(9.5), MUTED, mini_rect.width() - 65.0);

                // Center Square Artwork
                let art_rect = Rect::from_center_size(pos2(mini_rect.center().x, mini_rect.top() + 84.0), vec2(100.0, 100.0));
                if let Some(item) = app.now_playing() {
                    artwork(ui, &app.art, app.saved.covers.of(item), art_rect, 8.0);
                } else {
                    ui.painter().rect_filled(art_rect, 8.0, veil(0.08));
                    ui.painter().text(art_rect.center(), Align2::CENTER_CENTER, icon::VINYL_RECORD, glyph(28.0), pal_color);
                }

                // Transport Beneath Image
                let cy = mini_rect.top() + 146.0;
                let play_x = mini_rect.center().x;
                ui.painter().circle_filled(pos2(play_x, cy), 12.0, TEXT);
                ui.painter().text(pos2(play_x, cy), Align2::CENTER_CENTER, icon::PAUSE, solid(12.0), PANEL);
                ui.painter().text(pos2(play_x - 22.0, cy), Align2::CENTER_CENTER, icon::SKIP_BACK, solid(11.0), TEXT);
                ui.painter().text(pos2(play_x + 22.0, cy), Align2::CENTER_CENTER, icon::SKIP_FORWARD, solid(11.0), TEXT);
                ui.painter().text(pos2(play_x - 44.0, cy), Align2::CENTER_CENTER, icon::SHUFFLE, glyph(10.0), MUTED);
                ui.painter().text(pos2(play_x + 44.0, cy), Align2::CENTER_CENTER, icon::ARROWS_CLOCKWISE, glyph(10.0), MUTED);

                // Scrubber Line
                let p_scrub = Rect::from_min_size(pos2(mini_rect.left() + 14.0, mini_rect.top() + 168.0), vec2(mini_rect.width() - 28.0, 3.0));
                ui.painter().rect_filled(p_scrub, 1.5, veil(0.12));
                let fill_w = p_scrub.width() * 0.45;
                ui.painter().rect_filled(Rect::from_min_size(p_scrub.min, vec2(fill_w, 3.0)), 1.5, pal_color);
                let dot_center = pos2(p_scrub.left() + fill_w, p_scrub.center().y);
                ui.painter().circle_filled(dot_center, 3.5, TEXT);
                ui.painter().circle_stroke(dot_center, 3.5, Stroke::new(1.0_f32, pal_color));

                // Bottom: Time on Left, Speaker + Volume on Right
                let bot_y = mini_rect.top() + 185.0;
                ui.painter().text(pos2(mini_rect.left() + 14.0, bot_y), Align2::LEFT_CENTER, "1:24 / 3:45", sans(9.0), FAINT);
                ui.painter().text(pos2(mini_rect.right() - 56.0, bot_y), Align2::CENTER_CENTER, icon::SPEAKER_HIGH, glyph(10.0), MUTED);
                let v_track = Rect::from_min_max(pos2(mini_rect.right() - 48.0, bot_y - 1.5), pos2(mini_rect.right() - 14.0, bot_y + 1.5));
                ui.painter().rect_filled(v_track, 1.5, veil(0.10));
                let v_fill = Rect::from_min_max(v_track.min, pos2(v_track.left() + v_track.width() * app.saved.volume, v_track.bottom()));
                ui.painter().rect_filled(v_fill, 1.5, pal_color);
            }
        }
    });

    settings_card_panel(
        ui,
        "mini-customize",
        "Variant, theme & features",
        "Pick the HUD layout, accent, background tint and which tools it shows.",
        |ui| {
            let size = vec2(ui.available_width(), SETTING_ROW);

            if let Some(variant) = segmented_row(
                ui,
                "mini-variant-seg",
                icon::PICTURE_IN_PICTURE,
                "Mini player variant",
                "",
                app.saved.mini_variant,
                &[
                    (MiniVariant::ClassicHud, "Classic HUD"),
                    (MiniVariant::CapsulePill, "Capsule Pill"),
                    (MiniVariant::StudioCard, "Studio Card"),
                ],
            ) {
                out.push(Action::SetMiniVariant(variant));
            }
        ui.add_space(8.0);

        // Theme Palette Swatches
        eyebrow(ui, "Accent Color Theme", 0.0);
        let (pal_row, _) = ui.allocate_exact_size(vec2(size.x, 34.0), Sense::hover());
        let pal_w = (size.x - 35.0) / 8.0;
        for (i, &palette) in MiniPalette::ALL.iter().enumerate() {
            let active = app.saved.mini_palette == palette;
            let swatch_rect = Rect::from_min_size(
                pos2(pal_row.left() + i as f32 * (pal_w + 5.0), pal_row.top()),
                vec2(pal_w, 32.0),
            );
            let resp = ui.interact(swatch_rect, Id::new(("mini-pal", i)), Sense::click());
            let hover = hover_of(ui, &resp);
            let p_col = palette.color();
            ui.painter().rect_filled(swatch_rect, 8.0, veil(0.06 + 0.05 * hover));
            if active {
                ui.painter().rect_stroke(swatch_rect, 8.0, Stroke::new(1.5_f32, p_col), StrokeKind::Inside);
            }
            ui.painter().circle_filled(pos2(swatch_rect.left() + 12.0, swatch_rect.center().y), 5.0, p_col);
            let short_name = match palette {
                MiniPalette::CyberViolet => "Violet",
                MiniPalette::NeonEmerald => "Emerald",
                MiniPalette::ElectricCyan => "Cyan",
                MiniPalette::SunsetCrimson => "Crimson",
                MiniPalette::AmberGold => "Amber",
                MiniPalette::CobaltBlue => "Cobalt",
                MiniPalette::SakuraPink => "Sakura",
                MiniPalette::Monochrome => "Mono",
            };
            ui.painter().text(pos2(swatch_rect.left() + 22.0, swatch_rect.center().y), Align2::LEFT_CENTER, short_name, medium(10.5), if active { TEXT } else { MUTED });
            if resp.clicked() {
                out.push(Action::SetMiniPalette(palette));
            }
        }
        ui.add_space(8.0);

        // Mini Mode Background Tint Swatches
        eyebrow(ui, "Mini Background Canvas Tint", 0.0);
        let (bg_row, _) = ui.allocate_exact_size(vec2(size.x, 34.0), Sense::hover());
        let bg_w = (size.x - 25.0) / 6.0;
        for (i, &bg) in MiniBackground::ALL.iter().enumerate() {
            let active = app.saved.mini_bg == bg;
            let swatch_rect = Rect::from_min_size(
                pos2(bg_row.left() + i as f32 * (bg_w + 5.0), bg_row.top()),
                vec2(bg_w, 32.0),
            );
            let resp = ui.interact(swatch_rect, Id::new(("mini-bg", i)), Sense::click());
            let hover = hover_of(ui, &resp);
            let col = bg.color(pal_color);
            ui.painter().rect_filled(swatch_rect, 8.0, col);
            let stroke_col = if active { pal_color } else { veil(0.14 + 0.08 * hover) };
            ui.painter().rect_stroke(swatch_rect, 8.0, Stroke::new(if active { 1.5_f32 } else { 1.0 }, stroke_col), StrokeKind::Inside);
            ui.painter().text(swatch_rect.center(), Align2::CENTER_CENTER, bg.name(), medium(11.0), if active { TEXT } else { MUTED });
            if resp.clicked() {
                out.push(Action::SetMiniBackground(bg));
            }
        }
        ui.add_space(8.0);

        // Glass Opacity Slider
            if let Some(op) = slider_row(
                ui,
                "mini-opacity",
                icon::EYEDROPPER,
                "Glass card opacity",
                "",
                app.saved.mini_opacity,
                0.55..=1.0,
                |v| format!("{:.0}%", v * 100.0),
            ) {
                out.push(Action::SetMiniOpacity(op));
            }
            if toggle_row(
                ui,
                "mini-grain",
                icon::SPARKLE,
                "Frosted acrylic grain effect",
                "Adds a subtle procedural noise texture to the glass card.",
                app.saved.mini_grain,
            ) {
                out.push(Action::SetMiniGrain(!app.saved.mini_grain));
            }
            if app.saved.mini_grain {
                if let Some(strength) = slider_row(
                    ui,
                    "mini-grain-strength",
                    icon::WAVEFORM,
                    "Grain intensity",
                    "",
                    app.saved.mini_grain_strength,
                    0.05..=0.35,
                    |v| format!("{:.0}%", v * 100.0),
                ) {
                    out.push(Action::SetMiniGrainStrength(strength));
                }
            }

            // Feature toggles
            if toggle_row(ui, "mini-shuffle-repeat", icon::SHUFFLE, "Show shuffle & repeat controls", "", app.saved.mini_show_shuffle_repeat) {
                out.push(Action::SetMiniShowShuffleRepeat(!app.saved.mini_show_shuffle_repeat));
            }
            if toggle_row(ui, "mini-queue", icon::LIST, "Show upcoming queue drawer button", "", app.saved.mini_show_queue) {
                out.push(Action::SetMiniShowQueue(!app.saved.mini_show_queue));
            }
            if toggle_row(ui, "mini-volume", icon::SPEAKER_HIGH, "Show mini volume slider", "", app.saved.mini_show_volume) {
                out.push(Action::SetMiniShowVolume(!app.saved.mini_show_volume));
            }
            if toggle_row(ui, "mini-clock", icon::CLOCK, "Show track clock & elapsed time", "", app.saved.mini_show_clock) {
                out.push(Action::SetMiniShowClock(!app.saved.mini_show_clock));
            }
            if toggle_row(ui, "mini-always-top", icon::PUSH_PIN, "Always on top window overlay", "", app.saved.mini_always_on_top) {
                out.push(Action::SetMiniAlwaysOnTop(!app.saved.mini_always_on_top));
            }
            if toggle_row(
                ui,
                "mini-locked",
                icon::LOCK,
                "Lock mini player position",
                "Disables dragging the floating HUD.",
                app.saved.mini_locked,
            ) {
                out.push(Action::ToggleMiniLock);
            }
            if app.saved.mini_variant == MiniVariant::CapsulePill {
                if toggle_row(
                    ui,
                    "mini-orb",
                    icon::ARROWS_IN_SIMPLE,
                    "Retractable orb sub-mode",
                    "Rests as a compact spinning vinyl circle; expands on hover and auto-retracts 5s after the mouse leaves.",
                    app.saved.mini_capsule_retractable,
                ) {
                    out.push(Action::ToggleMiniCapsuleRetractable);
                }
            }
            ui.add_space(4.0);

            if button_row(
                ui,
                "mini-launch",
                icon::PICTURE_IN_PICTURE,
                "Switch to the floating glass mini player",
                "Mini Mode floats over games and apps with zero window borders.",
                "Open mini",
                false,
            ) {
                out.push(Action::ToggleMiniMode);
            }
        },
    );
}

fn render_appearance_preview(ui: &mut Ui, app: &App, out: &mut Vec<Action>, w: f32) {
    let pal_color = app.saved.theme_palette.color();
    ui.vertical(|ui| {
        ui.set_width(w);

        ui.label(RichText::new("LIVE PREVIEW").font(bold(11.5)).color(MUTED));
        ui.add_space(4.0);

        let frame = Frame::new()
            .fill(veil(0.05))
            .stroke(Stroke::new(1.0_f32, veil(0.08)))
            .corner_radius(CARD_RADIUS as u8)
            .inner_margin(Margin::same(12));

        frame.show(ui, |ui| {
            ui.horizontal(|ui| {
                let (badge_rect, _) = ui.allocate_exact_size(vec2(90.0, 18.0), Sense::hover());
                ui.painter().rect_filled(badge_rect, 9.0, pal_color.gamma_multiply(0.20));
                ui.painter().text(badge_rect.center(), Align2::CENTER_CENTER, app.saved.theme_preset.name(), bold(10.0), pal_color);
            });
            ui.add_space(6.0);

            // Mockup Container
            let card_w = w - 24.0;
            let (mockup_rect, _) = ui.allocate_exact_size(vec2(card_w, 230.0), Sense::hover());
            ui.painter().rect_filled(mockup_rect, 10.0, Color32::from_rgb(18, 19, 24));
            ui.painter().rect_stroke(mockup_rect, 10.0, Stroke::new(1.0_f32, Color32::from_rgb(38, 40, 48)), StrokeKind::Inside);

            // Header in preview: Accent Dot + "Good afternoon" + "Play all" button
            let p_header_y = mockup_rect.top() + 18.0;
            ui.painter().circle_filled(pos2(mockup_rect.left() + 16.0, p_header_y), 5.0, pal_color);
            label(ui, pos2(mockup_rect.left() + 26.0, p_header_y), Align2::LEFT_CENTER, "Good afternoon", bold(12.5), TEXT, 120.0);

            let play_all_r = Rect::from_min_size(pos2(mockup_rect.right() - 80.0, p_header_y - 11.0), vec2(68.0, 22.0));
            ui.painter().rect_filled(play_all_r, 11.0, pal_color);
            ui.painter().text(play_all_r.center(), Align2::CENTER_CENTER, "Play all", bold(10.0), contrast_text_for(pal_color));

            // 3 Card Skeletons representing playlists
            let cards_y = mockup_rect.top() + 42.0;
            let c_w = (card_w - 36.0) / 3.0;
            for c_i in 0..3 {
                let c_r = Rect::from_min_size(pos2(mockup_rect.left() + 12.0 + c_i as f32 * (c_w + 6.0), cards_y), vec2(c_w, 88.0));
                ui.painter().rect_filled(c_r, 8.0, veil(0.06));
                ui.painter().rect_stroke(c_r, 8.0, Stroke::new(1.0_f32, veil(0.08)), StrokeKind::Inside);

                ui.painter().rect_filled(Rect::from_min_size(pos2(c_r.left() + 6.0, c_r.bottom() - 18.0), vec2(c_w - 12.0, 5.0)), 2.5, veil(0.12));
                ui.painter().rect_filled(Rect::from_min_size(pos2(c_r.left() + 6.0, c_r.bottom() - 10.0), vec2(c_w - 22.0, 4.0)), 2.0, veil(0.08));
            }

            // Mini Player Bar at bottom of mockup
            let bar_r = Rect::from_min_size(pos2(mockup_rect.left() + 8.0, mockup_rect.bottom() - 56.0), vec2(card_w - 16.0, 48.0));
            ui.painter().rect_filled(bar_r, 8.0, Color32::from_rgb(26, 28, 35));
            ui.painter().rect_stroke(bar_r, 8.0, Stroke::new(1.0_f32, veil(0.12)), StrokeKind::Inside);

            let current_song = app.saved.current.and_then(|c| app.saved.queue.get(c));
            let live_title = current_song.map_or("Mangal Rang (From \"Ramayana\")", |s| s.title.as_str());
            let live_artist = current_song.map_or("A.R. Rahman, Arijit Singh...", |s| s.subtitle.as_str());

            let m_thumb = Rect::from_min_size(pos2(bar_r.left() + 6.0, bar_r.top() + 6.0), Vec2::splat(36.0));
            let mut drew = false;
            if let Some(cover_str) = current_song.map(|s| app.saved.covers.of(s)) {
                if let Some(pic) = app.art.get(ui.ctx(), cover_str, 1.0) {
                    egui::Image::from_texture((pic.id, m_thumb.size())).corner_radius(4.0).paint_at(ui, m_thumb);
                    drew = true;
                }
            }
            if !drew {
                ui.painter().rect_filled(m_thumb, 4.0, Color32::from_rgb(38, 40, 50));
                ui.painter().text(m_thumb.center(), Align2::CENTER_CENTER, icon::MUSIC_NOTE, glyph(14.0), MUTED);
            }

            label(ui, pos2(m_thumb.right() + 8.0, bar_r.top() + 10.0), Align2::LEFT_CENTER, live_title, bold(10.5), TEXT, bar_r.width() - 75.0);
            label(ui, pos2(m_thumb.right() + 8.0, bar_r.top() + 23.0), Align2::LEFT_CENTER, live_artist, sans(9.0), MUTED, bar_r.width() - 75.0);

            // Scrubber line
            let pb_x1 = m_thumb.right() + 8.0;
            let pb_x2 = bar_r.right() - 26.0;
            let pb_fill = pb_x1 + (pb_x2 - pb_x1) * 0.45;
            ui.painter().hline(pb_x1..=pb_x2, bar_r.bottom() - 9.0, Stroke::new(2.5_f32, veil(0.15)));
            ui.painter().hline(pb_x1..=pb_fill, bar_r.bottom() - 9.0, Stroke::new(2.5_f32, pal_color));
            ui.painter().circle_filled(pos2(pb_fill, bar_r.bottom() - 9.0), 3.0, pal_color);

            ui.painter().circle_filled(pos2(bar_r.right() - 13.0, bar_r.center().y), 8.5, pal_color);
            ui.painter().text(pos2(bar_r.right() - 13.0, bar_r.center().y), Align2::CENTER_CENTER, icon::PLAY, glyph(8.5), contrast_text_for(pal_color));

            ui.add_space(10.0);
            ui.label(RichText::new("Sliders and accent swatches update the preview live; changes apply to AURI immediately.").font(sans(10.5)).color(MUTED));
            ui.add_space(8.0);

            // Reset button
            let (reset_rect, reset_resp) = ui.allocate_exact_size(vec2(card_w, 28.0), Sense::click());
            let r_hov = hover_of(ui, &reset_resp);
            ui.painter().rect_filled(reset_rect, 6.0, veil(0.06 * r_hov));
            ui.painter().text(reset_rect.center(), Align2::CENTER_CENTER, "↺ Reset to defaults", medium(11.5), if r_hov > 0.1 { pal_color } else { MUTED });
            if reset_resp.clicked() {
                out.push(Action::ResetThemeDefaults);
            }
        });
    });
}

fn render_appearance_controls(ui: &mut Ui, app: &App, out: &mut Vec<Action>, w: f32) {
    let pal_color = app.saved.theme_palette.color();
    ui.vertical(|ui| {
        ui.set_width(w);

        // Header Preview Toggle Pill
        let (preview_pill, _) = ui.allocate_exact_size(vec2(w, 28.0), Sense::hover());
        let btn_w = 140.0;
        let btn_rect = Rect::from_min_size(pos2(preview_pill.right() - btn_w, preview_pill.center().y - 13.0), vec2(btn_w, 26.0));
        let btn_resp = ui.interact(btn_rect, Id::new("settings-appearance-toggle-preview-btn"), Sense::click());
        let hov = hover_of(ui, &btn_resp);
        let preview_active = app.settings_preview_open;
        ui.painter().rect_filled(btn_rect, 13.0, if preview_active { pal_color.gamma_multiply(0.20) } else { veil(0.06 + 0.04 * hov) });
        ui.painter().rect_stroke(btn_rect, 13.0, Stroke::new(1.0_f32, if preview_active { pal_color } else { veil(0.12) }), StrokeKind::Inside);
        let text = if preview_active { "✕ Close Preview" } else { "👁 Live Preview ➔" };
        ui.painter().text(btn_rect.center(), Align2::CENTER_CENTER, text, bold(11.0), if preview_active { pal_color } else { if hov > 0.1 { TEXT } else { MUTED } });
        if btn_resp.clicked() {
            out.push(Action::ToggleSettingsPreview);
        }
        ui.add_space(6.0);

        // Card 1: THEME PRESETS & ACCENT
        settings_card_panel(ui, "app-card-presets", "Theme presets & accent", "Base aesthetic palettes and the primary highlight accent color.", |ui| {
            let presets: [ThemePreset; 7] = [
                ThemePreset::Default,
                ThemePreset::Catppuccin,
                ThemePreset::TokyoNight,
                ThemePreset::Caffeine,
                ThemePreset::Neon,
                ThemePreset::Breeze,
                ThemePreset::Amoled,
            ];

            let pill_h = 30.0;
            let pill_spacing = 6.0;

            let row1 = &presets[0..3];
            let row2 = &presets[3..7];

            let (p_row1, _) = ui.allocate_exact_size(vec2(ui.available_width(), pill_h), Sense::hover());
            let w1 = (ui.available_width() - 2.0 * pill_spacing) / 3.0;
            for (idx, &preset) in row1.iter().enumerate() {
                let p_rect = Rect::from_min_size(pos2(p_row1.left() + idx as f32 * (w1 + pill_spacing), p_row1.top()), vec2(w1, pill_h));
                let resp = ui.interact(p_rect, Id::new(("theme-preset-pill", idx)), Sense::click());
                let hov = hover_of(ui, &resp);
                let is_cur = app.saved.theme_preset == preset;
                ui.painter().rect_filled(p_rect, 15.0, if is_cur { veil(0.12) } else { veil(0.04 + 0.04 * hov) });
                if is_cur {
                    ui.painter().rect_stroke(p_rect, 15.0, Stroke::new(1.5_f32, pal_color), StrokeKind::Inside);
                }
                let dot_col = preset.default_accent().color();
                let dot_center = pos2(p_rect.left() + 14.0, p_rect.center().y);
                ui.painter().circle_filled(dot_center, 5.5, dot_col);
                ui.painter().text(pos2(p_rect.left() + 26.0, p_rect.center().y), Align2::LEFT_CENTER, preset.name(), medium(11.5), if is_cur { TEXT } else { MUTED });
                if resp.clicked() {
                    out.push(Action::SetThemePreset(preset));
                }
            }
            ui.add_space(pill_spacing);

            let (p_row2, _) = ui.allocate_exact_size(vec2(ui.available_width(), pill_h), Sense::hover());
            let w2 = (ui.available_width() - 3.0 * pill_spacing) / 4.0;
            for (idx, &preset) in row2.iter().enumerate() {
                let p_rect = Rect::from_min_size(pos2(p_row2.left() + idx as f32 * (w2 + pill_spacing), p_row2.top()), vec2(w2, pill_h));
                let resp = ui.interact(p_rect, Id::new(("theme-preset-pill-2", idx)), Sense::click());
                let hov = hover_of(ui, &resp);
                let is_cur = app.saved.theme_preset == preset;
                ui.painter().rect_filled(p_rect, 15.0, if is_cur { veil(0.12) } else { veil(0.04 + 0.04 * hov) });
                if is_cur {
                    ui.painter().rect_stroke(p_rect, 15.0, Stroke::new(1.5_f32, pal_color), StrokeKind::Inside);
                }
                let dot_col = preset.default_accent().color();
                let dot_center = pos2(p_rect.left() + 12.0, p_rect.center().y);
                ui.painter().circle_filled(dot_center, 5.5, dot_col);
                ui.painter().text(pos2(p_rect.left() + 22.0, p_rect.center().y), Align2::LEFT_CENTER, preset.name(), medium(11.0), if is_cur { TEXT } else { MUTED });
                if resp.clicked() {
                    out.push(Action::SetThemePreset(preset));
                }
            }
            ui.add_space(10.0);

            // Light or Dark Segmented Control
            ui.horizontal(|ui| {
                ui.label(RichText::new("Light or dark").font(medium(12.5)).color(TEXT));
                ui.with_layout(egui::Layout::right_to_left(Align::Center), |ui| {
                    let (mode_rect, _) = ui.allocate_exact_size(vec2(210.0, 28.0), Sense::hover());
                    ui.painter().rect_filled(mode_rect, 14.0, veil(0.06));
                    ui.painter().rect_stroke(mode_rect, 14.0, Stroke::new(1.0_f32, veil(0.10)), StrokeKind::Inside);

                    let modes = [
                        (ThemeMode::Light, "☼ Light"),
                        (ThemeMode::Dark, "☾ Dark"),
                        (ThemeMode::System, "🖥 System"),
                    ];
                    let seg_w = mode_rect.width() / 3.0;
                    for (idx, (m, label_str)) in modes.iter().enumerate() {
                        let seg_r = Rect::from_min_size(pos2(mode_rect.left() + idx as f32 * seg_w, mode_rect.top()), vec2(seg_w, 28.0));
                        let resp = ui.interact(seg_r, Id::new(("theme-mode-seg", idx)), Sense::click());
                        let is_sel = app.saved.theme_mode == *m;
                        if is_sel {
                            ui.painter().rect_filled(seg_r, 12.0, veil(0.16));
                            ui.painter().rect_stroke(seg_r, 12.0, Stroke::new(1.0_f32, pal_color), StrokeKind::Inside);
                        }
                        ui.painter().text(seg_r.center(), Align2::CENTER_CENTER, label_str, bold(11.0), if is_sel { TEXT } else { MUTED });
                        if resp.clicked() {
                            out.push(Action::SetThemeMode(*m));
                        }
                    }
                });
            });
            ui.add_space(10.0);

            // Accent color swatches
            ui.label(RichText::new("Primary Accent").font(medium(12.5)).color(TEXT));
            ui.add_space(4.0);
            let palettes = [
                MiniPalette::SunsetCrimson,
                MiniPalette::AmberGold,
                MiniPalette::NeonEmerald,
                MiniPalette::ElectricCyan,
                MiniPalette::CobaltBlue,
                MiniPalette::CyberViolet,
                MiniPalette::SakuraPink,
                MiniPalette::Monochrome,
            ];

            let (swatch_row, _) = ui.allocate_exact_size(vec2(ui.available_width(), 34.0), Sense::hover());
            let dot_radius = 12.0;
            let spacing = (ui.available_width() - (palettes.len() as f32 + 1.0) * (dot_radius * 2.0)) / (palettes.len() as f32);

            for (idx, &pal) in palettes.iter().enumerate() {
                let cx = swatch_row.left() + dot_radius + idx as f32 * (dot_radius * 2.0 + spacing);
                let cy = swatch_row.center().y;
                let c_center = pos2(cx, cy);
                let hit_rect = Rect::from_center_size(c_center, Vec2::splat(dot_radius * 2.2));
                let resp = ui.interact(hit_rect, Id::new(("accent-dot", idx)), Sense::click());
                let hov = hover_of(ui, &resp);
                let is_sel = app.saved.theme_palette == pal;
                let col = pal.color();

                ui.painter().circle_filled(c_center, dot_radius + 1.0 * hov, col);
                if is_sel {
                    ui.painter().circle_stroke(c_center, dot_radius + 2.5, Stroke::new(2.0_f32, Color32::WHITE));
                    ui.painter().text(c_center, Align2::CENTER_CENTER, "✓", bold(11.0), contrast_text_for(col));
                }
                if resp.clicked() {
                    out.push(Action::SetThemePalette(pal));
                }
            }
            ui.add_space(8.0);

            // Background tint slider
            if let Some(tint) = slider_row(
                ui,
                "background-tint",
                icon::EYEDROPPER,
                "Background tint",
                "Shades the greys across background panels.",
                app.saved.background_tint_shade,
                0.0..=1.0,
                |v| format!("{:.0}%", v * 100.0),
            ) {
                out.push(Action::SetBackgroundTintShade(tint));
            }
        });

        // Card 2: EFFECTS & AMBIENT
        settings_card_panel(ui, "app-card-effects", "Effects & ambient", "Glows, adaptive artwork tinting and element roundness.", |ui| {
            if toggle_row(
                ui,
                "app-adapt-artwork",
                icon::IMAGE,
                "Adapt colors to artwork",
                "Uses the current album cover to tint the app's background canvas.",
                app.saved.ambient_artwork_blur,
            ) {
                out.push(Action::SetAmbientArtworkBlur(!app.saved.ambient_artwork_blur));
            }

            if app.saved.ambient_artwork_blur {
                if let Some(variant) = segmented_row(
                    ui,
                    "artwork-bg-variant",
                    icon::IMAGE,
                    "Artwork backdrop style",
                    "",
                    app.saved.artwork_bg_variant,
                    &[
                        (crate::app::ArtworkBgVariant::CanvasTint, "Canvas Tint"),
                        (crate::app::ArtworkBgVariant::BlurredBackdrop, "Frosted Blur"),
                        (crate::app::ArtworkBgVariant::FrostedDark, "Frosted Dark"),
                        (crate::app::ArtworkBgVariant::FrostedBright, "Frosted Bright"),
                        (crate::app::ArtworkBgVariant::AmbientRadialGlow, "Radial Glow"),
                        (crate::app::ArtworkBgVariant::MinimalEdgeGlow, "Edge Glow"),
                    ],
                ) {
                    out.push(Action::SetArtworkBgVariant(variant));
                }

                // Backdrop Opacity slider
                if let Some(op) = slider_row(
                    ui,
                    "artwork-bg-opacity",
                    icon::EYEDROPPER,
                    "Backdrop opacity",
                    "",
                    app.saved.artwork_bg_opacity,
                    0.05..=0.60,
                    |v| format!("{:.0}%", v * 100.0),
                ) {
                    out.push(Action::SetArtworkBgOpacity(op));
                }

                // Backdrop Blur Radius slider
                if let Some(blur) = slider_row(
                    ui,
                    "artwork-bg-blur",
                    icon::DROP,
                    "Backdrop blur radius",
                    "",
                    app.saved.artwork_bg_blur,
                    0.1..=1.0,
                    |v| format!("{:.0}%", v * 100.0),
                ) {
                    out.push(Action::SetArtworkBgBlur(blur));
                }
            }

            if toggle_row(
                ui,
                "app-ambient-glow",
                icon::SPARKLE,
                "Dynamic ambient cover glow",
                "Projects subtle, diffused ambient backlights matching the active song artwork.",
                app.saved.ambient_glow,
            ) {
                out.push(Action::SetAmbientGlow(!app.saved.ambient_glow));
            }

            if toggle_row(
                ui,
                "app-selection-glow",
                icon::CURSOR,
                "Selection outline & glow",
                "Adds a luminous accent border around active navigation tabs and selections.",
                app.saved.selection_glow,
            ) {
                out.push(Action::SetSelectionGlow(!app.saved.selection_glow));
            }

            if let Some(cr) = slider_row(
                ui,
                "corner-roundness",
                icon::SQUARES_FOUR,
                "Corner radius",
                "Controls roundness of cards, buttons, and capsules throughout AURI.",
                app.saved.corner_roundness,
                0.0..=24.0,
                |v| format!("{:.0} px", v),
            ) {
                out.push(Action::SetCornerRoundness(cr));
            }
        });

        // Card 2b: TITLE BAR BRANDING
        settings_card_panel(ui, "app-card-titlebar-brand", "Window title bar branding", "Choose the vector logotype and brand mark rendered in the top title bar.", |ui| {
            if let Some(style) = segmented_row(
                ui,
                "titlebar-brand-seg",
                icon::TEXT_T,
                "Title bar brand mark",
                "Capsule Pill features dynamic equalizer waves and status dot; Brand Lockup uses the signature metallic AURI logotype; Monogram is minimalist; Simple is classic.",
                app.saved.titlebar_brand,
                &[
                    (TitleBarBrandStyle::CapsulePill, "Capsule Pill"),
                    (TitleBarBrandStyle::BrandLockup, "Brand Lockup"),
                    (TitleBarBrandStyle::TrackedMonogram, "Monogram"),
                    (TitleBarBrandStyle::SimpleText, "Simple"),
                ],
            ) {
                out.push(Action::SetTitleBarBrand(style));
            }
        });

        // Card 2c: SIDEBAR HEADER BRANDING
        settings_card_panel(ui, "app-card-sidebar-brand", "Sidebar header branding", "Choose the vector logotype style rendered at the top of the sidebar navigation.", |ui| {
            if let Some(style) = segmented_row(
                ui,
                "sidebar-brand-seg",
                icon::LAYOUT,
                "Sidebar brand style",
                "Visualizer features a live dynamic equalizer spectrum; Marquee is the signature metallic studio logo; Crest is a squircle badge; Neon is futuristic; Simple is classic.",
                app.saved.sidebar_brand,
                &[
                    (SidebarBrandStyle::SpectrumVisualizer, "Visualizer"),
                    (SidebarBrandStyle::GrandMarquee, "Marquee"),
                    (SidebarBrandStyle::SoundwaveCrest, "Crest"),
                    (SidebarBrandStyle::NeonGlassShield, "Neon"),
                    (SidebarBrandStyle::ClassicText, "Simple"),
                ],
            ) {
                out.push(Action::SetSidebarBrand(style));
            }
        });

        // Card 2b: PANEL BACKGROUNDS
        settings_card_panel(ui, "app-card-panel-bg", "Panel backgrounds", "Backdrop style of the bottom player deck and the queue panel.", |ui| {
            if let Some(backdrop) = segmented_row(
                ui,
                "bar-backdrop-seg",
                icon::DROP,
                "Player deck background",
                "Glass is frosted, Translucent is sheer see-through glass, Solid is opaque, Artwork tints the deck, Unified melts it into the page canvas.",
                app.saved.bar_backdrop,
                &[
                    (crate::app::PanelBackdrop::Glass, "Glass"),
                    (crate::app::PanelBackdrop::Translucent, "Translucent"),
                    (crate::app::PanelBackdrop::Solid, "Solid"),
                    (crate::app::PanelBackdrop::Artwork, "Artwork"),
                    (crate::app::PanelBackdrop::Unified, "Unified"),
                ],
            ) {
                out.push(Action::SetBarBackdrop(backdrop));
            }
            if let Some(backdrop) = segmented_row(
                ui,
                "queue-backdrop-seg",
                icon::QUEUE,
                "Queue panel background",
                "Glass keeps the ambient cover glow, Translucent is sheer see-through glass, Solid is flat, Artwork washes the panel, Unified shares the page background.",
                app.saved.queue_backdrop,
                &[
                    (crate::app::PanelBackdrop::Glass, "Glass"),
                    (crate::app::PanelBackdrop::Translucent, "Translucent"),
                    (crate::app::PanelBackdrop::Solid, "Solid"),
                    (crate::app::PanelBackdrop::Artwork, "Artwork"),
                    (crate::app::PanelBackdrop::Unified, "Unified"),
                ],
            ) {
                out.push(Action::SetQueueBackdrop(backdrop));
            }
        });

        // Card 3: PLAYER VIEW & NAVIGATION
        settings_card_panel(ui, "app-card-layout", "Player view & navigation", "Layout of the player deck and side navigation panels.", |ui| {
            if toggle_row(
                ui,
                "app-sidebar",
                icon::LIST,
                "Navigation sidebar",
                "Shows the left navigation panel with your playlists, home, and library.",
                app.saved.sidebar_open,
            ) {
                out.push(Action::ToggleSidebar);
            }

            if toggle_row(
                ui,
                "app-queue",
                icon::QUEUE,
                "Song queue sidebar",
                "Shows the right side panel with upcoming tracks and current track artwork.",
                app.saved.queue_open,
            ) {
                out.push(Action::ToggleQueue);
            }
        });
    });
}

fn appearance_section(ui: &mut Ui, app: &App, out: &mut Vec<Action>) {
    // The live preview renders in the right rail (the queue dock slot), so the
    // controls always keep the full 740px settings column.
    render_appearance_controls(ui, app, out, ui.available_width().min(740.0));
}

fn player_bar_section(ui: &mut Ui, app: &App, out: &mut Vec<Action>) {
    let is_perf = app.saved.performance_mode;

    settings_card_panel(ui, "playback-quality", "Audio quality & streaming", "Bitrate used when streaming from YouTube Music.", |ui| {
        if let Some(quality) = segmented_row(
            ui,
            "stream-quality-seg",
            icon::SPEAKER_HIGH,
            "Stream quality",
            "High quality streams 160 kbps Opus; Data saver drops to 70 kbps.",
            app.saved.stream_quality,
            &[
                (StreamQuality::High, "High Quality (160 kbps Opus)"),
                (StreamQuality::Low, "Data Saver (70 kbps Opus)"),
            ],
        ) {
            out.push(Action::SetStreamQuality(quality));
        }
    });

    settings_card_panel(ui, "playback-transitions", "Track transitions", "How AURI moves from one track to the next.", |ui| {
        let xfade_desc = if is_perf {
            "Bypassed while Performance Mode is active to save CPU cycles."
        } else {
            "Blend the end of each track smoothly into the next."
        };
        if toggle_row(
            ui,
            "crossfade-toggle",
            icon::WAVEFORM,
            "Seamless track crossfade",
            xfade_desc,
            app.saved.crossfade_enabled,
        ) {
            out.push(Action::SetCrossfadeEnabled(!app.saved.crossfade_enabled));
        }
        if app.saved.crossfade_enabled {
            if let Some(secs) = slider_row(
                ui,
                "crossfade-duration",
                icon::TIMER,
                "Crossfade duration",
                "",
                app.saved.crossfade_secs as f32,
                1.0..=10.0,
                |v| format!("{} s", v.round() as u8),
            ) {
                if !is_perf {
                    out.push(Action::SetCrossfadeSecs(secs.round() as u8));
                }
            }
        }
    });

    settings_card_panel(ui, "playback-deck", "Deck appearance", "Layout and glassmorphism of the bottom player deck.", |ui| {
        if let Some(layout) = segmented_row(
            ui,
            "bar-layout-seg",
            icon::SLIDERS,
            "Deck layout",
            "Docked spans the window; capsules float above page content.",
            app.saved.bar_layout,
            &[
                (BarLayout::Docked, "Docked"),
                (BarLayout::FloatingPill, "Floating Island"),
                (BarLayout::MiniCapsule, "Mini Capsule"),
            ],
        ) {
            out.push(Action::SetBarLayout(layout));
        }
        if app.saved.bar_backdrop != crate::app::PanelBackdrop::Solid {
            if let Some(op) = slider_row(
                ui,
                "bar-opacity",
                icon::EYEDROPPER,
                "Deck opacity",
                "",
                app.saved.bar_opacity,
                0.20..=1.0,
                |v| format!("{:.0}%", v * 100.0),
            ) {
                out.push(Action::SetBarOpacity(op));
            }
        }
        if toggle_row(
            ui,
            "bar-grain",
            icon::SPARKLE,
            "Frosted acrylic grain filter",
            "Adds a subtle procedural noise texture to the deck.",
            app.saved.bar_grain,
        ) {
            out.push(Action::SetBarGrain(!app.saved.bar_grain));
        }
        if app.saved.bar_grain {
            if let Some(strength) = slider_row(
                ui,
                "bar-grain-strength",
                icon::WAVEFORM,
                "Grain intensity",
                "",
                app.saved.bar_grain_strength,
                0.05..=0.35,
                |v| format!("{:.0}%", v * 100.0),
            ) {
                out.push(Action::SetBarGrainStrength(strength));
            }
        }
    });
}

fn host_room_code(app: &App) -> String {
    let custom = app.saved.custom_room_code.trim().to_uppercase();
    if !custom.is_empty() && crate::sync::is_valid_room_code(&custom) {
        custom
    } else {
        crate::sync::new_room_code()
    }
}

fn sync_together_section(ui: &mut Ui, app: &App, out: &mut Vec<Action>) {
    let accent = ui.ctx().data(|d| d.get_temp(Id::new("app-theme-accent"))).unwrap_or(ACCENT);
    settings_card_panel(ui, "sync-card", "Listen Together (Group Sync)", "Synchronized playback with friends through instant room codes.", |ui| {
        let connected = app.sync_mode != crate::sync::SyncMode::Disconnected;
        let listeners = app.sync_listeners.values().filter(|(_, seen)| seen.elapsed() < Duration::from_secs(45)).count();
        let (status_title, status_desc, status_icon, status_color) = match app.sync_mode {
            crate::sync::SyncMode::Disconnected => (
                "Session status: Disconnected",
                "Host a room or enter a friend's room code to listen together.".to_owned(),
                icon::RADIO,
                MUTED,
            ),
            crate::sync::SyncMode::Host => (
                "Session status: Hosting live",
                format!("Broadcasting live in room {} ({} listener{} active).", app.sync_room, listeners + 1, if listeners == 0 { "" } else { "s" }),
                icon::BROADCAST,
                Color32::from_rgb(16, 185, 129),
            ),
            crate::sync::SyncMode::Guest => (
                "Session status: Syncing as guest",
                format!("Connected as guest in room {}. Following host's queue in real-time.", app.sync_room),
                icon::USERS,
                Color32::from_rgb(59, 130, 246),
            ),
        };

        // Row 1: Session Status & Host / Leave Action
        let row1 = row_base(ui, status_icon, status_title, &status_desc);
        let dot_y = if status_desc.is_empty() { row1.center().y } else { row1.center().y - 10.0 };
        ui.painter().circle_filled(pos2(row1.left() + 18.0, dot_y + 8.0), 3.0, status_color);

        if connected {
            let leave_w = 100.0;
            let leave_r = Rect::from_min_size(pos2(row1.right() - leave_w, row1.center().y - 14.0), vec2(leave_w, 28.0));
            let leave_resp = ui.interact(leave_r, Id::new("sync-leave-room-btn"), Sense::click());
            let l_hov = hover_of(ui, &leave_resp);
            let fill = Color32::from_rgb(239, 68, 68).gamma_multiply(0.18 + 0.12 * l_hov);
            let stroke = Color32::from_rgb(239, 68, 68).gamma_multiply(0.40 + 0.30 * l_hov);
            ui.painter().rect_filled(leave_r, 6.0, fill);
            ui.painter().rect_stroke(leave_r, 6.0, Stroke::new(1.0_f32, stroke), StrokeKind::Inside);
            ui.painter().text(leave_r.center(), Align2::CENTER_CENTER, "Leave Room", bold(11.5), Color32::from_rgb(248, 113, 113));
            describe(&leave_resp, "Disconnect from current Listen Together room");
            if leave_resp.clicked() {
                out.push(Action::StopSync);
            }
        } else {
            let host_w = 110.0;
            let host_r = Rect::from_min_size(pos2(row1.right() - host_w, row1.center().y - 15.0), vec2(host_w, 30.0));
            let host_resp = ui.interact(host_r, Id::new("sync-host-room-btn"), Sense::click());
            let h_hov = hover_of(ui, &host_resp);
            ui.painter().rect_filled(host_r, 6.0, accent.lerp_to_gamma(Color32::WHITE, 0.15 * h_hov));
            ui.painter().text(host_r.center(), Align2::CENTER_CENTER, "⚡ Host Room", bold(12.0), contrast_text_for(accent));
            describe(&host_resp, "Create a Listen Together room and invite friends");
            if host_resp.clicked() {
                out.push(Action::StartSyncHost(host_room_code(app)));
            }
        }

        // Row 2 (if connected): Active Room Code with Copy button
        if connected {
            let row2 = row_base(
                ui,
                icon::KEY,
                &format!("Active room: {}", app.sync_room),
                "Share this code with friends or let Discord friends join your session.",
            );
            let copy_w = 100.0;
            let copy_r = Rect::from_min_size(pos2(row2.right() - copy_w, row2.center().y - 14.0), vec2(copy_w, 28.0));
            let copy_resp = ui.interact(copy_r, Id::new("sync-copy-code-btn"), Sense::click());
            let c_hov = hover_of(ui, &copy_resp);
            ui.painter().rect_filled(copy_r, 6.0, veil(0.06 + 0.06 * c_hov));
            ui.painter().rect_stroke(copy_r, 6.0, Stroke::new(1.0_f32, veil(0.12)), StrokeKind::Inside);
            ui.painter().text(copy_r.center(), Align2::CENTER_CENTER, "📋 Copy Code", medium(11.5), TEXT);
            describe(&copy_resp, "Copy active room code to clipboard");
            if copy_resp.clicked() {
                ui.ctx().copy_text(app.sync_room.clone());
                out.push(Action::Notify("Room code copied to clipboard".to_owned()));
            }
        }

        // Row 3: Custom Host Code
        let row3 = row_base(
            ui,
            icon::PENCIL_SIMPLE,
            "Custom host code",
            "Set your own custom code (e.g. chill-room) instead of random characters.",
        );
        let input_w = 180.0;
        let input_r = Rect::from_min_size(pos2(row3.right() - input_w, row3.center().y - 14.0), vec2(input_w, 28.0));
        let mut buffer = app.saved.custom_room_code.clone();
        ui.painter().rect_filled(input_r, 6.0, veil(0.04));
        ui.painter().rect_stroke(input_r, 6.0, Stroke::new(1.0_f32, veil(0.12)), StrokeKind::Inside);
        let edit = egui::TextEdit::singleline(&mut buffer)
            .hint_text("e.g. chill-room")
            .desired_width(input_w - 16.0)
            .font(sans(12.0))
            .frame(false);
        let resp = ui.push_id("sync-custom-code-input", |ui| ui.put(input_r.shrink2(vec2(8.0, 3.0)), edit));
        if resp.inner.changed() {
            out.push(Action::SetCustomRoomCode(buffer));
        }

        // Row 4 (if disconnected): Join a Friend's Room
        if !connected {
            let row4 = row_base(
                ui,
                icon::SIGN_IN,
                "Join a room",
                "Paste a room code from a friend to sync playback instantly.",
            );
            let join_id = Id::new("sync-join-code-input");
            let mut join_code = ui.data(|d| d.get_temp::<String>(join_id)).unwrap_or_else(|| app.saved.sync_room_code.clone());

            let btn_w = 90.0;
            let join_in_w = 150.0;
            let total_w = join_in_w + 6.0 + btn_w;
            let start_x = row4.right() - total_w;

            let in_rect = Rect::from_min_size(pos2(start_x, row4.center().y - 14.0), vec2(join_in_w, 28.0));
            let btn_rect = Rect::from_min_size(pos2(start_x + join_in_w + 6.0, row4.center().y - 14.0), vec2(btn_w, 28.0));

            ui.painter().rect_filled(in_rect, 6.0, veil(0.04));
            ui.painter().rect_stroke(in_rect, 6.0, Stroke::new(1.0_f32, veil(0.12)), StrokeKind::Inside);
            let edit = egui::TextEdit::singleline(&mut join_code)
                .hint_text("Enter room code")
                .desired_width(join_in_w - 16.0)
                .font(sans(12.0))
                .frame(false);
            let in_resp = ui.push_id("sync-join-text-input", |ui| ui.put(in_rect.shrink2(vec2(8.0, 3.0)), edit));
            let enter_pressed = in_resp.inner.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));

            let btn_resp = ui.interact(btn_rect, Id::new("sync-join-room-btn"), Sense::click());
            let b_hov = hover_of(ui, &btn_resp);
            let can_join = !join_code.trim().is_empty();
            let btn_bg = if can_join {
                accent.gamma_multiply(0.20 + 0.10 * b_hov)
            } else {
                veil(0.04)
            };
            let btn_stroke = if can_join {
                accent.gamma_multiply(0.50 + 0.20 * b_hov)
            } else {
                veil(0.08)
            };
            ui.painter().rect_filled(btn_rect, 6.0, btn_bg);
            ui.painter().rect_stroke(btn_rect, 6.0, Stroke::new(1.0_f32, btn_stroke), StrokeKind::Inside);
            ui.painter().text(
                btn_rect.center(),
                Align2::CENTER_CENTER,
                "Join Room",
                bold(11.5),
                if can_join { TEXT } else { MUTED },
            );
            describe(&btn_resp, "Connect to the specified Listen Together room");

            if (btn_resp.clicked() || enter_pressed) && can_join {
                out.push(Action::StartSyncJoin(join_code.trim().to_uppercase()));
            }
            ui.data_mut(|d| d.insert_temp(join_id, join_code));
        }
    });
}

fn lyrics_settings_section(ui: &mut Ui, app: &App, out: &mut Vec<Action>) {
    settings_card_panel(ui, "lyrics-card", "Synced lyrics", "Karaoke-style timed lyrics while a song plays.", |ui| {
        if toggle_row(
            ui,
            "lyrics-synced",
            icon::MICROPHONE_STAGE,
            "Karaoke auto-sync scrolling",
            "Auto-scrolls to the active singing line.",
            app.saved.lyrics_synced_mode,
        ) {
            out.push(Action::SetLyricsSyncedMode(!app.saved.lyrics_synced_mode));
        }
        if let Some(align_center) = segmented_row(
            ui,
            "lyrics-align",
            icon::TEXT_ALIGN_CENTER,
            "Lyrics text alignment",
            "",
            app.saved.lyrics_align_center,
            &[(true, "Center"), (false, "Left")],
        ) {
            out.push(Action::SetLyricsAlignCenter(align_center));
        }
        if let Some(size) = segmented_row(
            ui,
            "lyrics-font-size",
            icon::TEXT_T,
            "Lyrics font size",
            "",
            app.saved.lyrics_font_size,
            &[(18.0, "Small 18 px"), (24.0, "Standard 24 px"), (30.0, "Large 30 px")],
        ) {
            out.push(Action::SetLyricsFontSize(size));
        }
        if let Some(dim) = slider_row(
            ui,
            "lyrics-dim-unsung",
            icon::EYE_SLASH,
            "Unsung line dimming",
            "Opacity of lines that are not being sung.",
            app.saved.lyrics_dim_unsung,
            0.10..=0.80,
            |v| format!("{:.0}%", v * 100.0),
        ) {
            out.push(Action::SetLyricsDimUnsung(dim));
        }
    });
}

fn storage_section(ui: &mut Ui, app: &App, out: &mut Vec<Action>) {
    let accent = ui.ctx().data(|d| d.get_temp(Id::new("app-theme-accent"))).unwrap_or(ACCENT);
    settings_card_panel(ui, "storage-dir", "Storage & downloads directory", "Where downloaded songs are saved on disk.", |ui| {
        let display_path = format!("{}\\downloads", app.saved.storage_dir);
        let row = row_base(ui, icon::FOLDER_SIMPLE, "Main storage directory", &display_path);
        let btn_w = 78.0;
        let buttons = [
            ("storage-browse-btn", "Browse", Action::BrowseStorageDir, 3),
            ("storage-open-btn", "Open", Action::OpenStorageDir, 2),
            ("storage-reset-btn", "Default", Action::ResetStorageDir, 1),
        ];
        for (id, label_str, action, slot) in buttons {
            let is_reset = matches!(action, Action::ResetStorageDir);
            let confirm_id = Id::new(("storage-reset-confirm", id));
            let armed = is_reset && is_confirm_armed(ui, confirm_id);
            let rect = Rect::from_min_size(
                pos2(row.right() - slot as f32 * btn_w - (slot - 1) as f32 * 6.0, row.center().y - 14.0),
                vec2(btn_w, 28.0),
            );
            let resp = ui.interact(rect, Id::new(id), Sense::click());
            let hover = hover_of(ui, &resp);
            if armed {
                let bg = Color32::from_rgb(239, 68, 68).lerp_to_gamma(Color32::from_rgb(248, 113, 113), hover);
                ui.painter().rect_filled(rect, 6.0, bg);
                ui.painter().rect_stroke(rect, 6.0, Stroke::new(1.0_f32, veil(0.20)), StrokeKind::Inside);
                ui.painter().text(rect.center(), Align2::CENTER_CENTER, "Confirm?", bold(11.5), Color32::WHITE);
                describe(&resp, "Click again to reset directory to default");
                if confirm_step_clicked(ui, confirm_id, &resp, armed) {
                    out.push(action);
                }
            } else {
                ui.painter().rect_filled(rect, 6.0, veil(0.06 + 0.05 * hover));
                ui.painter().rect_stroke(rect, 6.0, Stroke::new(1.0_f32, veil(0.12)), StrokeKind::Inside);
                ui.painter().text(
                    rect.center(),
                    Align2::CENTER_CENTER,
                    label_str,
                    medium(11.5),
                    if hover > 0.1 { TEXT } else { MUTED },
                );
                describe(&resp, label_str);
                if is_reset {
                    let _ = confirm_step_clicked(ui, confirm_id, &resp, false);
                } else if resp.clicked() {
                    out.push(action);
                }
            }
        }
    });

    settings_card_panel(
        ui,
        "storage-cache",
        "Offline audio cache & storage limits",
        "Configure cache quota, auto-download behavior, and automatic LRU eviction.",
        |ui| {
            if toggle_row(
                ui,
                "storage-auto-cache-toggle",
                icon::CLOUD_ARROW_DOWN,
                "Auto-download songs into offline cache",
                "Automatically saves played songs to cache for zero-latency replay. When disabled, streams in-memory only.",
                app.saved.auto_cache_songs,
            ) {
                out.push(Action::SetAutoCache(!app.saved.auto_cache_songs));
            }

            if let Some(limit_mb) = slider_row(
                ui,
                "storage-cache-limit-slider",
                icon::DATABASE,
                "Max cache storage quota",
                "When full, older cached songs are automatically deleted (LRU) to download new tracks.",
                app.saved.cache_limit_mb as f32,
                50.0..=2000.0,
                |v| format!("{:.0} MB", v),
            ) {
                out.push(Action::SetCacheLimitMb(limit_mb.round() as u32));
            }

            // Presets pills
            ui.horizontal(|ui| {
                ui.label(RichText::new("Quick presets:").font(sans(11.0)).color(MUTED));
                let presets = [(200, "200 MB (Default)"), (500, "500 MB"), (1000, "1 GB"), (2000, "2 GB")];
                for (mb, label) in presets {
                    let active = app.saved.cache_limit_mb == mb;
                    let (pill_r, resp) = ui.allocate_exact_size(vec2(label.len() as f32 * 6.5 + 20.0, 22.0), Sense::click());
                    let hov = hover_of(ui, &resp);
                    ui.painter().rect_filled(pill_r, 11.0, if active { accent.gamma_multiply(0.25) } else { veil(0.05 + 0.04 * hov) });
                    ui.painter().rect_stroke(pill_r, 11.0, Stroke::new(1.0_f32, if active { accent } else { veil(0.10) }), StrokeKind::Inside);
                    ui.painter().text(pill_r.center(), Align2::CENTER_CENTER, label, medium(10.5), if active { accent } else { MUTED });
                    if resp.clicked() {
                        out.push(Action::SetCacheLimitMb(mb));
                    }
                }
            });
            ui.add_space(8.0);

            // Live Cache Usage Progress Bar
            let cached_bytes = crate::cache::cache_size_bytes();
            let cached_count = crate::cache::count_cached_tracks();
            let cached_mb = cached_bytes as f64 / 1_048_576.0;
            let limit_mb = app.saved.cache_limit_mb as f64;
            let usage_ratio = (cached_mb / limit_mb).clamp(0.0, 1.0) as f32;

            ui.vertical(|ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(format!("{:.1} MB used of {:.0} MB ({:.0}%)", cached_mb, limit_mb, usage_ratio * 100.0)).font(medium(11.5)).color(TEXT));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        ui.label(RichText::new(format!("{} cached songs", cached_count)).font(sans(11.0)).color(MUTED));
                    });
                });
                ui.add_space(4.0);

                let bar_rect = Rect::from_min_size(ui.cursor().min, vec2(ui.available_width(), 8.0));
                ui.painter().rect_filled(bar_rect, 4.0, veil(0.10));
                let fill_w = bar_rect.width() * usage_ratio;
                let fill_color = if usage_ratio > 0.90 { Color32::from_rgb(239, 68, 68) } else { accent };
                ui.painter().rect_filled(Rect::from_min_size(bar_rect.min, vec2(fill_w, 8.0)), 4.0, fill_color);
                ui.allocate_exact_size(vec2(ui.available_width(), 8.0), Sense::hover());
            });
            ui.add_space(10.0);

            // Cache Action Buttons
            ui.horizontal(|ui| {
                if ui.add_sized([130.0, 28.0], egui::Button::new(RichText::new("Trim to Limit Now").font(medium(11.5)))).clicked() {
                    out.push(Action::TrimCacheNow);
                }
                let purge_id = Id::new("storage-purge-confirm");
                let purge_armed = is_confirm_armed(ui, purge_id);
                let (purge_r, purge_resp) = ui.allocate_exact_size(vec2(96.0, 28.0), Sense::click());
                let p_hov = hover_of(ui, &purge_resp);
                if purge_armed {
                    let bg = Color32::from_rgb(239, 68, 68).lerp_to_gamma(Color32::from_rgb(248, 113, 113), p_hov);
                    ui.painter().rect_filled(purge_r, 6.0, bg);
                    ui.painter().rect_stroke(purge_r, 6.0, Stroke::new(1.0_f32, veil(0.20)), StrokeKind::Inside);
                    ui.painter().text(purge_r.center(), Align2::CENTER_CENTER, "Confirm?", bold(11.5), Color32::WHITE);
                } else {
                    ui.painter().rect_filled(purge_r, 6.0, veil(0.06 + 0.05 * p_hov));
                    ui.painter().rect_stroke(purge_r, 6.0, Stroke::new(1.0_f32, veil(0.12)), StrokeKind::Inside);
                    ui.painter().text(purge_r.center(), Align2::CENTER_CENTER, "Purge All", medium(11.5), if p_hov > 0.1 { TEXT } else { MUTED });
                }
                if confirm_step_clicked(ui, purge_id, &purge_resp, purge_armed) {
                    out.push(Action::PurgeAudioCache);
                }
                if ui.add_sized([100.0, 28.0], egui::Button::new(RichText::new("Explore Folder").font(medium(11.5)))).clicked() {
                    out.push(Action::OpenCacheDir);
                }
            });
            ui.add_space(4.0);
            ui.label(
                RichText::new("Right-click any song in AURI to explicitly download it as a high-bitrate offline audio file.")
                    .font(sans(10.5))
                    .color(FAINT),
            );
        },
    );

    settings_card_panel(
        ui,
        "offline-vault-settings",
        "Offline Mode & Local Music",
        "Manage offline downloads, download quality, and local audio folders.",
        |ui| {
            let is_light = app.saved.theme_mode == ThemeMode::Light;
            let t_col = if is_light { Color32::from_rgb(24, 28, 36) } else { TEXT };
            let m_col = if is_light { Color32::from_rgb(100, 110, 125) } else { MUTED };
            let (dl_cnt, loc_cnt, pl_cnt) = crate::offline::offline_counts();
            let vault_mb = crate::offline::vault_size_bytes() as f64 / (1024.0 * 1024.0);
            ui.label(
                RichText::new(format!("{dl_cnt} downloaded · {loc_cnt} local files · {pl_cnt} offline playlists · {vault_mb:.1} MB"))
                    .font(medium(12.0))
                    .color(t_col),
            );
            ui.add_space(8.0);

            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = vec2(16.0, 6.0);
                let mut manual_off = app.saved.manual_offline_mode;
                if ui.checkbox(&mut manual_off, RichText::new("Force Offline Mode").font(medium(12.0)).color(t_col)).changed() {
                    out.push(Action::ToggleOfflineMode(manual_off));
                }
                let mut low_dl = app.saved.download_quality_low;
                if ui.checkbox(&mut low_dl, RichText::new("Data Saver Downloads (70 kbps)").font(medium(12.0)).color(t_col)).changed() {
                    out.push(Action::SetDownloadQualityLow(low_dl));
                }
            });
            ui.add_space(10.0);

            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = vec2(8.0, 8.0);
                if ui.add_sized([110.0, 28.0], egui::Button::new(RichText::new("+ Add Folder").font(medium(11.5)))).clicked() {
                    out.push(Action::ImportLocalFolder);
                }
                if ui.add_sized([100.0, 28.0], egui::Button::new(RichText::new("+ Add Files").font(medium(11.5)))).clicked() {
                    out.push(Action::ImportLocalFiles);
                }
                if ui.add_sized([76.0, 28.0], egui::Button::new(RichText::new("Rescan").font(medium(11.5)))).clicked() {
                    out.push(Action::RescanLocalLibrary);
                }
                if ui.add_sized([140.0, 28.0], egui::Button::new(RichText::new("Open Offline Library").font(medium(11.5)))).clicked() {
                    out.push(Action::Go(Route::Offline));
                }
                if dl_cnt > 0 {
                    let clr_id = Id::new("settings-offline-clear");
                    let clr_armed = is_confirm_armed(ui, clr_id);
                    let (clr_r, clr_resp) = ui.allocate_exact_size(vec2(126.0, 28.0), Sense::click());
                    let c_hov = hover_of(ui, &clr_resp);
                    if clr_armed {
                        let bg = Color32::from_rgb(239, 68, 68).lerp_to_gamma(Color32::from_rgb(248, 113, 113), c_hov);
                        ui.painter().rect_filled(clr_r, 6.0, bg);
                        ui.painter().rect_stroke(clr_r, 6.0, Stroke::new(1.0_f32, veil(0.20)), StrokeKind::Inside);
                        ui.painter().text(clr_r.center(), Align2::CENTER_CENTER, "Confirm?", bold(11.5), Color32::WHITE);
                    } else {
                        ui.painter().rect_filled(clr_r, 6.0, veil(0.06 + 0.05 * c_hov));
                        ui.painter().rect_stroke(clr_r, 6.0, Stroke::new(1.0_f32, veil(0.12)), StrokeKind::Inside);
                        ui.painter().text(clr_r.center(), Align2::CENTER_CENTER, "Clear Downloads", medium(11.5), if c_hov > 0.1 { t_col } else { m_col });
                    }
                    if confirm_step_clicked(ui, clr_id, &clr_resp, clr_armed) {
                        out.push(Action::ClearAllDownloads);
                    }
                }
            });

            let flac_cnt = crate::offline::archive_flac_count();
            let flac_mb = crate::offline::archive_flac_size_bytes() as f64 / (1024.0 * 1024.0);
            ui.add_space(10.0);
            ui.separator();
            ui.add_space(6.0);
            ui.label(
                RichText::new(format!("Archive FLAC Vault: {flac_cnt} tracks · {flac_mb:.1} MB (stored separately in offline\\flac\\)"))
                    .font(medium(11.5))
                    .color(t_col),
            );
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = vec2(8.0, 8.0);
                if ui.add_sized([96.0, 26.0], egui::Button::new(RichText::new("Open Folder").font(medium(11.5)))).clicked() {
                    out.push(Action::OpenFlacDir);
                }
                if flac_cnt > 0 {
                    let f_clr_id = Id::new("settings-flac-clear");
                    let f_clr_armed = is_confirm_armed(ui, f_clr_id);
                    let (f_clr_r, f_clr_resp) = ui.allocate_exact_size(vec2(102.0, 26.0), Sense::click());
                    let fh = hover_of(ui, &f_clr_resp);
                    if f_clr_armed {
                        let bg = Color32::from_rgb(239, 68, 68).lerp_to_gamma(Color32::from_rgb(248, 113, 113), fh);
                        ui.painter().rect_filled(f_clr_r, 6.0, bg);
                        ui.painter().rect_stroke(f_clr_r, 6.0, Stroke::new(1.0_f32, veil(0.20)), StrokeKind::Inside);
                        ui.painter().text(f_clr_r.center(), Align2::CENTER_CENTER, "Confirm?", bold(11.5), Color32::WHITE);
                    } else {
                        ui.painter().rect_filled(f_clr_r, 6.0, veil(0.06 + 0.05 * fh));
                        ui.painter().rect_stroke(f_clr_r, 6.0, Stroke::new(1.0_f32, veil(0.12)), StrokeKind::Inside);
                        ui.painter().text(f_clr_r.center(), Align2::CENTER_CENTER, "Clear FLAC", medium(11.5), if fh > 0.1 { t_col } else { m_col });
                    }
                    if confirm_step_clicked(ui, f_clr_id, &f_clr_resp, f_clr_armed) {
                        out.push(Action::ClearArchiveFlac);
                    }
                }
            });

            let folders = crate::offline::snapshot_local_folders();
            if !folders.is_empty() {
                ui.add_space(10.0);
                ui.label(RichText::new("Local Music Folders").font(medium(11.5)).color(m_col));
                ui.add_space(4.0);
                for folder in folders {
                    ui.horizontal(|ui| {
                        let max_path_w = (ui.available_width() - 80.0).max(80.0);
                        ui.add_sized(
                            [max_path_w, 20.0],
                            egui::Label::new(RichText::new(&folder).font(sans(11.5)).color(t_col)).truncate(),
                        );
                        if ui.small_button("Remove").clicked() {
                            out.push(Action::RemoveLocalFolder(folder));
                        }
                    });
                }
            }
        },
    );
}

fn about_section(ui: &mut Ui, app: &App, out: &mut Vec<Action>) {
    let accent = ui.ctx().data(|d| d.get_temp(Id::new("app-theme-accent"))).unwrap_or(ACCENT);
    let now = ui.input(|i| i.time);
    ui.ctx().request_repaint_after(Duration::from_millis(16));

    // 1. Hero Brand & Updates Card (AURI Mobile style + animated Wrap-like living backdrop)
    settings_card_panel(ui, "about-hero", "About AURI", "Minimalist, Gaming-First Desktop Music Player.", |ui| {
        let hero_w = ui.available_width();
        let (hero_r, _) = ui.allocate_exact_size(vec2(hero_w, 174.0), Sense::hover());

        // Clipped custom living animation layer behind the Hero card content
        let bg_painter = ui.painter().with_clip_rect(hero_r.expand2(vec2(8.0, 6.0)));
        let orb_l = pos2(
            hero_r.left() + hero_r.width() * 0.22 + (now * 0.45).cos() as f32 * 34.0,
            hero_r.center().y + (now * 0.35).sin() as f32 * 22.0,
        );
        let orb_r = pos2(
            hero_r.left() + hero_r.width() * 0.78 + (now * 0.38).sin() as f32 * 36.0,
            hero_r.center().y + (now * 0.31).cos() as f32 * 22.0,
        );
        for mul in [1.0_f32, 0.62, 0.35] {
            bg_painter.circle_filled(orb_l, 115.0 * mul, accent.gamma_multiply(0.055 / mul));
            bg_painter.circle_filled(orb_r, 105.0 * mul, accent.lerp_to_gamma(Color32::WHITE, 0.25).gamma_multiply(0.04 / mul));
        }
        paint_harmonic_waves(
            &bg_painter,
            hero_r.expand2(vec2(12.0, 0.0)),
            now,
            accent,
            accent.lerp_to_gamma(Color32::WHITE, 0.35),
        );
        paint_floating_music_icons(
            &bg_painter,
            hero_r.expand2(vec2(8.0, 4.0)),
            now,
            accent,
            Color32::WHITE.gamma_multiply(0.55),
            false,
        );

        // Real AURI app icon texture cached once in egui memory (no red circle underneath)
        let logo_id = Id::new("auri-about-emblem-tex");
        let logo_tex = ui.ctx().data(|d| d.get_temp::<TextureHandle>(logo_id)).unwrap_or_else(|| {
            let icon = app_icon();
            let img = ColorImage::from_rgba_unmultiplied([icon.width as usize, icon.height as usize], &icon.rgba);
            let tex = ui.ctx().load_texture("auri-about-emblem", img, TextureOptions::LINEAR);
            ui.ctx().data_mut(|d| d.insert_temp(logo_id, tex.clone()));
            tex
        });

        let float_y = (now * 1.5).sin() as f32 * 2.5;
        let emblem_c = pos2(hero_r.center().x, hero_r.top() + 36.0 + float_y);
        let emblem_rect = Rect::from_center_size(emblem_c, Vec2::splat(52.0));
        egui::Image::from_texture((logo_tex.id(), emblem_rect.size()))
            .corner_radius(12.0)
            .paint_at(ui, emblem_rect);

        ui.painter().text(pos2(hero_r.center().x, hero_r.top() + 86.0), Align2::CENTER_CENTER, "AURI", bold(22.0), TEXT);

        let ver_text = format!("v{}", crate::VERSION);
        let ver_galley = ui.painter().layout_no_wrap(ver_text.clone(), bold(11.0), accent);
        let ver_w = ver_galley.rect.width() + 18.0;
        let ver_rect = Rect::from_center_size(pos2(hero_r.center().x, hero_r.top() + 112.0), vec2(ver_w, 20.0));
        ui.painter().rect_filled(ver_rect, 10.0, accent.gamma_multiply(0.18));
        ui.painter().text(ver_rect.center(), Align2::CENTER_CENTER, &ver_text, bold(11.0), accent);

        // Action pills: Update Check + GitHub Repo
        let btn_y = hero_r.bottom() - 28.0;
        let upd_rect = Rect::from_min_size(pos2(hero_r.center().x - 134.0, btn_y), vec2(146.0, 28.0));
        if app.updating {
            let resp = ui.interact(upd_rect, Id::new("about-update-install-btn"), Sense::click());
            let hov = hover_of(ui, &resp);
            ui.painter().rect_filled(upd_rect, 14.0, accent.lerp_to_gamma(Color32::WHITE, 0.15 * hov));
            let pct = app.update_progress.as_ref().map(|p| p.percent).unwrap_or(0.01).clamp(0.0, 1.0);
            let label_txt = format!("Updating ({:.0}%)", pct * 100.0);
            ui.painter().text(upd_rect.center(), Align2::CENTER_CENTER, &label_txt, bold(11.0), contrast_text_for(accent));
            if resp.clicked() {
                out.push(Action::OpenUpdateDialog);
            }
        } else if app.update.is_some() {
            let resp = ui.interact(upd_rect, Id::new("about-update-install-btn"), Sense::click());
            let hov = hover_of(ui, &resp);
            ui.painter().rect_filled(upd_rect, 14.0, accent.lerp_to_gamma(Color32::WHITE, 0.15 * hov));
            ui.painter().text(upd_rect.center(), Align2::CENTER_CENTER, "Update Available", bold(11.0), contrast_text_for(accent));
            if resp.clicked() {
                out.push(Action::OpenUpdateDialog);
            }
        } else {
            let resp = ui.interact(upd_rect, Id::new("about-check-update-btn"), Sense::click());
            let hov = hover_of(ui, &resp);
            ui.painter().rect_filled(upd_rect, 14.0, veil(0.06 + 0.05 * hov));
            ui.painter().rect_stroke(upd_rect, 14.0, Stroke::new(1.0_f32, veil(0.12)), StrokeKind::Inside);
            ui.painter().text(upd_rect.center(), Align2::CENTER_CENTER, "Check for Updates", medium(11.0), if hov > 0.1 { TEXT } else { MUTED });
            if resp.clicked() {
                out.push(Action::CheckUpdate);
            }
        }

        let gh_rect = Rect::from_min_size(pos2(upd_rect.right() + 10.0, btn_y), vec2(112.0, 28.0));
        if history_action_pill(
            ui,
            gh_rect,
            Id::new("about-repo-btn"),
            icon::GLOBE,
            "GitHub",
            accent,
            TEXT,
            veil(0.05),
            veil(0.12),
        )
        .clicked()
        {
            ui.ctx().open_url(egui::OpenUrl::new_tab("https://github.com/SuryakiranMK/AURI"));
        }
    });

    // 2. Creator & Contributor Card (AURI Mobile CollaboratorsList style)
    settings_card_panel(ui, "about-creator", "Creator & contributor", "Built and maintained with care.", |ui| {
        let (card_r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), 68.0), Sense::click());
        let hov = hover_of(ui, &resp);
        ui.painter().rect_filled(card_r, 16.0, veil(0.04 + 0.04 * hov));
        ui.painter().rect_stroke(
            card_r,
            16.0,
            Stroke::new(1.0_f32, if hov > 0.1 { accent.gamma_multiply(0.45) } else { veil(0.08) }),
            StrokeKind::Inside,
        );

        let av_center = pos2(card_r.left() + 36.0, card_r.center().y);
        circular_artwork(
            ui,
            &app.art,
            "https://avatars.githubusercontent.com/u/166158653?v=4",
            av_center,
            22.0,
            Color32::WHITE,
            Stroke::NONE,
            icon::USER,
        );

        let tx = av_center.x + 34.0;
        label(ui, pos2(tx, card_r.center().y - 10.0), Align2::LEFT_CENTER, "Suryakiran M K", bold(15.0), TEXT, card_r.width() - 180.0);
        label(
            ui,
            pos2(tx, card_r.center().y + 11.0),
            Align2::LEFT_CENTER,
            "Creator & Lead Developer · @SuryakiranMK",
            sans(12.0),
            MUTED,
            card_r.width() - 180.0,
        );

        let pill_r = Rect::from_min_size(pos2(card_r.right() - 102.0, card_r.center().y - 14.0), vec2(90.0, 28.0));
        ui.painter().rect_filled(pill_r, 14.0, veil(0.06 + 0.05 * hov));
        ui.painter().rect_stroke(pill_r, 14.0, Stroke::new(1.0_f32, veil(0.12)), StrokeKind::Inside);
        let pcol = if hov > 0.1 { accent } else { MUTED };
        ui.painter().text(pos2(pill_r.center().x - 10.0, pill_r.center().y), Align2::CENTER_CENTER, "GitHub", medium(11.0), pcol);
        ui.painter().text(pos2(pill_r.right() - 14.0, pill_r.center().y), Align2::CENTER_CENTER, icon::ARROW_UP_RIGHT, glyph(11.5), pcol);

        describe(&resp, "Open Suryakiran M K's GitHub profile");
        if resp.clicked() {
            ui.ctx().open_url(egui::OpenUrl::new_tab("https://github.com/SuryakiranMK"));
        }
    });

    if !app.release_history_loaded && !app.release_history_loading {
        out.push(Action::FetchReleaseHistory);
    }

    settings_card_panel(ui, "about-rollback", "Version history & rollback", "Live GitHub releases for inspecting milestones or downloading a previous version.", |ui| {
        if app.release_history_loading && app.release_history.is_empty() {
            ui.label(RichText::new("Fetching release history from GitHub...").font(sans(12.0)).color(MUTED));
        } else if app.release_history.is_empty() {
            ui.horizontal(|ui| {
                ui.label(RichText::new("Could not load releases from GitHub.").font(sans(12.0)).color(MUTED));
                if ui.button("Retry").clicked() {
                    out.push(Action::FetchReleaseHistory);
                }
            });
        } else {
            let current_tag = format!("v{}", crate::VERSION);
            for rel in &app.release_history {
                let is_current = rel.tag == current_tag || rel.tag.trim_start_matches('v') == crate::VERSION;
                let (rel_rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 38.0), Sense::hover());
                ui.painter().rect_filled(rel_rect, 6.0, veil(if is_current { 0.06 } else { 0.03 }));
                ui.painter().rect_stroke(
                    rel_rect,
                    6.0,
                    Stroke::new(1.0_f32, if is_current { accent.gamma_multiply(0.38) } else { veil(0.06) }),
                    StrokeKind::Inside,
                );

                let tag_w = 58.0;
                let tag_rect = Rect::from_min_size(pos2(rel_rect.left() + 8.0, rel_rect.center().y - 10.0), vec2(tag_w, 20.0));
                ui.painter().rect_filled(tag_rect, 4.0, accent.gamma_multiply(if is_current { 0.30 } else { 0.18 }));
                ui.painter().text(tag_rect.center(), Align2::CENTER_CENTER, &rel.tag, bold(10.5), accent);

                let mut text_left = tag_rect.right() + 10.0;
                let mut reserved_w = 186.0;
                if is_current {
                    let cur_r = Rect::from_min_size(pos2(text_left, rel_rect.center().y - 9.0), vec2(52.0, 18.0));
                    ui.painter().rect_filled(cur_r, 9.0, Color32::from_rgb(16, 185, 129).gamma_multiply(0.20));
                    ui.painter().text(cur_r.center(), Align2::CENTER_CENTER, "Current", bold(9.5), Color32::from_rgb(16, 185, 129));
                    text_left = cur_r.right() + 8.0;
                    reserved_w += 60.0;
                }

                let summary_w = (rel_rect.width() - reserved_w).max(120.0);
                label(ui, pos2(text_left, rel_rect.center().y), Align2::LEFT_CENTER, &rel.summary, sans(11.0), TEXT, summary_w);

                let btn_rect = Rect::from_min_size(pos2(rel_rect.right() - 88.0, rel_rect.center().y - 12.0), vec2(80.0, 24.0));
                let btn_resp = ui.interact(btn_rect, Id::new(("about-rollback-btn", &rel.tag)), Sense::click());
                let bhov = hover_of(ui, &btn_resp);
                ui.painter().rect_filled(btn_rect, 4.0, veil(0.06 + 0.05 * bhov));
                ui.painter().rect_stroke(btn_rect, 4.0, Stroke::new(1.0_f32, veil(0.12)), StrokeKind::Inside);
                let btn_col = if bhov > 0.1 { accent } else { MUTED };
                ui.painter().text(pos2(btn_rect.center().x - 10.0, btn_rect.center().y), Align2::CENTER_CENTER, "Open", medium(10.0), btn_col);
                ui.painter().text(pos2(btn_rect.right() - 14.0, btn_rect.center().y), Align2::CENTER_CENTER, icon::ARROW_UP_RIGHT, glyph(11.0), btn_col);
                describe(&btn_resp, &format!("Open GitHub release page for {}", rel.tag));
                if btn_resp.clicked() {
                    ui.ctx().open_url(egui::OpenUrl::new_tab(rel.url.clone()));
                }
                ui.add_space(4.0);
            }
        }

        ui.add_space(6.0);
        let (foot_row, _) = ui.allocate_exact_size(vec2(ui.available_width(), 32.0), Sense::hover());
        let all_r = Rect::from_min_size(foot_row.min, vec2(214.0, 30.0));
        if history_action_pill(
            ui,
            all_r,
            Id::new("about-view-all-releases"),
            icon::GLOBE,
            "View All Releases on GitHub",
            accent,
            TEXT,
            veil(0.05),
            veil(0.12),
        )
        .clicked()
        {
            ui.ctx().open_url(egui::OpenUrl::new_tab("https://github.com/SuryakiranMK/AURI/releases"));
        }
        if !app.release_history_loading {
            let ref_r = Rect::from_min_size(pos2(all_r.right() + 10.0, foot_row.top()), vec2(96.0, 30.0));
            if history_action_pill(
                ui,
                ref_r,
                Id::new("about-refresh-releases"),
                icon::ARROWS_CLOCKWISE,
                "Refresh",
                accent,
                TEXT,
                veil(0.05),
                veil(0.12),
            )
            .clicked()
            {
                out.push(Action::FetchReleaseHistory);
            }
        }
    });

    ui.label(
        RichText::new("MIT License · Open source on github.com/SuryakiranMK/AURI")
            .font(sans(12.0))
            .color(FAINT),
    );
    ui.add_space(4.0);
}

fn general_section(ui: &mut Ui, app: &App, out: &mut Vec<Action>) {
    settings_card_panel(ui, "general-card", "General preferences", "Everyday window and behaviour options.", |ui| {
        if toggle_row(
            ui,
            "gen-close-to-tray",
            icon::MINUS_CIRCLE,
            "Run in background on window close (System Tray)",
            "Closing the window keeps AURI running silently in the background.",
            app.saved.close_to_tray,
        ) {
            out.push(Action::SetCloseToTray(!app.saved.close_to_tray));
        }
        if toggle_row(
            ui,
            "gen-notifications",
            icon::BELL,
            "Desktop notifications on song change",
            "Show a system toast whenever a new track starts.",
            app.saved.song_notifications,
        ) {
            out.push(Action::SetSongNotifications(!app.saved.song_notifications));
        }
        if app.saved.song_notifications {
            ui.horizontal(|ui| {
                ui.add_space(34.0);
                ui.label(RichText::new("Toast glass style").font(medium(11.5)).color(MUTED));
                ui.add_space(8.0);
                let pal = app.saved.theme_palette.color();
                for (style, lbl) in [
                    (crate::app::ToastBgStyle::FrostedAurora, "Frosted Aurora"),
                    (crate::app::ToastBgStyle::NeonCornerHalos, "Neon Corner Halos"),
                ] {
                    let active = app.saved.toast_bg_style == style;
                    let w = 24.0 + lbl.len() as f32 * 6.8;
                    let (r, resp) = ui.allocate_exact_size(vec2(w, 26.0), Sense::click());
                    let hov = hover_of(ui, &resp);
                    if active {
                        ui.painter().rect_filled(r, 13.0, pal);
                        ui.painter().text(r.center(), Align2::CENTER_CENTER, lbl, bold(11.5), contrast_text_for(pal));
                    } else {
                        ui.painter().rect_filled(r, 13.0, veil(0.06 + 0.05 * hov));
                        ui.painter().text(r.center(), Align2::CENTER_CENTER, lbl, medium(11.5), if hov > 0.1 { TEXT } else { MUTED });
                    }
                    if resp.clicked() && !active {
                        out.push(Action::SetToastBgStyle(style));
                    }
                }
            });
            ui.add_space(4.0);
        }
        if toggle_row(
            ui,
            "gen-startup",
            icon::POWER,
            "Launch AURI when Windows starts",
            "Starts AURI automatically when you sign in.",
            app.saved.launch_on_startup,
        ) {
            out.push(Action::SetLaunchOnStartup(!app.saved.launch_on_startup));
        }
        if toggle_row(
            ui,
            "gen-history",
            icon::CLOCK_COUNTER_CLOCKWISE,
            "Track playback history and listening stats",
            "Powers Recently played and the Stats page.",
            app.saved.history_enabled,
        ) {
            out.push(Action::SetHistoryEnabled(!app.saved.history_enabled));
        }
    });

    settings_card_panel(
        ui,
        "general-blocked",
        "Blocked artists",
        "Songs by blocked artists are auto-skipped and filtered from radio.",
        |ui| {
            if app.saved.blocked_artists.is_empty() {
                ui.label(RichText::new("No blocked artists. Songs by all artists are permitted.").font(sans(12.0)).color(MUTED));
            } else {
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
                    for artist in &app.saved.blocked_artists {
                        let chip_w = (artist.len() as f32 * 7.5 + 40.0).clamp(70.0, 220.0);
                        let (chip_rect, chip_resp) = ui.allocate_exact_size(vec2(chip_w, 28.0), Sense::click());
                        let chip_hov = hover_of(ui, &chip_resp);
                        ui.painter().rect_filled(chip_rect, 6.0, veil(0.08 + 0.05 * chip_hov));
                        ui.painter().rect_stroke(chip_rect, 6.0, Stroke::new(1.0_f32, veil(0.14)), StrokeKind::Inside);
                        label(
                            ui,
                            pos2(chip_rect.left() + 10.0, chip_rect.center().y),
                            Align2::LEFT_CENTER,
                            artist,
                            medium(11.5),
                            TEXT,
                            chip_w - 28.0,
                        );
                        ui.painter().text(
                            pos2(chip_rect.right() - 12.0, chip_rect.center().y),
                            Align2::CENTER_CENTER,
                            icon::X,
                            glyph(12.0),
                            Color32::from_rgb(239, 68, 68),
                        );
                        describe(&chip_resp, &format!("Unblock artist: {}", artist));
                        if chip_resp.clicked() {
                            out.push(Action::UnblockArtist(artist.clone()));
                        }
                    }
                });
            }
        },
    );

    settings_card_panel(ui, "general-stats", "Listening statistics", "Your listening history lives on this device only.", |ui| {
        if button_row(
            ui,
            "gen-reset-stats",
            icon::TRASH,
            "Reset listening statistics",
            "Clears all listening history, streaks, and top tracks.",
            "Reset data",
            true,
        ) {
            out.push(Action::ClearStats);
        }
    });
}

fn settings_header_and_tabs(ui: &mut Ui, app: &App, active_tab: SettingsTab, out: &mut Vec<Action>) {
    let full = ui.available_width();
    let width = (full - 48.0).clamp(680.0, 960.0);
    let pad = (full - width).max(0.0) / 2.0;

    ui.add_space(12.0);

    // Title Row
    let (title, _) = ui.allocate_exact_size(vec2(full, 50.0), Sense::hover());
    let at = pos2(title.left() + pad, title.bottom() - 6.0);
    label(ui, at, Align2::LEFT_BOTTOM, "Settings", display(38.0), TEXT, width);
    ui.add_space(10.0);

    // Tab switchers in 2 clean rows.
    let tab_items: [(SettingsTab, &str, &str); 11] = [
        (SettingsTab::General, "General", icon::GEAR_SIX),
        (SettingsTab::Appearance, "Appearance", icon::PALETTE),
        (SettingsTab::Playback, "Playback", icon::PLAY),
        (SettingsTab::Equalizer, "Equalizer", icon::SLIDERS),
        (SettingsTab::Performance, "Performance", icon::LIGHTNING),
        (SettingsTab::GamingMode, "Gaming Mode", icon::GAME_CONTROLLER),
        (SettingsTab::MiniMode, "Mini Mode", icon::PICTURE_IN_PICTURE),
        (SettingsTab::Discord, "Discord", icon::DISCORD_LOGO),
        (SettingsTab::GlobalHotkeys, "Hotkeys", icon::KEYBOARD),
        (SettingsTab::DataStorage, "Storage", icon::DATABASE),
        (SettingsTab::About, "About", icon::INFO),
    ];
    let (tabs_bar, _) = ui.allocate_exact_size(vec2(full, 80.0), Sense::hover());
    let tabs_left = tabs_bar.left() + pad;
    let pal_color = app.saved.theme_palette.color();

    let num_row0 = 6;
    for (i, &(tab, name, sym)) in tab_items.iter().enumerate() {
        let is_cur = active_tab == tab;
        let (row, col, count) = if i < num_row0 {
            (0, i, num_row0)
        } else {
            (1, i - num_row0, tab_items.len() - num_row0)
        };
        let row_w = (width - (count - 1) as f32 * 8.0) / count as f32;
        let tab_rect = Rect::from_min_size(
            pos2(tabs_left + col as f32 * (row_w + 8.0), tabs_bar.top() + row as f32 * 38.0),
            vec2(row_w, 34.0),
        );
        let resp = ui.interact(tab_rect, Id::new(("settings-sticky-tab", i)), Sense::click());
        let hover = hover_of(ui, &resp);
        let fill = if is_cur { veil(0.14) } else { veil(0.04 * hover) };
        ui.painter().rect_filled(tab_rect, 8.0, fill);
        if is_cur {
            if app.saved.selection_glow {
                ui.painter().rect_stroke(tab_rect.expand(1.0), 9.0, Stroke::new(1.0_f32, pal_color.gamma_multiply(0.40)), StrokeKind::Outside);
            }
            ui.painter().rect_stroke(
                tab_rect,
                8.0,
                Stroke::new(1.5_f32, pal_color.lerp_to_gamma(Color32::WHITE, 0.40)),
                StrokeKind::Inside,
            );
        }
        let tone = if is_cur { TEXT } else { MUTED.lerp_to_gamma(TEXT, hover) };
        let icon_color = if is_cur { pal_color } else { tone };
        let center = tab_rect.center();
        let galley = ui.painter().layout_no_wrap(name.to_string(), medium(13.0), tone);
        let icon_galley = ui.painter().layout_no_wrap(sym.to_string(), glyph(16.0), icon_color);
        let text_w = galley.size().x;
        let icon_w = icon_galley.size().x;
        let gap = 6.0;
        let total_w = icon_w + gap + text_w;
        let start_x = center.x - total_w / 2.0;
        ui.painter().galley(pos2(start_x, center.y - icon_galley.size().y / 2.0), icon_galley, icon_color);
        ui.painter().galley(pos2(start_x + icon_w + gap, center.y - galley.size().y / 2.0), galley, tone);
        if resp.clicked() {
            out.push(Action::Go(Route::Settings(tab)));
        }
    }
    ui.add_space(8.0);
    // Sticky bottom border separator
    let (sep, _) = ui.allocate_exact_size(vec2(full, 2.0), Sense::hover());
    ui.painter().hline(tabs_left..=(tabs_left + width), sep.center().y, Stroke::new(1.0_f32, veil(0.08)));
    ui.add_space(10.0);
}

fn settings_body(ui: &mut Ui, app: &App, active_tab: SettingsTab, out: &mut Vec<Action>) {
    match active_tab {
        SettingsTab::General => {
            settings_column(ui, |ui| general_section(ui, app, out));
        }
        SettingsTab::Appearance => {
            settings_column(ui, |ui| appearance_section(ui, app, out));
        }
        SettingsTab::Playback => {
            settings_column(ui, |ui| {
                player_bar_section(ui, app, out);
                lyrics_settings_section(ui, app, out);
            });
        }
        SettingsTab::Equalizer => {
            settings_column(ui, |ui| audio_dsp_section(ui, app, out));
        }
        SettingsTab::Performance => {
            settings_column(ui, |ui| performance_settings_section(ui, app, out));
        }
        SettingsTab::GamingMode => {
            settings_column(ui, |ui| gaming_mode_section(ui, app, out));
        }
        SettingsTab::MiniMode => {
            settings_column(ui, |ui| mini_mode_settings_section(ui, app, out));
        }
        SettingsTab::Discord => {
            settings_column(ui, |ui| discord_section(ui, app, out));
        }
        SettingsTab::GlobalHotkeys => {
            settings_column(ui, |ui| hotkey_section(ui, app, out));
        }
        SettingsTab::DataStorage => {
            settings_column(ui, |ui| {
                storage_section(ui, app, out);
                sync_together_section(ui, app, out);
            });
        }
        SettingsTab::About => {
            settings_column(ui, |ui| about_section(ui, app, out));
        }
    }
    ui.add_space(32.0);
}

fn nav_item(ui: &mut Ui, symbol: &str, text: &str, active: bool, trailing: &str, glow: bool, accent: Color32) -> Response {
    let (slot, response) = ui.allocate_exact_size(vec2(ui.available_width(), 42.0), Sense::click());
    let rect = slot.shrink2(vec2(12.0, 1.0));
    let hover = hover_of(ui, &response);
    ui.painter()
        .rect_filled(rect, ROW_RADIUS, veil(if active { 0.08 } else { 0.05 * hover }));
    if active && glow {
        ui.painter().rect_stroke(rect.expand(1.0), ROW_RADIUS + 1.0, Stroke::new(1.0_f32, accent.gamma_multiply(0.35)), StrokeKind::Outside);
        ui.painter().rect_stroke(rect, ROW_RADIUS, Stroke::new(1.5_f32, accent.lerp_to_gamma(Color32::WHITE, 0.40)), StrokeKind::Inside);
    }
    let tone = if active { TEXT } else { MUTED.lerp_to_gamma(TEXT, hover) };
    let icon_color = if active {
        if glow { accent.lerp_to_gamma(Color32::WHITE, 0.35) } else { accent }
    } else {
        tone
    };
    let font = if active { solid(19.0) } else { glyph(19.0) };
    ui.painter().text(
        pos2(rect.left() + 24.0, rect.center().y),
        Align2::CENTER_CENTER,
        symbol,
        font,
        icon_color,
    );
    label(
        ui,
        pos2(rect.left() + 48.0, rect.center().y),
        Align2::LEFT_CENTER,
        text,
        medium(14.0),
        tone,
        rect.width() - 96.0,
    );
    label(
        ui,
        pos2(rect.right() - 14.0, rect.center().y),
        Align2::RIGHT_CENTER,
        trailing,
        sans(12.5),
        FAINT,
        40.0,
    );
    describe(&response, text);
    response
}

fn stats_pill_button(ui: &Ui, rect: Rect, id: Id, sym: Option<&str>, text: &str, active: bool, accent: Color32, light: bool) -> Response {
    stats_pill_button_sized(ui, rect, id, sym, text, active, accent, light, 12.0)
}

fn stats_pill_button_sized(
    ui: &Ui,
    rect: Rect,
    id: Id,
    sym: Option<&str>,
    text: &str,
    active: bool,
    accent: Color32,
    light: bool,
    font_sz: f32,
) -> Response {
    let resp = ui.interact(rect, id, Sense::click());
    let hov = hover_of(ui, &resp);
    let t_color = if light { Color32::from_rgb(24, 28, 36) } else { TEXT };
    let m_color = if light { Color32::from_rgb(100, 110, 125) } else { MUTED };
    if active {
        let active_text_col = contrast_text_for(accent);
        ui.painter().rect_filled(rect, rect.height() * 0.5, accent);
        if active_text_col != Color32::WHITE {
            ui.painter().rect_stroke(rect, rect.height() * 0.5, Stroke::new(1.0_f32, Color32::from_rgb(160, 160, 170)), StrokeKind::Inside);
        }
        if let Some(s) = sym {
            ui.painter().text(pos2(rect.left() + 14.0, rect.center().y), Align2::CENTER_CENTER, s, solid(font_sz + 0.5), active_text_col);
            ui.painter().text(pos2(rect.center().x + 7.0, rect.center().y), Align2::CENTER_CENTER, text, bold(font_sz), active_text_col);
        } else {
            ui.painter().text(rect.center(), Align2::CENTER_CENTER, text, bold(font_sz), active_text_col);
        }
    } else {
        ui.painter().rect_filled(rect, rect.height() * 0.5, veil(0.05 + 0.04 * hov));
        ui.painter().rect_stroke(rect, rect.height() * 0.5, Stroke::new(1.0_f32, veil(0.08 + 0.06 * hov)), StrokeKind::Inside);
        let ink = if hov > 0.1 { t_color } else { m_color };
        if let Some(s) = sym {
            ui.painter().text(pos2(rect.left() + 14.0, rect.center().y), Align2::CENTER_CENTER, s, glyph(font_sz + 0.5), accent);
            ui.painter().text(pos2(rect.center().x + 7.0, rect.center().y), Align2::CENTER_CENTER, text, medium(font_sz), ink);
        } else {
            ui.painter().text(rect.center(), Align2::CENTER_CENTER, text, medium(font_sz), ink);
        }
    }
    describe(&resp, text);
    resp
}

fn daypart_summary(daypart_ms: &[u64; 4]) -> (u32, u32, u32, u32, u32, &'static str, &'static str, &'static str) {
    let sum = (daypart_ms[0] + daypart_ms[1] + daypart_ms[2] + daypart_ms[3]).max(1);
    let pct_m = ((daypart_ms[0] * 100) / sum) as u32;
    let pct_a = ((daypart_ms[1] * 100) / sum) as u32;
    let pct_e = ((daypart_ms[2] * 100) / sum) as u32;
    let pct_n = if daypart_ms.iter().sum::<u64>() > 0 {
        100u32.saturating_sub(pct_m + pct_a + pct_e)
    } else {
        0
    };
    let (top_pct, top_label, persona_title, persona_desc) = if daypart_ms.iter().sum::<u64>() == 0 {
        (0, "Anytime", "Everyday listener", "Play more tracks to reveal your listening personality.")
    } else if pct_m >= pct_a && pct_m >= pct_e && pct_m >= pct_n && pct_m > 0 {
        (pct_m, "Morning", "Morning listener", "You listen most between 6 AM and 12 PM.")
    } else if pct_a >= pct_e && pct_a >= pct_n && pct_a > 0 {
        (pct_a, "Afternoon", "Afternoon listener", "You listen most between 12 PM and 5 PM.")
    } else if pct_e >= pct_n && pct_e > 0 {
        (pct_e, "Evening", "Evening listener", "You listen most between 5 PM and 9 PM.")
    } else {
        (pct_n, "Night", "Night owl", "You listen most between 9 PM and 6 AM.")
    };
    (pct_m, pct_a, pct_e, pct_n, top_pct, top_label, persona_title, persona_desc)
}

fn draw_metric_cards_row(ui: &mut Ui, full: f32, pad: f32, width: f32, summary: &crate::wrap::WrapSummary, pal_color: Color32, is_light: bool) {
    let t_color = if is_light { Color32::from_rgb(24, 28, 36) } else { TEXT };
    let m_color = if is_light { Color32::from_rgb(100, 110, 125) } else { MUTED };
    let card_w = (width - 18.0) / 4.0;
    let (cards_row, _) = ui.allocate_exact_size(vec2(full, 82.0), Sense::hover());

    let metric_cards = [
        (icon::PLAY_CIRCLE, "Plays", summary.total_plays.to_string(), Some("qualified".to_owned())),
        (icon::MUSIC_NOTE, "Songs", summary.unique_songs.to_string(), Some("unique".to_owned())),
        (icon::USER, "Artists", summary.unique_artists.to_string(), Some("artists".to_owned())),
        (icon::FIRE, "Day streak", summary.current_streak_days.to_string(), Some(format!("best: {}d", summary.longest_streak_days))),
    ];

    for (i, &(sym, m_label, ref val_str, ref sub_opt)) in metric_cards.iter().enumerate() {
        let c_rect = Rect::from_min_size(
            pos2(cards_row.left() + pad + i as f32 * (card_w + 6.0), cards_row.top()),
            vec2(card_w, 80.0),
        );
        ui.painter().rect_filled(c_rect, 12.0, veil(0.04));
        ui.painter().rect_stroke(c_rect, 12.0, Stroke::new(1.0_f32, veil(0.08)), StrokeKind::Inside);

        ui.painter().text(pos2(c_rect.left() + 16.0, c_rect.top() + 18.0), Align2::LEFT_CENTER, sym, solid(13.0), pal_color);
        label(ui, pos2(c_rect.left() + 34.0, c_rect.top() + 18.0), Align2::LEFT_CENTER, m_label, sans(12.0), m_color, card_w - 44.0);

        let val_galley = ui.painter().layout_no_wrap(val_str.clone(), bold(22.0), t_color);
        let val_w = val_galley.rect.width();
        let val_pos = pos2(c_rect.left() + 16.0, c_rect.top() + 48.0 - val_galley.size().y / 2.0);
        ui.painter().galley(val_pos, val_galley, t_color);
        if let Some(sub) = sub_opt {
            let sub_x = c_rect.left() + 16.0 + val_w + 10.0;
            if sub_x + 28.0 < c_rect.right() - 8.0 {
                let avail = c_rect.right() - sub_x - 8.0;
                label(ui, pos2(sub_x, c_rect.top() + 48.0), Align2::LEFT_CENTER, sub, sans(11.0), m_color, avail);
            }
        }
    }
}

fn draw_activity_chart(ui: &mut Ui, full: f32, pad: f32, width: f32, summary: &crate::wrap::WrapSummary, pal_color: Color32, is_light: bool) {
    let t_color = if is_light { Color32::from_rgb(24, 28, 36) } else { TEXT };
    let m_color = if is_light { Color32::from_rgb(100, 110, 125) } else { MUTED };

    let (act_head, _) = ui.allocate_exact_size(vec2(full, 30.0), Sense::hover());
    let act_left = act_head.left() + pad;
    ui.painter().text(pos2(act_left + 10.0, act_head.center().y), Align2::CENTER_CENTER, icon::CHART_BAR, glyph(16.0), pal_color);
    label(ui, pos2(act_left + 26.0, act_head.center().y), Align2::LEFT_CENTER, "Listening activity", bold(18.0), t_color, 250.0);

    let (stat_sub, _) = ui.allocate_exact_size(vec2(full, 24.0), Sense::hover());
    label(
        ui,
        pos2(act_left + 4.0, stat_sub.center().y),
        Align2::LEFT_CENTER,
        &format!("Daily average: {} min    Busiest day: {}", summary.avg_daily_mins, summary.busiest_date_label),
        sans(12.0),
        m_color,
        width,
    );
    ui.add_space(10.0);

    let bars = &summary.daily_bars;
    if bars.is_empty() {
        return;
    }
    let chart_h = 170.0;
    let (chart_box, _) = ui.allocate_exact_size(vec2(full, chart_h), Sense::hover());
    let c_rect = Rect::from_min_size(pos2(chart_box.left() + pad, chart_box.top()), vec2(width, chart_h));
    let num_bars = bars.len();
    let bar_spacing = 3.0;
    let bar_w = ((width - (num_bars as f32 - 1.0) * bar_spacing) / num_bars as f32).max(6.0);
    let baseline_y = c_rect.bottom() - 24.0;
    let max_chart_h = chart_h - 45.0;

    ui.painter().hline(c_rect.x_range(), baseline_y, Stroke::new(1.0_f32, veil(0.08)));
    let max_bar_ms = bars.iter().map(|b| b.listen_ms).max().unwrap_or(1).max(60_000);
    let label_step = if num_bars <= 12 { 1 } else { 5 };

    for (idx, bar) in bars.iter().enumerate() {
        let bar_x = c_rect.left() + idx as f32 * (bar_w + bar_spacing);
        let frac = (bar.listen_ms as f32 / max_bar_ms as f32).clamp(0.0, 1.0);
        let bar_h = if bar.listen_ms > 0 { (frac * max_chart_h).max(6.0) } else { 2.0 };
        let b_rect = Rect::from_min_max(pos2(bar_x, baseline_y - bar_h), pos2(bar_x + bar_w, baseline_y));

        let resp = ui.interact(b_rect.expand(2.0), Id::new(("stat-bar", summary.title.as_str(), idx)), Sense::hover());
        let hov = hover_of(ui, &resp);

        if bar.listen_ms > 0 {
            let col = pal_color.lerp_to_gamma(Color32::WHITE, 0.25 * hov);
            ui.painter().rect_filled(b_rect, eframe::egui::CornerRadius { nw: 3, ne: 3, se: 0, sw: 0 }, col);
            if hov > 0.05 {
                let mins = (bar.listen_ms / 60_000).max(1);
                describe(&resp, &format!("{} · {mins} min ({} plays)", bar.tooltip_date, bar.plays));
            }
        } else {
            ui.painter().rect_filled(b_rect, eframe::egui::CornerRadius { nw: 1, ne: 1, se: 0, sw: 0 }, veil(0.06));
        }

        if idx % label_step == 0 || idx == num_bars - 1 {
            ui.painter().text(pos2(bar_x + bar_w / 2.0, baseline_y + 12.0), Align2::CENTER_CENTER, &bar.label, sans(10.0), m_color);
        }
    }
}

fn draw_top_artists_and_tracks(ui: &mut Ui, cx: &mut Cx, full: f32, pad: f32, width: f32, summary: &crate::wrap::WrapSummary, pal_color: Color32, is_light: bool) {
    let t_color = if is_light { Color32::from_rgb(24, 28, 36) } else { TEXT };
    let m_color = if is_light { Color32::from_rgb(100, 110, 125) } else { MUTED };

    let col_w = (width - 24.0) / 2.0;
    let (col_row, _) = ui.allocate_exact_size(vec2(full, 390.0), Sense::hover());
    let left_x = col_row.left() + pad;
    let right_x = left_x + col_w + 24.0;

    // --- LEFT COLUMN: TOP ARTISTS ---
    ui.painter().text(pos2(left_x + 10.0, col_row.top() + 12.0), Align2::CENTER_CENTER, icon::USER, glyph(16.0), pal_color);
    label(ui, pos2(left_x + 24.0, col_row.top() + 12.0), Align2::LEFT_CENTER, "Top artists", bold(18.0), t_color, col_w - 30.0);

    if summary.top_artists.is_empty() {
        let empty_rect = Rect::from_min_size(pos2(left_x, col_row.top() + 32.0), vec2(col_w, 160.0));
        ui.painter().rect_filled(empty_rect, 12.0, veil(0.03));
        label(ui, empty_rect.center(), Align2::CENTER_CENTER, "No artist history in this period yet.", sans(12.0), m_color, col_w - 20.0);
    } else {
        let top_art = &summary.top_artists[0];
        let hero_rect = Rect::from_min_size(pos2(left_x, col_row.top() + 32.0), vec2(col_w, 172.0));
        ui.painter().rect_filled(hero_rect, 14.0, veil(0.04));
        ui.painter().rect_stroke(hero_rect, 14.0, Stroke::new(1.0_f32, veil(0.08)), StrokeKind::Inside);

        let disc_center = pos2(hero_rect.left() + 78.0, hero_rect.center().y);
        if !top_art.thumb.is_empty() {
            rotating_circular_artwork(ui, cx.art, &top_art.thumb, disc_center, 50.0, 0.0, pal_color);
        } else {
            ui.painter().circle_filled(disc_center, 50.0, veil(0.08));
            ui.painter().text(disc_center, Align2::CENTER_CENTER, icon::USER, glyph(42.0), pal_color);
        }

        let info_x = hero_rect.left() + 144.0;
        let info_w = col_w - 156.0;
        ui.painter().text(pos2(info_x, hero_rect.top() + 40.0), Align2::LEFT_CENTER, "01", bold(14.0), pal_color);
        label(ui, pos2(info_x, hero_rect.top() + 64.0), Align2::LEFT_CENTER, &top_art.artist, bold(18.0), t_color, info_w);
        let mins = (top_art.listen_ms / 60_000).max(1);
        label(ui, pos2(info_x, hero_rect.top() + 90.0), Align2::LEFT_CENTER, &format!("{mins} min · {} plays", top_art.plays), sans(13.0), m_color, info_w);
        let denom = summary.total_listen_ms.max(top_art.listen_ms).max(1);
        let share_pct = ((top_art.listen_ms * 100) / denom).clamp(1, 100);
        label(ui, pos2(info_x, hero_rect.top() + 114.0), Align2::LEFT_CENTER, &format!("{share_pct}% of your listening"), sans(12.0), m_color, info_w);

        let mut row_y = hero_rect.bottom() + 14.0;
        for (idx, art) in summary.top_artists.iter().enumerate().skip(1).take(2) {
            let a_row = Rect::from_min_size(pos2(left_x, row_y), vec2(col_w, 54.0));
            ui.painter().text(pos2(a_row.left() + 10.0, a_row.center().y), Align2::LEFT_CENTER, format!("{:02}", idx + 1), medium(13.0), m_color);

            let a_disc = pos2(a_row.left() + 54.0, a_row.center().y);
            if !art.thumb.is_empty() {
                rotating_circular_artwork(ui, cx.art, &art.thumb, a_disc, 18.0, 0.0, pal_color);
            } else {
                ui.painter().circle_filled(a_disc, 18.0, veil(0.08));
                ui.painter().text(a_disc, Align2::CENTER_CENTER, icon::USER, glyph(16.0), pal_color);
            }

            let name_x = a_row.left() + 84.0;
            label(ui, pos2(name_x, a_row.center().y - 10.0), Align2::LEFT_CENTER, &art.artist, medium(13.5), t_color, col_w - 160.0);

            let p_track = Rect::from_min_size(pos2(name_x, a_row.center().y + 10.0), vec2(col_w - 170.0, 4.0));
            ui.painter().rect_filled(p_track, 2.0, veil(0.10));
            let top_ms = top_art.listen_ms.max(1);
            let p_frac = (art.listen_ms as f32 / top_ms as f32).clamp(0.05, 1.0);
            ui.painter().rect_filled(Rect::from_min_size(p_track.min, vec2(p_track.width() * p_frac, 4.0)), 2.0, pal_color);

            let art_mins = (art.listen_ms / 60_000).max(1);
            ui.painter().text(pos2(a_row.right() - 8.0, a_row.center().y), Align2::RIGHT_CENTER, format!("{art_mins} min"), sans(12.0), m_color);

            row_y += 66.0;
        }
    }

    // --- RIGHT COLUMN: TOP SONGS ---
    ui.painter().text(pos2(right_x + 10.0, col_row.top() + 12.0), Align2::CENTER_CENTER, icon::MUSIC_NOTE, glyph(16.0), pal_color);
    label(ui, pos2(right_x + 24.0, col_row.top() + 12.0), Align2::LEFT_CENTER, "Top songs", bold(18.0), t_color, col_w - 30.0);

    if summary.top_tracks.is_empty() {
        let empty_rect = Rect::from_min_size(pos2(right_x, col_row.top() + 32.0), vec2(col_w, 160.0));
        ui.painter().rect_filled(empty_rect, 12.0, veil(0.03));
        label(ui, empty_rect.center(), Align2::CENTER_CENTER, "No songs played in this period yet.", sans(12.0), m_color, col_w - 20.0);
    } else {
        let mut s_row_y = col_row.top() + 32.0;
        for (idx, song) in summary.top_tracks.iter().take(5).enumerate() {
            let s_rect = Rect::from_min_size(pos2(right_x, s_row_y), vec2(col_w, 56.0));
            let resp = ui.interact(s_rect, Id::new(("top-song-row", summary.title.as_str(), idx)), Sense::click());
            let hov = hover_of(ui, &resp);

            if hov > 0.05 {
                ui.painter().rect_filled(s_rect, 8.0, veil(0.05 * hov));
            }

            ui.painter().text(pos2(s_rect.left() + 10.0, s_rect.center().y), Align2::LEFT_CENTER, format!("{}", idx + 1), bold(13.5), m_color);

            let thumb_rect = Rect::from_center_size(pos2(s_rect.left() + 54.0, s_rect.center().y), vec2(42.0, 42.0));
            artwork(ui, cx.art, &song.thumb, thumb_rect, 6.0);

            if hov > 0.1 {
                ui.painter().rect_filled(thumb_rect, 6.0, shade(0.40));
                ui.painter().text(thumb_rect.center(), Align2::CENTER_CENTER, icon::PLAY, glyph(16.0), Color32::WHITE);
            }

            let text_x = s_rect.left() + 86.0;
            label(ui, pos2(text_x, s_rect.center().y - 10.0), Align2::LEFT_CENTER, &song.title, medium(13.5), t_color, col_w - 190.0);
            label(ui, pos2(text_x, s_rect.center().y + 10.0), Align2::LEFT_CENTER, &song.artist, sans(12.0), m_color, col_w - 190.0);

            ui.painter().text(pos2(s_rect.right() - 60.0, s_rect.center().y), Align2::RIGHT_CENTER, format!("{} plays", song.plays), sans(11.5), m_color);
            let dur_str = if !song.duration.is_empty() { &song.duration } else { "3:20" };
            ui.painter().text(pos2(s_rect.right() - 8.0, s_rect.center().y), Align2::RIGHT_CENTER, dur_str, sans(11.5), m_color);

            if resp.clicked() {
                let items = crate::wrap::top_tracks_as_items(&summary.top_tracks, 25);
                cx.out.push(Action::Play(items, idx));
            }
            s_row_y += 62.0;
        }
    }
}

fn draw_top_albums_shelf(ui: &mut Ui, cx: &mut Cx, full: f32, pad: f32, width: f32, summary: &crate::wrap::WrapSummary, pal_color: Color32, is_light: bool) {
    if summary.top_albums.is_empty() {
        return;
    }
    let t_color = if is_light { Color32::from_rgb(24, 28, 36) } else { TEXT };
    let m_color = if is_light { Color32::from_rgb(100, 110, 125) } else { MUTED };

    let (alb_head, _) = ui.allocate_exact_size(vec2(full, 30.0), Sense::hover());
    let alb_left = alb_head.left() + pad;
    ui.painter().text(pos2(alb_left + 10.0, alb_head.center().y), Align2::CENTER_CENTER, icon::DISC, glyph(16.0), pal_color);
    label(ui, pos2(alb_left + 24.0, alb_head.center().y), Align2::LEFT_CENTER, "Top albums", bold(18.0), t_color, width);
    ui.add_space(10.0);

    let (shelf_row, _) = ui.allocate_exact_size(vec2(full, 180.0), Sense::hover());
    let alb_card_w = 140.0;
    let mut alb_x = shelf_row.left() + pad;
    for (a_idx, alb) in summary.top_albums.iter().take(5).enumerate() {
        let a_card = Rect::from_min_size(pos2(alb_x, shelf_row.top()), vec2(alb_card_w, 175.0));
        let a_resp = ui.interact(a_card, Id::new(("top-alb-card", summary.title.as_str(), a_idx)), Sense::click());
        let a_hov = hover_of(ui, &a_resp);

        let art_rect = Rect::from_min_size(a_card.min, vec2(alb_card_w, alb_card_w));
        artwork(ui, cx.art, &alb.thumb, art_rect, 10.0);
        if a_hov > 0.1 {
            ui.painter().rect_filled(art_rect, 10.0, shade(0.35));
            ui.painter().circle_filled(art_rect.center(), 18.0, pal_color);
            ui.painter().text(art_rect.center(), Align2::CENTER_CENTER, icon::PLAY, glyph(16.0), Color32::WHITE);
        }
        label(ui, pos2(a_card.left(), art_rect.bottom() + 10.0), Align2::LEFT_CENTER, &alb.title, medium(12.5), t_color, alb_card_w);
        label(ui, pos2(a_card.left(), art_rect.bottom() + 24.0), Align2::LEFT_CENTER, &alb.artist, sans(11.0), m_color, alb_card_w);
        if a_resp.clicked() {
            cx.out.push(Action::Go(Route::Search(format!("{} {}", alb.title, alb.artist))));
        }
        alb_x += alb_card_w + 14.0;
    }
    ui.add_space(24.0);
}

fn draw_daypart_and_heatmap(ui: &mut Ui, full: f32, pad: f32, width: f32, summary: &crate::wrap::WrapSummary, pal_color: Color32, is_light: bool) {
    let t_color = if is_light { Color32::from_rgb(24, 28, 36) } else { TEXT };
    let m_color = if is_light { Color32::from_rgb(100, 110, 125) } else { MUTED };

    let (listen_head, _) = ui.allocate_exact_size(vec2(full, 30.0), Sense::hover());
    let listen_left = listen_head.left() + pad;
    ui.painter().text(pos2(listen_left + 10.0, listen_head.center().y), Align2::CENTER_CENTER, icon::CLOCK, glyph(16.0), pal_color);
    label(ui, pos2(listen_left + 24.0, listen_head.center().y), Align2::LEFT_CENTER, "When you listen", bold(18.0), t_color, width);
    ui.add_space(10.0);

    let (pct_m, pct_a, pct_e, pct_n, top_pct, top_label, persona_title, persona_desc) = daypart_summary(&summary.daypart_ms);

    let card_height = 310.0;
    let (container, _) = ui.allocate_exact_size(vec2(full, card_height), Sense::hover());
    let donut_w = (width * 0.38).clamp(340.0, 440.0);
    let heatmap_w = width - donut_w - 20.0;

    let donut_rect = Rect::from_min_size(pos2(container.left() + pad, container.top()), vec2(donut_w, card_height));
    let heat_rect = Rect::from_min_size(pos2(donut_rect.right() + 20.0, container.top()), vec2(heatmap_w, card_height));

    ui.painter().rect_filled(donut_rect, 14.0, veil(0.04));
    ui.painter().rect_stroke(donut_rect, 14.0, Stroke::new(1.0_f32, veil(0.08)), StrokeKind::Inside);

    let donut_center = pos2(donut_rect.center().x, donut_rect.top() + 95.0);
    let r_outer = 66.0_f32;
    let stroke_w = 18.0_f32;
    let r_mid = r_outer - stroke_w / 2.0;

    ui.painter().circle_stroke(donut_center, r_mid, Stroke::new(stroke_w, veil(0.06)));

    let col_m = Color32::from_rgb(244, 166, 175);
    let col_a = pal_color;
    let col_e = Color32::from_rgb(168, 85, 247);
    let col_n = Color32::from_rgb(99, 102, 241);

    if top_pct > 0 {
        let mut cur_angle = -std::f32::consts::FRAC_PI_2;
        for (pct, col) in [(pct_m, col_m), (pct_a, col_a), (pct_e, col_e), (pct_n, col_n)] {
            if pct == 0 { continue; }
            let sweep = (pct as f32 / 100.0) * std::f32::consts::TAU;
            let steps = (sweep * 16.0).max(4.0) as usize;
            let mut points = Vec::with_capacity(steps + 1);
            for s in 0..=steps {
                let theta = cur_angle + (s as f32 / steps as f32) * sweep;
                points.push(pos2(donut_center.x + r_mid * theta.cos(), donut_center.y + r_mid * theta.sin()));
            }
            if points.len() >= 2 {
                ui.painter().add(Shape::Path(eframe::epaint::PathShape {
                    points,
                    closed: false,
                    fill: Color32::TRANSPARENT,
                    stroke: Stroke::new(stroke_w, col).into(),
                }));
            }
            cur_angle += sweep;
        }
    }

    ui.painter().text(pos2(donut_center.x, donut_center.y - 7.0), Align2::CENTER_CENTER, format!("{top_pct}%"), bold(24.0), t_color);
    ui.painter().text(pos2(donut_center.x, donut_center.y + 12.0), Align2::CENTER_CENTER, top_label, sans(11.0), m_color);

    let leg_y = donut_rect.top() + 185.0;
    let col1_x = donut_rect.left() + 28.0;
    let col2_x = donut_rect.left() + donut_w * 0.52;
    let leg_col_w = donut_w * 0.44;
    let draw_legend_item = |ui: &Ui, center_x: f32, y: f32, col: Color32, name: &str, pct: u32| {
        ui.painter().circle_filled(pos2(center_x, y), 4.5, col);
        ui.painter().text(pos2(center_x + 12.0, y), Align2::LEFT_CENTER, name, sans(12.0), m_color);
        ui.painter().text(pos2(center_x + leg_col_w - 10.0, y), Align2::RIGHT_CENTER, format!("{pct}%"), medium(12.0), t_color);
    };
    draw_legend_item(ui, col1_x, leg_y, col_m, "Morning", pct_m);
    draw_legend_item(ui, col2_x, leg_y, col_a, "Afternoon", pct_a);
    draw_legend_item(ui, col1_x, leg_y + 24.0, col_e, "Evening", pct_e);
    draw_legend_item(ui, col2_x, leg_y + 24.0, col_n, "Night", pct_n);

    let badge_y = donut_rect.bottom() - 36.0;
    ui.painter().text(pos2(col1_x, badge_y), Align2::LEFT_CENTER, icon::SUN, solid(13.0), pal_color);
    label(ui, pos2(col1_x + 18.0, badge_y), Align2::LEFT_CENTER, persona_title, bold(12.5), t_color, donut_w - 50.0);
    label(ui, pos2(col1_x, badge_y + 16.0), Align2::LEFT_CENTER, persona_desc, sans(10.5), m_color, donut_w - 40.0);

    // Right Card: Weekly Activity Heatmap (now showing REAL busiest day & hour!)
    ui.painter().rect_filled(heat_rect, 14.0, veil(0.04));
    ui.painter().rect_stroke(heat_rect, 14.0, Stroke::new(1.0_f32, veil(0.08)), StrokeKind::Inside);

    let heat_info_y = heat_rect.top() + 20.0;
    label(ui, pos2(heat_rect.left() + 24.0, heat_info_y), Align2::LEFT_CENTER, "Busiest day of the week", sans(11.5), m_color, 160.0);
    label(ui, pos2(heat_rect.left() + 24.0, heat_info_y + 16.0), Align2::LEFT_CENTER, &summary.busiest_weekday, bold(13.5), t_color, 160.0);

    label(ui, pos2(heat_rect.left() + 180.0, heat_info_y), Align2::LEFT_CENTER, "Busiest hour", sans(11.5), m_color, 160.0);
    label(ui, pos2(heat_rect.left() + 180.0, heat_info_y + 16.0), Align2::LEFT_CENTER, &summary.busiest_hour_label, bold(13.5), t_color, 160.0);

    let grid_top = heat_rect.top() + 66.0;
    let grid_left = heat_rect.left() + 54.0;
    let grid_avail_w = heat_rect.width() - 74.0;
    let cell_gap = 3.0;
    let cell_w = ((grid_avail_w - 23.0 * cell_gap) / 24.0).max(8.0);
    let cell_h = 16.0;

    let day_names = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
    let max_cell_ms = summary
        .hourly_heatmap
        .iter()
        .flat_map(|row| row.iter().copied())
        .max()
        .unwrap_or(0)
        .max(60_000);

    for (d_idx, d_name) in day_names.iter().enumerate() {
        let row_y = grid_top + d_idx as f32 * (cell_h + cell_gap);
        ui.painter().text(pos2(heat_rect.left() + 24.0, row_y + cell_h / 2.0), Align2::LEFT_CENTER, *d_name, sans(11.0), m_color);

        for h in 0..24 {
            let cell_x = grid_left + h as f32 * (cell_w + cell_gap);
            let cell_rect = Rect::from_min_size(pos2(cell_x, row_y), vec2(cell_w, cell_h));
            let cell_resp = ui.interact(cell_rect, Id::new(("heat-cell", d_idx, h)), Sense::hover());
            let cell_hov = hover_of(ui, &cell_resp);

            let cell_ms = summary.hourly_heatmap[d_idx][h];
            if cell_ms > 0 {
                let frac = (cell_ms as f32 / max_cell_ms as f32).clamp(0.25, 1.0);
                let col = pal_color.gamma_multiply(frac).lerp_to_gamma(Color32::WHITE, 0.20 * cell_hov);
                ui.painter().rect_filled(cell_rect, 2.0, col);
                if cell_hov > 0.05 {
                    let mins = (cell_ms / 60_000).max(1);
                    describe(&cell_resp, &format!("{d_name} {} · {mins} min played", crate::wrap::format_hour(h)));
                }
            } else {
                ui.painter().rect_filled(cell_rect, 2.0, veil(0.04 + 0.04 * cell_hov));
            }
        }
    }

    let hours_y = grid_top + 7.0 * (cell_h + cell_gap) + 12.0;
    for &(h, label_str) in &[(0, "12 AM"), (6, "6 AM"), (12, "12 PM"), (18, "6 PM")] {
        let x = grid_left + h as f32 * (cell_w + cell_gap);
        ui.painter().text(pos2(x, hours_y), Align2::LEFT_CENTER, label_str, sans(10.5), m_color);
    }

    let legend_y = hours_y + 22.0;
    let leg_right = heat_rect.right() - 24.0;
    ui.painter().text(pos2(leg_right - 70.0, legend_y), Align2::RIGHT_CENTER, "Less", sans(10.5), m_color);
    for sw in 0..4 {
        let sw_x = leg_right - 62.0 + sw as f32 * 11.0;
        let sw_col = if sw == 0 { veil(0.04) } else { pal_color.gamma_multiply(sw as f32 * 0.33) };
        ui.painter().rect_filled(Rect::from_min_size(pos2(sw_x, legend_y - 4.0), vec2(8.0, 8.0)), 2.0, sw_col);
    }
    ui.painter().text(pos2(leg_right, legend_y), Align2::LEFT_CENTER, "More", sans(10.5), m_color);
}

fn draw_wrap_footer_cta(
    ui: &mut Ui,
    cx: &mut Cx,
    full: f32,
    pad: f32,
    width: f32,
    scope: crate::wrap::WrapScope,
    title: &str,
    pal_color: Color32,
    is_light: bool,
) {
    let t_color = if is_light { Color32::from_rgb(24, 28, 36) } else { TEXT };
    let m_color = if is_light { Color32::from_rgb(100, 110, 125) } else { MUTED };
    ui.add_space(12.0);
    let (cta_row, _) = ui.allocate_exact_size(vec2(full, 64.0), Sense::hover());
    let cta_rect = Rect::from_min_size(pos2(cta_row.left() + pad, cta_row.top()), vec2(width, 58.0));
    ui.painter().rect_filled(cta_rect, 14.0, veil(0.04));
    ui.painter().rect_stroke(cta_rect, 14.0, Stroke::new(1.0_f32, veil(0.08)), StrokeKind::Inside);
    label(
        ui,
        pos2(cta_rect.left() + 20.0, cta_rect.center().y - 9.0),
        Align2::LEFT_CENTER,
        title,
        bold(14.5),
        t_color,
        (width - 230.0).max(140.0),
    );
    label(
        ui,
        pos2(cta_rect.left() + 20.0, cta_rect.center().y + 10.0),
        Align2::LEFT_CENTER,
        "Experience animated highlights, top tracks & listening evolution",
        sans(11.5),
        m_color,
        (width - 230.0).max(140.0),
    );
    let btn_rect = Rect::from_min_size(pos2(cta_rect.right() - 186.0, cta_rect.center().y - 16.0), vec2(168.0, 32.0));
    if stats_pill_button(ui, btn_rect, Id::new(("wrap-footer-play", title)), Some(icon::PLAY), "Play Interactive Wrap", true, pal_color, is_light).clicked() {
        cx.out.push(Action::OpenWrapStory(scope));
    }
    ui.add_space(16.0);
}

fn wrap_bento_view(
    ui: &mut Ui,
    cx: &mut Cx,
    saved: &crate::app::Saved,
    full: f32,
    pad: f32,
    width: f32,
    summary: &crate::wrap::WrapSummary,
    scope: crate::wrap::WrapScope,
    pal_color: Color32,
    is_light: bool,
) {
    let t_color = if is_light { Color32::from_rgb(24, 28, 36) } else { TEXT };
    let m_color = if is_light { Color32::from_rgb(100, 110, 125) } else { MUTED };

    ui.add_space(10.0);

    // 1. Hero Summary Card (Obsidian Glass + Ambient #1 Cover Backdrop)
    let (hero_row, _) = ui.allocate_exact_size(vec2(full, 156.0), Sense::hover());
    let hero_rect = Rect::from_min_size(pos2(hero_row.left() + pad, hero_row.top()), vec2(width, 152.0));
    if let Some(top_track) = summary.top_tracks.first() {
        if let Some(blur_pic) = cx.art.get(ui.ctx(), &top_track.thumb, 1.0) {
            egui::Image::from_texture((blur_pic.id, hero_rect.size()))
                .corner_radius(16.0)
                .tint(Color32::from_rgba_unmultiplied(120, 120, 130, 56))
                .paint_at(ui, hero_rect);
        }
    }
    ui.painter().rect_filled(hero_rect, 16.0, Color32::from_rgba_unmultiplied(12, 13, 18, 185));
    ui.painter().rect_stroke(hero_rect, 16.0, Stroke::new(1.0_f32, veil(0.10)), StrokeKind::Inside);

    let (_, _, _, _, _, _, persona_title, _) = daypart_summary(&summary.daypart_ms);
    let hl = hero_rect.left() + 26.0;
    ui.painter().text(pos2(hl, hero_rect.top() + 28.0), Align2::LEFT_CENTER, &summary.subtitle.to_uppercase(), bold(11.0), pal_color);
    let duration_txt = crate::wrap::format_listen_duration(summary.total_listen_ms);
    label(ui, pos2(hl, hero_rect.top() + 68.0), Align2::LEFT_CENTER, &duration_txt, bold(44.0), t_color, width * 0.55);
    label(
        ui,
        pos2(hl, hero_rect.bottom() - 32.0),
        Align2::LEFT_CENTER,
        &format!(
            "{} plays · {} songs · {} artists · {} active days · {}",
            summary.total_plays, summary.unique_songs, summary.unique_artists, summary.active_days, persona_title
        ),
        sans(13.0),
        m_color,
        width * 0.72,
    );

    // Discovery vs Comfort badge on right inside hero
    let disc_rect = Rect::from_min_size(pos2(hero_rect.right() - 216.0, hero_rect.top() + 28.0), vec2(190.0, 96.0));
    ui.painter().rect_filled(disc_rect, 12.0, veil(0.05));
    ui.painter().rect_stroke(disc_rect, 12.0, Stroke::new(1.0_f32, veil(0.08)), StrokeKind::Inside);
    ui.painter().text(pos2(disc_rect.left() + 16.0, disc_rect.top() + 22.0), Align2::LEFT_CENTER, "DISCOVERY RATIO", bold(10.0), pal_color);
    ui.painter().text(pos2(disc_rect.left() + 16.0, disc_rect.top() + 52.0), Align2::LEFT_CENTER, format!("{}% fresh", summary.discovery_pct), bold(22.0), t_color);
    label(
        ui,
        pos2(disc_rect.left() + 16.0, disc_rect.bottom() - 18.0),
        Align2::LEFT_CENTER,
        &format!("{} new tracks · {} artists", summary.new_tracks_count, summary.new_artists_count),
        sans(11.0),
        m_color,
        162.0,
    );

    ui.add_space(18.0);

    // 3. #1 Anthem & #1 Artist Highlight Pair
    if let Some(top_track) = summary.top_tracks.first() {
        let pair_w = (width - 18.0) / 2.0;
        let (pair_row, _) = ui.allocate_exact_size(vec2(full, 140.0), Sense::hover());
        let left_card = Rect::from_min_size(pos2(pair_row.left() + pad, pair_row.top()), vec2(pair_w, 136.0));
        let right_card = Rect::from_min_size(pos2(left_card.right() + 18.0, pair_row.top()), vec2(pair_w, 136.0));

        // Left: #1 Anthem
        let ant_resp = ui.interact(left_card, Id::new("wrap-num1-song"), Sense::click());
        let ant_hov = hover_of(ui, &ant_resp);
        ui.painter().rect_filled(left_card, 14.0, veil(0.04 + 0.03 * ant_hov));
        ui.painter().rect_stroke(left_card, 14.0, Stroke::new(1.0_f32, veil(0.08)), StrokeKind::Inside);
        let art_rect = Rect::from_min_size(pos2(left_card.left() + 18.0, left_card.center().y - 46.0), Vec2::splat(92.0));
        artwork(ui, cx.art, &top_track.thumb, art_rect, 10.0);
        if ant_hov > 0.1 {
            ui.painter().rect_filled(art_rect, 10.0, shade(0.4));
            ui.painter().text(art_rect.center(), Align2::CENTER_CENTER, icon::PLAY, glyph(22.0), Color32::WHITE);
        }
        let tx = art_rect.right() + 16.0;
        let tw = pair_w - 142.0;
        ui.painter().text(pos2(tx, left_card.top() + 30.0), Align2::LEFT_CENTER, "#1 ANTHEM", bold(11.0), pal_color);
        label(ui, pos2(tx, left_card.top() + 56.0), Align2::LEFT_CENTER, &top_track.title, bold(18.0), t_color, tw);
        label(ui, pos2(tx, left_card.top() + 80.0), Align2::LEFT_CENTER, &top_track.artist, sans(13.0), m_color, tw);
        let t_mins = (top_track.listen_ms / 60_000).max(1);
        label(ui, pos2(tx, left_card.bottom() - 24.0), Align2::LEFT_CENTER, &format!("{t_mins} min · {} plays", top_track.plays), sans(11.5), m_color, tw);
        if ant_resp.clicked() {
            let items = crate::wrap::top_tracks_as_items(&summary.top_tracks, 25);
            cx.out.push(Action::Play(items, 0));
        }

        // Right: #1 Artist
        ui.painter().rect_filled(right_card, 14.0, veil(0.04));
        ui.painter().rect_stroke(right_card, 14.0, Stroke::new(1.0_f32, veil(0.08)), StrokeKind::Inside);
        if let Some(top_artist) = summary.top_artists.first() {
            let disc_c = pos2(right_card.left() + 64.0, right_card.center().y);
            if !top_artist.thumb.is_empty() {
                rotating_circular_artwork(ui, cx.art, &top_artist.thumb, disc_c, 44.0, 0.0, pal_color);
            } else {
                ui.painter().circle_filled(disc_c, 44.0, veil(0.08));
                ui.painter().text(disc_c, Align2::CENTER_CENTER, icon::USER, glyph(32.0), pal_color);
            }
            let ax = right_card.left() + 126.0;
            let aw = pair_w - 142.0;
            ui.painter().text(pos2(ax, right_card.top() + 30.0), Align2::LEFT_CENTER, "#1 ARTIST", bold(11.0), pal_color);
            label(ui, pos2(ax, right_card.top() + 56.0), Align2::LEFT_CENTER, &top_artist.artist, bold(18.0), t_color, aw);
            let denom = summary.total_listen_ms.max(top_artist.listen_ms).max(1);
            let pct = ((top_artist.listen_ms * 100) / denom).clamp(1, 100);
            let a_mins = (top_artist.listen_ms / 60_000).max(1);
            label(ui, pos2(ax, right_card.top() + 80.0), Align2::LEFT_CENTER, &format!("{pct}% of your listening · {a_mins} min"), sans(13.0), m_color, aw);
            let fav_song = summary
                .top_tracks
                .iter()
                .find(|t| t.artist == top_artist.artist)
                .map(|t| format!("Top track: {}", t.title))
                .unwrap_or_else(|| format!("{} plays", top_artist.plays));
            label(ui, pos2(ax, right_card.bottom() - 24.0), Align2::LEFT_CENTER, &fav_song, sans(11.5), m_color, aw);
        }
        ui.add_space(20.0);
    }

    // 4. 12-Month Evolution Strip (Yearly Wrap mode)
    if let crate::wrap::WrapScope::Year(year) = scope {
        if !summary.monthly_peaks.is_empty() {
            let (ev_head, _) = ui.allocate_exact_size(vec2(full, 28.0), Sense::hover());
            let el = ev_head.left() + pad;
            ui.painter().text(pos2(el + 10.0, ev_head.center().y), Align2::CENTER_CENTER, icon::CHART_BAR, glyph(15.0), pal_color);
            label(ui, pos2(el + 24.0, ev_head.center().y), Align2::LEFT_CENTER, &format!("{year} Monthly Evolution"), bold(18.0), t_color, width);
            ui.add_space(8.0);

            let (ev_row, _) = ui.allocate_exact_size(vec2(full, 152.0), Sense::hover());
            let strip_rect = Rect::from_min_size(pos2(ev_row.left() + pad, ev_row.top()), vec2(width, 148.0));
            ui.painter().rect_filled(strip_rect, 14.0, veil(0.04));
            ui.painter().rect_stroke(strip_rect, 14.0, Stroke::new(1.0_f32, veil(0.08)), StrokeKind::Inside);

            let max_m_ms = summary.monthly_peaks.iter().map(|m| m.listen_ms).max().unwrap_or(1).max(60_000);
            let col_step = (width - 32.0) / 12.0;
            for (idx, peak) in summary.monthly_peaks.iter().enumerate() {
                let cx_m = strip_rect.left() + 16.0 + idx as f32 * col_step + col_step * 0.5;
                let col_rect = Rect::from_center_size(pos2(cx_m, strip_rect.center().y), vec2((col_step - 6.0).max(20.0), 132.0));
                let m_resp = ui.interact(col_rect, Id::new(("yr-evo-col", year, idx)), Sense::click());
                let m_hov = hover_of(ui, &m_resp);

                let base_y = strip_rect.bottom() - 28.0;
                let max_h = 62.0_f32;
                let h = if peak.listen_ms > 0 { ((peak.listen_ms as f32 / max_m_ms as f32) * max_h).max(10.0) } else { 3.0 };
                let bar_w = (col_step * 0.42).clamp(12.0, 28.0);
                let b_rect = Rect::from_min_max(pos2(cx_m - bar_w * 0.5, base_y - h), pos2(cx_m + bar_w * 0.5, base_y));
                let bar_col = if peak.listen_ms > 0 { pal_color.lerp_to_gamma(Color32::WHITE, 0.25 * m_hov) } else { veil(0.08) };
                ui.painter().rect_filled(b_rect, 4.0, bar_col);

                if !peak.thumb.is_empty() && peak.listen_ms > 0 {
                    let mini_art = Rect::from_center_size(pos2(cx_m, strip_rect.top() + 26.0), Vec2::splat(26.0));
                    artwork(ui, cx.art, &peak.thumb, mini_art, 5.0);
                }

                ui.painter().text(
                    pos2(cx_m, strip_rect.bottom() - 12.0),
                    Align2::CENTER_CENTER,
                    crate::wrap::month_short(peak.month),
                    sans(11.0),
                    if peak.listen_ms > 0 { t_color } else { m_color },
                );

                if peak.listen_ms > 0 {
                    let mins = (peak.listen_ms / 60_000).max(1);
                    let tip = if !peak.top_track.is_empty() && !peak.top_artist.is_empty() {
                        format!(
                            "{} {year} · {mins} min · {} plays · Top: {} — {}",
                            crate::wrap::month_name(peak.month),
                            peak.plays,
                            peak.top_track,
                            peak.top_artist
                        )
                    } else if !peak.top_artist.is_empty() {
                        format!(
                            "{} {year} · {mins} min · {} plays · Top: {}",
                            crate::wrap::month_name(peak.month),
                            peak.plays,
                            peak.top_artist
                        )
                    } else {
                        format!("{} {year} · {mins} min · {} plays", crate::wrap::month_name(peak.month), peak.plays)
                    };
                    describe(&m_resp, &tip);
                    if m_resp.clicked() {
                        cx.out.push(Action::SetWrapMonth(year * 100 + peak.month));
                    }
                }
            }
            ui.add_space(22.0);
        }
    }

    draw_metric_cards_row(ui, full, pad, width, summary, pal_color, is_light);
    ui.add_space(24.0);
    draw_top_artists_and_tracks(ui, cx, full, pad, width, summary, pal_color, is_light);
    ui.add_space(24.0);
    draw_top_albums_shelf(ui, cx, full, pad, width, summary, pal_color, is_light);
    draw_daypart_and_heatmap(ui, full, pad, width, summary, pal_color, is_light);
    let _ = saved;
    if summary.total_plays > 0 || summary.total_listen_ms > 0 {
        draw_wrap_footer_cta(
            ui,
            cx,
            full,
            pad,
            width,
            scope,
            &format!("Ready to relive {}?", summary.title),
            pal_color,
            is_light,
        );
    }
    ui.add_space(32.0);
}

fn ease_out_stagger(elapsed: f32, delay: f32, dur: f32) -> f32 {
    let p = ((elapsed - delay) / dur).clamp(0.0, 1.0);
    let inv = 1.0 - p;
    1.0 - inv * inv * inv
}

fn circular_artwork(
    ui: &Ui,
    art: &Art,
    url: &str,
    center: Pos2,
    radius: f32,
    tint: Color32,
    rim: Stroke,
    fallback_icon: &str,
) {
    if !url.is_empty() {
        if let Some(picture) = art.get(ui.ctx(), url, (radius * 2.0).max(24.0)) {
            let segments = 28;
            let mut mesh = egui::Mesh::with_texture(picture.id);
            mesh.vertices.push(egui::epaint::Vertex {
                pos: center,
                uv: pos2(0.5, 0.5),
                color: tint,
            });
            for i in 0..segments {
                let th = i as f32 * std::f32::consts::TAU / segments as f32;
                let (s, c) = th.sin_cos();
                mesh.vertices.push(egui::epaint::Vertex {
                    pos: pos2(center.x + radius * c, center.y + radius * s),
                    uv: pos2(0.5 + 0.5 * c, 0.5 + 0.5 * s),
                    color: tint,
                });
            }
            for i in 1..segments {
                mesh.indices.extend_from_slice(&[0, i as u32, (i + 1) as u32]);
            }
            mesh.indices.extend_from_slice(&[0, segments as u32, 1]);
            ui.painter().add(Shape::mesh(mesh));
            if rim.width > 0.0 {
                ui.painter().circle_stroke(center, radius, rim);
            }
            return;
        }
    }
    let a = tint.a() as f32 / 255.0;
    ui.painter().circle_filled(center, radius, veil(0.08 * a));
    ui.painter().text(
        center,
        Align2::CENTER_CENTER,
        fallback_icon,
        glyph((radius * 0.85).clamp(11.0, 28.0)),
        tint,
    );
    if rim.width > 0.0 {
        ui.painter().circle_stroke(center, radius, rim);
    }
}

fn rotated_artwork_quad(
    ui: &Ui,
    art: &Art,
    url: &str,
    center: Pos2,
    size: f32,
    angle: f32,
    tint: Color32,
    border: Stroke,
) -> bool {
    if url.is_empty() {
        return false;
    }
    let Some(picture) = art.get(ui.ctx(), url, size.max(32.0)) else {
        return false;
    };
    let half = size * 0.5;
    let (sa, ca) = angle.sin_cos();
    let corners = [
        (vec2(-half, -half), pos2(0.0, 0.0)),
        (vec2(half, -half), pos2(1.0, 0.0)),
        (vec2(half, half), pos2(1.0, 1.0)),
        (vec2(-half, half), pos2(0.0, 1.0)),
    ];
    let mut mesh = egui::Mesh::with_texture(picture.id);
    let mut ring = Vec::with_capacity(5);
    for (local, uv) in corners {
        let p = pos2(
            center.x + local.x * ca - local.y * sa,
            center.y + local.x * sa + local.y * ca,
        );
        ring.push(p);
        mesh.vertices.push(egui::epaint::Vertex { pos: p, uv, color: tint });
    }
    mesh.indices.extend_from_slice(&[0, 1, 2, 0, 2, 3]);
    ui.painter().add(Shape::mesh(mesh));
    if border.width > 0.0 {
        ring.push(ring[0]);
        ui.painter().add(Shape::Path(eframe::epaint::PathShape {
            points: ring,
            closed: true,
            fill: Color32::TRANSPARENT,
            stroke: border.into(),
        }));
    }
    true
}

fn paint_vinyl_disc(painter: &Painter, center: Pos2, radius: f32, angle: f32, pal_color: Color32, alpha: f32) {
    let body = Color32::from_rgba_unmultiplied(16, 17, 22, (235.0 * alpha) as u8);
    painter.circle_filled(center, radius, body);
    painter.circle_stroke(center, radius, Stroke::new(1.5_f32, veil(0.22 * alpha)));
    for f in [0.84_f32, 0.68, 0.52] {
        painter.circle_stroke(center, radius * f, Stroke::new(1.0_f32, veil(0.10 * alpha)));
    }
    // Rotating light sheen arc on vinyl
    for k in 0..2 {
        let base_th = angle + k as f32 * std::f32::consts::PI;
        let pts: Vec<Pos2> = (0..=8)
            .map(|s| {
                let th = base_th + s as f32 * 0.09;
                pos2(center.x + radius * 0.76 * th.cos(), center.y + radius * 0.76 * th.sin())
            })
            .collect();
        painter.add(Shape::Path(eframe::epaint::PathShape {
            points: pts,
            closed: false,
            fill: Color32::TRANSPARENT,
            stroke: Stroke::new(2.0_f32, Color32::from_white_alpha((32.0 * alpha) as u8)).into(),
        }));
    }
    // Spinning accent center label
    painter.circle_filled(center, radius * 0.30, pal_color.gamma_multiply(0.92 * alpha));
    let hole_pos = pos2(
        center.x + (radius * 0.16) * (angle * 1.0).cos(),
        center.y + (radius * 0.16) * (angle * 1.0).sin(),
    );
    painter.circle_filled(hole_pos, (radius * 0.05).max(2.0), Color32::from_black_alpha((120.0 * alpha) as u8));
    painter.circle_filled(center, (radius * 0.08).max(3.5), Color32::from_rgb(10, 11, 14));
}

fn paint_harmonic_waves(painter: &Painter, area: Rect, now: f64, pal_color: Color32, bg_tint: Color32) {
    let layers = [
        (0.76_f32, 18.0_f32, 0.011_f32, 0.9_f64, pal_color, 0.16_f32, 1.6_f32),
        (0.81_f32, 24.0_f32, 0.008_f32, -1.2_f64, bg_tint, 0.14_f32, 1.4_f32),
        (0.24_f32, 15.0_f32, 0.010_f32, 0.7_f64, pal_color, 0.11_f32, 1.2_f32),
    ];
    let steps = 48usize;
    for (y_frac, amp, freq, spd, col, alpha, thick) in layers {
        let base_y = area.top() + area.height() * y_frac;
        let pts: Vec<Pos2> = (0..=steps)
            .map(|i| {
                let u = i as f32 / steps as f32;
                let x = area.left() + area.width() * u;
                let phase = x * freq + now as f32 * spd as f32;
                let envelope = (u * std::f32::consts::PI).sin();
                let y = base_y + (phase.sin() + 0.45 * (phase * 1.8).cos()) * amp * (0.45 + 0.55 * envelope);
                pos2(x, y)
            })
            .collect();
        painter.add(Shape::Path(eframe::epaint::PathShape {
            points: pts,
            closed: false,
            fill: Color32::TRANSPARENT,
            stroke: Stroke::new(thick, col.gamma_multiply(alpha)).into(),
        }));
    }
}

fn paint_floating_music_icons(
    painter: &Painter,
    area: Rect,
    now: f64,
    pal_color: Color32,
    bg_tint: Color32,
    celebration: bool,
) {
    let sprites: [(&str, bool, f32, f32, f32, f32, f32); 14] = [
        (icon::MUSIC_NOTES, false, 0.09, 0.22, 20.0, 0.52, 0.22),
        (icon::SPARKLE, true, 0.16, 0.72, 18.0, 0.75, 0.24),
        (icon::VINYL_RECORD, false, 0.89, 0.20, 24.0, 0.44, 0.20),
        (icon::HEADPHONES, false, 0.84, 0.78, 20.0, 0.58, 0.20),
        (icon::STAR_FOUR, true, 0.23, 0.18, 14.0, 0.90, 0.22),
        (icon::HEART, true, 0.78, 0.34, 16.0, 0.66, 0.20),
        (icon::MUSIC_NOTE, false, 0.12, 0.48, 22.0, 0.62, 0.21),
        (icon::SHOOTING_STAR, false, 0.91, 0.52, 20.0, 0.48, 0.20),
        (icon::WAVEFORM, false, 0.26, 0.86, 18.0, 0.56, 0.18),
        (icon::DISC, false, 0.74, 0.86, 19.0, 0.50, 0.18),
        (icon::CROWN, true, 0.07, 0.80, 17.0, 0.42, 0.18),
        (icon::MICROPHONE_STAGE, false, 0.93, 0.36, 18.0, 0.47, 0.18),
        (icon::PLANET, false, 0.06, 0.34, 18.0, 0.39, 0.16),
        (icon::SPARKLE, true, 0.77, 0.15, 15.0, 0.82, 0.22),
    ];
    for (i, (sym, use_solid, nx, ny, sz, spd, base_alpha)) in sprites.iter().enumerate() {
        let t = now as f32 * *spd + i as f32 * 1.13;
        let dx = t.cos() * 18.0 + (t * 0.5).sin() * 8.0;
        let dy = if celebration {
            let rise = ((now as f32 * 0.11 * *spd + i as f32 * 0.17).fract()) * area.height();
            let y_base = area.bottom() - rise;
            let x_sway = area.left() + area.width() * *nx + t.sin() * 26.0;
            let p = pos2(x_sway, y_base);
            let fade = ((1.0 - (y_base - area.top()) / area.height().max(1.0)).sin()).abs().clamp(0.15, 1.0);
            let sym_use = if i % 3 == 0 { icon::CONFETTI } else if i % 4 == 1 { icon::STAR } else { sym };
            let col = if i % 2 == 0 { pal_color } else { bg_tint }.gamma_multiply(*base_alpha * 1.35 * fade);
            let font = if *use_solid { solid(*sz) } else { glyph(*sz) };
            painter.text(p, Align2::CENTER_CENTER, sym_use, font, col);
            continue;
        } else {
            t.sin() * 16.0
        };
        let p = pos2(area.left() + area.width() * *nx + dx, area.top() + area.height() * *ny + dy);
        let pulse = 0.70 + 0.30 * (now as f32 * 1.5 + i as f32).sin();
        let col = if i % 2 == 0 { pal_color } else { bg_tint }.gamma_multiply(*base_alpha * pulse);
        let font = if *use_solid { solid(*sz * (0.94 + 0.08 * pulse)) } else { glyph(*sz * (0.94 + 0.08 * pulse)) };
        painter.text(p, Align2::CENTER_CENTER, sym, font, col);
    }
}

#[derive(Clone, Copy)]
enum WrapFrameKind {
    Polaroid,
    VinylSleeve,
    CirclePortrait,
    GlassTile,
}

fn rotated_quad_points(center: Pos2, size: Vec2, angle: f32) -> Vec<Pos2> {
    let hx = size.x * 0.5;
    let hy = size.y * 0.5;
    let (sa, ca) = angle.sin_cos();
    [vec2(-hx, -hy), vec2(hx, -hy), vec2(hx, hy), vec2(-hx, hy)]
        .into_iter()
        .map(|v| pos2(center.x + v.x * ca - v.y * sa, center.y + v.x * sa + v.y * ca))
        .collect()
}

fn paint_rotated_rect(painter: &Painter, center: Pos2, size: Vec2, angle: f32, fill: Color32, stroke: Stroke) {
    let pts = rotated_quad_points(center, size, angle);
    painter.add(Shape::convex_polygon(pts, fill, stroke));
}

fn draw_framed_artwork(
    ui: &Ui,
    art: &Art,
    url: &str,
    center: Pos2,
    size: f32,
    angle: f32,
    kind: WrapFrameKind,
    pal_color: Color32,
    alpha: f32,
    spin_t: f32,
) {
    let a = alpha.clamp(0.0, 1.0);
    if a <= 0.01 {
        return;
    }
    let tint = Color32::from_rgba_unmultiplied(255, 255, 255, (255.0 * a) as u8);
    match kind {
        WrapFrameKind::CirclePortrait => {
            let rad = size * 0.5;
            ui.painter().circle_filled(center, rad + 4.0, pal_color.gamma_multiply(0.10 * a));
            circular_artwork(
                ui,
                art,
                url,
                center,
                rad,
                tint,
                Stroke::new(1.5_f32, pal_color.gamma_multiply(0.45 * a)),
                icon::MUSIC_NOTE,
            );
            ui.painter().circle_stroke(center, rad + 4.0, Stroke::new(1.0_f32, veil(0.12 * a)));
        }
        WrapFrameKind::Polaroid => {
            let mat_w = size + 14.0;
            let mat_h = size + 26.0;
            let mat_center = pos2(center.x - angle.sin() * 5.0, center.y + angle.cos() * 5.0);
            paint_rotated_rect(
                ui.painter(),
                mat_center + vec2(3.0, 5.0),
                vec2(mat_w, mat_h),
                angle,
                Color32::from_black_alpha((95.0 * a) as u8),
                Stroke::NONE,
            );
            paint_rotated_rect(
                ui.painter(),
                mat_center,
                vec2(mat_w, mat_h),
                angle,
                Color32::from_rgba_unmultiplied(26, 28, 36, (235.0 * a) as u8),
                Stroke::new(1.0_f32, veil(0.22 * a)),
            );
            if !rotated_artwork_quad(ui, art, url, center, size, angle, tint, Stroke::new(1.0_f32, veil(0.16 * a))) {
                paint_rotated_rect(
                    ui.painter(),
                    center,
                    Vec2::splat(size),
                    angle,
                    veil(0.08 * a),
                    Stroke::new(1.0_f32, pal_color.gamma_multiply(0.25 * a)),
                );
                ui.painter().text(center, Align2::CENTER_CENTER, icon::MUSIC_NOTES, glyph((size * 0.36).clamp(14.0, 26.0)), pal_color.gamma_multiply(0.65 * a));
            }
        }
        WrapFrameKind::VinylSleeve => {
            let vinyl_off = size * 0.34;
            paint_vinyl_disc(
                ui.painter(),
                center + vec2(vinyl_off, 0.0),
                size * 0.45,
                spin_t,
                pal_color,
                a,
            );
            paint_rotated_rect(
                ui.painter(),
                center + vec2(2.0, 4.0),
                Vec2::splat(size),
                angle,
                Color32::from_black_alpha((100.0 * a) as u8),
                Stroke::NONE,
            );
            if !rotated_artwork_quad(ui, art, url, center, size, angle, tint, Stroke::new(1.2_f32, veil(0.24 * a))) {
                paint_rotated_rect(
                    ui.painter(),
                    center,
                    Vec2::splat(size),
                    angle,
                    Color32::from_rgba_unmultiplied(22, 24, 32, (230.0 * a) as u8),
                    Stroke::new(1.2_f32, pal_color.gamma_multiply(0.35 * a)),
                );
                ui.painter().text(center, Align2::CENTER_CENTER, icon::VINYL_RECORD, solid((size * 0.36).clamp(14.0, 26.0)), pal_color.gamma_multiply(0.75 * a));
            }
        }
        WrapFrameKind::GlassTile => {
            paint_rotated_rect(
                ui.painter(),
                center + vec2(0.0, 4.0),
                Vec2::splat(size + 6.0),
                angle,
                pal_color.gamma_multiply(0.09 * a),
                Stroke::NONE,
            );
            if !rotated_artwork_quad(ui, art, url, center, size, angle, tint, Stroke::new(1.2_f32, pal_color.gamma_multiply(0.40 * a))) {
                paint_rotated_rect(
                    ui.painter(),
                    center,
                    Vec2::splat(size),
                    angle,
                    veil(0.07 * a),
                    Stroke::new(1.0_f32, pal_color.gamma_multiply(0.30 * a)),
                );
                ui.painter().text(center, Align2::CENTER_CENTER, icon::DISC, glyph((size * 0.36).clamp(14.0, 26.0)), pal_color.gamma_multiply(0.70 * a));
            }
        }
    }
}

fn paint_icon_kicker(
    painter: &Painter,
    center: Pos2,
    sym_left: &str,
    title: &str,
    sym_right: Option<&str>,
    pal_color: Color32,
    alpha: f32,
) {
    let col = pal_color.gamma_multiply(alpha);
    let g_left = painter.layout_no_wrap(sym_left.to_string(), solid(13.0), col);
    let g_txt = painter.layout_no_wrap(title.to_string(), bold(12.0), col);
    let g_right = sym_right.map(|s| painter.layout_no_wrap(s.to_string(), solid(13.0), col));
    let gap = 7.0;
    let total_w = g_left.rect.width()
        + gap
        + g_txt.rect.width()
        + g_right.as_ref().map(|g| gap + g.rect.width()).unwrap_or(0.0);
    let mut x = center.x - total_w * 0.5;
    let lw = g_left.rect.width();
    let lh = g_left.rect.height();
    painter.galley(pos2(x, center.y - lh * 0.5), g_left, col);
    x += lw + gap;
    let tw = g_txt.rect.width();
    let th = g_txt.rect.height();
    painter.galley(pos2(x, center.y - th * 0.5), g_txt, col);
    x += tw + gap;
    if let Some(gr) = g_right {
        let rh = gr.rect.height();
        painter.galley(pos2(x, center.y - rh * 0.5), gr, col);
    }
}

fn collect_wrap_artwork_urls(summary: &crate::wrap::WrapSummary) -> Vec<String> {
    let mut urls: Vec<String> = Vec::new();
    let mut push_unique = |u: &str| {
        if !u.is_empty() && !urls.iter().any(|existing| existing == u) && urls.len() < 16 {
            urls.push(u.to_string());
        }
    };
    for t in &summary.top_tracks {
        push_unique(&t.thumb);
    }
    for a in &summary.top_artists {
        push_unique(&a.thumb);
    }
    for al in &summary.top_albums {
        push_unique(&al.thumb);
    }
    urls
}

fn paint_wrap_living_stage(
    ui: &Ui,
    area: Rect,
    app: &App,
    summary: &crate::wrap::WrapSummary,
    slide: usize,
    now: f64,
    pal_color: Color32,
    base_color: Color32,
) -> Color32 {
    let urls = collect_wrap_artwork_urls(summary);
    let focal_url = match slide {
        3 => summary
            .top_artists
            .first()
            .filter(|a| !a.thumb.is_empty())
            .map(|a| a.thumb.as_str())
            .or_else(|| urls.first().map(|s| s.as_str())),
        4 => summary
            .top_albums
            .first()
            .filter(|a| !a.thumb.is_empty())
            .map(|a| a.thumb.as_str())
            .or_else(|| urls.get(1).or_else(|| urls.first()).map(|s| s.as_str())),
        _ => urls.first().map(|s| s.as_str()),
    };

    let mut bg_tint = pal_color;
    if let Some(url) = focal_url {
        if let Some(blur) = app.art.get(ui.ctx(), url, 1.0) {
            let side = area.width().max(area.height()) * (1.10 + 0.045 * (now * 0.35).sin() as f32);
            let drift = vec2((now * 0.27).cos() as f32 * 28.0, (now * 0.19).sin() as f32 * 20.0);
            let fill = Rect::from_center_size(area.center() + drift, Vec2::splat(side));
            egui::Image::from_texture((blur.id, fill.size()))
                .tint(Color32::from_gray(86))
                .paint_at(ui, fill);
            bg_tint = blur.tint;
        }
    }
    wash(ui.painter(), area, Color32::from_black_alpha(126), base_color.gamma_multiply(0.92));

    // Kinetic glowing color auroras
    let orb1_c = pos2(
        area.center().x - area.width() * 0.26 + (now * 0.42).cos() as f32 * 52.0,
        area.center().y - area.height() * 0.18 + (now * 0.33).sin() as f32 * 36.0,
    );
    let orb2_c = pos2(
        area.center().x + area.width() * 0.26 + (now * 0.37).sin() as f32 * 54.0,
        area.center().y + area.height() * 0.22 + (now * 0.29).cos() as f32 * 38.0,
    );
    for r_mul in [1.0_f32, 0.65, 0.38] {
        ui.painter().circle_filled(orb1_c, 200.0 * r_mul, pal_color.gamma_multiply(0.065 / r_mul));
        ui.painter().circle_filled(orb2_c, 180.0 * r_mul, bg_tint.gamma_multiply(0.055 / r_mul));
    }

    // Rich multi-framed floating album & artist gallery across viewport periphery
    if !urls.is_empty() {
        let gallery: [(f32, f32, f32, f32, WrapFrameKind, f32); 10] = [
            (0.08, 0.20, 112.0, -0.18, WrapFrameKind::Polaroid, 0.24),
            (0.91, 0.21, 108.0, 0.16, WrapFrameKind::VinylSleeve, 0.23),
            (0.09, 0.78, 104.0, 0.14, WrapFrameKind::CirclePortrait, 0.22),
            (0.91, 0.77, 110.0, -0.15, WrapFrameKind::Polaroid, 0.23),
            (0.17, 0.46, 66.0, -0.10, WrapFrameKind::GlassTile, 0.18),
            (0.84, 0.48, 72.0, 0.12, WrapFrameKind::CirclePortrait, 0.20),
            (0.24, 0.15, 58.0, 0.22, WrapFrameKind::CirclePortrait, 0.18),
            (0.76, 0.16, 62.0, -0.20, WrapFrameKind::GlassTile, 0.18),
            (0.23, 0.85, 68.0, -0.16, WrapFrameKind::GlassTile, 0.17),
            (0.77, 0.84, 60.0, 0.15, WrapFrameKind::CirclePortrait, 0.19),
        ];
        for (idx, (nx, ny, sz, base_rot, kind, alpha)) in gallery.iter().enumerate() {
            let url = &urls[(idx + slide * 2) % urls.len()];
            let t = now as f32 * (0.26 + idx as f32 * 0.04) + idx as f32 * 1.35;
            let c = pos2(
                area.left() + area.width() * *nx + t.cos() * 14.0,
                area.top() + area.height() * *ny + t.sin() * 16.0,
            );
            let wobble = *base_rot + (t * 0.55).sin() * 0.05;
            draw_framed_artwork(ui, &app.art, url, c, *sz, wobble, *kind, pal_color, *alpha, now as f32 * 0.7);
        }
    }

    // Sweeping vector waveform ribbons + drifting vector music icons
    paint_harmonic_waves(ui.painter(), area, now, pal_color, bg_tint);
    paint_floating_music_icons(ui.painter(), area, now, pal_color, bg_tint, slide >= 5);

    bg_tint
}

#[derive(Clone, Copy)]
struct WrapPlaybackState {
    slide: usize,
    paused: bool,
    progress_secs: f32,
    last_t: f64,
}

fn paint_circular_wave_halo(painter: &Painter, center: Pos2, now: f64, e_head: f32, pal_color: Color32, bg_tint: Color32) {
    let t = now as f32;
    // Soft expanding breath ripples
    for ring_idx in 0..3 {
        let phase = ((now * 0.42 + ring_idx as f64 * 0.33).fract()) as f32;
        let r = 110.0 + phase * 115.0;
        let a = (1.0 - phase) * 0.14 * e_head;
        painter.circle_stroke(center, r, Stroke::new(1.2_f32, pal_color.gamma_multiply(a)));
    }

    // Two layered fluid polar soundwave ribbons around center
    let layers = [
        (146.0_f32, 6.5_f32, 4.0_f32, 2.5_f32, 2.1_f32, 1.0_f32, pal_color, 0.48_f32, 0.055_f32, 2.0_f32),
        (164.0_f32, 5.5_f32, 3.8_f32, 2.2_f32, -1.7_f32, -1.0_f32, bg_tint, 0.32_f32, 0.025_f32, 1.4_f32),
    ];
    let steps = 96usize;
    for (r_base, a1, a2, a3, spd, dir, col, stroke_a, fill_a, thick) in layers {
        let mut pts = Vec::with_capacity(steps);
        for s in 0..steps {
            let th = s as f32 * std::f32::consts::TAU / steps as f32;
            let wave = a1 * (5.0 * th + t * spd).sin()
                + a2 * (3.0 * th - t * spd * 0.78 * dir).cos()
                + a3 * (8.0 * th + t * spd * 1.4).sin();
            let r = (r_base + wave) * (0.86 + 0.14 * e_head);
            pts.push(pos2(center.x + r * th.cos(), center.y + r * th.sin()));
        }
        painter.add(Shape::Path(eframe::epaint::PathShape {
            points: pts,
            closed: true,
            fill: col.gamma_multiply(fill_a * e_head),
            stroke: Stroke::new(thick, col.gamma_multiply(stroke_a * e_head)).into(),
        }));
    }
}

fn wrap_story_stage(app: &App, ui: &mut Ui, story: &crate::wrap::WrapStoryState, out: &mut Vec<Action>) -> Color32 {
    let area = ui.max_rect();
    let pal_color = app.saved.theme_palette.color();
    let base_color = app.saved.theme_base.color();
    let now_secs = crate::wrap::unix_secs_now();
    let offset_secs = crate::wrap::local_utc_offset_secs();
    let summary = crate::wrap::compute_wrap_summary(&app.saved, story.scope, now_secs, offset_secs);

    let now = ui.input(|i| i.time);
    ui.ctx().request_repaint_after(Duration::from_millis(16));

    const SLIDE_AUTO_SECS: f32 = 8.5;
    let pointer_down = ui.input(|i| i.pointer.any_down());

    // Stateful playback & smooth entrance clock (supports Pause / Resume)
    let pb_id = Id::new("wrap-story-playback-state");
    let mut pb = ui
        .data(|d| d.get_temp::<WrapPlaybackState>(pb_id))
        .unwrap_or(WrapPlaybackState {
            slide: story.slide,
            paused: false,
            progress_secs: 0.0,
            last_t: now,
        });
    if pb.slide != story.slide {
        pb.slide = story.slide;
        pb.progress_secs = 0.0;
        pb.last_t = now;
    }

    let anim_id = Id::new("wrap-story-slide-clock");
    let (prev_slide, started_at) = ui.data(|d| d.get_temp::<(usize, f64)>(anim_id)).unwrap_or((story.slide, now));
    let slide_start = if prev_slide != story.slide { now } else { started_at };
    if prev_slide != story.slide || started_at == now {
        ui.data_mut(|d| d.insert_temp(anim_id, (story.slide, now)));
    }
    let elapsed = (now - slide_start).max(0.0) as f32;

    // Keyboard controls inside Story Deck
    if ui.input(|i| i.key_pressed(Key::Escape)) {
        out.push(Action::CloseWrapStory);
    } else if ui.input(|i| i.key_pressed(Key::Space) || i.key_pressed(Key::P)) {
        pb.paused = !pb.paused;
    } else if ui.input(|i| i.key_pressed(Key::ArrowRight)) {
        out.push(Action::WrapStorySlide(1));
    } else if ui.input(|i| i.key_pressed(Key::ArrowLeft)) {
        out.push(Action::WrapStorySlide(-1));
    }

    let dt = (now - pb.last_t).clamp(0.0, 0.1) as f32;
    pb.last_t = now;
    if story.slide < 5 && !pb.paused && !pointer_down {
        pb.progress_secs += dt;
    }

    let bg_tint = paint_wrap_living_stage(ui, area, app, &summary, story.slide, now, pal_color, base_color);

    // Top bar: [<] [ 6 status segments ] [>]  [2 / 6]  [Pause/Resume]  [Close]
    let stage_w = (area.width() - 120.0).clamp(520.0, 920.0);
    let top_rect = Rect::from_center_size(pos2(area.center().x, area.top() + 36.0), vec2(stage_w, 34.0));

    let prev_rect = Rect::from_center_size(pos2(top_rect.left() + 16.0, top_rect.center().y), Vec2::splat(28.0));
    if story.slide > 0 {
        if icon_button(ui, prev_rect, Id::new("story-top-prev"), icon::CARET_LEFT, solid(16.0), Color32::WHITE, "Previous slide").clicked() {
            out.push(Action::WrapStorySlide(-1));
        }
    } else {
        ui.painter().text(prev_rect.center(), Align2::CENTER_CENTER, icon::CARET_LEFT, solid(16.0), FAINT.gamma_multiply(0.35));
    }

    let close_rect = Rect::from_center_size(pos2(top_rect.right() - 16.0, top_rect.center().y), Vec2::splat(30.0));
    if icon_button(ui, close_rect, Id::new("story-close-btn"), icon::X, glyph(18.0), Color32::WHITE, "Exit Wrap (Esc)").clicked() {
        out.push(Action::CloseWrapStory);
    }

    let pause_rect = Rect::from_center_size(pos2(top_rect.right() - 52.0, top_rect.center().y), Vec2::splat(30.0));
    if story.slide < 5 {
        let (p_icon, p_col, p_hint) = if pb.paused {
            ui.painter().circle_filled(pause_rect.center(), 14.0, pal_color.gamma_multiply(0.22));
            (icon::PLAY, pal_color, "Resume Wrap (Space)")
        } else {
            (icon::PAUSE, Color32::WHITE, "Pause Wrap (Space)")
        };
        if icon_button(ui, pause_rect, Id::new("story-pause-btn"), p_icon, solid(15.0), p_col, p_hint).clicked() {
            pb.paused = !pb.paused;
        }
    }

    let count_pos = pos2(top_rect.right() - 94.0, top_rect.center().y);
    ui.painter().text(count_pos, Align2::CENTER_CENTER, &format!("{} / 6", story.slide + 1), medium(12.0), MUTED);

    let next_rect = Rect::from_center_size(pos2(top_rect.right() - 134.0, top_rect.center().y), Vec2::splat(28.0));
    if story.slide < 5 {
        if icon_button(ui, next_rect, Id::new("story-top-next"), icon::CARET_RIGHT, solid(16.0), Color32::WHITE, "Next slide").clicked() {
            out.push(Action::WrapStorySlide(1));
        }
    } else {
        ui.painter().text(next_rect.center(), Align2::CENTER_CENTER, icon::CARET_RIGHT, solid(16.0), FAINT.gamma_multiply(0.35));
    }

    let segs_left = prev_rect.right() + 10.0;
    let segs_right = next_rect.left() - 10.0;
    let seg_gap = 8.0;
    let seg_w = ((segs_right - segs_left) - 5.0 * seg_gap) / 6.0;
    let seg_frac = (pb.progress_secs / SLIDE_AUTO_SECS).clamp(0.0, 1.0);

    for s in 0..6 {
        let sx = segs_left + s as f32 * (seg_w + seg_gap);
        let seg_rect = Rect::from_min_size(pos2(sx, top_rect.center().y - 2.0), vec2(seg_w, 4.0));
        ui.painter().rect_filled(seg_rect, 2.0, veil(0.20));
        if s < story.slide {
            ui.painter().rect_filled(seg_rect, 2.0, pal_color);
        } else if s == story.slide {
            let fill_w = if story.slide == 5 { seg_w } else { seg_w * seg_frac };
            ui.painter().rect_filled(Rect::from_min_size(seg_rect.min, vec2(fill_w.max(2.0), 4.0)), 2.0, pal_color);
        }
        let click_r = ui.interact(seg_rect.expand2(vec2(0.0, 10.0)), Id::new(("story-seg", s)), Sense::click());
        if click_r.clicked() {
            out.push(Action::WrapStorySlide(s as isize - story.slide as isize));
        }
    }
    if story.slide < 5 && !pb.paused && pb.progress_secs >= SLIDE_AUTO_SECS && !pointer_down {
        out.push(Action::WrapStorySlide(1));
    }

    let card_h = (area.height() - 118.0).clamp(420.0, 640.0);
    let card = Rect::from_center_size(pos2(area.center().x, area.center().y + 10.0), vec2(stage_w, card_h));
    let (_, _, _, _, _, _, persona_title, persona_desc) = daypart_summary(&summary.daypart_ms);

    match story.slide {
        0 => {
            // Slide 1: The Pulse — Circular fluid wave halo + varied-frame orbiting artworks
            let e_head = ease_out_stagger(elapsed, 0.0, 0.45);
            let e_num = ease_out_stagger(elapsed, 0.08, 0.90);
            let e_sub = ease_out_stagger(elapsed, 0.25, 0.45);

            let pulse_c = pos2(card.center().x, card.center().y - 46.0);
            paint_circular_wave_halo(ui.painter(), pulse_c, now, e_head, pal_color, bg_tint);

            // Orbiting multi-framed artworks gliding cleanly around the circular wave (never crossing center text)
            let urls = collect_wrap_artwork_urls(&summary);
            if !urls.is_empty() {
                let orbit_specs: [(f32, WrapFrameKind); 6] = [
                    (46.0, WrapFrameKind::CirclePortrait),
                    (52.0, WrapFrameKind::Polaroid),
                    (42.0, WrapFrameKind::GlassTile),
                    (50.0, WrapFrameKind::VinylSleeve),
                    (44.0, WrapFrameKind::CirclePortrait),
                    (48.0, WrapFrameKind::Polaroid),
                ];
                let sub_y = card.center().y + 22.0;
                for (idx, (sz, kind)) in orbit_specs.iter().enumerate() {
                    let th = now as f32 * 0.24 + idx as f32 * (std::f32::consts::TAU / orbit_specs.len() as f32);
                    let ox = pulse_c.x + 216.0 * th.cos();
                    let mut oy = pulse_c.y + 114.0 * th.sin();
                    // Keep the center subtitle band ("13 qualified plays · ...") completely clear
                    if (ox - card.center().x).abs() < 208.0 && (oy - sub_y).abs() < 34.0 {
                        let push = (34.0 - (oy - sub_y).abs()) / 34.0;
                        if oy >= sub_y {
                            oy += push * 26.0;
                        } else {
                            oy -= push * 28.0;
                        }
                    }
                    let url = &urls[idx % urls.len()];
                    let tilt = 0.16 * th.sin();
                    draw_framed_artwork(
                        ui,
                        &app.art,
                        url,
                        pos2(ox, oy),
                        *sz * (0.85 + 0.15 * e_head),
                        tilt,
                        *kind,
                        pal_color,
                        0.92 * e_head,
                        now as f32 * 1.1,
                    );
                }
            }

            let y_h = (1.0 - e_head) * 20.0;
            paint_icon_kicker(ui.painter(), pos2(card.center().x, card.top() + 34.0 + y_h), icon::WAVEFORM, "YOUR PULSE", None, pal_color, e_head);
            ui.painter().text(pos2(card.center().x, card.top() + 68.0 + y_h), Align2::CENTER_CENTER, &summary.title, bold(34.0), Color32::WHITE.gamma_multiply(e_head));

            let anim_ms = (summary.total_listen_ms as f64 * e_num as f64).round() as u64;
            let dur = crate::wrap::format_listen_duration(anim_ms);
            ui.painter().text(pos2(card.center().x, pulse_c.y + (1.0 - e_num) * 18.0), Align2::CENTER_CENTER, &dur, bold(70.0), Color32::WHITE.gamma_multiply(e_head));

            let anim_plays = (summary.total_plays as f32 * e_num).round() as u32;
            let anim_songs = (summary.unique_songs as f32 * e_num).round() as usize;
            let anim_artists = (summary.unique_artists as f32 * e_num).round() as usize;
            ui.painter().text(
                pos2(card.center().x, card.center().y + 22.0 + (1.0 - e_sub) * 14.0),
                Align2::CENTER_CENTER,
                &format!("{anim_plays} qualified plays · {anim_songs} songs · {anim_artists} artists"),
                sans(15.5),
                MUTED.gamma_multiply(e_sub),
            );

            let sub_tiles = [
                (icon::CALENDAR_CHECK, "Active days", summary.active_days.to_string()),
                (icon::FIRE, "Longest streak", format!("{} days", summary.longest_streak_days)),
                (icon::STAR_FOUR, "Busiest day", summary.busiest_weekday.clone()),
                (icon::CLOCK, "Peak hour", summary.busiest_hour_label.clone()),
            ];
            let tw = (card.width() - 72.0) / 4.0;
            for (i, (sym, k, v)) in sub_tiles.iter().enumerate() {
                let et = ease_out_stagger(elapsed, 0.18 + i as f32 * 0.09, 0.45);
                let dy = (1.0 - et) * 26.0;
                let r = Rect::from_min_size(pos2(card.left() + 24.0 + i as f32 * (tw + 8.0), card.bottom() - 144.0 + dy), vec2(tw, 88.0));
                ui.painter().rect_filled(r, 14.0, veil(0.07 * et));
                ui.painter().rect_stroke(r, 14.0, Stroke::new(1.0_f32, veil(0.12 * et)), StrokeKind::Inside);

                let g_sym = ui.painter().layout_no_wrap(sym.to_string(), solid(13.0), pal_color.gamma_multiply(et));
                let g_lbl = ui.painter().layout_no_wrap(k.to_string(), sans(11.5), MUTED.gamma_multiply(et));
                let lw = g_sym.rect.width() + 6.0 + g_lbl.rect.width();
                let lx = r.center().x - lw * 0.5;
                let sw = g_sym.rect.width();
                let sh = g_sym.rect.height();
                let th = g_lbl.rect.height();
                ui.painter().galley(pos2(lx, r.top() + 24.0 - sh * 0.5), g_sym, pal_color.gamma_multiply(et));
                ui.painter().galley(pos2(lx + sw + 6.0, r.top() + 24.0 - th * 0.5), g_lbl, MUTED.gamma_multiply(et));
                ui.painter().text(pos2(r.center().x, r.top() + 55.0), Align2::CENTER_CENTER, v, bold(16.0), Color32::WHITE.gamma_multiply(et));
            }
            let ep = ease_out_stagger(elapsed, 0.50, 0.45);
            paint_icon_kicker(
                ui.painter(),
                pos2(card.center().x, card.bottom() - 26.0),
                icon::SPARKLE,
                &format!("{persona_title} — {persona_desc}"),
                None,
                pal_color,
                ep,
            );
        }
        1 => {
            // Slide 2: The Obsession (#1 Track) — Vinyl LP slide-out, symmetric vector spectrum & orbiting music notes
            let e1 = ease_out_stagger(elapsed, 0.0, 0.55);
            let e2 = ease_out_stagger(elapsed, 0.16, 0.50);
            paint_icon_kicker(ui.painter(), pos2(card.center().x, card.top() + 36.0 + (1.0 - e1) * 16.0), icon::CROWN, "YOUR #1 OBSESSION", None, pal_color, e1);
            if let Some(top) = summary.top_tracks.first() {
                let float_y = (now * 1.6).sin() as f32 * 5.0;
                let art_center = pos2(card.center().x - 26.0 * e1, card.center().y - 66.0 + float_y + (1.0 - e1) * 24.0);
                let vinyl_c = pos2(art_center.x + 88.0 * e1, art_center.y);
                paint_vinyl_disc(ui.painter(), vinyl_c, 92.0 * (0.88 + 0.12 * e1), now as f32 * 1.15, pal_color, e1);

                for side in [-1.0_f32, 1.0_f32] {
                    for b in 0..8 {
                        let bx = card.center().x + side * (162.0 + b as f32 * 10.0);
                        let amp = (8.0 + 26.0 * ((now * 5.2 + b as f64 * 0.7).sin().abs() as f32)) * (1.0 - b as f32 * 0.08) * e2;
                        let br = Rect::from_center_size(pos2(bx, art_center.y), vec2(4.0, amp));
                        ui.painter().rect_filled(br, 2.0, pal_color.gamma_multiply(0.55 * e2));
                    }
                }

                let halo_r = 122.0 + ((now * 2.2).sin() as f32 * 7.0);
                ui.painter().circle_filled(art_center, halo_r, pal_color.gamma_multiply(0.11 * e1));
                let art_size = 204.0 * (0.90 + 0.10 * e1);
                let art_r = Rect::from_center_size(art_center, Vec2::splat(art_size));
                artwork(ui, &app.art, &top.thumb, art_r, 16.0);
                ui.painter().rect_stroke(art_r, 16.0, Stroke::new(1.2_f32, veil(0.18 * e1)), StrokeKind::Inside);

                for k in 0..4 {
                    let th = now as f32 * 0.8 + k as f32 * std::f32::consts::FRAC_PI_2;
                    let np = pos2(art_center.x + 148.0 * th.cos(), art_center.y + 114.0 * th.sin());
                    let sym = if k % 2 == 0 { icon::MUSIC_NOTE } else { icon::SPARKLE };
                    ui.painter().text(np, Align2::CENTER_CENTER, sym, solid(15.0), pal_color.gamma_multiply(0.50 * e2));
                }

                let bars_y = art_r.bottom() + 20.0;
                for b in 0..14 {
                    let bx = card.center().x + (b as f32 - 6.5) * 9.0;
                    let amp = if app.playing() {
                        4.0 + 12.0 * ((now * 6.0 + b as f64 * 0.75).sin().abs() as f32)
                    } else {
                        4.0 + 5.0 * ((now * 3.0 + b as f64 * 0.6).sin().abs() as f32)
                    } * e2;
                    let br = Rect::from_center_size(pos2(bx, bars_y), vec2(4.0, amp));
                    ui.painter().rect_filled(br, 2.0, pal_color.gamma_multiply(0.85 * e2));
                }

                let ty = bars_y + 24.0 + (1.0 - e2) * 16.0;
                label(ui, pos2(card.center().x, ty), Align2::CENTER_CENTER, &top.title, bold(27.0), Color32::WHITE.gamma_multiply(e2), card.width() - 80.0);
                label(ui, pos2(card.center().x, ty + 30.0), Align2::CENTER_CENTER, &top.artist, sans(15.5), MUTED.gamma_multiply(e2), card.width() - 80.0);
                let mins = ((top.listen_ms / 60_000).max(1) as f32 * e2).round().max(1.0) as u64;
                let plays = (top.plays as f32 * e2).round().max(1.0) as u32;
                paint_icon_kicker(
                    ui.painter(),
                    pos2(card.center().x, ty + 62.0),
                    icon::HEART,
                    &format!("Played {plays} times · {mins} minutes together"),
                    None,
                    pal_color,
                    e2,
                );
                let p_rect = Rect::from_center_size(pos2(card.center().x, card.bottom() - 26.0), vec2(150.0, 32.0));
                if stats_pill_button(ui, p_rect, Id::new("story-play-anthem"), Some(icon::PLAY), "Play Anthem", true, pal_color, false).clicked() {
                    let items = crate::wrap::top_tracks_as_items(&summary.top_tracks, 25);
                    out.push(Action::Play(items, 0));
                }
            } else {
                ui.painter().text(card.center(), Align2::CENTER_CENTER, "No tracks recorded in this period yet.", sans(15.0), MUTED);
            }
        }
        2 => {
            // Slide 3: Top 5 Anthems — Trophy/music vector accents + staggered artwork rows + live #1 EQ
            let eh = ease_out_stagger(elapsed, 0.0, 0.40);
            paint_icon_kicker(ui.painter(), pos2(card.center().x, card.top() + 34.0), icon::TROPHY, "TOP 5 ANTHEMS", Some(icon::MUSIC_NOTES), pal_color, eh);
            ui.painter().text(pos2(card.center().x, card.top() + 64.0), Align2::CENTER_CENTER, &summary.title, bold(26.0), Color32::WHITE.gamma_multiply(eh));
            let top_score = summary.top_tracks.first().map(|t| t.listen_ms.max(t.plays as u64 * 1000)).unwrap_or(1).max(1);
            for (idx, tr) in summary.top_tracks.iter().take(5).enumerate() {
                let er = ease_out_stagger(elapsed, 0.08 + idx as f32 * 0.09, 0.45);
                let slide_dx = (1.0 - er) * 42.0;
                let row = Rect::from_center_size(pos2(card.center().x + slide_dx, card.top() + 128.0 + idx as f32 * 62.0), vec2(card.width() - 72.0, 54.0));
                let r_resp = ui.interact(row, Id::new(("story-top-song", idx)), Sense::click());
                let r_hov = hover_of(ui, &r_resp);
                ui.painter().rect_filled(row, 12.0, veil((0.05 + 0.06 * r_hov) * er));
                ui.painter().rect_stroke(row, 12.0, Stroke::new(1.0_f32, veil((0.06 + 0.14 * r_hov) * er)), StrokeKind::Inside);

                let score = tr.listen_ms.max(tr.plays as u64 * 1000);
                let frac = (score as f32 / top_score as f32).clamp(0.14, 1.0) * er;
                let fill_rect = Rect::from_min_size(row.min, vec2(row.width() * frac, row.height()));
                ui.painter().rect_filled(fill_rect, 12.0, pal_color.gamma_multiply(0.11 * er));

                if idx == 0 {
                    ui.painter().text(pos2(row.left() + 24.0, row.center().y - 10.0), Align2::CENTER_CENTER, icon::CROWN, solid(11.0), pal_color.gamma_multiply(er));
                    ui.painter().text(pos2(row.left() + 24.0, row.center().y + 6.0), Align2::CENTER_CENTER, "#1", bold(14.5), pal_color.gamma_multiply(er));
                } else {
                    ui.painter().text(pos2(row.left() + 24.0, row.center().y), Align2::CENTER_CENTER, format!("#{}", idx + 1), bold(15.5), pal_color.gamma_multiply(er));
                }
                let thumb = Rect::from_center_size(pos2(row.left() + 68.0, row.center().y), Vec2::splat(42.0));
                artwork(ui, &app.art, &tr.thumb, thumb, 8.0);
                if r_hov > 0.15 {
                    ui.painter().rect_filled(thumb, 8.0, Color32::from_black_alpha((120.0 * r_hov) as u8));
                    ui.painter().text(thumb.center(), Align2::CENTER_CENTER, icon::PLAY, solid(15.0), Color32::WHITE);
                }
                label(ui, pos2(row.left() + 104.0, row.center().y - 9.0), Align2::LEFT_CENTER, &tr.title, bold(14.5), Color32::WHITE.gamma_multiply(er), row.width() - 255.0);
                label(ui, pos2(row.left() + 104.0, row.center().y + 9.0), Align2::LEFT_CENTER, &tr.artist, sans(12.0), MUTED.gamma_multiply(er), row.width() - 255.0);

                if idx == 0 || r_hov > 0.15 {
                    for b in 0..3 {
                        let bh = 5.0 + 10.0 * ((now * 6.5 + b as f64 * 1.1).sin().abs() as f32);
                        let br = Rect::from_center_size(pos2(row.right() - 88.0 + b as f32 * 5.5, row.center().y), vec2(3.0, bh));
                        ui.painter().rect_filled(br, 1.5, pal_color.gamma_multiply(er));
                    }
                }
                ui.painter().text(pos2(row.right() - 18.0, row.center().y), Align2::RIGHT_CENTER, format!("{} plays", tr.plays), medium(12.5), MUTED.gamma_multiply(er));
                if r_resp.clicked() {
                    let items = crate::wrap::top_tracks_as_items(&summary.top_tracks, 25);
                    out.push(Action::Play(items, idx));
                }
            }
        }
        3 => {
            // Slide 4: Top Artists — orbiting vinyl halo + crowned #1 + runner-up artist thumbnails flanking & rows
            let eh = ease_out_stagger(elapsed, 0.0, 0.45);
            paint_icon_kicker(ui.painter(), pos2(card.center().x, card.top() + 34.0), icon::MICROPHONE_STAGE, "YOUR SOUNDTRACK CREATORS", None, pal_color, eh);
            if let Some(top_art) = summary.top_artists.first() {
                let disc = pos2(card.center().x, card.top() + 140.0 + (1.0 - eh) * 18.0);
                let angle = (now * 0.55) as f32;

                ui.painter().circle_stroke(disc, 70.0, Stroke::new(1.2_f32, pal_color.gamma_multiply(0.32 * eh)));
                ui.painter().circle_stroke(disc, 84.0, Stroke::new(1.0_f32, veil(0.10 * eh)));
                let orbit_pt = disc + vec2((angle * 1.4).cos(), (angle * 1.4).sin()) * 70.0;
                ui.painter().circle_filled(orbit_pt, 4.5, pal_color.gamma_multiply(eh));
                let orbit_note = disc + vec2((-angle * 0.9).cos(), (-angle * 0.9).sin()) * 84.0;
                ui.painter().text(orbit_note, Align2::CENTER_CENTER, icon::MUSIC_NOTE, solid(13.0), pal_color.gamma_multiply(0.85 * eh));

                let side_offsets = [(-175.0_f32, -8.0_f32, 26.0_f32), (175.0, -8.0, 26.0), (-248.0, 18.0, 20.0), (248.0, 18.0, 20.0)];
                for (si, a) in summary.top_artists.iter().skip(1).take(4).enumerate() {
                    let (ox, oy, orad) = side_offsets[si];
                    let bob = (now as f32 * 1.4 + si as f32 * 1.3).sin() * 6.0;
                    let sat_c = pos2(disc.x + ox * eh, disc.y + oy + bob);
                    ui.painter().line_segment([disc, sat_c], Stroke::new(1.0_f32, pal_color.gamma_multiply(0.14 * eh)));
                    circular_artwork(
                        ui,
                        &app.art,
                        &a.thumb,
                        sat_c,
                        orad,
                        Color32::from_rgba_unmultiplied(255, 255, 255, (210.0 * eh) as u8),
                        Stroke::new(1.5_f32, pal_color.gamma_multiply(0.45 * eh)),
                        icon::USER,
                    );
                }

                if !top_art.thumb.is_empty() {
                    rotating_circular_artwork(ui, &app.art, &top_art.thumb, disc, 56.0, angle, pal_color);
                } else {
                    circular_artwork(ui, &app.art, "", disc, 56.0, Color32::WHITE, Stroke::new(1.5_f32, pal_color), icon::CROWN);
                }
                ui.painter().text(pos2(disc.x, disc.y - 68.0), Align2::CENTER_CENTER, icon::CROWN, solid(17.0), pal_color.gamma_multiply(eh));

                ui.painter().text(pos2(card.center().x, disc.y + 82.0), Align2::CENTER_CENTER, &top_art.artist, bold(26.0), Color32::WHITE.gamma_multiply(eh));
                let denom = summary.total_listen_ms.max(top_art.listen_ms).max(1);
                let raw_pct = ((top_art.listen_ms * 100) / denom).clamp(1, 100);
                let anim_pct = ((raw_pct as f32) * ease_out_stagger(elapsed, 0.12, 0.70)).round() as u64;
                ui.painter().text(pos2(card.center().x, disc.y + 108.0), Align2::CENTER_CENTER, format!("#1 Artist · {anim_pct}% of your listening"), sans(13.5), pal_color.gamma_multiply(eh));

                let top_ms = top_art.listen_ms.max(1);
                for (i, a) in summary.top_artists.iter().enumerate().skip(1).take(4) {
                    let ea = ease_out_stagger(elapsed, 0.14 + (i as f32 - 1.0) * 0.09, 0.45);
                    let y = disc.y + 148.0 + (i - 1) as f32 * 44.0 + (1.0 - ea) * 16.0;
                    let rw = card.width() - 96.0;
                    let rx = card.left() + 48.0;
                    ui.painter().text(pos2(rx, y), Align2::LEFT_CENTER, format!("#{}", i + 1), bold(13.0), pal_color.gamma_multiply(ea));
                    circular_artwork(
                        ui,
                        &app.art,
                        &a.thumb,
                        pos2(rx + 42.0, y),
                        14.0,
                        Color32::from_rgba_unmultiplied(255, 255, 255, (255.0 * ea) as u8),
                        Stroke::new(1.0_f32, veil(0.22 * ea)),
                        icon::USER,
                    );
                    label(ui, pos2(rx + 68.0, y), Align2::LEFT_CENTER, &a.artist, medium(14.0), Color32::WHITE.gamma_multiply(ea), 196.0);
                    let bar_bg = Rect::from_min_size(pos2(rx + 276.0, y - 4.0), vec2((rw - 346.0).max(80.0), 8.0));
                    ui.painter().rect_filled(bar_bg, 4.0, veil(0.08 * ea));
                    let frac = (a.listen_ms as f32 / top_ms as f32).clamp(0.06, 1.0) * ea;
                    ui.painter().rect_filled(Rect::from_min_size(bar_bg.min, vec2(bar_bg.width() * frac, 8.0)), 4.0, pal_color.gamma_multiply(ea));
                    let mins = (a.listen_ms / 60_000).max(1);
                    ui.painter().text(pos2(rx + rw, y), Align2::RIGHT_CENTER, format!("{mins}m"), sans(12.0), MUTED.gamma_multiply(ea));
                }
            }
        }
        4 => {
            // Slide 5: Taste & Evolution — Discovery compass + orbiting sparkle + top albums & daypart icons
            let eh = ease_out_stagger(elapsed, 0.0, 0.45);
            let eg = ease_out_stagger(elapsed, 0.10, 0.85);
            paint_icon_kicker(ui.painter(), pos2(card.center().x, card.top() + 34.0), icon::COMPASS, "TASTE & EVOLUTION", Some(icon::SPARKLE), pal_color, eh);

            let g_center = pos2(card.center().x, card.top() + 126.0);
            let g_rad = 54.0_f32;
            for (ai, al) in summary.top_albums.iter().take(4).enumerate() {
                let side = if ai % 2 == 0 { -1.0_f32 } else { 1.0_f32 };
                let dist = if ai < 2 { 158.0 } else { 236.0 };
                let float_a = pos2(
                    g_center.x + side * dist,
                    g_center.y + (now as f32 * 1.1 + ai as f32 * 1.6).sin() * 8.0,
                );
                let sz = if ai < 2 { 54.0 } else { 44.0 };
                let frame = if ai % 2 == 0 { WrapFrameKind::Polaroid } else { WrapFrameKind::CirclePortrait };
                draw_framed_artwork(
                    ui,
                    &app.art,
                    &al.thumb,
                    float_a,
                    sz,
                    side * (0.12 + 0.04 * (now as f32 + ai as f32).sin()),
                    frame,
                    pal_color,
                    0.90 * eh,
                    now as f32,
                );
            }

            ui.painter().circle_stroke(g_center, g_rad, Stroke::new(10.0_f32, veil(0.08)));
            ui.painter().circle_stroke(g_center, g_rad + 14.0, Stroke::new(1.0_f32, pal_color.gamma_multiply(0.18 * eh)));
            let sweep = (summary.discovery_pct as f32 / 100.0) * std::f32::consts::TAU * eg;
            if sweep > 0.04 {
                let steps = (sweep * 20.0).max(6.0) as usize;
                let mut pts = Vec::with_capacity(steps + 1);
                for s in 0..=steps {
                    let th = -std::f32::consts::FRAC_PI_2 + (s as f32 / steps as f32) * sweep;
                    pts.push(pos2(g_center.x + g_rad * th.cos(), g_center.y + g_rad * th.sin()));
                }
                ui.painter().add(Shape::Path(eframe::epaint::PathShape {
                    points: pts,
                    closed: false,
                    fill: Color32::TRANSPARENT,
                    stroke: Stroke::new(10.0_f32, pal_color).into(),
                }));
                let tip_th = -std::f32::consts::FRAC_PI_2 + sweep;
                let tip_p = pos2(g_center.x + (g_rad + 14.0) * tip_th.cos(), g_center.y + (g_rad + 14.0) * tip_th.sin());
                ui.painter().text(tip_p, Align2::CENTER_CENTER, icon::SPARKLE, solid(14.0), Color32::WHITE.gamma_multiply(eg));
            }
            let anim_disc = (summary.discovery_pct as f32 * eg).round() as u32;
            ui.painter().text(g_center, Align2::CENTER_CENTER, format!("{anim_disc}%"), bold(25.0), Color32::WHITE.gamma_multiply(eh));
            ui.painter().text(
                pos2(card.center().x, g_center.y + 80.0),
                Align2::CENTER_CENTER,
                format!("New Discoveries · {} new tracks · {} new artists", summary.new_tracks_count, summary.new_artists_count),
                sans(13.5),
                MUTED.gamma_multiply(eh),
            );

            let (pct_m, pct_a, pct_e, pct_n, _, _, _, _) = daypart_summary(&summary.daypart_ms);
            let bars = [
                (icon::SUN_HORIZON, "Morning", pct_m),
                (icon::SUN, "Afternoon", pct_a),
                (icon::CLOUD_SUN, "Evening", pct_e),
                (icon::MOON_STARS, "Night", pct_n),
            ];
            for (i, (sym, name, pct)) in bars.iter().enumerate() {
                let eb = ease_out_stagger(elapsed, 0.22 + i as f32 * 0.08, 0.55);
                let y = card.top() + 252.0 + i as f32 * 42.0;
                let rx = card.left() + 64.0;
                let bw = card.width() - 224.0;
                ui.painter().text(pos2(rx, y), Align2::CENTER_CENTER, sym, solid(15.0), pal_color.gamma_multiply(eb));
                ui.painter().text(pos2(rx + 22.0, y), Align2::LEFT_CENTER, name, medium(13.5), Color32::WHITE.gamma_multiply(eb));
                let track = Rect::from_min_size(pos2(rx + 108.0, y - 5.0), vec2(bw, 10.0));
                ui.painter().rect_filled(track, 5.0, veil(0.08 * eb));
                if *pct > 0 {
                    let frac = ((*pct as f32 / 100.0) * eb).clamp(0.02, 1.0);
                    let filled_w = bw * frac;
                    ui.painter().rect_filled(Rect::from_min_size(track.min, vec2(filled_w, 10.0)), 5.0, pal_color);
                    ui.painter().circle_filled(pos2(track.left() + filled_w, y), 6.0, Color32::WHITE.gamma_multiply(0.85 * eb));
                }
                let shown_pct = (*pct as f32 * eb).round() as u32;
                ui.painter().text(pos2(track.right() + 14.0, y), Align2::LEFT_CENTER, format!("{shown_pct}%"), bold(13.0), MUTED.gamma_multiply(eb));
            }
        }
        _ => {
            // Slide 6: Animated Finale Keepsake — Fanned Multi-Framed Collage + Song/Artist Keepsakes
            let ef = ease_out_stagger(elapsed, 0.0, 0.60);
            let center = pos2(card.center().x, card.center().y - 54.0);
            let angle = (now * 0.65) as f32;

            if let Some(t2) = summary.top_tracks.get(1) {
                draw_framed_artwork(
                    ui,
                    &app.art,
                    &t2.thumb,
                    pos2(center.x - 94.0 * ef, center.y + 8.0),
                    102.0 * ef,
                    -0.26 + (now as f32 * 0.9).sin() * 0.03,
                    WrapFrameKind::Polaroid,
                    pal_color,
                    0.92 * ef,
                    now as f32,
                );
            }
            if let Some(t3) = summary.top_tracks.get(2) {
                draw_framed_artwork(
                    ui,
                    &app.art,
                    &t3.thumb,
                    pos2(center.x + 94.0 * ef, center.y + 8.0),
                    102.0 * ef,
                    0.26 + (now as f32 * 0.9 + 1.4).sin() * 0.03,
                    WrapFrameKind::GlassTile,
                    pal_color,
                    0.92 * ef,
                    now as f32,
                );
            }

            let ring_r = 94.0 + (now * 2.0).sin() as f32 * 6.0;
            ui.painter().circle_stroke(center, ring_r, Stroke::new(1.5_f32, pal_color.gamma_multiply(0.38 * ef)));
            if let Some(top) = summary.top_tracks.first() {
                rotating_circular_artwork(ui, &app.art, &top.thumb, center, 72.0 * (0.9 + 0.1 * ef), angle, pal_color);
            } else {
                circular_artwork(ui, &app.art, "", center, 72.0, Color32::WHITE, Stroke::new(1.5_f32, pal_color), icon::VINYL_RECORD);
            }
            ui.painter().text(pos2(center.x, center.y - 98.0), Align2::CENTER_CENTER, icon::CONFETTI, solid(20.0), pal_color.gamma_multiply(ef));
            ui.painter().text(pos2(card.center().x, center.y + 104.0), Align2::CENTER_CENTER, &format!("{} Wrap Complete", summary.title), bold(29.0), Color32::WHITE.gamma_multiply(ef));

            let chip_w = ((card.width() - 96.0) * 0.5).clamp(200.0, 290.0);
            let chip_y = center.y + 158.0;
            if let Some(top) = summary.top_tracks.first() {
                let c1 = Rect::from_center_size(pos2(card.center().x - chip_w * 0.5 - 8.0, chip_y), vec2(chip_w, 50.0));
                ui.painter().rect_filled(c1, 12.0, veil(0.08 * ef));
                ui.painter().rect_stroke(c1, 12.0, Stroke::new(1.0_f32, veil(0.14 * ef)), StrokeKind::Inside);
                artwork(ui, &app.art, &top.thumb, Rect::from_center_size(pos2(c1.left() + 26.0, c1.center().y), Vec2::splat(34.0)), 6.0);
                ui.painter().text(pos2(c1.left() + 52.0, c1.center().y - 9.0), Align2::LEFT_CENTER, "TOP TRACK", bold(9.5), pal_color.gamma_multiply(ef));
                label(ui, pos2(c1.left() + 52.0, c1.center().y + 8.0), Align2::LEFT_CENTER, &top.title, bold(12.5), Color32::WHITE.gamma_multiply(ef), chip_w - 64.0);
            }
            if let Some(art_top) = summary.top_artists.first() {
                let c2 = Rect::from_center_size(pos2(card.center().x + chip_w * 0.5 + 8.0, chip_y), vec2(chip_w, 50.0));
                ui.painter().rect_filled(c2, 12.0, veil(0.08 * ef));
                ui.painter().rect_stroke(c2, 12.0, Stroke::new(1.0_f32, veil(0.14 * ef)), StrokeKind::Inside);
                circular_artwork(
                    ui,
                    &app.art,
                    &art_top.thumb,
                    pos2(c2.left() + 26.0, c2.center().y),
                    17.0,
                    Color32::from_rgba_unmultiplied(255, 255, 255, (255.0 * ef) as u8),
                    Stroke::new(1.2_f32, pal_color.gamma_multiply(0.65 * ef)),
                    icon::USER,
                );
                ui.painter().text(pos2(c2.left() + 52.0, c2.center().y - 9.0), Align2::LEFT_CENTER, "TOP ARTIST", bold(9.5), pal_color.gamma_multiply(ef));
                label(ui, pos2(c2.left() + 52.0, c2.center().y + 8.0), Align2::LEFT_CENTER, &art_top.artist, bold(12.5), Color32::WHITE.gamma_multiply(ef), chip_w - 64.0);
            }

            let btn_y = card.bottom() - 32.0;
            let draw_wrap_vector_btn = |rect: Rect, id: Id, is_close: bool, text_lbl: &str, filled: bool| -> Response {
                let resp = ui.interact(rect, id, Sense::click());
                let hov = hover_of(ui, &resp);
                let rounding = rect.height() * 0.5;
                let (bg, border, ink, sym_col) = if filled {
                    let fg = contrast_text_for(pal_color);
                    let lift = if hov > 0.01 { pal_color.lerp_to_gamma(Color32::WHITE, 0.12 * hov) } else { pal_color };
                    (lift, Stroke::new(1.0_f32, veil(0.16)), fg, fg)
                } else {
                    (
                        veil(0.06 + 0.06 * hov),
                        Stroke::new(1.0_f32, pal_color.gamma_multiply(0.28 + 0.35 * hov)),
                        if hov > 0.1 { Color32::WHITE } else { TEXT },
                        pal_color,
                    )
                };
                ui.painter().rect_filled(rect, rounding, bg);
                ui.painter().rect_stroke(rect, rounding, border, StrokeKind::Inside);

                let font = if filled { bold(12.5) } else { medium(12.5) };
                let galley = ui.painter().layout_no_wrap(text_lbl.to_string(), font, ink);
                let icon_sz = 12.0_f32;
                let gap = 8.0_f32;
                let total_w = icon_sz + gap + galley.rect.width();
                let ic = pos2(rect.center().x - total_w * 0.5 + icon_sz * 0.5, rect.center().y);
                let stroke = Stroke::new(1.8_f32, sym_col);

                if is_close {
                    let r = 4.6_f32;
                    ui.painter().line_segment([pos2(ic.x - r, ic.y - r), pos2(ic.x + r, ic.y + r)], stroke);
                    ui.painter().line_segment([pos2(ic.x + r, ic.y - r), pos2(ic.x - r, ic.y + r)], stroke);
                } else {
                    // Clean circular vector replay arrow (285-deg arc + crisp arrowhead)
                    let r = 5.4_f32;
                    let steps = 18usize;
                    let start = -std::f32::consts::FRAC_PI_2 - 0.35;
                    let sweep = std::f32::consts::TAU * 0.78;
                    let arc: Vec<Pos2> = (0..=steps)
                        .map(|s| {
                            let th = start + (s as f32 / steps as f32) * sweep;
                            pos2(ic.x + r * th.cos(), ic.y + r * th.sin())
                        })
                        .collect();
                    ui.painter().add(Shape::Path(eframe::epaint::PathShape {
                        points: arc,
                        closed: false,
                        fill: Color32::TRANSPARENT,
                        stroke: stroke.into(),
                    }));
                    let tip_th = start + sweep;
                    let tip = pos2(ic.x + r * tip_th.cos(), ic.y + r * tip_th.sin());
                    let tang = vec2(-tip_th.sin(), tip_th.cos());
                    let rad_dir = vec2(tip_th.cos(), tip_th.sin());
                    ui.painter().line_segment([tip, tip - tang * 4.2 + rad_dir * 2.8], stroke);
                    ui.painter().line_segment([tip, tip - tang * 4.2 - rad_dir * 2.8], stroke);
                }

                let text_pos = pos2(ic.x + icon_sz * 0.5 + gap, rect.center().y - galley.rect.height() * 0.5);
                ui.painter().galley(text_pos, galley, ink);
                describe(&resp, text_lbl);
                resp
            };

            let rep_r = Rect::from_center_size(pos2(card.center().x - 82.0, btn_y), vec2(146.0, 34.0));
            if draw_wrap_vector_btn(rep_r, Id::new("story-replay-btn"), false, "Replay Wrap", false).clicked() {
                out.push(Action::WrapStorySlide(-(story.slide as isize)));
            }
            let close_finish_r = Rect::from_center_size(pos2(card.center().x + 82.0, btn_y), vec2(146.0, 34.0));
            if draw_wrap_vector_btn(close_finish_r, Id::new("story-close-finish-btn"), true, "Close", true).clicked() {
                out.push(Action::CloseWrapStory);
            }
        }
    }

    ui.data_mut(|d| d.insert_temp(pb_id, pb));
    bg_tint
}

fn draw_scheduled_wrap_banner(
    ui: &mut Ui,
    cx: &mut Cx,
    saved: &crate::app::Saved,
    pad: f32,
    width: f32,
    pal_color: Color32,
    is_light: bool,
    allow_dismiss: bool,
) {
    let now_secs = crate::wrap::unix_secs_now();
    let offset_secs = crate::wrap::local_utc_offset_secs();
    let t_color = if is_light { Color32::from_rgb(24, 28, 36) } else { TEXT };

    if let Some(year) = crate::wrap::active_yearly_wrap_window(now_secs, offset_secs) {
        let dismiss_id = Id::new(("wrap-dismiss-year", year, allow_dismiss));
        if !(allow_dismiss && ui.data(|d| d.get_temp::<bool>(dismiss_id)).unwrap_or(false)) {
            let has_data = saved
                .monthly_wraps
                .iter()
                .any(|w| w.month_key / 100 == year && (w.plays > 0 || w.listen_ms > 0));
            if has_data {
                let (row, _) = ui.allocate_exact_size(vec2(ui.available_width(), 54.0), Sense::hover());
                let b_rect = Rect::from_min_size(pos2(row.left() + pad, row.top()), vec2(width, 50.0));
                ui.painter().rect_filled(b_rect, 12.0, pal_color.gamma_multiply(0.14));
                ui.painter().rect_stroke(b_rect, 12.0, Stroke::new(1.0_f32, pal_color.gamma_multiply(0.42)), StrokeKind::Inside);
                label(
                    ui,
                    pos2(b_rect.left() + 18.0, b_rect.center().y),
                    Align2::LEFT_CENTER,
                    &format!("Your {year} Yearly Wrap is ready — view top artists, songs & highlights"),
                    medium(13.0),
                    t_color,
                    (width - 180.0).max(140.0),
                );
                let mut rx = b_rect.right() - 12.0;
                if allow_dismiss {
                    let x_rect = Rect::from_center_size(pos2(rx - 10.0, b_rect.center().y), Vec2::splat(24.0));
                    if icon_button(ui, x_rect, Id::new(("dismiss-y-banner", year)), icon::X, glyph(13.0), MUTED, "Dismiss").clicked() {
                        ui.data_mut(|d| d.insert_temp(dismiss_id, true));
                    }
                    rx -= 30.0;
                }
                let open_r = Rect::from_min_size(pos2(rx - 112.0, b_rect.center().y - 14.0), vec2(112.0, 28.0));
                if stats_pill_button(ui, open_r, Id::new(("banner-open-y", allow_dismiss)), None, "Open Wrap", true, pal_color, is_light).clicked() {
                    cx.out.push(Action::SetWrapYear(year));
                    cx.out.push(Action::Go(Route::Stats));
                }
                ui.add_space(16.0);
            }
        }
    }

    if let Some(mk) = crate::wrap::active_monthly_wrap_window(now_secs, offset_secs) {
        let dismiss_id = Id::new(("wrap-dismiss-month", mk, allow_dismiss));
        if !(allow_dismiss && ui.data(|d| d.get_temp::<bool>(dismiss_id)).unwrap_or(false)) {
            let has_data = saved
                .monthly_wraps
                .iter()
                .any(|w| w.month_key == mk && (w.plays > 0 || w.listen_ms > 0));
            if has_data {
                let (row, _) = ui.allocate_exact_size(vec2(ui.available_width(), 54.0), Sense::hover());
                let b_rect = Rect::from_min_size(pos2(row.left() + pad, row.top()), vec2(width, 50.0));
                ui.painter().rect_filled(b_rect, 12.0, pal_color.gamma_multiply(0.12));
                ui.painter().rect_stroke(b_rect, 12.0, Stroke::new(1.0_f32, pal_color.gamma_multiply(0.35)), StrokeKind::Inside);
                let m_label = crate::wrap::format_month_key(mk);
                label(
                    ui,
                    pos2(b_rect.left() + 18.0, b_rect.center().y),
                    Align2::LEFT_CENTER,
                    &format!("Your {m_label} Monthly Recap is ready — view top artists, songs & highlights"),
                    medium(13.0),
                    t_color,
                    (width - 180.0).max(140.0),
                );
                let mut rx = b_rect.right() - 12.0;
                if allow_dismiss {
                    let x_rect = Rect::from_center_size(pos2(rx - 10.0, b_rect.center().y), Vec2::splat(24.0));
                    if icon_button(ui, x_rect, Id::new(("dismiss-m-banner", mk)), icon::X, glyph(13.0), MUTED, "Dismiss").clicked() {
                        ui.data_mut(|d| d.insert_temp(dismiss_id, true));
                    }
                    rx -= 30.0;
                }
                let open_r = Rect::from_min_size(pos2(rx - 116.0, b_rect.center().y - 14.0), vec2(116.0, 28.0));
                if stats_pill_button(ui, open_r, Id::new(("banner-open-m", allow_dismiss)), None, "Open Recap", true, pal_color, is_light).clicked() {
                    cx.out.push(Action::SetWrapMonth(mk));
                    cx.out.push(Action::Go(Route::Stats));
                }
                ui.add_space(16.0);
            }
        }
    }
}

fn stats_view(
    ui: &mut Ui,
    cx: &mut Cx,
    saved: &crate::app::Saved,
    view_mode: crate::wrap::StatsViewMode,
    selected_month: Option<u32>,
    selected_year: Option<u32>,
) {
    let full = ui.available_width();
    let pad = 24.0;
    let width = (full - 2.0 * pad).max(640.0);
    let is_light = saved.theme_mode == ThemeMode::Light;
    let t_color = if is_light { Color32::from_rgb(24, 28, 36) } else { TEXT };
    let m_color = if is_light { Color32::from_rgb(100, 110, 125) } else { MUTED };
    let pal_color = saved.theme_palette.color();

    let now_secs = crate::wrap::unix_secs_now();
    let offset_secs = crate::wrap::local_utc_offset_secs();
    let months = crate::wrap::available_months(saved, now_secs, offset_secs);
    let years = crate::wrap::available_years(saved, now_secs, offset_secs);
    let window_month = crate::wrap::active_monthly_wrap_window(now_secs, offset_secs);
    let window_year = crate::wrap::active_yearly_wrap_window(now_secs, offset_secs);
    let active_month = selected_month
        .or(window_month)
        .unwrap_or_else(|| months.first().copied().unwrap_or(202612));
    let active_year = selected_year
        .or(window_year)
        .unwrap_or_else(|| years.first().copied().unwrap_or(2026));

    ui.add_space(8.0);

    // 1. Header: Title on left + Mode Switcher [Overview | Monthly | Yearly] top-right
    // Matches pre-wrap vertical gap (48px header + 16px space) before the Giant Stat Display.
    let (head_rect, _) = ui.allocate_exact_size(vec2(full, 48.0), Sense::hover());
    let title_pos = pos2(head_rect.left() + pad, head_rect.center().y);
    let page_title = match view_mode {
        crate::wrap::StatsViewMode::Overview => "Listening stats",
        crate::wrap::StatsViewMode::Monthly => "Monthly Recap",
        crate::wrap::StatsViewMode::Yearly => "Yearly Wrap",
    };
    label(ui, title_pos, Align2::LEFT_CENTER, page_title, bold(28.0), t_color, 260.0);

    let right_edge = head_rect.left() + pad + width;
    let mode_pills = [
        (crate::wrap::StatsViewMode::Overview, "Overview", 84.0),
        (crate::wrap::StatsViewMode::Monthly, "Monthly", 78.0),
        (crate::wrap::StatsViewMode::Yearly, "Yearly", 72.0),
    ];
    let total_modes_w: f32 =
        mode_pills.iter().map(|(_, _, w)| *w).sum::<f32>() + (mode_pills.len() as f32 - 1.0) * 6.0;
    let mut mx = right_edge - total_modes_w;
    for (mode, name, pw) in mode_pills {
        let rect = Rect::from_min_size(pos2(mx, head_rect.center().y - 14.0), vec2(pw, 28.0));
        if stats_pill_button(ui, rect, Id::new(("stats-mode-pill", name)), None, name, view_mode == mode, pal_color, is_light).clicked() {
            cx.out.push(Action::SetStatsViewMode(mode));
        }
        mx += pw + 6.0;
    }

    // Compact secondary timeframe row directly beneath [Overview | Monthly | Yearly] on the right
    let sub_pills_y = head_rect.center().y + 20.0;
    match view_mode {
        crate::wrap::StatsViewMode::Overview => {
            let filter_pills = [
                (crate::app::StatsPeriod::SevenDays, "7 days", 58.0),
                (crate::app::StatsPeriod::ThirtyDays, "30 days", 62.0),
                (crate::app::StatsPeriod::TwelveMonths, "12 months", 74.0),
                (crate::app::StatsPeriod::AllTime, "All time", 58.0),
            ];
            let total_filter_w: f32 =
                filter_pills.iter().map(|(_, _, w)| *w).sum::<f32>() + (filter_pills.len() as f32 - 1.0) * 5.0;
            let mut px = right_edge - total_filter_w;
            for (period, name, pw) in filter_pills {
                let p_rect = Rect::from_min_size(pos2(px, sub_pills_y), vec2(pw, 22.0));
                if stats_pill_button_sized(ui, p_rect, Id::new(("stat-period-pill", name)), None, name, saved.stats_filter == period, pal_color, is_light, 11.0).clicked() {
                    cx.out.push(Action::SetStatsPeriod(period));
                }
                px += pw + 5.0;
            }
        }
        crate::wrap::StatsViewMode::Monthly => {
            let shown_months: Vec<u32> = months.iter().take(5).copied().collect();
            if !shown_months.is_empty() {
                let pill_w = 76.0;
                let total_w = shown_months.len() as f32 * pill_w + (shown_months.len().saturating_sub(1) as f32) * 5.0;
                let mut px = right_edge - total_w;
                for mk in shown_months {
                    let lbl = crate::wrap::format_month_short_key(mk);
                    let p_rect = Rect::from_min_size(pos2(px, sub_pills_y), vec2(pill_w, 22.0));
                    if stats_pill_button_sized(ui, p_rect, Id::new(("stat-month-pill", mk)), None, &lbl, active_month == mk, pal_color, is_light, 11.0).clicked() {
                        cx.out.push(Action::SetWrapMonth(mk));
                    }
                    px += pill_w + 5.0;
                }
            }
        }
        crate::wrap::StatsViewMode::Yearly => {
            let shown_years: Vec<u32> = years.iter().take(5).copied().collect();
            if !shown_years.is_empty() {
                let pill_w = 58.0;
                let total_w = shown_years.len() as f32 * pill_w + (shown_years.len().saturating_sub(1) as f32) * 5.0;
                let mut px = right_edge - total_w;
                for y in shown_years {
                    let lbl = y.to_string();
                    let p_rect = Rect::from_min_size(pos2(px, sub_pills_y), vec2(pill_w, 22.0));
                    if stats_pill_button_sized(ui, p_rect, Id::new(("stat-year-pill", y)), None, &lbl, active_year == y, pal_color, is_light, 11.0).clicked() {
                        cx.out.push(Action::SetWrapYear(y));
                    }
                    px += pill_w + 5.0;
                }
            }
        }
    }

    match view_mode {
        crate::wrap::StatsViewMode::Monthly => {
            ui.add_space(24.0);
            let scope = crate::wrap::WrapScope::Month(active_month);
            let summary = crate::wrap::compute_wrap_summary(saved, scope, now_secs, offset_secs);
            wrap_bento_view(ui, cx, saved, full, pad, width, &summary, scope, pal_color, is_light);
        }
        crate::wrap::StatsViewMode::Yearly => {
            ui.add_space(24.0);
            let scope = crate::wrap::WrapScope::Year(active_year);
            let summary = crate::wrap::compute_wrap_summary(saved, scope, now_secs, offset_secs);
            wrap_bento_view(ui, cx, saved, full, pad, width, &summary, scope, pal_color, is_light);
        }
        crate::wrap::StatsViewMode::Overview => {
            ui.add_space(16.0);
            let summary = crate::wrap::compute_wrap_summary(saved, crate::wrap::WrapScope::Period(saved.stats_filter), now_secs, offset_secs);

            // Hero Time Display
            let total_secs = summary.total_listen_ms / 1000;
            let hours = total_secs / 3600;
            let mins = (total_secs % 3600) / 60;
            let (stat_row, _) = ui.allocate_exact_size(vec2(full, 68.0), Sense::hover());
            let row_left = stat_row.left() + pad;
            let (num_str, unit_str) = if hours > 0 { (format!("{hours} h {mins}"), "m") } else { (format!("{mins}"), "m") };
            let num_galley = ui.painter().layout_no_wrap(num_str, bold(56.0), t_color);
            let num_w = num_galley.rect.width();
            ui.painter().galley(pos2(row_left, stat_row.top() + 4.0), num_galley, t_color);
            ui.painter().text(pos2(row_left + num_w + 6.0, stat_row.bottom() - 14.0), Align2::LEFT_BOTTOM, unit_str, sans(24.0), m_color);

            let (sub_row, _) = ui.allocate_exact_size(vec2(full, 22.0), Sense::hover());
            label(ui, pos2(sub_row.left() + pad, sub_row.center().y), Align2::LEFT_CENTER, &summary.subtitle, sans(13.5), m_color, width);
            ui.add_space(16.0);

            draw_scheduled_wrap_banner(ui, cx, saved, pad, width, pal_color, is_light, false);

            draw_metric_cards_row(ui, full, pad, width, &summary, pal_color, is_light);
            ui.add_space(26.0);
            draw_activity_chart(ui, full, pad, width, &summary, pal_color, is_light);
            ui.add_space(28.0);
            draw_top_artists_and_tracks(ui, cx, full, pad, width, &summary, pal_color, is_light);
            ui.add_space(28.0);
            draw_top_albums_shelf(ui, cx, full, pad, width, &summary, pal_color, is_light);
            draw_daypart_and_heatmap(ui, full, pad, width, &summary, pal_color, is_light);
            ui.add_space(16.0);

            if saved.stats_total_plays > 0 || saved.stats_total_listen_ms > 0 {
                let footer_scope = if let Some(y) = window_year {
                    crate::wrap::WrapScope::Year(y)
                } else {
                    crate::wrap::WrapScope::Month(active_month)
                };
                let footer_label = if let Some(y) = window_year {
                    format!("Your {y} Interactive Wrap")
                } else {
                    format!("Your {} Interactive Wrap", crate::wrap::format_month_key(active_month))
                };
                draw_wrap_footer_cta(ui, cx, full, pad, width, footer_scope, &footer_label, pal_color, is_light);
            }
            ui.add_space(12.0);

            // Footer
            let (foot_row, _) = ui.allocate_exact_size(vec2(full, 36.0), Sense::hover());
            let f_left = foot_row.left() + pad;
            let f_right = f_left + width;
            ui.painter().text(pos2(f_left, foot_row.center().y), Align2::LEFT_CENTER, "Counted on this device from what you play in AURI. Nothing is sent anywhere.", sans(11.5), m_color);

            let stat_clr_id = Id::new("stat-clear-confirm");
            let stat_armed = is_confirm_armed(ui, stat_clr_id);
            let clear_w = if stat_armed { 114.0 } else { 156.0 };
            let clear_btn_rect = Rect::from_min_size(pos2(f_right - clear_w, foot_row.center().y - 14.0), vec2(clear_w, 28.0));
            let cl_resp = history_action_pill(
                ui,
                clear_btn_rect,
                Id::new("stat-clear-history-btn"),
                if stat_armed { icon::CHECK } else { icon::TRASH },
                if stat_armed { "Confirm?" } else { "Clear listening history" },
                if stat_armed { Color32::WHITE } else { Color32::from_rgb(248, 113, 113) },
                if stat_armed { Color32::WHITE } else { m_color },
                if stat_armed { Color32::from_rgb(239, 68, 68) } else { veil(0.04) },
                if stat_armed { Color32::from_rgb(248, 113, 113) } else { veil(0.10) },
            );
            if confirm_step_clicked(ui, stat_clr_id, &cl_resp, stat_armed) {
                cx.out.push(Action::ClearStats);
            }
            ui.add_space(40.0);
        }
    }
}

fn sidebar_item_subtitle<'a>(item: &'a Item, account_name: Option<&str>) -> std::borrow::Cow<'a, str> {
    if item.is_artist {
        return std::borrow::Cow::Borrowed("Artist");
    }
    let sub = item.subtitle.trim();
    if let Some(acct) = account_name.map(str::trim).filter(|s| !s.is_empty()) {
        if sub.eq_ignore_ascii_case(acct) {
            return std::borrow::Cow::Borrowed("Playlist");
        }
        if sub.len() > acct.len() && sub.get(..acct.len()).is_some_and(|p| p.eq_ignore_ascii_case(acct)) {
            let tail = sub[acct.len()..].trim_start();
            for sep in ["•", "·", "-", "|"] {
                if let Some(rest) = tail.strip_prefix(sep) {
                    let clean = rest.trim();
                    return if clean.is_empty() {
                        std::borrow::Cow::Borrowed("Playlist")
                    } else {
                        std::borrow::Cow::Borrowed(clean)
                    };
                }
            }
        }
    }
    std::borrow::Cow::Borrowed(sub)
}

fn sidebar(app: &mut App, ui: &mut Ui, anim_w: f32, out: &mut Vec<Action>) {
    let area = ui.max_rect();
    let is_light = app.saved.theme_mode == ThemeMode::Light;
    let t_color = if is_light { Color32::from_rgb(24, 28, 36) } else { TEXT };
    let m_color = if is_light { Color32::from_rgb(100, 110, 125) } else { MUTED };
    let pal_color = app.saved.theme_palette.color();

    ui.painter().vline(area.right() - 0.5, area.y_range(), Stroke::new(1.0_f32, veil(if is_light { 0.12 } else { 0.06 })));

    let is_search = matches!(app.route(), Route::Search(_));
    let is_library = matches!(app.route(), Route::Liked | Route::Offline);
    let is_history = matches!(app.route(), Route::Recent);
    let is_settings = matches!(app.route(), Route::Settings(_));
    let dl_prog = app.download_manager.snapshot();
    let dl_active = dl_prog.active_title.is_some() || dl_prog.queued_count > 0;
    let dl_pct = if dl_prog.current_total > 0 {
        (dl_prog.current_done as f32 / dl_prog.current_total as f32).clamp(0.0, 1.0)
    } else {
        0.0
    };

    if anim_w < 110.0 {
        // --- DOCKED SIDEBAR (Image 1) ---
        // 1. Expand Arrow Button (round accent circle with > pointing right)
        let exp_btn_rect = Rect::from_center_size(pos2(area.left() + 30.0, area.top() + 32.0), vec2(30.0, 30.0));
        let exp_resp = ui.interact(exp_btn_rect, Id::new("docked-expand-btn"), Sense::click());
        let exp_hov = hover_of(ui, &exp_resp);
        ui.painter().circle_filled(exp_btn_rect.center(), 14.0, pal_color.gamma_multiply(0.12 + 0.12 * exp_hov));
        ui.painter().circle_stroke(exp_btn_rect.center(), 14.0, Stroke::new(1.2_f32, pal_color.gamma_multiply(0.70 + 0.30 * exp_hov)));
        ui.painter().text(exp_btn_rect.center(), Align2::CENTER_CENTER, icon::CARET_RIGHT, solid(14.0), pal_color);
        describe(&exp_resp, "Expand sidebar");
        if exp_resp.clicked() {
            out.push(Action::ToggleSidebar);
        }

        // 2. Docked Navigation Icons Column
        let links: [(&str, &str, Route, bool); 6] = [
            (icon::HOUSE, "Home", Route::Home, *app.route() == Route::Home),
            (icon::MAGNIFYING_GLASS, "Search", Route::Search(String::new()), is_search),
            (icon::BOOKMARK_SIMPLE, "Library", Route::Liked, is_library),
            (icon::CLOCK_COUNTER_CLOCKWISE, "History", Route::Recent, is_history),
            (icon::CHART_BAR, "Stats", Route::Stats, *app.route() == Route::Stats),
            (icon::GEAR_SIX, "Settings", Route::Settings(SettingsTab::General), is_settings),
        ];

        let mut y = area.top() + 76.0;
        for (sym, name, route, active) in links {
            let item_rect = Rect::from_center_size(pos2(area.left() + 30.0, y), vec2(38.0, 38.0));
            let resp = ui.interact(item_rect, Id::new(("dock-nav-item", name)), Sense::click());
            let hov = hover_of(ui, &resp);

            if active {
                // Active indicator notch on left edge
                let notch = Rect::from_min_max(pos2(area.left(), item_rect.top() + 4.0), pos2(area.left() + 4.0, item_rect.bottom() - 4.0));
                ui.painter().rect_filled(notch, 2.0, pal_color);

                // Active background pill
                ui.painter().rect_filled(item_rect, 10.0, pal_color.gamma_multiply(0.20));
                if app.saved.selection_glow {
                    ui.painter().rect_stroke(item_rect, 10.0, Stroke::new(1.0_f32, pal_color.gamma_multiply(0.40)), StrokeKind::Inside);
                }
                ui.painter().text(item_rect.center(), Align2::CENTER_CENTER, sym, glyph(18.0), pal_color);
            } else {
                if hov > 0.05 {
                    ui.painter().rect_filled(item_rect, 10.0, veil(0.06 * hov));
                }
                let icon_col = if hov > 0.1 { t_color } else { m_color };
                ui.painter().text(item_rect.center(), Align2::CENTER_CENTER, sym, glyph(18.0), icon_col);
            }
            describe(&resp, name);
            if resp.clicked() {
                out.push(Action::Go(route));
            }
            y += 48.0;
        }

        if app.is_offline() {
            let off_rect = Rect::from_center_size(pos2(area.left() + 30.0, y + 4.0), vec2(44.0, 22.0));
            let off_resp = ui.interact(off_rect, Id::new("dock-offline-pill"), Sense::click());
            let off_hov = hover_of(ui, &off_resp);
            ui.painter().rect_filled(off_rect, 11.0, Color32::from_rgba_unmultiplied(245, 158, 11, (38.0 + 18.0 * off_hov) as u8));
            ui.painter().rect_stroke(off_rect, 11.0, Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(245, 158, 11, 140)), StrokeKind::Inside);
            ui.painter().text(off_rect.center(), Align2::CENTER_CENTER, "OFF", bold(10.0), Color32::from_rgb(252, 211, 77));
            describe(&off_resp, "Offline Mode active — click to open Offline & Local");
            if off_resp.clicked() {
                out.push(Action::Go(Route::Offline));
            }
        }

        if dl_active {
            let dl_rect = Rect::from_min_size(pos2(area.left() + 8.0, area.bottom() - 52.0), vec2(area.width() - 16.0, 44.0));
            let dl_resp = ui.interact(dl_rect, Id::new("dock-dl-prog"), Sense::click());
            let dl_hov = hover_of(ui, &dl_resp);
            ui.ctx().request_repaint_after(std::time::Duration::from_millis(60));
            ui.painter().rect_filled(dl_rect, 8.0, veil(0.06 + 0.06 * dl_hov));
            ui.painter().rect_stroke(dl_rect, 8.0, Stroke::new(1.0_f32, pal_color.gamma_multiply(0.35 + 0.25 * dl_hov)), StrokeKind::Inside);
            let sym = if dl_hov > 0.2 { icon::X } else { icon::ARROW_DOWN };
            let sym_col = if dl_hov > 0.2 { Color32::from_rgb(248, 113, 113) } else { pal_color };
            ui.painter().text(pos2(dl_rect.center().x, dl_rect.top() + 14.0), Align2::CENTER_CENTER, sym, solid(13.0), sym_col);
            let pct_lbl = if dl_prog.queued_count > 0 {
                format!("{:.0}% +{}", dl_pct * 100.0, dl_prog.queued_count)
            } else {
                format!("{:.0}%", dl_pct * 100.0)
            };
            ui.painter().text(pos2(dl_rect.center().x, dl_rect.top() + 28.0), Align2::CENTER_CENTER, pct_lbl, sans(9.5), m_color);
            let p_track = Rect::from_min_size(pos2(dl_rect.left() + 6.0, dl_rect.bottom() - 7.0), vec2(dl_rect.width() - 12.0, 3.0));
            ui.painter().rect_filled(p_track, 1.5, veil(0.12));
            let fill_w = p_track.width() * dl_pct;
            if fill_w > 0.0 {
                ui.painter().rect_filled(Rect::from_min_size(p_track.min, vec2(fill_w, 3.0)), 1.5, pal_color);
            }
            let title_hint = dl_prog.active_title.as_deref().unwrap_or("Downloading");
            describe(&dl_resp, &format!("{title_hint} ({:.0}%) — click to cancel", dl_pct * 100.0));
            if dl_resp.clicked() {
                out.push(Action::CancelDownloads);
            }
        }

        return;
    }

    // Top Brand Row: Logo + Theme Light/Dark Toggle + Collapse Sidebar Button
    let (brand, response) = ui.allocate_exact_size(vec2(area.width(), 72.0), Sense::click());
    if response.clicked() {
        out.push(Action::Go(Route::Home));
    }

    // Collapse Sidebar Button
    let col_btn_rect = Rect::from_center_size(pos2(brand.right() - 24.0, brand.center().y), vec2(26.0, 26.0));
    let col_resp = ui.interact(col_btn_rect, Id::new("sidebar-collapse-btn"), Sense::click());
    let col_hover = hover_of(ui, &col_resp);
    ui.painter().rect_filled(col_btn_rect, 6.0, veil(0.04 + 0.06 * col_hover));
    ui.painter().text(col_btn_rect.center(), Align2::CENTER_CENTER, icon::CARET_LEFT, solid(16.0), if col_hover > 0.1 { t_color } else { m_color });
    describe(&col_resp, "Collapse sidebar");
    if col_resp.clicked() {
        out.push(Action::ToggleSidebar);
    }

    let is_playing = app.playing();
    let bg_cutout = if is_light { Color32::from_rgb(240, 241, 246) } else { panel_bg_color(&app.saved) };
    let content_rect = Rect::from_min_max(pos2(brand.left() + 18.0, brand.top() + 8.0), pos2(col_btn_rect.left() - 8.0, brand.bottom() - 8.0));
    paint_sidebar_brand(ui, content_rect, app.saved.sidebar_brand, t_color, pal_color, m_color, is_playing, is_light, bg_cutout);

    // Navigation Tabs (Image 1): Home, Search, Library, History, Stats, Settings
    let count = |items: &[Item]| if items.is_empty() { String::new() } else { items.len().to_string() };
    let is_search = matches!(app.route(), Route::Search(_));
    let is_library = matches!(app.route(), Route::Liked | Route::Offline);
    let is_history = matches!(app.route(), Route::Recent);
    let is_settings = matches!(app.route(), Route::Settings(_));

    if app.is_offline() {
        let (off_slot, off_resp) = ui.allocate_exact_size(vec2(ui.available_width() - 24.0, 26.0), Sense::click());
        let off_rect = off_slot.translate(vec2(12.0, 0.0));
        let off_hov = hover_of(ui, &off_resp);
        ui.painter().rect_filled(off_rect, 13.0, Color32::from_rgba_unmultiplied(245, 158, 11, (32.0 + 16.0 * off_hov) as u8));
        ui.painter().rect_stroke(off_rect, 13.0, Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(245, 158, 11, 130)), StrokeKind::Inside);
        ui.painter().text(off_rect.center(), Align2::CENTER_CENTER, "Offline Mode", bold(11.0), Color32::from_rgb(252, 211, 77));
        describe(&off_resp, "Offline Mode active — click to open Offline & Local");
        if off_resp.clicked() {
            out.push(Action::Go(Route::Offline));
        }
        ui.add_space(6.0);
    }

    let links = [
        (icon::HOUSE, "Home", Route::Home, String::new(), *app.route() == Route::Home),
        (icon::MAGNIFYING_GLASS, "Search", Route::Search(String::new()), String::new(), is_search),
        (icon::BOOKMARK_SIMPLE, "Library", Route::Liked, count(&app.saved.liked), is_library),
        (icon::CLOCK_COUNTER_CLOCKWISE, "History", Route::Recent, count(&app.saved.recent), is_history),
        (icon::CHART_BAR, "Stats", Route::Stats, if app.saved.stats_total_plays > 0 { app.saved.stats_total_plays.to_string() } else { String::new() }, *app.route() == Route::Stats),
        (icon::GEAR_SIX, "Settings", Route::Settings(SettingsTab::General), String::new(), is_settings),
    ];

    for (symbol, text, route, trailing, active) in links {
        if nav_item(ui, symbol, text, active, &trailing, app.saved.selection_glow, pal_color).clicked() {
            out.push(Action::Go(route));
        }
    }

    ui.add_space(14.0);
    let (sep_row, _) = ui.allocate_exact_size(vec2(ui.available_width(), 2.0), Sense::hover());
    ui.painter().hline(sep_row.x_range().shrink(14.0), sep_row.center().y, Stroke::new(1.0_f32, veil(0.08)));
    ui.add_space(12.0);

    // + New Playlist Button (Image 1)
    let (pl_slot, pl_resp) = ui.allocate_exact_size(vec2(ui.available_width() - 24.0, 36.0), Sense::click());
    let pl_rect = pl_slot.translate(vec2(12.0, 0.0));
    let pl_hov = hover_of(ui, &pl_resp);
    ui.painter().rect_filled(pl_rect, 8.0, veil(if is_light { 0.08 + 0.04 * pl_hov } else { 0.05 + 0.04 * pl_hov }));
    ui.painter().rect_stroke(pl_rect, 8.0, Stroke::new(1.0_f32, veil(0.10 + 0.08 * pl_hov)), StrokeKind::Inside);
    ui.painter().text(pos2(pl_rect.left() + 20.0, pl_rect.center().y), Align2::CENTER_CENTER, icon::PLUS, solid(14.0), pal_color);
    label(ui, pos2(pl_rect.left() + 38.0, pl_rect.center().y), Align2::LEFT_CENTER, "New Playlist", medium(13.0), t_color, pl_rect.width() - 50.0);
    if pl_resp.clicked() {
        out.push(Action::PromptCreatePlaylist);
    }
    ui.add_space(8.0);

    let (header_row, _) = ui.allocate_exact_size(vec2(ui.available_width(), 24.0), Sense::hover());
    label(ui, pos2(header_row.left() + 26.0, header_row.center().y), Align2::LEFT_CENTER, "PLAYLISTS", bold(11.0), FAINT, 120.0);

    if app.creating_playlist {
        ui.add_space(4.0);
        let mut create_name = None;
        let mut cancel = false;
        Frame::new()
            .inner_margin(Margin::symmetric(14, 6))
            .fill(RAISED)
            .corner_radius(6.0)
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    let re = ui.add(
                        egui::TextEdit::singleline(&mut app.new_playlist_name)
                            .hint_text("Playlist name...")
                            .desired_width(120.0),
                    );
                    if re.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                        create_name = Some(app.new_playlist_name.trim().to_string());
                    }
                    if ui.button(RichText::new("✓").color(pal_color)).clicked() {
                        create_name = Some(app.new_playlist_name.trim().to_string());
                    }
                    if ui.button(RichText::new("✕").color(MUTED)).clicked() {
                        cancel = true;
                    }
                });
            });
        if let Some(name) = create_name {
            if !name.is_empty() {
                out.push(Action::CreatePlaylist(name));
            } else {
                out.push(Action::CancelCreatePlaylist);
            }
        } else if cancel {
            out.push(Action::CancelCreatePlaylist);
        }
        ui.add_space(4.0);
    }

    let bottom_limit = area.bottom();
    let dl_box_h = 48.0;
    let dl_lift = if dl_active { dl_box_h + 8.0 } else { 0.0 };
    if dl_active {
        let dl_rect = Rect::from_min_size(
            pos2(area.left() + 10.0, bottom_limit - dl_box_h - 4.0),
            vec2(area.width() - 20.0, dl_box_h),
        );
        let dl_resp = ui.interact(dl_rect, Id::new("sidebar-dl-prog"), Sense::click());
        let dl_hov = hover_of(ui, &dl_resp);
        let pal_color = app.saved.theme_palette.color();
        ui.painter().rect_filled(dl_rect, 8.0, veil(0.06 + 0.05 * dl_hov));
        ui.painter().rect_stroke(dl_rect, 8.0, Stroke::new(1.0_f32, pal_color.gamma_multiply(0.35 + 0.25 * dl_hov)), StrokeKind::Inside);

        let icon_pos = pos2(dl_rect.left() + 18.0, dl_rect.top() + 16.0);
        ui.ctx().request_repaint_after(std::time::Duration::from_millis(60));
        let sym = if dl_hov > 0.2 { icon::X } else { icon::ARROW_DOWN };
        let sym_col = if dl_hov > 0.2 { Color32::from_rgb(248, 113, 113) } else { pal_color };
        ui.painter().text(icon_pos, Align2::CENTER_CENTER, sym, solid(14.0), sym_col);

        let title_str = dl_prog.active_title.as_deref().unwrap_or("Downloading...");
        let right_lbl = if dl_prog.queued_count > 0 {
            format!("{:.0}% +{}", dl_pct * 100.0, dl_prog.queued_count)
        } else {
            format!("{:.0}%", dl_pct * 100.0)
        };
        label(ui, pos2(dl_rect.left() + 34.0, dl_rect.top() + 16.0), Align2::LEFT_CENTER, title_str, medium(12.0), t_color, (dl_rect.width() - 104.0).max(40.0));
        label(ui, pos2(dl_rect.right() - 10.0, dl_rect.top() + 16.0), Align2::RIGHT_CENTER, &right_lbl, sans(11.5), pal_color, 64.0);

        let p_track = Rect::from_min_size(pos2(dl_rect.left() + 12.0, dl_rect.bottom() - 10.0), vec2(dl_rect.width() - 24.0, 3.5));
        ui.painter().rect_filled(p_track, 1.75, veil(0.12));
        let fill_w = p_track.width() * dl_pct;
        if fill_w > 0.0 {
            ui.painter().rect_filled(Rect::from_min_size(p_track.min, vec2(fill_w, 3.5)), 1.75, pal_color);
            let knob_x = p_track.left() + fill_w;
            ui.painter().circle_filled(pos2(knob_x, p_track.center().y), 3.5, pal_color);
            ui.painter().circle_filled(pos2(knob_x, p_track.center().y), 1.5, Color32::WHITE);
        }
        describe(&dl_resp, "Click to cancel active downloads");
        if dl_resp.clicked() {
            out.push(Action::CancelDownloads);
        }
    }

    let lift = dl_lift + if app.update.is_some() { UPDATE_HEIGHT } else { 0.0 };
    let offer = Rect::from_min_max(pos2(area.left(), bottom_limit - lift), pos2(area.right(), bottom_limit));
    update_offer(app, ui, offer, out);

    let height = (offer.top() - ui.cursor().top()).max(0.0);
    egui::ScrollArea::vertical().max_height(height).auto_shrink(false).show(ui, |ui| {
        // Render custom playlists first
        for pl in &app.saved.playlists {
            let (slot, response) = ui.allocate_exact_size(vec2(ui.available_width(), ROW_HEIGHT), Sense::click());
            let rect = slot.shrink2(vec2(12.0, 1.0));
            let active = matches!(app.route(), Route::CustomPlaylist(id) if id == &pl.id);
            let hover = hover_of(ui, &response);
            ui.painter()
                .rect_filled(rect, ROW_RADIUS, veil(if active { 0.08 } else { 0.05 * hover }));
            if active && app.saved.selection_glow {
                ui.painter().rect_stroke(rect.expand(1.0), ROW_RADIUS + 1.0, Stroke::new(1.0_f32, pal_color.gamma_multiply(0.35)), StrokeKind::Outside);
                ui.painter().rect_stroke(rect, ROW_RADIUS, Stroke::new(1.4_f32, pal_color.lerp_to_gamma(Color32::WHITE, 0.40)), StrokeKind::Inside);
            }
            let icon_rect = Rect::from_min_size(pos2(rect.left() + 8.0, rect.center().y - 20.0), Vec2::splat(40.0));
            ui.painter().rect_filled(icon_rect, 6.0, pal_color.gamma_multiply(0.14));
            ui.painter().text(icon_rect.center(), Align2::CENTER_CENTER, icon::PLAYLIST, glyph(20.0), pal_color);
            let (left, width) = (icon_rect.right() + 12.0, rect.right() - icon_rect.right() - 22.0);
            label(
                ui,
                pos2(left, rect.center().y - 9.0),
                Align2::LEFT_CENTER,
                &pl.name,
                medium(13.5),
                TEXT,
                width,
            );
            let song_count_str = if pl.songs.len() == 1 { "1 song".to_string() } else { format!("{} songs", pl.songs.len()) };
            label(
                ui,
                pos2(left, rect.center().y + 9.0),
                Align2::LEFT_CENTER,
                &song_count_str,
                sans(12.5),
                MUTED,
                width,
            );
            describe(&response, &pl.name);
            if response.clicked() {
                out.push(Action::Go(Route::CustomPlaylist(pl.id.clone())));
            }
        }

        // Pinned and library items
        let account_name = app.saved.account.as_ref().map(|a| a.name.as_str());
        let pinned = &app.saved.pinned;
        let own = app
            .library
            .iter()
            .filter(|item| !pinned.iter().any(|saved| saved.browse_id == item.browse_id));
        let entries: Vec<&Item> = pinned.iter().chain(own).collect();
        for item in entries {
            let (slot, response) = ui.allocate_exact_size(vec2(ui.available_width(), ROW_HEIGHT), Sense::click());
            let rect = slot.shrink2(vec2(12.0, 1.0));
            let active = matches!(app.route(), Route::Browse(id) if *id == item.browse_id);
            let hover = hover_of(ui, &response);
            ui.painter()
                .rect_filled(rect, ROW_RADIUS, veil(if active { 0.08 } else { 0.05 * hover }));
            if active && app.saved.selection_glow {
                ui.painter().rect_stroke(rect.expand(1.0), ROW_RADIUS + 1.0, Stroke::new(1.0_f32, pal_color.gamma_multiply(0.35)), StrokeKind::Outside);
                ui.painter().rect_stroke(rect, ROW_RADIUS, Stroke::new(1.4_f32, pal_color.lerp_to_gamma(Color32::WHITE, 0.40)), StrokeKind::Inside);
            }
            let art = Rect::from_min_size(pos2(rect.left() + 8.0, rect.center().y - 20.0), Vec2::splat(40.0));
            artwork(ui, &app.art, &item.thumb, art, if item.is_artist { 20.0 } else { 5.0 });
            let (left, width) = (art.right() + 12.0, rect.right() - art.right() - 22.0);
            let kind = sidebar_item_subtitle(item, account_name);
            label(
                ui,
                pos2(left, rect.center().y - 9.0),
                Align2::LEFT_CENTER,
                &item.title,
                medium(13.5),
                TEXT,
                width,
            );
            label(
                ui,
                pos2(left, rect.center().y + 9.0),
                Align2::LEFT_CENTER,
                kind.as_ref(),
                sans(12.5),
                MUTED,
                width,
            );
            describe(&response, &item.title);
            if response.clicked() {
                out.push(Action::Go(Route::Browse(item.browse_id.clone())));
            }
        }
        ui.add_space(12.0);
    });
}

fn update_offer(app: &App, ui: &Ui, slot: Rect, out: &mut Vec<Action>) {
    let Some(version) = &app.update else { return };
    let pal_color = app.saved.theme_palette.color();
    let row = slot.shrink2(vec2(12.0, 4.0));
    let response = ui.interact(row, Id::new("update-offer"), Sense::click());
    let hover = hover_of(ui, &response);
    ui.painter()
        .rect_filled(row, ROW_RADIUS, pal_color.gamma_multiply(0.14 + 0.08 * hover));
    let mark = pos2(row.left() + 24.0, row.center().y);
    if app.updating {
        egui::Spinner::new()
            .color(pal_color)
            .paint_at(ui, Rect::from_center_size(mark, Vec2::splat(16.0)));
    } else {
        ui.painter()
            .text(mark, Align2::CENTER_CENTER, icon::ARROW_CIRCLE_UP, solid(19.0), pal_color);
    }
    let text = if app.updating {
        if let Some(prog) = &app.update_progress {
            format!("Updating... {:.0}%", prog.percent * 100.0)
        } else {
            "Updating...".to_owned()
        }
    } else {
        format!("Update to {version}")
    };
    label(
        ui,
        pos2(row.left() + 48.0, row.center().y),
        Align2::LEFT_CENTER,
        &text,
        medium(13.5),
        TEXT,
        row.width() - 60.0,
    );
    describe(&response, &text);
    if app.updating {
        let pct = app.update_progress.as_ref().map(|p| p.percent).unwrap_or(0.01).clamp(0.0, 1.0);
        let track_rect = Rect::from_min_max(
            pos2(row.left(), row.bottom() - 3.0),
            pos2(row.right(), row.bottom()),
        );
        ui.painter().rect_filled(track_rect, 1.5, veil(0.15));
        let fill_rect = Rect::from_min_max(
            pos2(row.left(), row.bottom() - 3.0),
            pos2(row.left() + row.width() * pct, row.bottom()),
        );
        ui.painter().rect_filled(fill_rect, 1.5, pal_color);
    }
    if response.clicked() {
        out.push(Action::OpenUpdateDialog);
    }
}

fn sign_in_dialog(app: &mut App, ctx: &egui::Context, out: &mut Vec<Action>) {
    let Some(sign_in) = &mut app.sign_in else { return };
    let frame = Frame::new()
        .fill(rgb(0x15161A))
        .stroke(Stroke::new(1.0_f32, veil(0.08)))
        .corner_radius(18)
        .inner_margin(Margin::same(30));
    let modal = egui::Modal::new(Id::new("sign-in-dialog"))
        .frame(frame)
        .backdrop_color(shade(0.6))
        .show(ctx, |ui| {
            ui.set_width(430.0);
            let width = ui.available_width();
            let (head, _) = ui.allocate_exact_size(vec2(width, 44.0), Sense::hover());
            ui.painter()
                .text(head.left_center(), Align2::LEFT_CENTER, "Sign in", display(38.0), TEXT);
            let slot = Rect::from_center_size(pos2(head.right() - 16.0, head.center().y), Vec2::splat(34.0));
            let closed = icon_button(ui, slot, Id::new("sign-in-close"), icon::X, glyph(16.0), MUTED, "Close").clicked();
            ui.add_space(8.0);
            paragraph(ui, "Your own home feed and playlists from YouTube Music.", sans(14.0), MUTED, 2);
            ui.add_space(24.0);

            let (row, _) = ui.allocate_exact_size(vec2(width, 42.0), Sense::hover());
            if pill(ui, row.min, Id::new("sign-in-browser"), icon::GLOBE, "Continue in browser", true).clicked() && !sign_in.busy {
                out.push(Action::BrowserSignIn);
            }
            ui.add_space(12.0);
            paragraph(
                ui,
                "Opens a separate Edge or Chrome window. Sign in to Google there and it closes by itself.",
                sans(13.0),
                MUTED,
                3,
            );
            ui.add_space(22.0);

            eyebrow(ui, "Or paste your cookie", 0.0);
            let steps = [
                "1.  Open music.youtube.com in your browser and sign in.",
                "2.  Press F12, open Network and click a request to music.youtube.com.",
                "3.  Copy the whole cookie value under Request Headers and paste it here.",
            ];
            for step in steps {
                paragraph(ui, step, sans(13.0), MUTED, 2);
                ui.add_space(5.0);
            }
            ui.add_space(7.0);
            let background = ui.painter().add(Shape::Noop);
            let field = egui::ScrollArea::vertical().max_height(74.0).auto_shrink(false).show(ui, |ui| {
                let edit = egui::TextEdit::multiline(&mut sign_in.cookie)
                    .frame(false)
                    .margin(Margin::same(10))
                    .desired_width(f32::INFINITY)
                    .desired_rows(3)
                    .font(FontId::monospace(11.5))
                    .text_color(TEXT)
                    .hint_text(RichText::new("SID=...; SAPISID=...; LOGIN_INFO=...").color(FAINT));
                ui.add(edit);
            });
            ui.painter().set(
                background,
                RectShape::new(field.inner_rect, 10.0, veil(0.06), Stroke::new(1.0_f32, veil(0.08)), StrokeKind::Inside),
            );
            ui.add_space(14.0);
            let (row, _) = ui.allocate_exact_size(vec2(width, 42.0), Sense::hover());
            if pill(
                ui,
                row.min,
                Id::new("sign-in-cookie"),
                icon::CLIPBOARD_TEXT,
                "Use this cookie",
                false,
            )
            .clicked()
                && !sign_in.busy
            {
                out.push(Action::CookieSignIn);
            }

            if !sign_in.status.is_empty() {
                ui.add_space(18.0);
                let indent = if sign_in.busy { 26.0 } else { 0.0 };
                let status = fit(ui, &sign_in.status, medium(13.0), TEXT, width - indent, 3);
                let (row, _) = ui.allocate_exact_size(vec2(width, status.size().y.max(18.0)), Sense::hover());
                if sign_in.busy {
                    let pal_color = app.saved.theme_palette.color();
                    egui::Spinner::new()
                        .color(pal_color)
                        .paint_at(ui, Rect::from_min_size(row.min + vec2(0.0, 1.0), Vec2::splat(16.0)));
                }
                crate::emoji::paint_galley(ui.painter(), row.min + vec2(indent, 0.0), status, TEXT, &sign_in.status);
            }
            ui.add_space(20.0);
            paragraph(ui, crate::auth::SESSION_KEPT, sans(12.0), FAINT, 2);
            closed
        });
    if modal.inner || modal.should_close() {
        out.push(Action::CloseSignIn);
    }
}

fn update_dialog(app: &mut App, ctx: &egui::Context, out: &mut Vec<Action>) {
    if !app.update_dialog_open {
        return;
    }
    let Some(version) = &app.update else {
        return;
    };
    let version_str = version.clone();
    let pal_color = app.saved.theme_palette.color();

    let frame = Frame::new()
        .fill(Color32::from_rgb(18, 20, 28))
        .stroke(Stroke::new(1.5_f32, pal_color.gamma_multiply(0.40)))
        .corner_radius(18)
        .inner_margin(Margin::same(26));

    let modal = egui::Modal::new(Id::new("update-available-modal"))
        .frame(frame)
        .backdrop_color(shade(0.65))
        .show(ctx, |ui| {
            ui.set_width(450.0);
            let width = ui.available_width();

            // Header Row: Icon + Title + Close Button
            let (head, _) = ui.allocate_exact_size(vec2(width, 40.0), Sense::hover());
            let icon_center = pos2(head.left() + 18.0, head.center().y);
            ui.painter().circle_filled(icon_center, 18.0, pal_color.gamma_multiply(0.20));
            ui.painter().text(icon_center, Align2::CENTER_CENTER, icon::SPARKLE, solid(20.0), pal_color);
            label(ui, pos2(head.left() + 46.0, head.center().y), Align2::LEFT_CENTER, "Software Update Ready", display(24.0), TEXT, width - 85.0);

            let close_slot = Rect::from_center_size(pos2(head.right() - 14.0, head.center().y), Vec2::splat(28.0));
            let closed = icon_button(ui, close_slot, Id::new("update-close-btn"), icon::X, glyph(16.0), MUTED, "Close").clicked() && !app.updating;

            ui.add_space(8.0);
            paragraph(ui, "A new update for AURI is available directly from GitHub Releases.", sans(13.0), MUTED, 2);
            ui.add_space(14.0);

            // Version Badges Comparison Row
            let (v_row, _) = ui.allocate_exact_size(vec2(width, 32.0), Sense::hover());
            let cur_pill = Rect::from_min_size(pos2(v_row.left(), v_row.top()), vec2(140.0, 30.0));
            ui.painter().rect_filled(cur_pill, 15.0, veil(0.08));
            ui.painter().rect_stroke(cur_pill, 15.0, Stroke::new(1.0_f32, veil(0.12)), StrokeKind::Inside);
            let cur_lbl = format!("Current: v{}", crate::VERSION);
            ui.painter().text(cur_pill.center(), Align2::CENTER_CENTER, &cur_lbl, medium(12.0), MUTED);

            let arrow_center = pos2(cur_pill.right() + 18.0, v_row.center().y);
            ui.painter().text(arrow_center, Align2::CENTER_CENTER, icon::ARROW_RIGHT, solid(16.0), pal_color);

            let new_pill = Rect::from_min_size(pos2(arrow_center.x + 18.0, v_row.top()), vec2(140.0, 30.0));
            ui.painter().rect_filled(new_pill, 15.0, pal_color.gamma_multiply(0.20));
            ui.painter().rect_stroke(new_pill, 15.0, Stroke::new(1.5_f32, pal_color), StrokeKind::Inside);
            let new_lbl = format!("Latest: v{}", version_str);
            ui.painter().text(new_pill.center(), Align2::CENTER_CENTER, &new_lbl, bold(12.5), Color32::WHITE);

            ui.add_space(16.0);

            // Highlights card
            let card_frame = Frame::new()
                .fill(veil(0.04))
                .stroke(Stroke::new(1.0_f32, veil(0.08)))
                .corner_radius(10)
                .inner_margin(Margin::same(14));
            card_frame.show(ui, |ui| {
                ui.label(RichText::new("What's New in This Version:").strong().size(12.5).color(TEXT));
                ui.add_space(4.0);
                if !app.update_notes.is_empty() {
                    for note in app.update_notes.iter().take(6) {
                        let clean_note = note.replace("**", "");
                        ui.label(RichText::new(format!("• {clean_note}")).size(11.5).color(TEXT));
                    }
                } else {
                    ui.label(RichText::new("• Live Diagnostics & Logs Viewer (Ctrl+Shift+L / top-right icon)").size(11.5).color(TEXT));
                    ui.label(RichText::new("• 1-Click Diagnostic Report copying for instant playback troubleshooting").size(11.5).color(TEXT));
                    ui.label(RichText::new("• Audio device discovery & loss auto-detection").size(11.5).color(TEXT));
                    ui.label(RichText::new("• Seamless Live Audio Streaming & chunk recovery").size(11.5).color(TEXT));
                    ui.label(RichText::new("• Discord Rich Presence status & 1-click Listen Together").size(11.5).color(TEXT));
                }
            });

            ui.add_space(20.0);

            // Bottom Actions / Status
            if app.updating {
                let (prog_row, _) = ui.allocate_exact_size(vec2(width, 54.0), Sense::hover());
                let prog = app.update_progress.as_ref();
                let pct = prog.map(|p| p.percent).unwrap_or(0.01).clamp(0.0, 1.0);
                let stage = prog.map(|p| p.stage.as_str()).unwrap_or("Downloading update...");
                let speed_str = prog.map(|p| p.speed_string()).unwrap_or_default();
                let size_str = prog.map(|p| p.size_string()).unwrap_or_default();

                // Top label row (Stage on left, Speed & Size on right)
                let top_y = prog_row.top() + 6.0;
                let spin_center = pos2(prog_row.left() + 10.0, top_y + 6.0);
                egui::Spinner::new().color(pal_color).paint_at(ui, Rect::from_center_size(spin_center, Vec2::splat(14.0)));

                label(ui, pos2(prog_row.left() + 24.0, top_y + 6.0), Align2::LEFT_CENTER, stage, medium(12.5), TEXT, width * 0.55);

                let meta_text = match (!speed_str.is_empty(), !size_str.is_empty()) {
                    (true, true) => format!("{size_str}  •  {speed_str}"),
                    (false, true) => size_str,
                    (true, false) => speed_str,
                    (false, false) => String::new(),
                };
                if !meta_text.is_empty() {
                    ui.painter().text(pos2(prog_row.right(), top_y + 6.0), Align2::RIGHT_CENTER, &meta_text, medium(12.0), MUTED);
                }

                // Progress Bar Track & Fill
                let bar_y = prog_row.top() + 24.0;
                let bar_height = 8.0;
                let bar_rect = Rect::from_min_size(pos2(prog_row.left(), bar_y), vec2(width, bar_height));
                ui.painter().rect_filled(bar_rect, 4.0, veil(0.12));

                let fill_width = (width * pct).max(6.0);
                let fill_rect = Rect::from_min_size(pos2(prog_row.left(), bar_y), vec2(fill_width, bar_height));
                ui.painter().rect_filled(fill_rect, 4.0, pal_color);

                // Subtle reflective highlight inside the filled bar
                let hl_rect = Rect::from_min_size(pos2(prog_row.left() + 1.0, bar_y + 1.0), vec2((fill_width - 2.0).max(1.0), 2.0));
                ui.painter().rect_filled(hl_rect, 1.0, Color32::WHITE.gamma_multiply(0.25));

                // Bottom row: Reassurance note and percentage
                let bot_y = prog_row.top() + 42.0;
                label(ui, pos2(prog_row.left(), bot_y), Align2::LEFT_CENTER, "Please keep AURI open while the update completes", sans(11.5), MUTED, width - 80.0);
                ui.painter().text(pos2(prog_row.right(), bot_y), Align2::RIGHT_CENTER, format!("{:.0}%", pct * 100.0), bold(13.0), pal_color);
            } else {
                let (act_row, _) = ui.allocate_exact_size(vec2(width, 36.0), Sense::hover());

                // Later button
                let later_rect = Rect::from_min_size(pos2(act_row.left(), act_row.top()), vec2(90.0, 36.0));
                let later_resp = ui.interact(later_rect, Id::new("update-later-btn"), Sense::click());
                let l_hov = hover_of(ui, &later_resp);
                ui.painter().rect_filled(later_rect, 8.0, veil(0.06 + 0.05 * l_hov));
                ui.painter().rect_stroke(later_rect, 8.0, Stroke::new(1.0_f32, veil(0.12)), StrokeKind::Inside);
                ui.painter().text(later_rect.center(), Align2::CENTER_CENTER, "Later", medium(12.5), MUTED);
                if later_resp.clicked() {
                    out.push(Action::CloseUpdateDialog);
                }

                // Release notes button
                let rel_rect = Rect::from_min_size(pos2(later_rect.right() + 8.0, act_row.top()), vec2(130.0, 36.0));
                let rel_resp = ui.interact(rel_rect, Id::new("update-relnotes-btn"), Sense::click());
                let r_hov = hover_of(ui, &rel_resp);
                ui.painter().rect_filled(rel_rect, 8.0, veil(0.06 + 0.05 * r_hov));
                ui.painter().rect_stroke(rel_rect, 8.0, Stroke::new(1.0_f32, veil(0.12)), StrokeKind::Inside);
                ui.painter().text(rel_rect.center(), Align2::CENTER_CENTER, "Release Notes ↗", medium(12.5), TEXT);
                describe(&rel_resp, "Open full release notes and changelog on GitHub");
                if rel_resp.clicked() {
                    out.push(Action::OpenRelease);
                }

                // Update Now button (prominent)
                let upd_rect = Rect::from_min_size(pos2(act_row.right() - 140.0, act_row.top()), vec2(140.0, 36.0));
                let upd_resp = ui.interact(upd_rect, Id::new("update-install-btn"), Sense::click());
                let u_hov = hover_of(ui, &upd_resp);
                ui.painter().rect_filled(upd_rect, 8.0, pal_color.gamma_multiply(0.85 + 0.15 * u_hov));
                ui.painter().text(upd_rect.center(), Align2::CENTER_CENTER, "Update Now", bold(13.0), Color32::WHITE);
                if upd_resp.clicked() {
                    out.push(Action::GetUpdate);
                }
            }
            closed
        });

    if (modal.inner || modal.should_close()) && !app.updating {
        out.push(Action::CloseUpdateDialog);
    }
}

fn sync_invite_dialog(app: &mut App, ctx: &egui::Context, out: &mut Vec<Action>) {
    let Some(room) = app.pending_sync_join.clone() else {
        return;
    };
    let pal_color = app.saved.theme_palette.color();
    let frame = Frame::new()
        .fill(Color32::from_rgb(20, 22, 28))
        .stroke(Stroke::new(1.0_f32, veil(0.18)))
        .corner_radius(16.0)
        .shadow(Shadow {
            offset: [0, 12],
            blur: 32,
            spread: 0,
            color: shade(0.75),
        })
        .inner_margin(Margin::same(24));

    let modal = egui::Modal::new(Id::new("sync-invite-modal"))
        .frame(frame)
        .backdrop_color(shade(0.70))
        .show(ctx, |ui| {
            ui.set_width(380.0);
            let width = ui.available_width();

            // Icon + Title
            ui.vertical_centered(|ui| {
                let (icon_rect, _) = ui.allocate_exact_size(vec2(52.0, 52.0), Sense::hover());
                ui.painter().circle_filled(icon_rect.center(), 26.0, pal_color.gamma_multiply(0.20));
                ui.painter().circle_stroke(icon_rect.center(), 26.0, Stroke::new(1.0_f32, pal_color.gamma_multiply(0.5)));
                ui.painter().text(icon_rect.center(), Align2::CENTER_CENTER, icon::USERS, solid(24.0), pal_color);

                ui.add_space(10.0);
                ui.painter().text(pos2(icon_rect.center().x, ui.cursor().top() + 8.0), Align2::CENTER_CENTER, "Listen Together Invite", bold(17.5), TEXT);
                ui.add_space(20.0);

                paragraph(ui, "A friend has invited you to listen along with them in real-time.", sans(12.5), MUTED, 2);
            });

            ui.add_space(14.0);

            // Room Code Card
            let (chip, _) = ui.allocate_exact_size(vec2(width, 48.0), Sense::hover());
            ui.painter().rect_filled(chip, 10.0, pal_color.gamma_multiply(0.12));
            ui.painter().rect_stroke(chip, 10.0, Stroke::new(1.0_f32, pal_color.gamma_multiply(0.40)), StrokeKind::Inside);
            ui.painter().text(pos2(chip.center().x, chip.top() + 14.0), Align2::CENTER_CENTER, "ROOM CODE", bold(9.0), pal_color);
            ui.painter().text(pos2(chip.center().x, chip.bottom() - 14.0), Align2::CENTER_CENTER, &room, bold(15.0), TEXT);

            if app.sync_mode != crate::sync::SyncMode::Disconnected {
                ui.add_space(8.0);
                paragraph(ui, "⚠️ Note: Joining will leave your current session.", sans(11.0), Color32::from_rgb(251, 191, 36), 2);
            }

            ui.add_space(18.0);

            // Action Buttons Row: [Decline]  [Join Session]
            ui.horizontal(|ui| {
                let btn_w = (width - 12.0) / 2.0;

                // Decline Button
                let (dec_rect, dec_resp) = ui.allocate_exact_size(vec2(btn_w, 36.0), Sense::click());
                let dhov = hover_of(ui, &dec_resp);
                ui.painter().rect_filled(dec_rect, 10.0, veil(0.06 + 0.06 * dhov));
                ui.painter().rect_stroke(dec_rect, 10.0, Stroke::new(1.0_f32, veil(0.14)), StrokeKind::Inside);
                ui.painter().text(dec_rect.center(), Align2::CENTER_CENTER, "Decline", bold(12.5), if dhov > 0.1 { TEXT } else { MUTED });
                if dec_resp.clicked() {
                    out.push(Action::DismissSyncPrompt);
                }

                // Join Button
                let (join_rect, join_resp) = ui.allocate_exact_size(vec2(btn_w, 36.0), Sense::click());
                let jhov = hover_of(ui, &join_resp);
                ui.painter().rect_filled(join_rect, 10.0, pal_color.gamma_multiply(0.85 + 0.15 * jhov));
                ui.painter().text(join_rect.center(), Align2::CENTER_CENTER, "Join Session", bold(12.5), Color32::WHITE);
                if join_resp.clicked() {
                    out.push(Action::StartSyncJoin(room.clone()));
                    out.push(Action::DismissSyncPrompt);
                }
            });
        });

    if modal.should_close() {
        out.push(Action::DismissSyncPrompt);
    }
}

fn diagnostics_modal(app: &mut App, ctx: &egui::Context, out: &mut Vec<Action>) {
    if !app.diagnostics_open {
        return;
    }
    let pal_color = app.saved.theme_palette.color();

    let frame = Frame::new()
        .fill(Color32::from_rgb(14, 16, 22))
        .stroke(Stroke::new(1.5_f32, pal_color.gamma_multiply(0.40)))
        .corner_radius(16.0)
        .shadow(Shadow {
            offset: [0, 16],
            blur: 40,
            spread: 0,
            color: shade(0.85),
        })
        .inner_margin(Margin::same(20));

    let modal = egui::Modal::new(Id::new("auri-diagnostics-modal"))
        .frame(frame)
        .backdrop_color(shade(0.70))
        .show(ctx, |ui| {
            ui.set_width(740.0);
            let width = ui.available_width();

            // Header Row: Terminal Icon + Title + Close Button
            let (head, _) = ui.allocate_exact_size(vec2(width, 36.0), Sense::hover());
            let icon_center = pos2(head.left() + 16.0, head.center().y);
            ui.painter().circle_filled(icon_center, 16.0, pal_color.gamma_multiply(0.20));
            ui.painter().text(icon_center, Align2::CENTER_CENTER, icon::TERMINAL_WINDOW, solid(18.0), pal_color);
            label(
                ui,
                pos2(head.left() + 42.0, head.center().y),
                Align2::LEFT_CENTER,
                "AURI Diagnostics & Live Logs",
                display(20.0),
                TEXT,
                width - 150.0,
            );

            // Version badge
            let v_badge = Rect::from_center_size(pos2(head.right() - 65.0, head.center().y), vec2(60.0, 22.0));
            ui.painter().rect_filled(v_badge, 11.0, veil(0.08));
            ui.painter().text(v_badge.center(), Align2::CENTER_CENTER, format!("v{}", crate::VERSION), medium(11.0), MUTED);

            // Close button
            let close_slot = Rect::from_center_size(pos2(head.right() - 14.0, head.center().y), Vec2::splat(26.0));
            if icon_button(ui, close_slot, Id::new("diag-close-btn"), icon::X, glyph(16.0), MUTED, "Close (Esc)").clicked() {
                out.push(Action::CloseDiagnostics);
            }

            ui.add_space(8.0);
            paragraph(
                ui,
                "Live subsystem logs, decoder diagnostics, and streaming status. Use the buttons below to copy the report or inspect playback issues.",
                sans(12.0),
                MUTED,
                2,
            );
            ui.add_space(10.0);

            // System Quick Status Card
            let audio_dev = app.player.device_name();
            let has_audio = audio_dev.is_some();
            let is_loading = app.player.loading();
            let is_playing = app.playing();
            let cur_track = app.now_playing();
            let cur_err = app.player.current_error();

            let card_frame = Frame::new()
                .fill(Color32::from_rgb(20, 23, 31))
                .stroke(Stroke::new(1.0_f32, veil(0.12)))
                .corner_radius(10.0)
                .inner_margin(Margin::symmetric(14, 10));

            card_frame.show(ui, |ui| {
                ui.horizontal(|ui| {
                    // Audio Device Status Pill
                    let dev_text = if let Some(dev) = &audio_dev {
                        format!("🔊 Audio: {dev}")
                    } else {
                        "⚠️ Audio: NO OUTPUT DEVICE BOUND".to_string()
                    };
                    let dev_color = if has_audio { Color32::from_rgb(16, 185, 129) } else { Color32::from_rgb(239, 68, 68) };
                    ui.label(RichText::new(dev_text).size(11.5).color(dev_color).strong());

                    ui.separator();

                    // Playback status
                    let state_str = if is_loading {
                        "⏳ Loading stream..."
                    } else if is_playing {
                        "▶ Playing"
                    } else {
                        "⏸ Paused / Idle"
                    };
                    let state_color = if is_loading { Color32::from_rgb(245, 158, 11) } else if is_playing { pal_color } else { MUTED };
                    ui.label(RichText::new(state_str).size(11.5).color(state_color));

                    ui.separator();

                    // Track info
                    let trk_str = if let Some(t) = cur_track {
                        format!("🎵 {} ({})", t.title, t.video_id)
                    } else {
                        "🎵 No active track".to_string()
                    };
                    ui.add(egui::Label::new(RichText::new(trk_str).size(11.5).color(TEXT)).truncate());
                });

                if let Some(err) = &cur_err {
                    ui.add_space(4.0);
                    let err_copy = err.clone();
                    let resp = ui.add(egui::Label::new(RichText::new(format!("⚠️ Error: {err}")).size(11.5).color(Color32::from_rgb(239, 68, 68)).strong()).selectable(true));
                    resp.context_menu(|ui| {
                        if ui.button("📋 Copy error message").clicked() {
                            ui.ctx().copy_text(err_copy);
                            ui.close();
                        }
                    });
                }
            });

            ui.add_space(10.0);

            // Action Bar: Copy, Open Folder, Clear, Auto-scroll & Filter Tabs
            let raw_entries = crate::logger::entries();
            let total_count = raw_entries.len();
            let err_count = raw_entries.iter().filter(|e| e.level == crate::logger::LogLevel::Error || e.level == crate::logger::LogLevel::Warn).count();
            let stream_count = raw_entries.iter().filter(|e| e.level == crate::logger::LogLevel::Stream).count();
            let audio_count = raw_entries.iter().filter(|e| e.level == crate::logger::LogLevel::Audio).count();

            ui.horizontal(|ui| {
                // Copy Logs Button
                if ui.button(RichText::new("📋 Copy Logs").size(12.0).strong().color(Color32::WHITE)).clicked() {
                    out.push(Action::CopyLogs);
                }

                // Open Folder Button
                if ui.button(RichText::new("📂 Open Log Folder").size(12.0).color(TEXT)).clicked() {
                    out.push(Action::OpenLogFolder);
                }

                // Clear Logs Button (2-step confirm)
                let diag_clr_id = Id::new("diag-clear-confirm");
                let diag_armed = is_confirm_armed(ui, diag_clr_id);
                let diag_btn = if diag_armed {
                    egui::Button::new(RichText::new("Confirm?").size(12.0).strong().color(Color32::WHITE))
                        .fill(Color32::from_rgb(239, 68, 68))
                } else {
                    egui::Button::new(RichText::new("Clear").size(12.0).color(MUTED))
                };
                let diag_resp = ui.add(diag_btn);
                if confirm_step_clicked(ui, diag_clr_id, &diag_resp, diag_armed) {
                    out.push(Action::ClearLogs);
                }

                ui.separator();

                // Filter Buttons: All, Errors, Stream, Audio
                let mut filter_btn = |id_idx: usize, label_text: &str, count: usize| {
                    let active = app.diagnostics_filter == id_idx;
                    let text = format!("{label_text} ({count})");
                    let rt = if active {
                        RichText::new(text).size(11.5).strong().color(pal_color)
                    } else {
                        RichText::new(text).size(11.5).color(MUTED)
                    };
                    if ui.selectable_label(active, rt).clicked() {
                        app.diagnostics_filter = id_idx;
                    }
                };

                filter_btn(0, "All", total_count);
                filter_btn(1, "Errors", err_count);
                filter_btn(2, "Stream", stream_count);
                filter_btn(3, "Audio", audio_count);

                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.checkbox(&mut app.diagnostics_auto_scroll, "Auto-scroll");
                });
            });

            ui.add_space(8.0);

            // Log Console Area
            let filtered_entries: Vec<&crate::logger::LogEntry> = raw_entries
                .iter()
                .filter(|e| match app.diagnostics_filter {
                    1 => e.level == crate::logger::LogLevel::Error || e.level == crate::logger::LogLevel::Warn,
                    2 => e.level == crate::logger::LogLevel::Stream,
                    3 => e.level == crate::logger::LogLevel::Audio,
                    _ => true,
                })
                .collect();

            let console_frame = Frame::new()
                .fill(Color32::from_rgb(10, 11, 16))
                .stroke(Stroke::new(1.0_f32, veil(0.15)))
                .corner_radius(8.0)
                .inner_margin(Margin::same(10));

            console_frame.show(ui, |ui| {
                ui.set_height(280.0);
                if filtered_entries.is_empty() {
                    ui.vertical_centered(|ui| {
                        ui.add_space(110.0);
                        ui.label(RichText::new("No log records in this category yet.").size(13.0).color(MUTED));
                        ui.add_space(4.0);
                        ui.label(RichText::new("Play a song or perform actions to see live streaming logs.").size(11.5).color(FAINT));
                    });
                } else {
                    let mut scroll = egui::ScrollArea::vertical().max_height(280.0);
                    if app.diagnostics_auto_scroll {
                        scroll = scroll.stick_to_bottom(true);
                    }
                    scroll.show(ui, |ui| {
                        ui.style_mut().interaction.selectable_labels = true;
                        ui.set_width(ui.available_width());
                        for entry in &filtered_entries {
                            let (badge_color, badge_text) = match entry.level {
                                crate::logger::LogLevel::Error => (Color32::from_rgb(239, 68, 68), "[ERROR] "),
                                crate::logger::LogLevel::Warn => (Color32::from_rgb(245, 158, 11), "[WARN]  "),
                                crate::logger::LogLevel::Stream => (Color32::from_rgb(56, 189, 248), "[STREAM]"),
                                crate::logger::LogLevel::Audio => (Color32::from_rgb(16, 185, 129), "[AUDIO] "),
                                crate::logger::LogLevel::Info => (Color32::from_rgb(148, 163, 184), "[INFO]  "),
                            };
                            let msg_color = match entry.level {
                                crate::logger::LogLevel::Error => Color32::from_rgb(248, 113, 113),
                                crate::logger::LogLevel::Warn => Color32::from_rgb(252, 211, 77),
                                _ => Color32::from_rgb(226, 232, 240),
                            };

                            let mut job = LayoutJob::default();
                            // Timestamp
                            job.append(
                                &format!("{} ", entry.timestamp),
                                0.0,
                                TextFormat {
                                    font_id: FontId::monospace(11.0),
                                    color: Color32::from_rgb(100, 116, 139),
                                    ..Default::default()
                                },
                            );
                            // Level badge
                            job.append(
                                &format!("{badge_text} "),
                                0.0,
                                TextFormat {
                                    font_id: FontId::monospace(11.0),
                                    color: badge_color,
                                    ..Default::default()
                                },
                            );
                            // Component
                            job.append(
                                &format!("[{}] ", entry.component),
                                0.0,
                                TextFormat {
                                    font_id: FontId::monospace(11.0),
                                    color: Color32::from_rgb(167, 139, 250),
                                    ..Default::default()
                                },
                            );
                            // Message
                            job.append(
                                &entry.message,
                                0.0,
                                TextFormat {
                                    font_id: FontId::monospace(11.0),
                                    color: msg_color,
                                    ..Default::default()
                                },
                            );

                            let resp = ui.add(egui::Label::new(job).selectable(true));
                            let entry_msg = entry.message.clone();
                            let full_line = format!(
                                "{} {badge_text}[{}] {}",
                                entry.timestamp, entry.component, entry.message
                            );
                            resp.context_menu(|ui| {
                                if ui.button("📋 Copy message").clicked() {
                                    ui.ctx().copy_text(entry_msg);
                                    ui.close();
                                }
                                if ui.button("📋 Copy full log line").clicked() {
                                    ui.ctx().copy_text(full_line);
                                    ui.close();
                                }
                            });
                        }
                    });
                }
            });
        });

    if modal.should_close() {
        out.push(Action::CloseDiagnostics);
    }
}

fn underline_tab(ui: &Ui, at: Pos2, id: Id, text: &str, active: bool, accent: Color32, compact: bool) -> Response {
    let font = if active { bold(if compact { 13.0 } else { 13.5 }) } else { medium(if compact { 13.0 } else { 13.5 }) };
    let galley = fit(ui, text, font, TEXT, 140.0, 1);
    let pad_x = if compact { 10.0 } else { 14.0 };
    let h = if compact { 28.0 } else { 32.0 };
    let rect = Rect::from_min_size(at, vec2(galley.size().x + pad_x * 2.0, h));
    let response = ui.interact(rect, id, Sense::click());
    let hover = hover_of(ui, &response);
    let ink = if active { Color32::WHITE } else { MUTED.lerp_to_gamma(TEXT, hover) };
    crate::emoji::paint_galley_override(
        ui.painter(),
        rect.center() - galley.size() / 2.0 - vec2(0.0, 1.0),
        galley,
        ink,
        text,
    );
    if active {
        let bar_rect = Rect::from_min_max(
            pos2(rect.left() + pad_x * 0.5, rect.bottom() - 2.0),
            pos2(rect.right() - pad_x * 0.5, rect.bottom()),
        );
        ui.painter().rect_filled(bar_rect, 1.0, accent);
    } else if hover > 0.05 {
        let bar_rect = Rect::from_min_max(
            pos2(rect.left() + pad_x * 0.7, rect.bottom() - 1.5),
            pos2(rect.right() - pad_x * 0.7, rect.bottom()),
        );
        ui.painter().rect_filled(bar_rect, 1.0, veil(0.25 * hover));
    }
    describe(&response, text);
    response
}

fn queue_panel(app: &App, ui: &mut Ui, out: &mut Vec<Action>) {
    let area = ui.max_rect();
    let cover = app.now_playing().map(|item| app.saved.covers.of(item));
    let tint = cover
        .and_then(|cover| app.art.get(ui.ctx(), cover, BAR_ART))
        .map(|picture| picture.tint);
    let glow = mood(ui, "queue-glow", tint, PANEL, 0.3);

    match app.saved.queue_backdrop {
        crate::app::PanelBackdrop::Solid => {}
        crate::app::PanelBackdrop::Artwork => {
            // Full-height wash tinted by the playing cover, fading into the panel.
            wash(ui.painter(), area, tint.unwrap_or(glow), PANEL);
        }
        crate::app::PanelBackdrop::Glass => {
            let haze = Rect::from_min_size(area.min, vec2(area.width(), AMBIENT_HEIGHT.min(area.height())));
            wash(ui.painter(), haze, glow, PANEL);
        }
        crate::app::PanelBackdrop::Translucent => {
            // Sheer glass: a faint cover tint fading into a lifted plate, so
            // the canvas behind the panel still shows through.
            wash(ui.painter(), area, sheer(tint.unwrap_or(glow), 60), sheer(Color32::from_rgb(46, 50, 58), 150));
        }
        crate::app::PanelBackdrop::Unified => paint_page_backdrop(ui, app, area),
    }
    ui.painter().vline(area.left() + 0.5, area.y_range(), Stroke::new(1.0_f32, veil(0.06)));

    egui::ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
        Frame::new().inner_margin(Margin::same(20)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            let (q_head, _) = ui.allocate_exact_size(vec2(ui.available_width(), 24.0), Sense::hover());
            label(ui, pos2(q_head.left(), q_head.center().y), Align2::LEFT_CENTER, "NOW PLAYING", bold(11.0), FAINT, 120.0);
            if app.saved.queue_retractable {
                let col_resp = icon_button(
                    ui,
                    Rect::from_center_size(pos2(q_head.right() - 8.0, q_head.center().y), vec2(20.0, 20.0)),
                    Id::new("queue-collapse-btn"),
                    icon::CARET_RIGHT,
                    solid(15.0),
                    MUTED,
                    "Collapse queue",
                );
                if col_resp.clicked() {
                    out.push(Action::ToggleQueue);
                }
            }
            ui.add_space(4.0);

            let Some(item) = app.now_playing() else {
                message(
                    ui,
                    icon::VINYL_RECORD,
                    "Nothing playing",
                    "Pick a song and the queue lines up here.",
                );
                return;
            };
            let (head, cover) = ui.allocate_exact_size(vec2(ui.available_width(), QUEUE_ART), Sense::click());
            let art = Rect::from_min_size(head.min, Vec2::splat(QUEUE_ART));
            artwork(ui, &app.art, app.saved.covers.of(item), art, ART_RADIUS);
            let lift = hover_of(ui, &cover);
            ui.painter().rect_filled(art, ART_RADIUS, shade(0.4 * lift));
            ui.painter().text(
                art.center(),
                Align2::CENTER_CENTER,
                icon::ARROWS_OUT_SIMPLE,
                glyph(22.0),
                TEXT.gamma_multiply(lift),
            );
            describe(&cover, "Now playing");
            if cover.clicked() {
                out.push(Action::Expand(true));
            }
            let left = art.right() + 14.0;
            let title = fit(ui, &item.title, bold(15.5), TEXT, head.right() - left, 2);
            let top = head.center().y - (title.size().y + 22.0) / 2.0;
            let below = pos2(left, top + title.size().y + 12.0);
            crate::emoji::paint_galley(ui.painter(), pos2(left, top), title, TEXT, &item.title);
            byline(ui, out, item, Id::new("queue-artist"), below, sans(13.0), head.right() - left);
            ui.add_space(26.0);
            queue_rows(app, ui, true, out);
        });
    });
}

fn lyrics_mini_pill(ui: &Ui, rect: Rect, id: Id, text: &str, active: bool, accent: Color32, hint: &str) -> Response {
    let resp = ui.interact(rect, id, Sense::click());
    let hov = hover_of(ui, &resp);
    let fill = if active {
        accent.gamma_multiply(0.22)
    } else {
        Color32::from_white_alpha((12.0 + 18.0 * hov) as u8)
    };
    ui.painter().rect_filled(rect, 6.0, fill);
    if active {
        ui.painter().rect_stroke(rect, 6.0, Stroke::new(1.0_f32, accent.gamma_multiply(0.5)), StrokeKind::Inside);
    }
    let ink = if active { accent } else { MUTED.lerp_to_gamma(Color32::WHITE, hov) };
    ui.painter().text(rect.center(), Align2::CENTER_CENTER, text, medium(11.0), ink);
    describe(&resp, hint);
    resp
}

fn format_offset_badge(offset_ms: i64) -> String {
    let secs = offset_ms as f32 / 1000.0;
    if offset_ms > 0 {
        format!("+{secs:.1}s")
    } else {
        format!("{secs:.1}s")
    }
}

fn paint_lyrics_galley(
    ui: &Ui,
    pos: Pos2,
    galley: std::sync::Arc<egui::Galley>,
    color: Color32,
    blur_radius: f32,
    active_glow: f32,
) {
    if blur_radius <= 0.15 {
        if active_glow > 0.01 {
            let glow_col = Color32::from_white_alpha((26.0 * active_glow) as u8);
            for (dx, dy) in [(-1.5, 0.0), (1.5, 0.0), (0.0, -1.5), (0.0, 1.5)] {
                ui.painter().galley_with_override_text_color(pos + vec2(dx, dy), galley.clone(), glow_col);
            }
        }
        ui.painter().galley_with_override_text_color(pos, galley, color);
        return;
    }
    // 24-point Vogel-spiral Gaussian disk: uniform non-banded coverage with zero spoked moire.
    const SAMPLES: usize = 24;
    const GOLDEN_ANGLE: f32 = 2.39996323;
    let mut weights = [0.0_f32; SAMPLES];
    let mut offsets = [Vec2::ZERO; SAMPLES];
    let mut total_w = 0.0_f32;
    for i in 0..SAMPLES {
        let frac = (i as f32 + 0.5) / (SAMPLES as f32);
        let norm_r = frac.sqrt();
        let angle = (i as f32) * GOLDEN_ANGLE;
        let r = blur_radius * norm_r;
        offsets[i] = vec2(angle.cos() * r, angle.sin() * r);
        let w = (-2.4 * norm_r * norm_r).exp();
        weights[i] = w;
        total_w += w;
    }
    // Slight >1.0 energy factor compensates for premultiplied dark-backdrop attenuation at wide radii.
    let norm = 1.45 / total_w.max(0.001);
    for i in 0..SAMPLES {
        let tap_col = color.gamma_multiply((weights[i] * norm).clamp(0.02, 0.25));
        ui.painter().galley_with_override_text_color(pos + offsets[i], galley.clone(), tap_col);
    }
}

fn lyrics_view_mode(app: &App, ui: &mut Ui, out: &mut Vec<Action>) {
    let pal_color = app.saved.theme_palette.color();
    let lyrics = match app.lyrics.as_ref().map(|(_, words)| words) {
        Some(Words::Ready(lyrics)) => lyrics,
        Some(Words::Missing) => {
            message(
                ui,
                icon::SUBTITLES,
                "No lyrics for this song",
                "YouTube Music and lrclib do not have them yet.",
            );
            ui.add_space(8.0);
            let retry_rect = Rect::from_center_size(pos2(ui.available_rect_before_wrap().center().x, ui.cursor().top() + 16.0), vec2(156.0, 30.0));
            if lyrics_mini_pill(ui, retry_rect, Id::new("lyrics-retry-missing"), "Search lrclib.net", false, pal_color, "Retry lookup on lrclib.net").clicked() {
                out.push(Action::RefetchLyrics(true));
            }
            return;
        }
        Some(Words::Failed) => {
            message(ui, icon::WARNING_CIRCLE, "Lyrics did not load", "Could not fetch lyrics right now.");
            ui.add_space(8.0);
            let retry_rect = Rect::from_center_size(pos2(ui.available_rect_before_wrap().center().x, ui.cursor().top() + 16.0), vec2(116.0, 30.0));
            if lyrics_mini_pill(ui, retry_rect, Id::new("lyrics-retry-fail"), "Try again", false, pal_color, "Retry loading lyrics").clicked() {
                out.push(Action::RefetchLyrics(false));
            }
            return;
        }
        Some(Words::Loading) | None => {
            let pulse = veil(0.05 + 0.025 * (ui.input(|input| input.time) * 3.2).sin() as f32);
            ui.ctx().request_repaint_after(Duration::from_millis(60));
            ui.add_space(18.0);
            for share in [0.68, 0.88, 0.52, 0.78, 0.62, 0.42] {
                let (row, _) = ui.allocate_exact_size(vec2(ui.available_width(), 38.0), Sense::hover());
                let w = row.width() * share;
                let x = if app.saved.lyrics_align_center {
                    row.center().x - w * 0.5
                } else {
                    row.left() + 4.0
                };
                let bar = Rect::from_min_size(pos2(x, row.top() + 8.0), vec2(w, 18.0));
                ui.painter().rect_filled(bar, 6.0, pulse);
            }
            return;
        }
    };

    let item = app.now_playing();
    let vid = item.map(|it| it.video_id.clone()).unwrap_or_default();
    let offset_ms = app.saved.lyrics_offsets.get(&vid).copied().unwrap_or(0);
    let is_synced = lyrics.synced && app.saved.lyrics_synced_mode;
    let align_center = app.saved.lyrics_align_center;
    let romanize = app.saved.lyrics_romanized;

    // 1. Sleek Top Controls Bar
    let (ctrl_row, _) = ui.allocate_exact_size(vec2(ui.available_width(), 28.0), Sense::hover());
    let src_text = if is_synced { "Synced" } else { "Unsynced" };
    label(
        ui,
        pos2(ctrl_row.left() + 2.0, ctrl_row.center().y),
        Align2::LEFT_CENTER,
        src_text,
        sans(11.0),
        Color32::from_white_alpha(125),
        (ctrl_row.width() - 285.0).max(50.0),
    );

    let mut cx_r = ctrl_row.right();
    let cy = ctrl_row.center().y;

    // Alignment toggle
    let al_rect = Rect::from_center_size(pos2(cx_r - 12.0, cy), vec2(24.0, 22.0));
    if icon_button(
        ui,
        al_rect,
        Id::new("lyr-align-btn"),
        icon::TEXT_ALIGN_CENTER,
        glyph(13.0),
        if app.saved.lyrics_align_center { pal_color } else { MUTED },
        if app.saved.lyrics_align_center { "Center aligned (click for left)" } else { "Left aligned (click for center)" },
    )
    .clicked()
    {
        out.push(Action::SetLyricsAlignCenter(!app.saved.lyrics_align_center));
    }
    cx_r -= 28.0;

    // Font Size A+ / A-
    let plus_rect = Rect::from_center_size(pos2(cx_r - 13.0, cy), vec2(24.0, 22.0));
    if lyrics_mini_pill(ui, plus_rect, Id::new("lyr-font-up"), "A+", false, pal_color, "Increase lyric font size").clicked() {
        out.push(Action::SetLyricsFontSize((app.saved.lyrics_font_size + 2.0).clamp(16.0, 36.0)));
    }
    cx_r -= 26.0;
    let minus_rect = Rect::from_center_size(pos2(cx_r - 13.0, cy), vec2(24.0, 22.0));
    if lyrics_mini_pill(ui, minus_rect, Id::new("lyr-font-down"), "A−", false, pal_color, "Decrease lyric font size").clicked() {
        out.push(Action::SetLyricsFontSize((app.saved.lyrics_font_size - 2.0).clamp(16.0, 36.0)));
    }
    cx_r -= 30.0;

    // Script Toggle: Original language script (default) vs Phonetic English-letter script (NOT translation)
    let script_w = 56.0;
    let script_rect = Rect::from_center_size(pos2(cx_r - script_w * 0.5, cy), vec2(script_w, 22.0));
    let script_label = if romanize { "English" } else { "Original" };
    let script_hint = if romanize {
        "Phonetic English script (not translated) — click for original script"
    } else {
        "Original language script — click for phonetic English script (not translated)"
    };
    if lyrics_mini_pill(ui, script_rect, Id::new("lyr-romanize"), script_label, romanize, pal_color, script_hint).clicked() {
        out.push(Action::SetLyricsRomanized(!romanize));
    }
    cx_r -= script_w + 6.0;

    // Sync Offset Nudge (-0.5s | 0.0s | +0.5s) when synced
    if lyrics.synced && !vid.is_empty() {
        let p_rect = Rect::from_center_size(pos2(cx_r - 12.0, cy), vec2(22.0, 22.0));
        if lyrics_mini_pill(ui, p_rect, Id::new("lyr-off-plus"), "+", false, pal_color, "Shift lyrics +0.5s earlier").clicked() {
            out.push(Action::NudgeLyricsOffset(vid.clone(), 500));
        }
        cx_r -= 24.0;

        if offset_ms != 0 {
            let badge_w = 42.0;
            let rst_rect = Rect::from_center_size(pos2(cx_r - badge_w * 0.5, cy), vec2(badge_w, 22.0));
            if lyrics_mini_pill(ui, rst_rect, Id::new("lyr-off-reset"), &format_offset_badge(offset_ms), true, pal_color, "Click to reset sync offset").clicked() {
                out.push(Action::NudgeLyricsOffset(vid.clone(), 0));
            }
            cx_r -= badge_w + 2.0;
        }

        let m_rect = Rect::from_center_size(pos2(cx_r - 12.0, cy), vec2(22.0, 22.0));
        if lyrics_mini_pill(ui, m_rect, Id::new("lyr-off-minus"), "−", false, pal_color, "Shift lyrics −0.5s later").clicked() {
            out.push(Action::NudgeLyricsOffset(vid.clone(), -500));
        }
    }

    ui.add_space(4.0);

    // 2. Scrollable Lyrics Body
    let position = app.player.position_ms();
    let effective_pos = (position as i64 + offset_ms).max(0) as u64;
    let sung = if is_synced {
        lyrics.lines.iter().rposition(|(start, _)| *start <= effective_pos)
    } else {
        None
    };

    if is_synced && app.playing() {
        ui.ctx().request_repaint_after(Duration::from_millis(24));
    }

    let follow_id = Id::new(("lyrics-follow", &vid));
    let moved = ui.data(|data| data.get_temp::<Option<usize>>(follow_id)) != Some(sung);
    ui.data_mut(|data| data.insert_temp(follow_id, sung));

    let body_rect = ui.available_rect_before_wrap();
    let pointer_in_body = ui.rect_contains_pointer(body_rect);
    let scroll_grace_id = Id::new(("lyrics-manual-scroll-time", &vid));
    let catchup_id = Id::new(("lyrics-auto-scroll-catchup", &vid));
    let now = ui.input(|i| i.time);
    let user_scrolled = pointer_in_body && ui.input(|i| i.raw_scroll_delta.y.abs() > 0.1 || i.smooth_scroll_delta.y.abs() > 0.1);
    if user_scrolled {
        ui.data_mut(|data| {
            data.insert_temp(scroll_grace_id, now);
            data.insert_temp(catchup_id, true);
        });
    }

    let last_manual_scroll = ui.data(|data| data.get_temp::<f64>(scroll_grace_id)).unwrap_or(0.0);
    const MANUAL_SCROLL_GRACE_SECS: f64 = 3.5;
    let in_grace_period = last_manual_scroll > 0.0 && (now - last_manual_scroll) < MANUAL_SCROLL_GRACE_SECS;
    let mut needs_catchup = ui.data(|data| data.get_temp::<bool>(catchup_id)).unwrap_or(false);

    if moved && in_grace_period {
        ui.data_mut(|data| data.insert_temp(catchup_id, true));
        needs_catchup = true;
    }

    let base_sz = app.saved.lyrics_font_size.clamp(18.0, 36.0);
    let dim_unsung = app.saved.lyrics_dim_unsung.clamp(0.10, 0.80);
    let sense = if lyrics.synced { Sense::click() } else { Sense::hover() };

    let mut snap_back = false;
    let top_pad = if is_synced { (body_rect.height() * 0.34).max(56.0) } else { 24.0 };
    let bot_pad = if is_synced { (body_rect.height() * 0.45).max(72.0) } else { 48.0 };
    let scroll_anim_id = Id::new(("lyrics-smooth-scroll-y", &vid));
    let mut active_center_in_content: Option<f32> = None;

    let mut scroll = egui::ScrollArea::vertical()
        .id_salt(("lyrics-scroll", &vid))
        .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
        .auto_shrink([false, false]);
    if is_synced && !in_grace_period && !user_scrolled {
        if let Some(smooth_y) = ui.data(|d| d.get_temp::<f32>(scroll_anim_id)) {
            scroll = scroll.vertical_scroll_offset(smooth_y);
        }
    }

    let scroll_out = scroll.show(ui, |ui| {
        let width = ui.available_width();
        let content_top = ui.cursor().top();
        ui.add_space(top_pad);

            for (index, (start, line)) in lyrics.lines.iter().enumerate() {
                if line.is_empty() {
                    ui.add_space(16.0);
                    continue;
                }

                let current = sung == Some(index);
                let dist = sung.map_or(0usize, |s| s.abs_diff(index));
                let lit = ui
                    .ctx()
                    .animate_bool_with_time(Id::new(("lyr-lit", &vid, index)), current || !is_synced, 0.28);

                // Animated instrumental interlude (`♪`)
                if line == "♪" {
                    let (rect, response) = ui.allocate_exact_size(vec2(width, 38.0), sense);
                    if lyrics.synced && response.clicked() {
                        let target_ms = (*start as i64 - offset_ms).max(0) as u64;
                        out.push(Action::Seek(target_ms));
                        snap_back = true;
                    }
                    if current {
                        active_center_in_content = Some(rect.center().y - content_top);
                    }
                    if ui.is_rect_visible(rect) {
                        let cx_dot = if align_center { rect.center().x } else { rect.left() + 26.0 };
                        let cy_dot = rect.center().y;
                        let next_start = lyrics.lines.get(index + 1).map(|(t, _)| *t).unwrap_or(start + 4000);
                        let span = next_start.saturating_sub(*start).max(1500) as f32;
                        let prog = if current {
                            ((effective_pos.saturating_sub(*start)) as f32 / span).clamp(0.0, 1.0)
                        } else {
                            0.0
                        };
                        for d in 0..3 {
                            let dx = cx_dot + (d as f32 - 1.0) * 14.0;
                            let threshold = (d as f32 + 0.5) / 3.0;
                            let wave = if current {
                                0.55 + 0.45 * ((now * 3.8 - d as f64 * 0.7).sin() as f32 * 0.5 + 0.5)
                            } else {
                                0.25
                            };
                            let alpha = if current && prog >= threshold { 1.0 } else { wave * if current { 0.85 } else { 0.45 } };
                            let rad = if current { 4.2 + 1.0 * wave } else { 3.2 };
                            ui.painter().circle_filled(pos2(dx, cy_dot), rad, Color32::WHITE.gamma_multiply(alpha));
                        }
                    }
                    ui.add_space(10.0);
                    continue;
                }

                let shown_line = if romanize {
                    crate::ytm::romanize_line(line)
                } else {
                    line.clone()
                };
                let font = if current { bold(base_sz) } else { medium(base_sz) };
                let text_max_w = (width - 56.0).max(120.0);

                let mut job = LayoutJob::simple(shown_line, font, TEXT, text_max_w);
                if align_center {
                    job.halign = Align::Center;
                }
                job.wrap = TextWrapping {
                    max_width: text_max_w,
                    max_rows: usize::MAX,
                    break_anywhere: false,
                    overflow_character: None,
                };
                let galley = ui.painter().layout_job(job);
                let row_h = galley.size().y + 22.0;
                let (rect, response) = ui.allocate_exact_size(vec2(width, row_h), sense);

                if lyrics.synced && response.clicked() {
                    let target_ms = (*start as i64 - offset_ms).max(0) as u64;
                    out.push(Action::Seek(target_ms));
                    snap_back = true;
                }

                if current {
                    active_center_in_content = Some(rect.center().y - content_top);
                }

                if !ui.is_rect_visible(rect) {
                    continue;
                }

                let hover = hover_of(ui, &response);
                if hover > 0.05 && !current {
                    ui.painter().rect_filled(rect.expand2(vec2(6.0, 0.0)), 8.0, Color32::from_white_alpha((12.0 * hover) as u8));
                }

                // Sharp current + 1-line prev/next (dist <= 1); progressive blur & dim for dist >= 2
                let (base_alpha, base_blur) = if !is_synced {
                    (0.92, 0.0)
                } else if current {
                    (1.0, 0.0)
                } else {
                    match dist {
                        1 => (dim_unsung.max(0.58), 0.0),
                        2 => (dim_unsung.max(0.38), 2.6),
                        3 => (dim_unsung.max(0.24), 4.2),
                        _ => (dim_unsung.max(0.14), 5.8),
                    }
                };
                let target_alpha = (base_alpha + (1.0 - base_alpha) * 0.80 * hover).clamp(0.12, 1.0);
                let target_blur = base_blur * (1.0 - hover);
                let eff_alpha = ui.ctx().animate_value_with_time(Id::new(("lyr-alpha", &vid, index)), target_alpha, 0.42);
                let eff_blur = ui.ctx().animate_value_with_time(Id::new(("lyr-blur", &vid, index)), target_blur, 0.42);
                let ink = Color32::WHITE.gamma_multiply(eff_alpha);

                let text_pos = if align_center {
                    pos2(rect.center().x, rect.center().y - galley.size().y * 0.5)
                } else {
                    pos2(rect.left() + 4.0, rect.center().y - galley.size().y * 0.5)
                };

                let active_glow = if current && is_synced { lit } else { 0.0 };
                paint_lyrics_galley(ui, text_pos, galley, ink, eff_blur, active_glow);

                // Hover timestamp badge on synced lyrics
                if lyrics.synced && hover > 0.20 {
                    let ts_str = clock(*start);
                    ui.painter().text(
                        pos2(rect.right() - 6.0, rect.center().y),
                        Align2::RIGHT_CENTER,
                        ts_str,
                        sans(11.0),
                        Color32::from_white_alpha((165.0 * hover) as u8),
                    );
                }

                if lyrics.synced {
                    point_at(&response);
                    describe(&response, "Click to seek to this line");
                }
            }

            ui.add_space(bot_pad);
        });

    if snap_back {
        ui.data_mut(|data| {
            data.insert_temp(scroll_grace_id, 0.0);
            data.insert_temp(catchup_id, false);
        });
    }

    if is_synced {
        let max_scroll = (scroll_out.content_size.y - body_rect.height()).max(0.0);
        if (!in_grace_period || snap_back) && !user_scrolled {
            if let Some(center_y) = active_center_in_content {
                let target_y = (center_y - body_rect.height() * 0.44).clamp(0.0, max_scroll);
                let curr_y = ui.data(|d| d.get_temp::<f32>(scroll_anim_id)).unwrap_or(target_y);
                let dt = ui.input(|i| i.stable_dt).clamp(0.001, 0.05);
                let factor = 1.0 - (-dt * 7.5).exp();
                let next_y = if (target_y - curr_y).abs() < 0.4 {
                    target_y
                } else {
                    curr_y + (target_y - curr_y) * factor
                };
                ui.data_mut(|d| d.insert_temp(scroll_anim_id, next_y));
                if (target_y - next_y).abs() >= 0.4 {
                    ui.ctx().request_repaint();
                }
            }
        } else {
            ui.data_mut(|d| d.insert_temp(scroll_anim_id, scroll_out.state.offset.y));
        }
    }

    // Floating "Sync to live" pill if user manually scrolled away while playing
    if is_synced && (in_grace_period || needs_catchup) {
        let pill_w = 112.0;
        let pill_rect = Rect::from_center_size(pos2(body_rect.center().x, body_rect.bottom() - 22.0), vec2(pill_w, 28.0));
        let pill_resp = ui.interact(pill_rect, Id::new("lyr-sync-live"), Sense::click());
        let p_hov = hover_of(ui, &pill_resp);
        ui.painter().rect_filled(pill_rect, 14.0, pal_color.lerp_to_gamma(Color32::WHITE, 0.15 * p_hov));
        let ink = contrast_text_for(pal_color);
        ui.painter().text(pill_rect.center(), Align2::CENTER_CENTER, "Sync to live", bold(11.5), ink);
        describe(&pill_resp, "Jump back to current lyric line");
        if pill_resp.clicked() {
            ui.data_mut(|data| {
                data.insert_temp(scroll_grace_id, 0.0);
                data.insert_temp(catchup_id, true);
            });
        }
    }
}

fn queue_row(ui: &Ui, app: &App, item: &Item, slot: Rect, hover: f32) -> (Pos2, f32) {
    ui.painter()
        .rect_filled(slot.expand2(vec2(8.0, 0.0)), ROW_RADIUS, veil(0.06 * hover));
    let art = Rect::from_min_size(pos2(slot.left(), slot.center().y - 20.0), Vec2::splat(40.0));
    artwork(ui, &app.art, app.saved.covers.of(item), art, 5.0);
    let (left, width) = (art.right() + 12.0, slot.right() - art.right() - 44.0);
    label(
        ui,
        pos2(left, slot.center().y - 9.0),
        Align2::LEFT_CENTER,
        &item.title,
        medium(13.5),
        TEXT,
        width,
    );
    (pos2(left, slot.center().y + 9.0), width)
}

fn queue_rows(app: &App, ui: &mut Ui, heading: bool, out: &mut Vec<Action>) -> bool {
    let queue = &app.saved.queue;
    let upcoming = app.saved.current.map_or(0, |current| current + 1);
    if upcoming >= queue.len() {
        return false;
    }
    if heading {
        eyebrow(ui, "Next up", 0.0);
    }

    let filter_id = Id::new("queue-filter-text");
    let mut filter_text = ui.data(|d| d.get_temp::<String>(filter_id)).unwrap_or_default();

    let search_w = ui.available_width();
    let (search_row, _) = ui.allocate_exact_size(vec2(search_w, 26.0), Sense::hover());
    ui.painter().rect_filled(search_row, 13.0, veil(0.035));
    ui.painter().rect_stroke(search_row, 13.0, Stroke::new(1.0_f32, veil(0.07)), StrokeKind::Inside);
    ui.painter().text(pos2(search_row.left() + 10.0, search_row.center().y), Align2::LEFT_CENTER, icon::MAGNIFYING_GLASS, glyph(12.0), MUTED);

    let edit_rect = Rect::from_min_max(pos2(search_row.left() + 26.0, search_row.top() + 2.0), pos2(search_row.right() - 24.0, search_row.bottom() - 2.0));
    let mut edit_ui = ui.new_child(UiBuilder::new().max_rect(edit_rect));
    let mut new_text = filter_text.clone();
    let edit_resp = edit_ui.add(egui::TextEdit::singleline(&mut new_text).hint_text("").frame(false));
    if edit_resp.changed() {
        filter_text = new_text.clone();
        ui.data_mut(|d| d.insert_temp(filter_id, new_text));
    }
    if !filter_text.is_empty() {
        let clear_rect = Rect::from_center_size(pos2(search_row.right() - 12.0, search_row.center().y), vec2(16.0, 16.0));
        let clear_resp = ui.interact(clear_rect, Id::new("clear-queue-filter"), Sense::click());
        ui.painter().text(clear_rect.center(), Align2::CENTER_CENTER, icon::X, glyph(11.0), MUTED);
        if clear_resp.clicked() {
            ui.data_mut(|d| d.insert_temp(filter_id, String::new()));
            filter_text.clear();
        }
    }
    ui.add_space(6.0);

    if !filter_text.is_empty() {
        let query_lower = filter_text.to_lowercase();
        let matching: Vec<(usize, &Item)> = (upcoming..queue.len())
            .filter_map(|idx| {
                let it = &queue[idx];
                if it.title.to_lowercase().contains(&query_lower) || it.subtitle.to_lowercase().contains(&query_lower) {
                    Some((idx, it))
                } else {
                    None
                }
            })
            .collect();

        if matching.is_empty() {
            label(ui, pos2(ui.cursor().left() + 10.0, ui.cursor().top() + 12.0), Align2::LEFT_CENTER, "No upcoming tracks match filter", sans(12.5), MUTED, search_w);
            ui.add_space(32.0);
            return true;
        }

        for (actual_idx, item) in matching {
            let (slot, response) = ui.allocate_exact_size(vec2(ui.available_width(), QUEUE_ROW), Sense::click());
            let hover = hover_of(ui, &response);
            queue_row(ui, app, item, slot, hover);
            if response.clicked() {
                out.push(Action::Jump(actual_idx));
            }
        }
        return true;
    }

    let top = ui.cursor().top();
    let pointer = ui.ctx().pointer_interact_pos();
    let grab = Id::new("queue-grab");
    let rows: Vec<(Rect, Response)> = (upcoming..queue.len())
        .map(|_| ui.allocate_exact_size(vec2(ui.available_width(), QUEUE_ROW), Sense::click_and_drag()))
        .collect();
    let carried = rows.iter().position(|(_, row)| row.dragged() || row.drag_stopped());
    if let (Some((slot, _)), Some(pointer)) = (rows.iter().find(|(_, row)| row.drag_started()), pointer) {
        ui.data_mut(|data| data.insert_temp(grab, pointer.y - slot.top()));
    }
    let held = ui.data(|data| data.get_temp::<f32>(grab)).unwrap_or(QUEUE_ROW / 2.0);
    let moving = carried.zip(pointer).map(|(from, pointer)| {
        let lifted = pointer.y - held;
        let over = ((lifted + QUEUE_ROW / 2.0 - top) / QUEUE_ROW).floor().max(0.0) as usize;
        (from, over.min(rows.len() - 1), lifted)
    });
    let glide = if moving.is_some() { 0.12 } else { 0.0 };
    for (at, (slot, response)) in rows.iter().enumerate() {
        let (index, item) = (upcoming + at, &queue[upcoming + at]);
        let aside = match moving {
            Some((from, to, _)) if from < at && at <= to => -QUEUE_ROW,
            Some((from, to, _)) if to <= at && at < from => QUEUE_ROW,
            _ => 0.0,
        };
        let aside = ui.ctx().animate_value_with_time(response.id.with("aside"), aside, glide);
        let slot = slot.translate(vec2(0.0, aside));
        if moving.is_some_and(|(from, ..)| from == at) || !ui.is_rect_visible(slot) {
            continue;
        }
        let hover = hover_of(ui, response);
        let (below, width) = queue_row(ui, app, item, slot, hover);
        byline(ui, out, item, response.id.with("artist"), below, sans(12.5), width);
        describe(response, &item.title);
        if hover > 0.0 {
            let close = Rect::from_center_size(pos2(slot.right() - 12.0, slot.center().y), Vec2::splat(28.0));
            let tone = MUTED.gamma_multiply(hover);
            if icon_button(
                ui,
                close,
                response.id.with("remove"),
                icon::X,
                glyph(13.0),
                tone,
                "Remove from queue",
            )
            .clicked()
            {
                out.push(Action::Remove(index));
            }
        }
        if response.clicked() {
            out.push(Action::Jump(index));
        }
    }

    let Some((from, to, lifted)) = moving else { return true };
    let (slot, response) = &rows[from];
    if response.drag_stopped() {
        let gap = if to > from { to + 1 } else { to };
        out.push(Action::Move(upcoming + from, upcoming + gap));
        return true;
    }

    if let Some(pos) = pointer {
        let clip = ui.clip_rect();
        let edge_margin = 55.0;
        let mut scroll_dy = 0.0;
        if pos.y < clip.top() + edge_margin {
            let dist = (clip.top() + edge_margin - pos.y).clamp(0.0, edge_margin);
            scroll_dy = (dist / edge_margin).powf(1.4) * 16.0;
        } else if pos.y > clip.bottom() - edge_margin {
            let dist = (pos.y - (clip.bottom() - edge_margin)).clamp(0.0, edge_margin);
            scroll_dy = -((dist / edge_margin).powf(1.4) * 16.0);
        }
        if scroll_dy.abs() > 0.001 {
            ui.scroll_with_delta(vec2(0.0, scroll_dy));
            ui.ctx().request_repaint();
        }
    }

    ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
    let lifted = slot.translate(vec2(0.0, lifted - slot.top()));
    let plate = lifted.expand2(vec2(8.0, 0.0));
    let layer = egui::LayerId::new(egui::Order::Tooltip, grab);
    let ghost = ui.new_child(UiBuilder::new().layer_id(layer).max_rect(lifted));
    let shadow = Shadow {
        offset: [0, 8],
        blur: 24,
        spread: 0,
        color: shade(0.5),
    };
    ghost.painter().add(shadow.as_shape(plate, ROW_RADIUS));
    ghost.painter().rect_filled(plate, ROW_RADIUS, FLOATING);
    let item = &queue[upcoming + from];
    let (below, width) = queue_row(&ghost, app, item, lifted, 0.0);
    label(&ghost, below, Align2::LEFT_CENTER, &item.subtitle, sans(12.5), MUTED, width);
    true
}

fn now_playing(app: &App, ui: &mut Ui, out: &mut Vec<Action>) -> Color32 {
    let area = ui.max_rect();
    let Some(item) = app.now_playing() else { return PANEL };
    let shown = entrance(ui, Id::new("now-playing"));
    ui.set_opacity(shown);
    let cover = app.saved.covers.of(item);
    let pal_color = app.saved.theme_palette.color();
    let lyrics = app.saved.lyrics_open;
    let focus_lyrics = lyrics && app.saved.lyrics_focus_mode;
    let floating_bar_pad = if app.saved.bar_layout != BarLayout::Docked { 96.0 } else { 0.0 };

    let tint = |size: f32| app.art.get(ui.ctx(), cover, size).map(|picture| picture.tint);
    let glow = mood(ui, "stage", tint(STAGE_ART).or_else(|| tint(BAR_ART)), PANEL, 0.46);
    let mut glow = dimmed(glow, STAGE_LUMINANCE);
    match app.art.get(ui.ctx(), cover, 1.0) {
        Some(blur) => {
            let fill = Rect::from_center_size(area.center(), Vec2::splat(area.width().max(area.height())));
            let dark = Color32::from_gray(STAGE_BLUR);
            egui::Image::from_texture((blur.id, fill.size())).tint(dark).paint_at(ui, fill);
            wash(ui.painter(), area, Color32::TRANSPARENT, PANEL);
            let scale = |channel: u8| (channel as u16 * STAGE_BLUR as u16 / 255) as u8;
            glow = Color32::from_rgb(scale(blur.tint.r()), scale(blur.tint.g()), scale(blur.tint.b()));
        }
        None => wash(ui.painter(), area, glow, PANEL),
    }

    let close = Rect::from_center_size(area.min + vec2(44.0, 42.0), Vec2::splat(38.0));
    if icon_button(ui, close, Id::new("stage-close"), icon::CARET_DOWN, glyph(19.0), MUTED, "Collapse").clicked() {
        out.push(Action::Expand(false));
    }

    if focus_lyrics {
        // Focus / Cinema Lyrics Stage: compact header + wide centered editorial lyrics
        let max_w = (area.width() - 120.0).clamp(360.0, 780.0);
        let top_rect = Rect::from_center_size(pos2(area.center().x, area.top() + 44.0), vec2(max_w, 52.0));
        let art = Rect::from_min_size(top_rect.min + vec2(0.0, 3.0), Vec2::splat(46.0));
        artwork(ui, &app.art, cover, art, 8.0);
        let t_left = art.right() + 14.0;
        let t_w = (top_rect.width() - 210.0).max(120.0);
        label(ui, pos2(t_left, top_rect.center().y - 9.0), Align2::LEFT_CENTER, &item.title, bold(16.0), Color32::WHITE, t_w);
        byline(ui, out, item, Id::new("focus-stage-artist"), pos2(t_left, top_rect.center().y + 10.0), sans(13.0), t_w);

        let split_rect = Rect::from_center_size(pos2(top_rect.right() - 48.0, top_rect.center().y), vec2(92.0, 28.0));
        if lyrics_mini_pill(ui, split_rect, Id::new("stage-exit-focus"), "Split view", false, pal_color, "Return to Split Stage").clicked() {
            out.push(Action::SetLyricsFocusMode(false));
        }

        let body = Rect::from_min_max(pos2(top_rect.left(), top_rect.bottom() + 14.0), pos2(top_rect.right(), area.bottom() - 16.0 - floating_bar_pad));
        let mut list = ui.new_child(UiBuilder::new().id_salt("stage-focus-lyrics").max_rect(body));
        lyrics_view_mode(app, &mut list, out);
        return PANEL.lerp_to_gamma(glow, shown);
    }

    // Rebalanced Split Stage (Reference 1): wide borderless lyrics column when Lyrics tab is active
    let column = if lyrics {
        (area.width() * 0.50).clamp(400.0, 680.0)
    } else {
        (area.width() * 0.34).clamp(320.0, 440.0)
    };
    let stage = Rect::from_min_max(area.min, pos2(area.right() - column - 32.0, area.bottom() - floating_bar_pad));
    let side = (stage.width() - 96.0).min(stage.height() - 230.0).clamp(120.0, STAGE_ART);

    let centered = |text: &str, font: FontId, color: Color32, rows: usize| {
        crate::emoji::layout_text(
            ui,
            text,
            font,
            color,
            Align::Center,
            TextWrapping {
                max_width: (stage.width() - 64.0).min(side.max(440.0)),
                max_rows: rows,
                break_anywhere: false,
                overflow_character: Some('…'),
            },
        )
    };
    let size = match item.title.chars().count() {
        0..=18 => 48.0,
        19..=40 => 38.0,
        _ => 32.0,
    };
    let title = centered(&item.title, display(size), TEXT, 2);
    let artist = centered(&item.subtitle, sans(16.0), MUTED, 1);
    let block = side + 28.0 + title.size().y + 8.0 + artist.size().y;
    let top = (stage.center().y - block / 2.0).max(stage.top() + 56.0);
    let art = Rect::from_min_size(pos2(stage.center().x - side / 2.0, top), Vec2::splat(side));
    let shadow = Shadow {
        offset: [0, 22],
        blur: 56,
        spread: 0,
        color: shade(0.45),
    };
    ui.painter().add(shadow.as_shape(art, 18.0));
    artwork(ui, &app.art, cover, art, 18.0);
    let below = art.bottom() + 28.0;
    let lower = below + title.size().y + 8.0;
    crate::emoji::paint_galley(ui.painter(), pos2(stage.center().x, below), title, TEXT, &item.title);
    let origin = pos2(stage.center().x, lower);
    crate::emoji::paint_galley(ui.painter(), origin, artist.clone(), MUTED, &item.subtitle);
    artist_links(ui, out, item, Id::new("stage-artist"), origin, &artist);

    // Open borderless right stage area (Reference 1: no boxed dark container)
    let card = Rect::from_min_max(
        pos2(stage.right(), area.top() + 28.0),
        pos2(area.right() - 32.0, area.bottom() - 16.0 - floating_bar_pad),
    );
    if !lyrics {
        ui.painter().rect_filled(card, 18.0, shade(0.22));
    }

    let tab_y = card.top() + 8.0;
    let mut at = pos2(card.left() + if lyrics { 4.0 } else { 18.0 }, tab_y);
    for (text, shows_lyrics) in [("UP NEXT", false), ("LYRICS", true)] {
        let tab_resp = underline_tab(ui, at, Id::new(("stage-tab", text)), text, lyrics == shows_lyrics, Color32::WHITE, false);
        if tab_resp.clicked() {
            out.push(Action::ShowLyrics(shows_lyrics));
        }
        at.x = tab_resp.rect.right() + 12.0;
    }

    if lyrics {
        let focus_rect = Rect::from_center_size(pos2(card.right() - 14.0, tab_y + 16.0), vec2(26.0, 26.0));
        if icon_button(ui, focus_rect, Id::new("stage-enter-focus"), icon::ARROWS_OUT_SIMPLE, glyph(15.0), MUTED, "Focus Cinema Lyrics").clicked() {
            out.push(Action::SetLyricsFocusMode(true));
        }
    }

    let body = Rect::from_min_max(pos2(card.left(), card.top() + 52.0), card.max);
    let mut list = ui.new_child(UiBuilder::new().id_salt("stage-card").max_rect(body));
    if lyrics {
        lyrics_view_mode(app, &mut list, out);
    } else {
        let margin = Margin {
            left: 20,
            right: 20,
            top: 6,
            bottom: 14,
        };
        egui::ScrollArea::vertical()
            .id_salt("stage-queue-scroll")
            .auto_shrink(false)
            .show(&mut list, |ui| {
                Frame::new().inner_margin(margin).show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    if !queue_rows(app, ui, false, out) {
                        message(ui, icon::QUEUE, "Nothing queued", "Songs you add line up here.");
                    }
                });
            });
    }
    PANEL.lerp_to_gamma(glow, shown)
}

fn player_bar(app: &App, ui: &mut Ui, out: &mut Vec<Action>) -> Scrub {
    let bar = ui.max_rect();
    let (deck, rounding) = match app.saved.bar_layout {
        BarLayout::Docked => (bar, 0.0),
        BarLayout::FloatingPill | BarLayout::MiniCapsule => (bar, bar.height() * 0.5),
    };
    let mid = deck.center().y + 2.0;
    let item = app.now_playing();
    let p_dur = app.player.duration_ms();
    let duration = if p_dur > 0 {
        p_dur
    } else {
        item.and_then(|it| parse_duration_str_to_ms(&it.duration)).unwrap_or(0)
    };
    let raw_pos = if app.playing() {
        app.player.position_ms()
    } else {
        app.resume_at.unwrap_or_else(|| app.player.position_ms())
    };
    let cur_pos = if duration > 0 { raw_pos.min(duration) } else { raw_pos };
    if app.playing() {
        ui.ctx().request_repaint_after(Duration::from_millis(50));
    }
    let cover = item.map(|item| app.saved.covers.of(item));
    let tint = cover
        .and_then(|cover| app.art.get(ui.ctx(), cover, BAR_ART))
        .map(|picture| picture.tint);
    let pal_color = app.saved.theme_palette.color();

    let floating = app.saved.bar_layout != BarLayout::Docked;
    let unified = app.saved.bar_backdrop == crate::app::PanelBackdrop::Unified;
    // Unified removes the plate entirely when the deck is docked into the page
    // frame; a floating deck still needs a glass veil, otherwise its controls
    // sit unreadable on top of the page content.
    let bare = unified && !floating;

    // Floating bar drop shadow so it visibly pops above page content
    if floating && !bare {
        ui.painter().rect_filled(deck.translate(vec2(0.0, 4.0)), rounding, Color32::from_black_alpha(85));
        ui.painter().rect_filled(deck.translate(vec2(0.0, 10.0)).expand(2.0), rounding + 2.0, Color32::from_black_alpha(45));
        ui.painter().rect_filled(deck.translate(vec2(0.0, 18.0)).expand(5.0), rounding + 4.0, Color32::from_black_alpha(20));
    }

    // Deck Background: Glass / Translucent / Solid / Artwork / Unified + Opacity / Grain
    let opacity = match app.saved.bar_backdrop {
        crate::app::PanelBackdrop::Solid => 1.0,
        crate::app::PanelBackdrop::Translucent => app.saved.bar_opacity.clamp(0.15, 1.0) * 0.5,
        crate::app::PanelBackdrop::Unified if floating => 0.62,
        crate::app::PanelBackdrop::Unified => 0.0,
        _ => app.saved.bar_opacity.clamp(0.15, 1.0),
    };
    let mut deck_base = if floating {
        if app.saved.theme_mode == ThemeMode::Light {
            Color32::from_rgb(245, 245, 248)
        } else {
            Color32::from_rgb(20, 21, 26)
        }
    } else {
        PANEL
    };
    // Sheer glass: lift the plate above the canvas behind it so it reads.
    if app.saved.bar_backdrop == crate::app::PanelBackdrop::Translucent {
        deck_base = deck_base.lerp_to_gamma(Color32::from_rgb(140, 146, 158), 0.30);
    }
    // Artwork backdrop: blend the deck plate toward the playing cover's tint.
    if app.saved.bar_backdrop == crate::app::PanelBackdrop::Artwork {
        if let Some(tint) = tint {
            deck_base = deck_base.lerp_to_gamma(tint, 0.38);
        }
    }
    let bg_color = Color32::from_rgba_unmultiplied(deck_base.r(), deck_base.g(), deck_base.b(), (opacity * 255.0) as u8);
    if !bare {
        ui.painter().rect_filled(deck, rounding, bg_color);
    }
    // Light accents (e.g. Monochrome Glass) would wash the whole deck out and
    // hide the white transport controls, so dim light glow tints back down.
    let active_tint = tint
        .or_else(|| Some(pal_color))
        .map(|c| if is_light_color(c) { c.gamma_multiply(0.45) } else { c });
    let glow_left = mood(ui, "bar-glow-left", active_tint, PANEL, 0.42 * opacity);
    let glow_mid = mood(ui, "bar-glow-mid", active_tint, PANEL, 0.14 * opacity);
    let glow_right = mood(ui, "bar-glow-right", active_tint, PANEL, 0.03 * opacity);
    if !bare {
        if rounding > 0.0 {
            paint_rounded_gradient(ui.painter(), deck, rounding, glow_left, glow_right);
        } else {
            horizontal_wash_3(ui.painter(), deck, glow_left, glow_mid, glow_right);
        }
        if app.saved.bar_layout == BarLayout::FloatingPill || app.saved.bar_layout == BarLayout::MiniCapsule {
            ui.painter().rect_stroke(
                deck,
                rounding,
                Stroke::new(1.0_f32, Color32::from_white_alpha(36)),
                StrokeKind::Inside,
            );
        }
        if app.saved.bar_grain {
            paint_glass_grain(ui.painter(), deck, rounding, app.saved.bar_grain_strength);
        }
    }

    if app.saved.bar_layout == BarLayout::MiniCapsule {
        let pal_color = app.saved.theme_palette.color();
        let art_center = pos2(deck.left() + 28.0, mid);
        let angle = if app.playing() && !app.saved.performance_mode {
            let minimized = ui.ctx().input(|i| i.viewport().minimized == Some(true));
            if !minimized {
                ui.ctx().request_repaint_after(Duration::from_millis(33));
            }
            (ui.ctx().input(|i| i.time) * 1.5) as f32
        } else {
            0.0
        };
        let cover_str = item.map_or("", |it| app.saved.covers.of(it));
        rotating_circular_artwork(ui, &app.art, cover_str, art_center, 18.0, angle, pal_color);

        let title_x = deck.left() + 54.0;
        let title_w = (deck.center().x - 70.0 - title_x).max(60.0);
        let title_str = item.map_or("AURI", |it| it.title.as_str());
        let sub_str = item.map_or("Ready", |it| it.subtitle.as_str());
        label(ui, pos2(title_x, mid - 8.0), Align2::LEFT_CENTER, title_str, medium(12.0), TEXT, title_w);
        label(ui, pos2(title_x, mid + 8.0), Align2::LEFT_CENTER, sub_str, sans(10.0), MUTED, title_w);

        let play_center = pos2(deck.center().x + 20.0, mid);
        let play_rect = Rect::from_center_size(play_center, vec2(30.0, 30.0));
        let play_resp = ui.interact(play_rect, Id::new("capsule-bar-play"), Sense::click());
        let active = item.is_some();
        ui.painter().circle_filled(play_center, 14.0, if active { TEXT } else { veil(0.14) });
        let symbol = if app.playing() { icon::PAUSE } else { icon::PLAY };
        ui.painter().text(play_center, Align2::CENTER_CENTER, symbol, solid(14.0), if active { PANEL } else { FAINT });
        if play_resp.clicked() {
            out.push(Action::Toggle);
        }

        let prev_rect = Rect::from_center_size(pos2(play_center.x - 30.0, mid), vec2(24.0, 24.0));
        if icon_button(ui, prev_rect, Id::new("capsule-bar-prev"), icon::SKIP_BACK, solid(13.0), if active { TEXT } else { FAINT }, "Previous").clicked() {
            out.push(Action::Previous);
        }

        let next_rect = Rect::from_center_size(pos2(play_center.x + 30.0, mid), vec2(24.0, 24.0));
        if icon_button(ui, next_rect, Id::new("capsule-bar-next"), icon::SKIP_FORWARD, solid(13.0), if active { TEXT } else { FAINT }, "Next").clicked() {
            out.push(Action::Next);
        }

        let vol_rect = Rect::from_center_size(pos2(deck.right() - 56.0, mid), vec2(24.0, 24.0));
        let vol_resp = icon_button(
            ui,
            vol_rect,
            Id::new("capsule-bar-vol"),
            if app.saved.volume <= 0.001 { icon::SPEAKER_SIMPLE_SLASH } else { icon::SPEAKER_HIGH },
            glyph(14.0),
            MUTED,
            &format!("Volume: {:.0}% (Scroll to adjust)", app.saved.volume * 100.0),
        );
        let scroll_delta = ui.input(|i| i.raw_scroll_delta.y);
        if vol_resp.hovered() && scroll_delta.abs() > 0.1 {
            let next_vol = (app.saved.volume + scroll_delta.signum() * 0.05).clamp(0.0, 1.0);
            out.push(Action::Volume(next_vol));
        }
        if vol_resp.clicked() {
            let next_vol = if app.saved.volume > 0.05 { 0.0 } else { 0.70 };
            out.push(Action::Volume(next_vol));
        }

        let expand_rect = Rect::from_center_size(pos2(deck.right() - 26.0, mid), vec2(24.0, 24.0));
        let exp_symbol = if app.expanded { icon::ARROWS_IN_SIMPLE } else { icon::ARROWS_OUT_SIMPLE };
        if icon_button(ui, expand_rect, Id::new("capsule-bar-exp"), exp_symbol, glyph(13.0), MUTED, "Toggle Now Playing").clicked() {
            out.push(Action::Expand(!app.expanded));
        }

        // Compact scrubber centered under the prev/play/next cluster.
        let scrub_track = Rect::from_center_size(pos2(play_center.x, deck.bottom() - 4.5), vec2(150.0, 3.0));
        let sense = if duration > 0 { Sense::click_and_drag() } else { Sense::hover() };
        let scrub_resp = ui.interact(scrub_track.expand(4.0), Id::new("capsule-bar-scrub"), sense);
        if let (true, Some(pointer)) = (scrub_resp.dragged() || scrub_resp.clicked(), scrub_resp.interact_pointer_pos()) {
            if duration > 0 {
                let fraction = ((pointer.x - scrub_track.left()) / scrub_track.width()).clamp(0.0, 1.0);
                out.push(Action::Seek((fraction * duration as f32) as u64));
            }
        }
        let pos_ms = cur_pos;
        let frac = if duration > 0 { (pos_ms as f32 / duration as f32).clamp(0.0, 1.0) } else { 0.0 };
        ui.painter().rect_filled(scrub_track, 1.5, veil(0.14));
        let fill_rect = Rect::from_min_size(scrub_track.min, vec2(scrub_track.width() * frac, 3.0));
        ui.painter().rect_filled(fill_rect, 1.5, pal_color);
        let thumb_x = scrub_track.left() + scrub_track.width() * frac;
        ui.painter().circle_filled(pos2(thumb_x, scrub_track.center().y), 4.0, pal_color);
        ui.painter().circle_filled(pos2(thumb_x, scrub_track.center().y), 1.8, Color32::WHITE);
        if item.is_some() || duration > 0 {
            label(
                ui,
                pos2(scrub_track.left() - 6.0, scrub_track.center().y - 1.0),
                Align2::RIGHT_CENTER,
                &clock(cur_pos),
                sans(9.5),
                MUTED,
                34.0,
            );
            label(
                ui,
                pos2(scrub_track.right() + 6.0, scrub_track.center().y - 1.0),
                Align2::LEFT_CENTER,
                &clock(duration),
                sans(9.5),
                MUTED,
                34.0,
            );
        }

        return Scrub {
            played: frac,
            buffered: if item.is_some() { app.player.buffered() } else { 0.0 },
            hover: scrub_resp.hovered() as i32 as f32,
        };
    }

    let backdrop = ui.interact(deck, Id::new("bar-backdrop"), Sense::click());
    if backdrop.clicked() && item.is_some() {
        out.push(Action::Expand(!app.expanded));
    }

    // YouTube-Music-style center block: the transport row sits slightly above
    // center with an always-visible scrubber and time labels below it.
    let (row_y, scrub_y) = match app.saved.bar_layout {
        BarLayout::FloatingPill => (mid - 15.0, mid + 15.0),
        _ => (mid - 16.0, mid + 22.0),
    };
    // Floating decks get a compact scrubber tucked under the transport
    // buttons instead of the wide docked-style line.
    let half = if app.saved.bar_layout == BarLayout::FloatingPill {
        110.0
    } else {
        (deck.width() * 0.30).clamp(120.0, 320.0)
    };
    let (track_rect, zone) = {
        let track = Rect::from_min_max(
            pos2(deck.center().x - half, scrub_y - 1.5),
            pos2(deck.center().x + half, scrub_y + 1.5),
        );
        let zone = track.expand2(vec2(4.0, 8.0));
        (track, zone)
    };
    let sense = if duration > 0 { Sense::click_and_drag() } else { Sense::hover() };
    let scrubber = ui.interact(zone, Id::new("scrubber"), sense);
    if duration > 0 {
        point_at(&scrubber);
    }
    let fraction_at = |pointer: Pos2| ((pointer.x - track_rect.left()) / track_rect.width()).clamp(0.0, 1.0);
    let pointed = scrubber.interact_pointer_pos().map(fraction_at);
    let mut position = cur_pos;
    if let (true, Some(fraction)) = (scrubber.dragged() || scrubber.is_pointer_button_down_on(), pointed) {
        position = (fraction * duration as f32) as u64;
    }
    if let (true, Some(fraction)) = (scrubber.clicked() || scrubber.drag_stopped(), pointed) {
        out.push(Action::Seek((fraction * duration as f32) as u64));
    }
    let played_frac = if duration > 0 { (position as f32 / duration as f32).clamp(0.0, 1.0) } else { 0.0 };
    let scrub = Scrub {
        played: played_frac,
        buffered: if item.is_some() { app.player.buffered() } else { 0.0 },
        hover: ui
            .ctx()
            .animate_bool_with_time(scrubber.id, scrubber.hovered() || scrubber.dragged(), HOVER_TIME),
    };

    let scrub_h = 3.0 + 1.0 * scrub.hover;
    let track = Rect::from_min_size(pos2(track_rect.left(), track_rect.center().y - scrub_h * 0.5), vec2(track_rect.width(), scrub_h));
    let span = |fraction: f32| Rect::from_min_size(track.min, vec2(track.width() * fraction, scrub_h));
    let track_bg = if app.saved.bar_layout == BarLayout::Docked { veil(0.12) } else { veil(0.18) };
    ui.painter().rect_filled(track, 1.5, track_bg);
    ui.painter().rect_filled(span(scrub.buffered), 1.5, veil(0.28));
    let played = span(scrub.played);
    // Dark under-edge so a light accent (Monochrome Glass) fill stays readable
    // over glass decks and light artwork bleed-through.
    if is_light_color(pal_color) && played.width() > 0.5 {
        ui.painter().rect_filled(played.expand(1.0), 1.5, Color32::from_black_alpha(80));
    }
    ui.painter().rect_filled(played, 1.5, pal_color);
    let thumb_x = track.left() + track.width() * scrub.played;
    let thumb_r = 4.0 + 1.5 * scrub.hover;
    ui.painter().circle_filled(pos2(thumb_x, track.center().y), thumb_r, pal_color);
    ui.painter().circle_filled(pos2(thumb_x, track.center().y), thumb_r * 0.45, Color32::WHITE);
    label(
        ui,
        pos2(track_rect.left() - 8.0, scrub_y),
        Align2::RIGHT_CENTER,
        &clock(if duration > 0 { position.min(duration) } else { position }),
        sans(11.0),
        MUTED,
        46.0,
    );
    label(
        ui,
        pos2(track_rect.right() + 8.0, scrub_y),
        Align2::LEFT_CENTER,
        &clock(duration),
        sans(11.0),
        MUTED,
        46.0,
    );

    match item {
        Some(item) => {
            let art = Rect::from_min_size(pos2(deck.left() + 18.0, mid - BAR_ART / 2.0), Vec2::splat(BAR_ART));
            artwork(ui, &app.art, app.saved.covers.of(item), art, 6.0);
            let left = art.right() + 14.0;
            let center_left = (track_rect.left() - 56.0).min(deck.center().x - 116.0);
            let width = (center_left - left - 86.0).max(40.0);
            let title = label(
                ui,
                pos2(left, mid - 10.0),
                Align2::LEFT_CENTER,
                &item.title,
                medium(14.0),
                TEXT,
                width,
            );
            let reach = left + fit(ui, &item.subtitle, sans(12.5), MUTED, width, 1).size().x;
            let zone = Rect::from_min_max(art.min, pos2(title.right().max(reach), art.bottom()));
            let open = ui.interact(zone, Id::new("bar-now-playing"), Sense::click());
            let lift = hover_of(ui, &open);
            let symbol = if app.expanded { icon::CARET_DOWN } else { icon::CARET_UP };
            ui.painter().rect_filled(art, 6.0, shade(0.55 * lift));
            ui.painter()
                .text(art.center(), Align2::CENTER_CENTER, symbol, glyph(20.0), TEXT.gamma_multiply(lift));
            describe(&open, "Now playing");
            if open.clicked() {
                out.push(Action::Expand(!app.expanded));
            }
            let below = pos2(left, mid + 10.0);
            let artist = byline(ui, out, item, Id::new("bar-artist"), below, sans(12.5), width);
            let liked = app.saved.liked.iter().any(|liked| liked.video_id == item.video_id);
            let slot = Rect::from_center_size(pos2(title.right().max(artist.right()) + 26.0, mid), Vec2::splat(34.0));
            let (font, color, hint) = if liked {
                (solid(17.0), pal_color, "Remove from Liked songs")
            } else {
                (glyph(17.0), MUTED, "Add to Liked songs")
            };
            if icon_button(ui, slot, Id::new("bar-like"), icon::HEART, font, color, hint).clicked() {
                out.push(Action::Like(item.clone()));
            }
            let share = Rect::from_center_size(pos2(slot.center().x + 34.0, mid), Vec2::splat(34.0));
            if icon_button(
                ui,
                share,
                Id::new("bar-share"),
                icon::SHARE_NETWORK,
                glyph(16.0),
                MUTED,
                "Copy playback URL",
            )
            .clicked()
            {
                out.push(Action::Share(item.clone()));
            }
        }
        None => {
            let art = Rect::from_min_size(pos2(deck.left() + 18.0, mid - BAR_ART / 2.0), Vec2::splat(BAR_ART));
            ui.painter().rect_filled(art, 6.0, veil(0.05));
            ui.painter()
                .text(art.center(), Align2::CENTER_CENTER, icon::VINYL_RECORD, glyph(22.0), FAINT);
            label(
                ui,
                pos2(art.right() + 14.0, mid),
                Align2::LEFT_CENTER,
                "Nothing playing",
                sans(13.5),
                FAINT,
                200.0,
            );
        }
    }

    let center = pos2(deck.center().x, row_y);
    let active = item.is_some();
    let play = Rect::from_center_size(center, Vec2::splat(42.0));
    let toggle = ui.interact(play, Id::new("bar-play"), Sense::click());
    let lift = hover_of(ui, &toggle);
    let pressed = if toggle.is_pointer_button_down_on() { 1.0 } else { 0.0 };
    // Thin dark halo keeps the white play button cleanly visible over glass
    // decks and light artwork bleeding through (light accent themes).
    ui.painter().circle_filled(center, 21.5 + lift - pressed, Color32::from_black_alpha(70));
    ui.painter()
        .circle_filled(center, 20.0 + lift - pressed, if active { TEXT } else { veil(0.14) });
    if app.player.loading() {
        egui::Spinner::new()
            .color(PANEL)
            .paint_at(ui, Rect::from_center_size(center, Vec2::splat(18.0)));
    } else {
        let symbol = if app.playing() { icon::PAUSE } else { icon::PLAY };
        ui.painter().text(
            center,
            Align2::CENTER_CENTER,
            symbol,
            solid(19.0),
            if active { PANEL } else { FAINT },
        );
    }
    let name = if app.playing() { "Pause" } else { "Play" };
    describe(&toggle, name);
    if toggle.on_hover_text(name).clicked() {
        out.push(Action::Toggle);
    }
    let around = |offset: f32, size: f32| Rect::from_center_size(center + vec2(offset, 0.0), Vec2::splat(size));
    let tone = if active { TEXT } else { FAINT };
    if icon_button(
        ui,
        around(-56.0, 36.0),
        Id::new("bar-previous"),
        icon::SKIP_BACK,
        solid(18.0),
        tone,
        "Previous",
    )
    .clicked()
    {
        out.push(Action::Previous);
    }
    if icon_button(
        ui,
        around(56.0, 36.0),
        Id::new("bar-next"),
        icon::SKIP_FORWARD,
        solid(18.0),
        tone,
        "Next",
    )
    .clicked()
    {
        out.push(Action::Next);
    }
    let pal_color = app.saved.theme_palette.color();
    let shuffle = if app.saved.shuffle { pal_color } else { MUTED };
    if icon_button(
        ui,
        around(-104.0, 34.0),
        Id::new("bar-shuffle"),
        icon::SHUFFLE,
        glyph(17.0),
        shuffle,
        "Shuffle",
    )
    .clicked()
    {
        out.push(Action::ToggleShuffle);
    }
    let (symbol, repeat, hint) = match app.saved.repeat {
        Repeat::Off => (icon::REPEAT, MUTED, "Repeat"),
        Repeat::All => (icon::REPEAT, pal_color, "Repeat one"),
        Repeat::One => (icon::REPEAT_ONCE, pal_color, "Stop repeating"),
    };
    if icon_button(ui, around(104.0, 34.0), Id::new("bar-repeat"), symbol, glyph(17.0), repeat, hint).clicked() {
        out.push(Action::CycleRepeat);
    }

    let mut right = deck.right() - 22.0;
    let volume = app.saved.volume;
    let track = Rect::from_min_max(pos2(right - 96.0, mid - 8.0), pos2(right, mid + 8.0));
    let slider = ui.interact(track, Id::new("bar-volume"), Sense::click_and_drag());
    point_at(&slider);
    let grip = ui
        .ctx()
        .animate_bool_with_time(slider.id, slider.hovered() || slider.dragged(), HOVER_TIME);
    if let (true, Some(pointer)) = (
        slider.dragged() || slider.is_pointer_button_down_on(),
        slider.interact_pointer_pos(),
    ) {
        out.push(Action::Volume((pointer.x - track.left()) / track.width()));
    }
    let wheel = ui.input(|input| input.smooth_scroll_delta.y);
    if slider.hovered() && wheel != 0.0 {
        out.push(Action::Volume(volume + wheel * 0.002));
    }
    let line = Rect::from_center_size(track.center(), vec2(track.width(), 4.0));
    let level = Rect::from_min_size(line.min, vec2(line.width() * volume, 4.0));
    ui.painter().rect_filled(line, 2.0, veil(0.14));
    ui.painter().rect_filled(level, 2.0, TEXT.lerp_to_gamma(pal_color, grip));
    ui.painter().circle_filled(pos2(level.right(), mid), 6.0 * grip, TEXT);
    slider.widget_info(|| WidgetInfo::slider(true, volume as f64, "Volume"));
    right -= 96.0 + 22.0;

    let symbol = if volume == 0.0 {
        icon::SPEAKER_X
    } else if volume < 0.5 {
        icon::SPEAKER_LOW
    } else {
        icon::SPEAKER_HIGH
    };
    let memory = Id::new("volume-before-mute");
    if icon_button(
        ui,
        Rect::from_center_size(pos2(right, mid), Vec2::splat(34.0)),
        Id::new("bar-mute"),
        symbol,
        glyph(18.0),
        MUTED,
        "Mute",
    )
    .clicked()
    {
        let restored = ui.data(|data| data.get_temp::<f32>(memory)).unwrap_or(0.8);
        ui.data_mut(|data| data.insert_temp(memory, if volume > 0.0 { volume } else { 0.8 }));
        out.push(Action::Volume(if volume > 0.0 { 0.0 } else { restored }));
    }
    right -= 38.0;
    let queue = if app.saved.queue_open { pal_color } else { MUTED };
    if icon_button(
        ui,
        Rect::from_center_size(pos2(right, mid), Vec2::splat(34.0)),
        Id::new("bar-queue"),
        icon::QUEUE,
        glyph(18.0),
        queue,
        "Queue",
    )
    .clicked()
    {
        out.push(Action::ToggleQueue);
    }
    right -= 38.0;
    let singing = app.expanded && app.saved.lyrics_open;
    if icon_button(
        ui,
        Rect::from_center_size(pos2(right, mid), Vec2::splat(34.0)),
        Id::new("bar-lyrics"),
        icon::SUBTITLES,
        glyph(18.0),
        if singing { pal_color } else { MUTED },
        "Lyrics",
    )
    .clicked()
    {
        out.push(Action::ShowLyrics(true));
        out.push(Action::Expand(!singing));
    }
    right -= 38.0;
    let mini_color = if app.saved.mini_mode { pal_color } else { MUTED };
    if icon_button(
        ui,
        Rect::from_center_size(pos2(right, mid), Vec2::splat(34.0)),
        Id::new("bar-mini-mode"),
        icon::PICTURE_IN_PICTURE,
        glyph(18.0),
        mini_color,
        "Gaming Mini Mode",
    )
    .clicked()
    {
        out.push(Action::ToggleMiniMode);
    }
    let _ = right;
    scrub
}

fn notice(app: &App, ctx: &egui::Context, out: &mut Vec<Action>) {
    let Some(notice) = &app.notice else { return };
    egui::Area::new(Id::new("notice"))
        .order(egui::Order::Foreground)
        .anchor(Align2::CENTER_BOTTOM, vec2(0.0, -(BAR_HEIGHT + 22.0)))
        .interactable(notice.action.is_some())
        .show(ctx, |ui| {
            let text = fit(ui, &notice.text, medium(13.5), PANEL, 420.0, 2);
            let button = notice.action.as_ref().map(|(name, _)| fit(ui, name, bold(13.0), TEXT, 160.0, 1));
            let button_width = button.as_ref().map_or(0.0, |name| name.size().x + 28.0 + 14.0);
            let height = (text.size().y + 24.0).max(44.0);
            let (toast, _) = ui.allocate_exact_size(vec2(20.0 + text.size().x + button_width + 20.0, height), Sense::hover());
            ui.painter().rect_filled(toast, 22.0, TEXT);
            crate::emoji::paint_galley(
                ui.painter(),
                pos2(toast.left() + 20.0, toast.center().y - text.size().y / 2.0),
                text,
                PANEL,
                &notice.text,
            );
            let (Some(name), Some((hint, action))) = (button, &notice.action) else {
                return;
            };
            let slot = Rect::from_min_max(
                pos2(toast.right() - 8.0 - name.size().x - 28.0, toast.center().y - 15.0),
                pos2(toast.right() - 8.0, toast.center().y + 15.0),
            );
            let response = ui.interact(slot, Id::new("notice-action"), Sense::click());
            let hover = hover_of(ui, &response);
            let accent = ui.ctx().data(|d| d.get_temp(Id::new("app-theme-accent"))).unwrap_or(ACCENT);
            ui.painter().rect_filled(slot, 15.0, PANEL.lerp_to_gamma(accent, hover));
            let ink = TEXT.lerp_to_gamma(ON_ACCENT, hover);
            crate::emoji::paint_galley_override(ui.painter(), slot.center() - name.size() / 2.0, name, ink, hint);
            describe(&response, hint);
            if response.clicked() {
                out.push(action.clone());
            }
        });
}

fn create_playlist_dialog(app: &mut App, ctx: &egui::Context, out: &mut Vec<Action>) {
    if !app.creating_playlist {
        return;
    }
    let pal_color = app.saved.theme_palette.color();
    let frame = Frame::new()
        .fill(Color32::from_rgb(20, 22, 28))
        .stroke(Stroke::new(1.0_f32, veil(0.18)))
        .corner_radius(16.0)
        .shadow(Shadow {
            offset: [0, 12],
            blur: 32,
            spread: 0,
            color: shade(0.75),
        })
        .inner_margin(Margin::same(24));

    let mut create_name = None;
    let mut cancel = false;

    egui::Modal::new(Id::new("create-playlist-modal"))
        .frame(frame)
        .backdrop_color(shade(0.70))
        .show(ctx, |ui| {
            ui.set_width(380.0);
            let width = ui.available_width();

            ui.vertical_centered(|ui| {
                let (icon_rect, _) = ui.allocate_exact_size(vec2(52.0, 52.0), Sense::hover());
                ui.painter().circle_filled(icon_rect.center(), 26.0, pal_color.gamma_multiply(0.20));
                ui.painter().circle_stroke(icon_rect.center(), 26.0, Stroke::new(1.0_f32, pal_color.gamma_multiply(0.5)));
                ui.painter().text(icon_rect.center(), Align2::CENTER_CENTER, icon::PLAYLIST, solid(24.0), pal_color);

                ui.add_space(8.0);
                ui.label(RichText::new("New Playlist").font(bold(17.5)).color(TEXT));
                ui.add_space(4.0);
                match app.playlist_add_songs.len() {
                    0 => paragraph(ui, "Create a custom playlist in your library to organize and play your favorite songs.", sans(12.0), MUTED, 2),
                    1 => paragraph(ui, &format!("Adding track '{}' to your new playlist.", app.playlist_add_songs[0].title), sans(12.0), MUTED, 2),
                    n => paragraph(ui, &format!("Saving {} tracks into your new playlist.", n), sans(12.0), MUTED, 2),
                }
            });

            ui.add_space(14.0);
            let te = egui::TextEdit::singleline(&mut app.new_playlist_name)
                .hint_text("Enter playlist name...")
                .desired_width(width)
                .margin(Margin::symmetric(14, 10));
            let re = ui.add(te);
            re.request_focus();

            if re.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                create_name = Some(app.new_playlist_name.trim().to_string());
            }
            if ui.input(|i| i.key_pressed(Key::Escape)) {
                cancel = true;
            }

            ui.add_space(16.0);
            let can_create = !app.new_playlist_name.trim().is_empty();
            let btn_w = (width - 12.0) / 2.0;
            ui.horizontal(|ui| {
                if ui.add_sized(vec2(btn_w, 36.0), egui::Button::new(RichText::new("Cancel").color(MUTED))).clicked() {
                    cancel = true;
                }
                let create_btn = ui.add_sized(
                    vec2(btn_w, 36.0),
                    egui::Button::new(RichText::new("Create Playlist").font(bold(13.0)).color(if can_create { contrast_text_for(pal_color) } else { FAINT }))
                        .fill(if can_create { pal_color } else { veil(0.06) }),
                );
                if create_btn.clicked() && can_create {
                    create_name = Some(app.new_playlist_name.trim().to_string());
                }
            });
        });

    if let Some(name) = create_name {
        if !name.is_empty() {
            out.push(Action::CreatePlaylist(name));
        } else {
            out.push(Action::CancelCreatePlaylist);
        }
    } else if cancel {
        out.push(Action::CancelCreatePlaylist);
    }
}

pub fn parse_duration_str_to_ms(s: &str) -> Option<u64> {
    let parts: Vec<&str> = s.trim().split(':').collect();
    if parts.is_empty() {
        return None;
    }
    let mut total_secs: u64 = 0;
    for part in parts {
        let n: u64 = part.trim().parse().ok()?;
        total_secs = total_secs.checked_mul(60)?.checked_add(n)?;
    }
    Some(total_secs * 1000)
}

pub fn draw_mini(app: &mut App, ctx: &egui::Context) -> Vec<Action> {
    let mut out = Vec::new();
    let item = app.now_playing();
    let active = item.is_some();
    let p_dur = app.player.duration_ms();
    let duration = if p_dur > 0 {
        p_dur
    } else {
        item.and_then(|it| parse_duration_str_to_ms(&it.duration)).unwrap_or(0)
    };
    let pal_color = app.saved.mini_palette.color();
    let is_locked = app.saved.mini_locked;

    if app.playing() {
        let minimized = ctx.input(|i| i.viewport().minimized == Some(true));
        if !minimized {
            ctx.request_repaint_after(Duration::from_millis(40));
        }
    }

    ctx.style_mut(|s| {
        s.visuals.panel_fill = Color32::TRANSPARENT;
        s.visuals.window_fill = Color32::TRANSPARENT;
        s.visuals.window_stroke = Stroke::NONE;
    });

    egui::CentralPanel::default()
        .frame(Frame::NONE.fill(Color32::TRANSPARENT).inner_margin(Margin::ZERO))
        .show(ctx, |ui| {
            let (mut w, h) = app.saved.mini_variant.size(app.mini_queue_open);
            let mut is_retracted = false;

            if app.saved.mini_variant == MiniVariant::CapsulePill && app.saved.mini_capsule_retractable {
                let pointer_pos = ctx.input(|i| i.pointer.hover_pos());
                let last_hover_id = Id::new("mini-capsule-last-hover-time");
                let mut last_hover_time: f64 = ui.data(|d| d.get_temp(last_hover_id)).unwrap_or(0.0);
                let now = ctx.input(|i| i.time);

                let is_hovered = pointer_pos.map_or(false, |pos| ui.max_rect().expand(8.0).contains(pos));
                if is_hovered {
                    last_hover_time = now;
                    ui.data_mut(|d| d.insert_temp(last_hover_id, last_hover_time));
                }

                let elapsed = now - last_hover_time;
                let is_expanded = is_hovered || (elapsed < 5.0 && last_hover_time > 0.0);

                if !is_hovered && elapsed < 5.0 && last_hover_time > 0.0 {
                    let wait = (5.0 - elapsed).max(0.05);
                    ctx.request_repaint_after(Duration::from_secs_f64(wait));
                }

                if !is_expanded {
                    is_retracted = true;
                }

                let target_w = if is_retracted { 68.0 } else { 330.0 };
                let anim_w = ctx.animate_value_with_time(Id::new("mini-capsule-anim-w"), target_w, 0.45);
                w = anim_w;

                let prev_w: f32 = ui.data(|d| d.get_temp(Id::new("mini-prev-capsule-w"))).unwrap_or(330.0);
                if (prev_w - anim_w).abs() > 0.5 {
                    ui.data_mut(|d| d.insert_temp(Id::new("mini-prev-capsule-w"), anim_w));
                    ctx.send_viewport_cmd(egui::ViewportCommand::InnerSize(vec2(anim_w, 68.0)));
                }
            }

            let card_rect = Rect::from_min_size(ui.max_rect().min, vec2(w, h));

            if app.saved.mini_variant != MiniVariant::CapsulePill {
                let rounding = match app.saved.mini_variant {
                    MiniVariant::ClassicHud => 16.0,
                    _ => 18.0,
                };
                let bg_base = app.saved.mini_bg.color(pal_color);
                let alpha = (app.saved.mini_opacity.clamp(0.05, 1.0) * 255.0) as u8;
                ui.painter().rect_filled(card_rect, rounding, Color32::from_rgba_unmultiplied(bg_base.r(), bg_base.g(), bg_base.b(), alpha));
                ui.painter().rect_stroke(
                    card_rect,
                    rounding,
                    Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(pal_color.r(), pal_color.g(), pal_color.b(), 160)),
                    StrokeKind::Inside,
                );

                if app.saved.mini_grain {
                    paint_glass_grain(ui.painter(), card_rect, rounding, app.saved.mini_grain_strength);
                }
            }

            // Drag area: user can click and drag anywhere on non-interactive top area or disc to move window
            // Movement is restricted if locked. Uses drag_started to start native drag once without flooding Win32.
            let drag_rect = if app.saved.mini_variant == MiniVariant::CapsulePill {
                Rect::from_min_max(card_rect.min, pos2(card_rect.left() + 150.0, card_rect.bottom()))
            } else {
                Rect::from_min_max(
                    card_rect.min,
                    pos2(card_rect.right() - 60.0, card_rect.top() + 45.0),
                )
            };
            let drag_resp = ui.interact(drag_rect, Id::new("mini-drag"), Sense::drag());
            if !is_locked && drag_resp.drag_started() {
                ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
            }

            match app.saved.mini_variant {
                MiniVariant::ClassicHud => {
                    // 1. Top-Right Utilities
                    let restore_rect = Rect::from_center_size(pos2(card_rect.right() - 18.0, card_rect.top() + 18.0), vec2(24.0, 24.0));
                    if icon_button(ui, restore_rect, Id::new("mini-restore"), icon::ARROWS_OUT_SIMPLE, glyph(15.0), MUTED, "Restore Normal Mode").clicked() {
                        out.push(Action::ToggleMiniMode);
                    }

                    let pin_rect = Rect::from_center_size(pos2(card_rect.right() - 42.0, card_rect.top() + 18.0), vec2(24.0, 24.0));
                    let pin_tone = if is_locked { pal_color } else { MUTED };
                    let pin_hint = if is_locked { "Mini Mode Position Locked (Click to unlock)" } else { "Lock Mini Mode Position (Restrict movement)" };
                    if icon_button(ui, pin_rect, Id::new("mini-pin"), icon::PUSH_PIN, glyph(15.0), pin_tone, pin_hint).clicked() {
                        out.push(Action::ToggleMiniLock);
                    }

                    if app.saved.mini_show_queue {
                        let q_rect = Rect::from_center_size(pos2(card_rect.right() - 66.0, card_rect.top() + 18.0), vec2(24.0, 24.0));
                        let q_tone = if app.mini_queue_open { pal_color } else { MUTED };
                        if icon_button(ui, q_rect, Id::new("mini-queue-toggle"), icon::LIST, glyph(15.0), q_tone, "Upcoming Queue").clicked() {
                            out.push(Action::ToggleMiniQueue);
                        }
                    }

                    // 2. Left: Album Art
                    let art_rect = Rect::from_min_size(pos2(card_rect.left() + 14.0, card_rect.top() + 12.0), vec2(64.0, 64.0));
                    if let Some(item) = item {
                        artwork(ui, &app.art, app.saved.covers.of(item), art_rect, 10.0);
                    } else {
                        ui.painter().rect_filled(art_rect, 10.0, veil(0.06));
                        ui.painter().text(art_rect.center(), Align2::CENTER_CENTER, icon::VINYL_RECORD, glyph(28.0), pal_color);
                    }

                    // 3. Middle Top: Title, Subtitle
                    let mid_left = art_rect.right() + 12.0;
                    let title_w = card_rect.width() - 170.0;
                    let title_str = item.map_or("AURI Gaming Mode", |it| it.title.as_str());
                    let sub_str = item.map_or("Ready to play", |it| it.subtitle.as_str());
                    label(ui, pos2(mid_left, card_rect.top() + 16.0), Align2::LEFT_CENTER, title_str, medium(13.0), TEXT, title_w);
                    label(ui, pos2(mid_left, card_rect.top() + 30.0), Align2::LEFT_CENTER, sub_str, sans(11.0), MUTED, title_w);

                    // 4. Center Transport Controls (Centered horizontally in card)
                    let play_center = pos2(card_rect.center().x, card_rect.top() + 52.0);
                    let play_rect = Rect::from_center_size(play_center, vec2(30.0, 30.0));
                    let play_resp = ui.interact(play_rect, Id::new("mini-play"), Sense::click());
                    ui.painter().circle_filled(play_center, 14.0, if active { TEXT } else { veil(0.14) });
                    let symbol = if app.playing() { icon::PAUSE } else { icon::PLAY };
                    ui.painter().text(play_center, Align2::CENTER_CENTER, symbol, solid(15.0), if active { PANEL } else { FAINT });
                    if play_resp.clicked() {
                        out.push(Action::Toggle);
                    }

                    let prev_rect = Rect::from_center_size(pos2(play_center.x - 28.0, play_center.y), vec2(24.0, 24.0));
                    if icon_button(ui, prev_rect, Id::new("mini-prev"), icon::SKIP_BACK, solid(14.0), if active { TEXT } else { FAINT }, "Previous").clicked() {
                        out.push(Action::Previous);
                    }

                    let next_rect = Rect::from_center_size(pos2(play_center.x + 28.0, play_center.y), vec2(24.0, 24.0));
                    if icon_button(ui, next_rect, Id::new("mini-next"), icon::SKIP_FORWARD, solid(14.0), if active { TEXT } else { FAINT }, "Next").clicked() {
                        out.push(Action::Next);
                    }

                    if app.saved.mini_show_shuffle_repeat {
                        let shuf_rect = Rect::from_center_size(pos2(play_center.x - 56.0, play_center.y), vec2(22.0, 22.0));
                        let shuf_tone = if app.saved.shuffle { pal_color } else { MUTED };
                        if icon_button(ui, shuf_rect, Id::new("mini-shuffle"), icon::SHUFFLE, glyph(13.0), shuf_tone, "Shuffle").clicked() {
                            out.push(Action::ToggleShuffle);
                        }

                        let rep_rect = Rect::from_center_size(pos2(play_center.x + 56.0, play_center.y), vec2(22.0, 22.0));
                        let rep_tone = if app.saved.repeat != Repeat::Off { pal_color } else { MUTED };
                        let rep_sym = if app.saved.repeat == Repeat::One { icon::REPEAT_ONCE } else { icon::ARROWS_CLOCKWISE };
                        if icon_button(ui, rep_rect, Id::new("mini-repeat"), rep_sym, glyph(13.0), rep_tone, "Repeat").clicked() {
                            out.push(Action::CycleRepeat);
                        }
                    }

                    // 5. Vertical Volume Bar (Moved down and left into card)
                    if app.saved.mini_show_volume {
                        let vol_rect = Rect::from_min_max(
                            pos2(card_rect.right() - 24.0, card_rect.top() + 36.0),
                            pos2(card_rect.right() - 20.0, card_rect.top() + 88.0),
                        );
                        let vol_resp = ui.interact(vol_rect.expand(6.0), Id::new("mini-vert-vol"), Sense::click_and_drag());
                        if let (true, Some(pointer)) = (vol_resp.dragged() || vol_resp.clicked(), vol_resp.interact_pointer_pos()) {
                            let fraction = ((vol_rect.bottom() - pointer.y) / vol_rect.height()).clamp(0.0, 1.0);
                            out.push(Action::Volume(fraction));
                        }
                        ui.painter().rect_filled(vol_rect, 2.0, veil(0.12));
                        let fill_h = vol_rect.height() * app.saved.volume;
                        let vol_fill = Rect::from_min_max(pos2(vol_rect.left(), vol_rect.bottom() - fill_h), vol_rect.max);
                        ui.painter().rect_filled(vol_fill, 2.0, pal_color);
                        describe(&vol_resp, &format!("Volume: {:.0}%", app.saved.volume * 100.0));
                    }

                    // 6. Bottom Song Control Bar (Moved down with thumb knob & timestamps)
                    let scrub_y = card_rect.top() + 96.0;
                    let scrub_rect = Rect::from_min_max(
                        pos2(card_rect.left() + 14.0, scrub_y),
                        pos2(card_rect.right() - 36.0, scrub_y + 3.5),
                    );
                    let scrub_resp = ui.interact(scrub_rect.expand2(vec2(0.0, 8.0)), Id::new("mini-bottom-scrubber"), Sense::click_and_drag());
                    let fraction_at = |pos: Pos2| ((pos.x - scrub_rect.left()) / scrub_rect.width()).clamp(0.0, 1.0);
                    let pointed = scrub_resp.interact_pointer_pos().map(fraction_at);

                    let mut pos_ms = if duration > 0 { app.player.position_ms().min(duration) } else { app.player.position_ms() };
                    if let (true, Some(frac)) = (scrub_resp.dragged() || scrub_resp.is_pointer_button_down_on(), pointed) {
                        if duration > 0 {
                            pos_ms = (frac * duration as f32) as u64;
                        }
                    }
                    if let (true, Some(frac)) = (scrub_resp.clicked() || scrub_resp.drag_stopped(), pointed) {
                        if duration > 0 {
                            out.push(Action::Seek((frac * duration as f32) as u64));
                        }
                    }
                    let frac = if duration > 0 { (pos_ms as f32 / duration as f32).clamp(0.0, 1.0) } else { 0.0 };
                    ui.painter().rect_filled(scrub_rect, 1.75, veil(0.14));
                    let fill_rect = Rect::from_min_size(scrub_rect.min, vec2(scrub_rect.width() * frac, 3.5));
                    ui.painter().rect_filled(fill_rect, 1.75, pal_color);
                    let thumb_x = scrub_rect.left() + scrub_rect.width() * frac;
                    ui.painter().circle_filled(pos2(thumb_x, scrub_rect.center().y), 4.5, pal_color);
                    ui.painter().circle_filled(pos2(thumb_x, scrub_rect.center().y), 2.0, Color32::WHITE);

                    if app.saved.mini_show_clock && (duration > 0 || active) {
                        let dur_text = if duration > 0 {
                            format!("{} / {}", clock(pos_ms), clock(duration))
                        } else {
                            clock(pos_ms)
                        };
                        ui.painter().text(pos2(card_rect.right() - 40.0, card_rect.top() + 86.0), Align2::RIGHT_CENTER, dur_text, sans(10.0), FAINT);
                    }
                }
                MiniVariant::CapsulePill => {
                    let disc_center = pos2(card_rect.left() + 34.0, card_rect.top() + 34.0);
                    let bg_base = app.saved.mini_bg.color(pal_color);
                    let alpha = (app.saved.mini_opacity.clamp(0.05, 1.0) * 255.0) as u8;
                    let bg_fill = Color32::from_rgba_unmultiplied(bg_base.r(), bg_base.g(), bg_base.b(), alpha);
                    let pal_stroke = Color32::from_rgba_unmultiplied(pal_color.r(), pal_color.g(), pal_color.b(), 180);

                    // 1. Right Pill Body (height 48px, rounded 24px) extending from circle center to anim_w
                    if w > 74.0 {
                        let pill_rect = Rect::from_min_max(
                            pos2(disc_center.x, disc_center.y - 24.0),
                            pos2(card_rect.left() + w, disc_center.y + 24.0),
                        );
                        let rounding = eframe::egui::CornerRadius { nw: 0, ne: 24, se: 24, sw: 0 };
                        ui.painter().rect_filled(pill_rect, rounding, bg_fill);
                        ui.painter().rect_stroke(pill_rect, rounding, Stroke::new(1.0_f32, pal_stroke), StrokeKind::Inside);
                        if app.saved.mini_grain {
                            paint_glass_grain(ui.painter(), pill_rect, 24.0, app.saved.mini_grain_strength);
                        }
                    }

                    // 2. Vinyl circular disc on left (diameter 66px, radius 33px)
                    ui.painter().circle_filled(disc_center, 33.0, bg_fill);
                    ui.painter().circle_stroke(disc_center, 33.0, Stroke::new(1.0_f32, pal_stroke));

                    // 3. Spinning vinyl album art inside disc (radius 24px) - always spins while playing
                    let angle = if app.playing() {
                        let minimized = ctx.input(|i| i.viewport().minimized == Some(true));
                        if !minimized {
                            ctx.request_repaint_after(Duration::from_millis(33));
                        }
                        (ctx.input(|i| i.time) * 1.5) as f32
                    } else {
                        0.0
                    };
                    let cover = item.map_or("", |it| app.saved.covers.of(it));
                    rotating_circular_artwork(ui, &app.art, cover, disc_center, 24.0, angle, pal_color);

                    if w > 160.0 {
                        // Title & Artist beside the disc
                        let title_x = card_rect.left() + 74.0;
                        let title_str = item.map_or("AURI", |it| it.title.as_str());
                        let sub_str = item.map_or("Ready", |it| it.subtitle.as_str());
                        label(ui, pos2(title_x, disc_center.y - 8.0), Align2::LEFT_CENTER, title_str, medium(12.0), TEXT, 70.0);
                        label(ui, pos2(title_x, disc_center.y + 8.0), Align2::LEFT_CENTER, sub_str, sans(10.0), MUTED, 70.0);

                        // Centered 3 Transport Buttons
                        let play_center = pos2(card_rect.left() + 185.0, disc_center.y);
                        let play_rect = Rect::from_center_size(play_center, vec2(28.0, 28.0));
                        let play_resp = ui.interact(play_rect, Id::new("pill-play"), Sense::click());

                        ui.painter().circle_filled(play_center, 13.0, if active { TEXT } else { veil(0.14) });
                        let symbol = if app.playing() { icon::PAUSE } else { icon::PLAY };
                        ui.painter().text(play_center, Align2::CENTER_CENTER, symbol, solid(14.0), if active { PANEL } else { FAINT });
                        if play_resp.clicked() {
                            out.push(Action::Toggle);
                        }

                        let prev_rect = Rect::from_center_size(pos2(play_center.x - 26.0, play_center.y), vec2(22.0, 22.0));
                        if icon_button(ui, prev_rect, Id::new("pill-prev"), icon::SKIP_BACK, solid(13.0), if active { TEXT } else { FAINT }, "Previous").clicked() {
                            out.push(Action::Previous);
                        }

                        let next_rect = Rect::from_center_size(pos2(play_center.x + 26.0, play_center.y), vec2(22.0, 22.0));
                        if icon_button(ui, next_rect, Id::new("pill-next"), icon::SKIP_FORWARD, solid(13.0), if active { TEXT } else { FAINT }, "Next").clicked() {
                            out.push(Action::Next);
                        }

                        // Volume Button
                        let vol_btn_rect = Rect::from_center_size(pos2(play_center.x + 52.0, play_center.y), vec2(22.0, 22.0));
                        let vol_resp = icon_button(
                            ui,
                            vol_btn_rect,
                            Id::new("pill-vol-btn"),
                            icon::SPEAKER_HIGH,
                            glyph(14.0),
                            if app.saved.volume > 0.0 { pal_color } else { MUTED },
                            &format!("Volume: {:.0}%", app.saved.volume * 100.0),
                        );
                        if vol_resp.clicked() {
                            let next_vol = if app.saved.volume >= 0.99 { 0.35 } else if app.saved.volume >= 0.65 { 1.0 } else { 0.70 };
                            out.push(Action::Volume(next_vol));
                        }
                        let scroll = ui.input(|i| i.raw_scroll_delta.y);
                        if vol_resp.hovered() && scroll.abs() > 0.1 {
                            let delta = if scroll > 0.0 { 0.05 } else { -0.05 };
                            out.push(Action::Volume((app.saved.volume + delta).clamp(0.0, 1.0)));
                        }

                        // Lock Pin & Restore
                        let pin_rect = Rect::from_center_size(pos2(card_rect.left() + w - 40.0, disc_center.y), vec2(22.0, 22.0));
                        let pin_tone = if is_locked { pal_color } else { MUTED };
                        let pin_hint = if is_locked { "Mini Mode Position Locked" } else { "Lock Mini Mode Position" };
                        if icon_button(ui, pin_rect, Id::new("pill-pin"), icon::PUSH_PIN, glyph(13.0), pin_tone, pin_hint).clicked() {
                            out.push(Action::ToggleMiniLock);
                        }

                        let restore_rect = Rect::from_center_size(pos2(card_rect.left() + w - 18.0, disc_center.y), vec2(22.0, 22.0));
                        if icon_button(ui, restore_rect, Id::new("pill-restore"), icon::ARROWS_OUT_SIMPLE, glyph(13.0), MUTED, "Restore Normal Mode").clicked() {
                            out.push(Action::ToggleMiniMode);
                        }
                    }
                }
                MiniVariant::StudioCard => {
                    // 1. Top Right: Utilities (Queue, Pin, Restore)
                    let restore_rect = Rect::from_center_size(pos2(card_rect.right() - 18.0, card_rect.top() + 20.0), vec2(22.0, 22.0));
                    if icon_button(ui, restore_rect, Id::new("studio-restore"), icon::ARROWS_OUT_SIMPLE, glyph(14.0), MUTED, "Restore Normal Mode").clicked() {
                        out.push(Action::ToggleMiniMode);
                    }

                    let pin_rect = Rect::from_center_size(pos2(card_rect.right() - 42.0, card_rect.top() + 20.0), vec2(22.0, 22.0));
                    let pin_tone = if is_locked { pal_color } else { MUTED };
                    let pin_hint = if is_locked { "Mini Mode Position Locked (Click to unlock)" } else { "Lock Mini Mode Position (Restrict movement)" };
                    if icon_button(ui, pin_rect, Id::new("studio-pin"), icon::PUSH_PIN, glyph(14.0), pin_tone, pin_hint).clicked() {
                        out.push(Action::ToggleMiniLock);
                    }

                    if app.saved.mini_show_queue {
                        let q_rect = Rect::from_center_size(pos2(card_rect.right() - 66.0, card_rect.top() + 20.0), vec2(22.0, 22.0));
                        let q_tone = if app.mini_queue_open { pal_color } else { MUTED };
                        if icon_button(ui, q_rect, Id::new("studio-queue"), icon::LIST, glyph(14.0), q_tone, "Upcoming Queue").clicked() {
                            out.push(Action::ToggleMiniQueue);
                        }
                    }

                    // 2. Top: Song Title and Artist above the image
                    let title_w = card_rect.width() - 100.0;
                    let title_str = item.map_or("AURI Studio", |it| it.title.as_str());
                    let sub_str = item.map_or("Ready to play", |it| it.subtitle.as_str());
                    label(ui, pos2(card_rect.left() + 18.0, card_rect.top() + 14.0), Align2::LEFT_CENTER, title_str, bold(13.5), TEXT, title_w);
                    label(ui, pos2(card_rect.left() + 18.0, card_rect.top() + 30.0), Align2::LEFT_CENTER, sub_str, sans(11.0), MUTED, title_w);

                    // 3. Large Square Artwork in upper-middle of vertical card
                    let art_rect = Rect::from_center_size(pos2(card_rect.center().x, card_rect.top() + 165.0), vec2(230.0, 230.0));
                    if let Some(item) = item {
                        artwork(ui, &app.art, app.saved.covers.of(item), art_rect, 14.0);
                    } else {
                        ui.painter().rect_filled(art_rect, 14.0, veil(0.06));
                        ui.painter().text(art_rect.center(), Align2::CENTER_CENTER, icon::VINYL_RECORD, glyph(48.0), pal_color);
                    }

                    // 4. Beneath Image: 3 Controls with Shuffle on Left & Repeat on Right
                    let play_y = card_rect.top() + 308.0;
                    let play_center = pos2(card_rect.center().x, play_y);
                    let play_rect = Rect::from_center_size(play_center, vec2(32.0, 32.0));
                    let play_resp = ui.interact(play_rect, Id::new("studio-play"), Sense::click());
                    ui.painter().circle_filled(play_center, 15.0, if active { TEXT } else { veil(0.14) });
                    let symbol = if app.playing() { icon::PAUSE } else { icon::PLAY };
                    ui.painter().text(play_center, Align2::CENTER_CENTER, symbol, solid(16.0), if active { PANEL } else { FAINT });
                    if play_resp.clicked() {
                        out.push(Action::Toggle);
                    }

                    let prev_rect = Rect::from_center_size(pos2(play_center.x - 36.0, play_y), vec2(24.0, 24.0));
                    if icon_button(ui, prev_rect, Id::new("studio-prev"), icon::SKIP_BACK, solid(14.0), if active { TEXT } else { FAINT }, "Previous").clicked() {
                        out.push(Action::Previous);
                    }

                    let next_rect = Rect::from_center_size(pos2(play_center.x + 36.0, play_y), vec2(24.0, 24.0));
                    if icon_button(ui, next_rect, Id::new("studio-next"), icon::SKIP_FORWARD, solid(14.0), if active { TEXT } else { FAINT }, "Next").clicked() {
                        out.push(Action::Next);
                    }

                    let shuf_rect = Rect::from_center_size(pos2(play_center.x - 72.0, play_y), vec2(22.0, 22.0));
                    let shuf_tone = if app.saved.shuffle { pal_color } else { MUTED };
                    if icon_button(ui, shuf_rect, Id::new("studio-shuf"), icon::SHUFFLE, glyph(13.0), shuf_tone, "Shuffle").clicked() {
                        out.push(Action::ToggleShuffle);
                    }

                    let rep_rect = Rect::from_center_size(pos2(play_center.x + 72.0, play_y), vec2(22.0, 22.0));
                    let rep_tone = if app.saved.repeat != Repeat::Off { pal_color } else { MUTED };
                    let rep_sym = if app.saved.repeat == Repeat::One { icon::REPEAT_ONCE } else { icon::ARROWS_CLOCKWISE };
                    if icon_button(ui, rep_rect, Id::new("studio-rep"), rep_sym, glyph(13.0), rep_tone, "Repeat").clicked() {
                        out.push(Action::CycleRepeat);
                    }

                    // 5. Scrubber Line under controls
                    let scrub_y = card_rect.top() + 342.0;
                    let scrub_rect = Rect::from_min_max(
                        pos2(card_rect.left() + 20.0, scrub_y),
                        pos2(card_rect.right() - 20.0, scrub_y + 3.5),
                    );
                    let scrub_resp = ui.interact(scrub_rect.expand2(vec2(0.0, 8.0)), Id::new("studio-scrub"), Sense::click_and_drag());
                    let fraction_at = |pos: Pos2| ((pos.x - scrub_rect.left()) / scrub_rect.width()).clamp(0.0, 1.0);
                    let pointed = scrub_resp.interact_pointer_pos().map(fraction_at);

                    let mut pos_ms = if duration > 0 { app.player.position_ms().min(duration) } else { app.player.position_ms() };
                    if let (true, Some(frac)) = (scrub_resp.dragged() || scrub_resp.is_pointer_button_down_on(), pointed) {
                        if duration > 0 {
                            pos_ms = (frac * duration as f32) as u64;
                        }
                    }
                    if let (true, Some(frac)) = (scrub_resp.clicked() || scrub_resp.drag_stopped(), pointed) {
                        if duration > 0 {
                            out.push(Action::Seek((frac * duration as f32) as u64));
                        }
                    }
                    let frac = if duration > 0 { (pos_ms as f32 / duration as f32).clamp(0.0, 1.0) } else { 0.0 };
                    ui.painter().rect_filled(scrub_rect, 1.75, veil(0.14));
                    let fill_rect = Rect::from_min_size(scrub_rect.min, vec2(scrub_rect.width() * frac, 3.5));
                    ui.painter().rect_filled(fill_rect, 1.75, pal_color);
                    let thumb_x = scrub_rect.left() + scrub_rect.width() * frac;
                    ui.painter().circle_filled(pos2(thumb_x, scrub_rect.center().y), 4.5, pal_color);
                    ui.painter().circle_filled(pos2(thumb_x, scrub_rect.center().y), 2.0, Color32::WHITE);

                    // 6. Bottom Row: Timestamps on left, Volume with Speaker Icon on bottom right
                    let bot_y = card_rect.top() + 366.0;
                    if duration > 0 || active {
                        let dur_text = if duration > 0 {
                            format!("{} / {}", clock(pos_ms), clock(duration))
                        } else {
                            clock(pos_ms)
                        };
                        ui.painter().text(pos2(card_rect.left() + 20.0, bot_y), Align2::LEFT_CENTER, dur_text, sans(10.5), FAINT);
                    }

                    // Speaker icon
                    ui.painter().text(pos2(card_rect.right() - 88.0, bot_y), Align2::CENTER_CENTER, icon::SPEAKER_HIGH, glyph(13.0), MUTED);
                    let v_line = Rect::from_min_max(pos2(card_rect.right() - 76.0, bot_y - 2.0), pos2(card_rect.right() - 20.0, bot_y + 2.0));
                    let v_resp = ui.interact(v_line.expand(5.0), Id::new("studio-vol"), Sense::click_and_drag());
                    if let (true, Some(pointer)) = (v_resp.dragged() || v_resp.clicked(), v_resp.interact_pointer_pos()) {
                        let fraction = ((pointer.x - v_line.left()) / v_line.width()).clamp(0.0, 1.0);
                        out.push(Action::Volume(fraction));
                    }
                    ui.painter().rect_filled(v_line, 2.0, veil(0.14));
                    let v_fill = Rect::from_min_size(v_line.min, vec2(v_line.width() * app.saved.volume, 4.0));
                    ui.painter().rect_filled(v_fill, 2.0, pal_color);
                    let v_thumb_x = v_line.left() + v_line.width() * app.saved.volume;
                    ui.painter().circle_filled(pos2(v_thumb_x, v_line.center().y), 4.0, pal_color);
                    describe(&v_resp, &format!("Volume: {:.0}%", app.saved.volume * 100.0));
                }
            }

            // Expandable Mini-Queue Drawer (for ClassicHud and StudioCard)
            if app.mini_queue_open {
                let q_top = match app.saved.mini_variant {
                    MiniVariant::ClassicHud => Some(card_rect.top() + 104.0),
                    MiniVariant::StudioCard => Some(card_rect.top() + 388.0),
                    _ => None,
                };
                if let Some(top_y) = q_top {
                    ui.painter().hline(card_rect.x_range().shrink(12.0), top_y, Stroke::new(1.0_f32, veil(0.08)));
                    let q_content_top = top_y + 4.0;
                    ui.painter().text(pos2(card_rect.left() + 16.0, q_content_top + 10.0), Align2::LEFT_CENTER, "UPCOMING QUEUE", bold(10.0), pal_color);
                    let start = app.saved.current.map_or(0, |c| c + 1);
                    let upcoming: Vec<(usize, &Item)> = app.saved.queue.iter().enumerate().skip(start).take(3).collect();
                    if upcoming.is_empty() {
                        label(ui, pos2(card_rect.center().x, q_content_top + 45.0), Align2::CENTER_CENTER, "No more songs in queue", sans(11.5), FAINT, card_rect.width() - 40.0);
                    } else {
                        for (rel_i, &(idx, song)) in upcoming.iter().enumerate() {
                            let row_y = q_content_top + 22.0 + rel_i as f32 * 40.0;
                            let row_rect = Rect::from_min_size(pos2(card_rect.left() + 10.0, row_y), vec2(card_rect.width() - 20.0, 36.0));
                            let resp = ui.interact(row_rect, Id::new(("mini-q-row", idx)), Sense::click());
                            let hover = hover_of(ui, &resp);
                            if hover > 0.0 {
                                ui.painter().rect_filled(row_rect, 6.0, veil(0.06 * hover));
                            }
                            // Thumbnail
                            let thumb_rect = Rect::from_min_size(pos2(row_rect.left() + 6.0, row_rect.center().y - 14.0), vec2(28.0, 28.0));
                            artwork(ui, &app.art, app.saved.covers.of(song), thumb_rect, 4.0);
                            // Song Title & Artist
                            label(ui, pos2(row_rect.left() + 40.0, row_rect.center().y - 7.0), Align2::LEFT_CENTER, &song.title, medium(12.0), TEXT, row_rect.width() - 50.0);
                            label(ui, pos2(row_rect.left() + 40.0, row_rect.center().y + 8.0), Align2::LEFT_CENTER, &song.subtitle, sans(10.0), MUTED, row_rect.width() - 50.0);
                            if resp.clicked() {
                                out.push(Action::Jump(idx));
                            }
                        }
                    }
                }
            }
        });

    out
}

fn format_ms(ms: u64) -> String {
    let total_secs = ms / 1000;
    let mins = total_secs / 60;
    let secs = total_secs % 60;
    format!("{:02}:{:02}", mins, secs)
}




fn render_hud_queue_drawer(ui: &mut Ui, app: &App, actions: &mut Vec<Action>, rect: Rect, div_y: f32, is_preview: bool, accent: Color32) {
    if rect.bottom() <= div_y + 30.0 {
        return;
    }
    let font_scale = app.saved.game_hud_font_scale.clamp(0.80, 1.50);
    let fs = |pt: f32| pt * font_scale;
    ui.painter().hline(rect.x_range().shrink(10.0), div_y, Stroke::new(1.0_f32, veil(0.12)));

    let q_head_y = div_y + 14.0;
    ui.painter().text(pos2(rect.left() + 12.0, q_head_y), Align2::LEFT_CENTER, "UPCOMING QUEUE", bold(fs(10.0)), accent);

    let upcoming_start = app.saved.current.map_or(0, |c| c + 1);
    let upcoming_count = app.saved.queue.len().saturating_sub(upcoming_start);
    ui.painter().text(pos2(rect.left() + 116.0, q_head_y), Align2::LEFT_CENTER, &format!("({} tracks)", upcoming_count), sans(fs(9.5)), MUTED);

    // Header Action: Clear Upcoming Queue (2-step confirm)
    let clr_r = Rect::from_center_size(pos2(rect.right() - 18.0, q_head_y), Vec2::splat(20.0));
    let clr_id = if is_preview { Id::new("game-hud-clr-prev") } else { Id::new("game-hud-clr") };
    let clr_confirm_id = Id::new("game-hud-clr-confirm");
    let clr_armed = !is_preview && is_confirm_armed(ui, clr_confirm_id);
    let clr_resp = ui.interact(clr_r, clr_id, if is_preview { Sense::hover() } else { Sense::click() });
    let clr_hov = hover_of(ui, &clr_resp);
    if clr_armed {
        let bg = Color32::from_rgb(239, 68, 68).lerp_to_gamma(Color32::from_rgb(248, 113, 113), clr_hov);
        ui.painter().circle_filled(clr_r.center(), 10.0, bg);
        ui.painter().text(clr_r.center(), Align2::CENTER_CENTER, icon::CHECK, glyph(fs(11.0)), Color32::WHITE);
    } else {
        ui.painter().circle_filled(clr_r.center(), 10.0, veil(0.08 * clr_hov));
        ui.painter().text(clr_r.center(), Align2::CENTER_CENTER, icon::TRASH, glyph(fs(12.0)), if clr_hov > 0.1 { Color32::from_rgb(239, 68, 68) } else { MUTED });
    }
    describe(
        &clr_resp,
        if is_preview {
            "Clear upcoming tracks (Preview)"
        } else if clr_armed {
            "Click again to confirm clearing upcoming tracks"
        } else {
            "Clear upcoming tracks"
        },
    );
    if !is_preview && confirm_step_clicked(ui, clr_confirm_id, &clr_resp, clr_armed) {
        actions.push(Action::ClearUpcomingQueue);
    }

    // Header Action: Shuffle Upcoming Queue
    let shuf_r = Rect::from_center_size(pos2(rect.right() - 42.0, q_head_y), Vec2::splat(20.0));
    let shuf_id = if is_preview { Id::new("game-hud-shuf-prev") } else { Id::new("game-hud-shuf") };
    let shuf_resp = ui.interact(shuf_r, shuf_id, if is_preview { Sense::hover() } else { Sense::click() });
    let shuf_hov = hover_of(ui, &shuf_resp);
    let is_shuf = app.saved.shuffle;
    ui.painter().circle_filled(shuf_r.center(), 10.0, if is_shuf { accent.gamma_multiply(0.20) } else { veil(0.08 * shuf_hov) });
    ui.painter().text(shuf_r.center(), Align2::CENTER_CENTER, icon::SHUFFLE, glyph(fs(12.0)), if is_shuf || shuf_hov > 0.1 { accent } else { MUTED });
    describe(&shuf_resp, if is_preview { "Shuffle upcoming tracks (Preview)" } else if is_shuf { "Shuffle active" } else { "Shuffle upcoming tracks" });
    if !is_preview && shuf_resp.clicked() {
        actions.push(Action::ToggleShuffle);
    }

    // Scrollable Queue List
    let list_rect = Rect::from_min_max(pos2(rect.left() + 6.0, div_y + 26.0), pos2(rect.right() - 6.0, rect.bottom() - 6.0));
    let mut list_ui = ui.new_child(UiBuilder::new().max_rect(list_rect));
    egui::ScrollArea::vertical()
        .id_salt(if is_preview { "game-hud-q-scroll-prev" } else { "game-hud-q-scroll" })
        .auto_shrink(false)
        .show(&mut list_ui, |ui| {
            ui.set_width(ui.available_width());
            let total = app.saved.queue.len();
            if total == 0 || upcoming_start >= total {
                ui.add_space(20.0);
                ui.vertical_centered(|ui| {
                    ui.label(RichText::new("Queue is empty").font(medium(fs(11.0))).color(MUTED));
                    ui.label(RichText::new("No upcoming tracks lined up").font(sans(fs(9.5))).color(FAINT));
                });
            } else {
                for idx in upcoming_start..total {
                    let song = &app.saved.queue[idx];
                    let (row_rect, row_resp) = ui.allocate_exact_size(vec2(ui.available_width(), 32.0), if is_preview { Sense::hover() } else { Sense::click() });
                    let hov = hover_of(ui, &row_resp);
                    if hov > 0.0 {
                        ui.painter().rect_filled(row_rect, 5.0, veil(0.06 * hov));
                    }

                    // Artwork thumbnail
                    let thumb_r = Rect::from_center_size(pos2(row_rect.left() + 16.0, row_rect.center().y), Vec2::splat(22.0));
                    artwork(ui, &app.art, app.saved.covers.of(song), thumb_r, 4.0);

                    // Song title & artist
                    let title_left = thumb_r.right() + 8.0;
                    let text_w = row_rect.width() - 84.0;
                    label(ui, pos2(title_left, row_rect.center().y - 6.0), Align2::LEFT_CENTER, &song.title, medium(fs(11.0)), TEXT, text_w);
                    label(ui, pos2(title_left, row_rect.center().y + 6.0), Align2::LEFT_CENTER, &song.subtitle, sans(fs(9.0)), MUTED, text_w);

                    // Remove button [X]
                    let rm_r = Rect::from_center_size(pos2(row_rect.right() - 14.0, row_rect.center().y), Vec2::splat(18.0));
                    let rm_id = if is_preview { Id::new(("game-hud-rm-prev", idx)) } else { Id::new(("game-hud-rm", idx)) };
                    let rm_resp = ui.interact(rm_r, rm_id, if is_preview { Sense::hover() } else { Sense::click() });
                    let rm_hov = hover_of(ui, &rm_resp);
                    ui.painter().circle_filled(rm_r.center(), 9.0, veil(0.08 * rm_hov));
                    ui.painter().text(rm_r.center(), Align2::CENTER_CENTER, icon::X, glyph(fs(10.0)), if rm_hov > 0.1 { Color32::from_rgb(239, 68, 68) } else { MUTED.gamma_multiply(0.7) });
                    describe(&rm_resp, if is_preview { "Remove track (Preview)" } else { "Remove track from queue" });
                    if !is_preview && rm_resp.clicked() {
                        actions.push(Action::Remove(idx));
                    }

                    // Jump to song on row click
                    if !is_preview && row_resp.clicked() && !rm_resp.clicked() {
                        actions.push(Action::Jump(idx));
                    }
                }
            }
        });
}

pub fn render_quick_hud_card(ui: &mut Ui, app: &App, actions: &mut Vec<Action>, rect: Rect, is_preview: bool) {
    let font_scale = app.saved.game_hud_font_scale.clamp(0.80, 1.50);
    let fs = |pt: f32| pt * font_scale;
    let accent = app.saved.theme_palette.color();
    let opacity = app.saved.game_hud_opacity.clamp(0.20, 1.0);
    let bg_color = app.saved.game_hud_background.color(accent).gamma_multiply(opacity);
    let variant = app.saved.game_hud_variant;
    let radius = match variant {
        GameHudVariant::CompactPill => 29.0_f32.min(app.saved.game_hud_corner_radius),
        GameHudVariant::MiniTicker => 22.0_f32.min(app.saved.game_hud_corner_radius),
        _ => app.saved.game_hud_corner_radius,
    };

    // Draw background & border
    match variant {
        GameHudVariant::GlassmorphismHud => {
            ui.painter().rect_filled(rect, radius, veil(0.12 * opacity));
            paint_glass_grain(ui.painter(), rect, radius, 0.22);
            ui.painter().rect_stroke(rect, radius, Stroke::new(1.0_f32, Color32::from_white_alpha(45)), StrokeKind::Inside);
        }
        GameHudVariant::CyberpunkBevel => {
            let neon_cyan = Color32::from_rgb(0, 240, 255);
            ui.painter().rect_filled(rect, radius.min(8.0), bg_color);
            ui.painter().rect_stroke(rect, radius.min(8.0), Stroke::new(1.5_f32, neon_cyan.gamma_multiply(0.75)), StrokeKind::Inside);
        }
        _ => {
            ui.painter().rect_filled(rect, radius, bg_color);
            ui.painter().rect_stroke(
                rect,
                radius,
                Stroke::new(1.0_f32, accent.gamma_multiply(0.35)),
                StrokeKind::Inside,
            );
        }
    }

    // Drag handle across the top / body
    let drag_h: f32 = match variant {
        GameHudVariant::CompactPill => 58.0,
        GameHudVariant::MiniTicker => 44.0,
        _ => 30.0,
    };
    let drag_rect = Rect::from_min_size(rect.min, vec2(rect.width(), drag_h.min(rect.height())));
    let drag_id = if is_preview { Id::new("game-hud-drag-prev") } else { Id::new("game-hud-drag-top") };
    let drag_resp = ui.interact(drag_rect, drag_id, if is_preview { Sense::hover() } else { Sense::drag() });
    if !is_preview {
        if drag_resp.dragged() {
            ui.ctx().send_viewport_cmd(egui::ViewportCommand::StartDrag);
        }
        if drag_resp.drag_stopped() {
            if let Some(outer) = ui.ctx().input(|i| i.viewport().outer_rect) {
                actions.push(Action::SaveGameHudCustomPos(outer.min.x, outer.min.y));
            }
        }
    }

    let item = app.saved.current.and_then(|c| app.saved.queue.get(c)).cloned();
    let is_playing = app.playing();
    let p_dur = app.player.duration_ms();
    let dur_ms = if p_dur > 0 {
        p_dur
    } else {
        item.as_ref().and_then(|it| parse_duration_str_to_ms(&it.duration)).unwrap_or(0)
    };
    let pos_ms = app.player.position_ms();

    match variant {
        GameHudVariant::CompactPill => {
            // Left: Album Art
            let mut left_x = rect.left() + 8.0;
            if app.saved.game_hud_show_art {
                let art_rect = Rect::from_min_size(pos2(left_x, rect.top() + 8.0), vec2(42.0, 42.0));
                if let Some(ref it) = item {
                    artwork(ui, &app.art, app.saved.covers.of(it), art_rect, 6.0);
                } else {
                    ui.painter().rect_filled(art_rect, 6.0, veil(0.08));
                    ui.painter().text(art_rect.center(), Align2::CENTER_CENTER, icon::MUSIC_NOTE, glyph(fs(18.0)), accent);
                }
                left_x += 48.0;
            }

            // Right: Transport & Action Buttons
            let mid_y = rect.top() + 29.0;
            let mut right_x = rect.right() - 8.0;

            // Close button
            let close_r = Rect::from_center_size(pos2(right_x - 10.0, mid_y), Vec2::splat(22.0));
            let close_id = if is_preview { Id::new("cp-close-prev") } else { Id::new("cp-close") };
            let c_resp = ui.interact(close_r, close_id, if is_preview { Sense::hover() } else { Sense::click() });
            let c_hov = hover_of(ui, &c_resp);
            ui.painter().circle_filled(close_r.center(), 11.0, veil(0.08 * c_hov));
            ui.painter().text(close_r.center(), Align2::CENTER_CENTER, icon::X, glyph(fs(12.0)), if c_hov > 0.1 { TEXT } else { MUTED });
            describe(&c_resp, if is_preview { "Hide HUD (Preview)" } else { "Hide HUD" });
            if !is_preview && c_resp.clicked() {
                actions.push(Action::ToggleGameOverlay);
            }
            right_x -= 24.0;

            // Queue toggle button
            let q_r = Rect::from_center_size(pos2(right_x - 10.0, mid_y), Vec2::splat(22.0));
            let q_id = if is_preview { Id::new("cp-queue-prev") } else { Id::new("cp-queue") };
            let q_resp = ui.interact(q_r, q_id, if is_preview { Sense::hover() } else { Sense::click() });
            let q_hov = hover_of(ui, &q_resp);
            let q_open = app.game_hud_queue_open;
            ui.painter().circle_filled(q_r.center(), 11.0, if q_open { accent.gamma_multiply(0.25) } else { veil(0.08 * q_hov) });
            ui.painter().text(q_r.center(), Align2::CENTER_CENTER, icon::QUEUE, glyph(fs(12.0)), if q_open || q_hov > 0.1 { accent } else { MUTED });
            describe(&q_resp, if is_preview { "Queue (Preview)" } else if q_open { "Hide Queue" } else { "Upcoming Queue" });
            if !is_preview && q_resp.clicked() {
                actions.push(Action::ToggleGameHudQueue);
            }
            right_x -= 24.0;

            // Next button
            let next_r = Rect::from_center_size(pos2(right_x - 10.0, mid_y), Vec2::splat(22.0));
            let next_id = if is_preview { Id::new("cp-next-prev") } else { Id::new("cp-next") };
            let n_resp = ui.interact(next_r, next_id, if is_preview { Sense::hover() } else { Sense::click() });
            let n_hov = hover_of(ui, &n_resp);
            ui.painter().circle_filled(next_r.center(), 11.0, veil(0.08 * n_hov));
            ui.painter().text(next_r.center(), Align2::CENTER_CENTER, icon::SKIP_FORWARD, solid(fs(13.0)), TEXT);
            describe(&n_resp, if is_preview { "Next track (Preview)" } else { "Next track" });
            if !is_preview && n_resp.clicked() {
                actions.push(Action::Next);
            }
            right_x -= 24.0;

            // Play / Pause button
            let play_r = Rect::from_center_size(pos2(right_x - 12.0, mid_y), Vec2::splat(26.0));
            let play_id = if is_preview { Id::new("cp-play-prev") } else { Id::new("cp-play") };
            let p_resp = ui.interact(play_r, play_id, if is_preview { Sense::hover() } else { Sense::click() });
            let p_hov = hover_of(ui, &p_resp);
            ui.painter().circle_filled(play_r.center(), 13.0, accent.lerp_to_gamma(Color32::WHITE, 0.15 * p_hov));
            let p_sym = if is_playing { icon::PAUSE } else { icon::PLAY };
            ui.painter().text(play_r.center(), Align2::CENTER_CENTER, p_sym, solid(fs(13.0)), contrast_text_for(accent));
            describe(&p_resp, if is_preview { "Play/Pause (Preview)" } else if is_playing { "Pause" } else { "Play" });
            if !is_preview && p_resp.clicked() {
                actions.push(Action::Toggle);
            }
            right_x -= 28.0;

            // Prev button
            let prev_r = Rect::from_center_size(pos2(right_x - 10.0, mid_y), Vec2::splat(22.0));
            let prev_id = if is_preview { Id::new("cp-prev-prev") } else { Id::new("cp-prev") };
            let pr_resp = ui.interact(prev_r, prev_id, if is_preview { Sense::hover() } else { Sense::click() });
            let pr_hov = hover_of(ui, &pr_resp);
            ui.painter().circle_filled(prev_r.center(), 11.0, veil(0.08 * pr_hov));
            ui.painter().text(prev_r.center(), Align2::CENTER_CENTER, icon::SKIP_BACK, solid(fs(13.0)), TEXT);
            describe(&pr_resp, if is_preview { "Previous track (Preview)" } else { "Previous track" });
            if !is_preview && pr_resp.clicked() {
                actions.push(Action::Previous);
            }
            right_x -= 22.0;

            // Center Track Info
            let text_avail = (right_x - left_x - 8.0).max(40.0);
            if let Some(ref it) = item {
                label(ui, pos2(left_x, rect.top() + 19.0), Align2::LEFT_CENTER, &it.title, bold(fs(11.5)), TEXT, text_avail);
                label(ui, pos2(left_x, rect.top() + 37.0), Align2::LEFT_CENTER, &it.subtitle, sans(fs(9.5)), MUTED, text_avail);
            } else {
                label(ui, pos2(left_x, mid_y), Align2::LEFT_CENTER, "No track playing", medium(fs(11.5)), MUTED, text_avail);
            }

            // Scrubber line if enabled
            if app.saved.game_hud_show_scrubber {
                let scrob_left = left_x;
                let scrob_right = (right_x - 4.0).max(left_x + 30.0);
                let scrob_y = rect.top() + 52.0;
                let frac = if dur_ms > 0 { (pos_ms as f32 / dur_ms as f32).clamp(0.0, 1.0) } else { 0.0 };
                ui.painter().hline(scrob_left..=scrob_right, scrob_y, Stroke::new(2.0_f32, veil(0.15)));
                let fill_x = scrob_left + (scrob_right - scrob_left) * frac;
                ui.painter().hline(scrob_left..=fill_x, scrob_y, Stroke::new(2.0_f32, accent));
            }

            // Queue Drawer
            if app.game_hud_queue_open {
                render_hud_queue_drawer(ui, app, actions, rect, rect.top() + 58.0, is_preview, accent);
            }
        }

        GameHudVariant::MiniTicker => {
            let mid_y = rect.top() + 22.0;
            let mut left_x = rect.left() + 8.0;

            // Mini Art
            let art_rect = Rect::from_min_size(pos2(left_x, rect.top() + 8.0), vec2(28.0, 28.0));
            if let Some(ref it) = item {
                artwork(ui, &app.art, app.saved.covers.of(it), art_rect, 4.0);
            } else {
                ui.painter().rect_filled(art_rect, 4.0, veil(0.08));
                ui.painter().text(art_rect.center(), Align2::CENTER_CENTER, icon::MUSIC_NOTE, glyph(fs(14.0)), accent);
            }
            left_x += 34.0;

            // Right Controls
            let mut right_x = rect.right() - 6.0;

            // Close button
            let close_r = Rect::from_center_size(pos2(right_x - 8.0, mid_y), Vec2::splat(18.0));
            let close_id = if is_preview { Id::new("mt-close-prev") } else { Id::new("mt-close") };
            let c_resp = ui.interact(close_r, close_id, if is_preview { Sense::hover() } else { Sense::click() });
            ui.painter().text(close_r.center(), Align2::CENTER_CENTER, icon::X, glyph(fs(11.0)), MUTED);
            if !is_preview && c_resp.clicked() {
                actions.push(Action::ToggleGameOverlay);
            }
            right_x -= 20.0;

            // Queue toggle
            let q_r = Rect::from_center_size(pos2(right_x - 8.0, mid_y), Vec2::splat(18.0));
            let q_id = if is_preview { Id::new("mt-queue-prev") } else { Id::new("mt-queue") };
            let q_resp = ui.interact(q_r, q_id, if is_preview { Sense::hover() } else { Sense::click() });
            ui.painter().text(q_r.center(), Align2::CENTER_CENTER, icon::QUEUE, glyph(fs(11.0)), if app.game_hud_queue_open { accent } else { MUTED });
            if !is_preview && q_resp.clicked() {
                actions.push(Action::ToggleGameHudQueue);
            }
            right_x -= 20.0;

            // Next
            let next_r = Rect::from_center_size(pos2(right_x - 8.0, mid_y), Vec2::splat(18.0));
            let next_id = if is_preview { Id::new("mt-next-prev") } else { Id::new("mt-next") };
            let n_resp = ui.interact(next_r, next_id, if is_preview { Sense::hover() } else { Sense::click() });
            ui.painter().text(next_r.center(), Align2::CENTER_CENTER, icon::SKIP_FORWARD, solid(fs(11.0)), TEXT);
            if !is_preview && n_resp.clicked() {
                actions.push(Action::Next);
            }
            right_x -= 20.0;

            // Play / Pause
            let play_r = Rect::from_center_size(pos2(right_x - 10.0, mid_y), Vec2::splat(22.0));
            let play_id = if is_preview { Id::new("mt-play-prev") } else { Id::new("mt-play") };
            let p_resp = ui.interact(play_r, play_id, if is_preview { Sense::hover() } else { Sense::click() });
            ui.painter().circle_filled(play_r.center(), 11.0, accent);
            let p_sym = if is_playing { icon::PAUSE } else { icon::PLAY };
            ui.painter().text(play_r.center(), Align2::CENTER_CENTER, p_sym, solid(fs(11.0)), contrast_text_for(accent));
            if !is_preview && p_resp.clicked() {
                actions.push(Action::Toggle);
            }
            right_x -= 24.0;

            // Prev
            let prev_r = Rect::from_center_size(pos2(right_x - 8.0, mid_y), Vec2::splat(18.0));
            let prev_id = if is_preview { Id::new("mt-prev-prev") } else { Id::new("mt-prev") };
            let pr_resp = ui.interact(prev_r, prev_id, if is_preview { Sense::hover() } else { Sense::click() });
            ui.painter().text(prev_r.center(), Align2::CENTER_CENTER, icon::SKIP_BACK, solid(fs(11.0)), TEXT);
            if !is_preview && pr_resp.clicked() {
                actions.push(Action::Previous);
            }
            right_x -= 18.0;

            // Center single-line ticker
            let text_avail = (right_x - left_x - 6.0).max(40.0);
            if let Some(ref it) = item {
                let single_line = format!("{} • {}", it.title, it.subtitle);
                label(ui, pos2(left_x, mid_y), Align2::LEFT_CENTER, &single_line, medium(fs(10.5)), TEXT, text_avail);
            } else {
                label(ui, pos2(left_x, mid_y), Align2::LEFT_CENTER, "No track playing", medium(fs(10.5)), MUTED, text_avail);
            }

            // Bottom micro scrubber
            if app.saved.game_hud_show_scrubber {
                let scrob_y = rect.top() + 42.0;
                let frac = if dur_ms > 0 { (pos_ms as f32 / dur_ms as f32).clamp(0.0, 1.0) } else { 0.0 };
                ui.painter().hline(rect.left()..=rect.right(), scrob_y, Stroke::new(1.5_f32, veil(0.12)));
                let fill_x = rect.left() + rect.width() * frac;
                ui.painter().hline(rect.left()..=fill_x, scrob_y, Stroke::new(1.5_f32, accent));
            }

            // Queue Drawer
            if app.game_hud_queue_open {
                render_hud_queue_drawer(ui, app, actions, rect, rect.top() + 44.0, is_preview, accent);
            }
        }

        GameHudVariant::StreamerBanner => {
            // Left: Album Art + LIVE Badge
            let art_rect = Rect::from_min_size(pos2(rect.left() + 10.0, rect.top() + 10.0), vec2(64.0, 64.0));
            if let Some(ref it) = item {
                artwork(ui, &app.art, app.saved.covers.of(it), art_rect, 6.0);
            } else {
                ui.painter().rect_filled(art_rect, 6.0, veil(0.08));
                ui.painter().text(art_rect.center(), Align2::CENTER_CENTER, icon::MUSIC_NOTE, glyph(fs(24.0)), accent);
            }

            // Red LIVE ON AIR pill badge
            let live_r = Rect::from_min_size(pos2(art_rect.left() + 4.0, art_rect.top() + 4.0), vec2(36.0, 14.0));
            ui.painter().rect_filled(live_r, 3.0, Color32::from_rgb(220, 38, 38));
            ui.painter().text(live_r.center(), Align2::CENTER_CENTER, "LIVE", bold(fs(8.5)), Color32::WHITE);

            // Right Controls Section
            let mut top_rx = rect.right() - 8.0;
            let top_y = rect.top() + 18.0;

            // Close
            let close_r = Rect::from_center_size(pos2(top_rx - 10.0, top_y), Vec2::splat(20.0));
            let close_id = if is_preview { Id::new("sb-close-prev") } else { Id::new("sb-close") };
            let c_resp = ui.interact(close_r, close_id, if is_preview { Sense::hover() } else { Sense::click() });
            ui.painter().text(close_r.center(), Align2::CENTER_CENTER, icon::X, glyph(fs(12.0)), MUTED);
            if !is_preview && c_resp.clicked() {
                actions.push(Action::ToggleGameOverlay);
            }
            top_rx -= 24.0;

            // Queue
            let q_r = Rect::from_center_size(pos2(top_rx - 10.0, top_y), Vec2::splat(20.0));
            let q_id = if is_preview { Id::new("sb-queue-prev") } else { Id::new("sb-queue") };
            let q_resp = ui.interact(q_r, q_id, if is_preview { Sense::hover() } else { Sense::click() });
            let q_open = app.game_hud_queue_open;
            ui.painter().text(q_r.center(), Align2::CENTER_CENTER, icon::QUEUE, glyph(fs(12.0)), if q_open { accent } else { MUTED });
            if !is_preview && q_resp.clicked() {
                actions.push(Action::ToggleGameHudQueue);
            }
            top_rx -= 24.0;

            // Exit mode
            let exit_r = Rect::from_center_size(pos2(top_rx - 10.0, top_y), Vec2::splat(20.0));
            let exit_id = if is_preview { Id::new("sb-exit-prev") } else { Id::new("sb-exit") };
            let e_resp = ui.interact(exit_r, exit_id, if is_preview { Sense::hover() } else { Sense::click() });
            ui.painter().text(exit_r.center(), Align2::CENTER_CENTER, icon::SIGN_OUT, glyph(fs(12.0)), MUTED);
            if !is_preview && e_resp.clicked() {
                actions.push(Action::ExitGameMode);
            }

            // Bottom Right Transport
            let bot_y = rect.top() + 54.0;
            let mut bot_rx = rect.right() - 8.0;

            // Next
            let next_r = Rect::from_center_size(pos2(bot_rx - 10.0, bot_y), Vec2::splat(22.0));
            let next_id = if is_preview { Id::new("sb-next-prev") } else { Id::new("sb-next") };
            let n_resp = ui.interact(next_r, next_id, if is_preview { Sense::hover() } else { Sense::click() });
            ui.painter().text(next_r.center(), Align2::CENTER_CENTER, icon::SKIP_FORWARD, solid(fs(13.0)), TEXT);
            if !is_preview && n_resp.clicked() {
                actions.push(Action::Next);
            }
            bot_rx -= 24.0;

            // Play / Pause
            let play_r = Rect::from_center_size(pos2(bot_rx - 12.0, bot_y), Vec2::splat(26.0));
            let play_id = if is_preview { Id::new("sb-play-prev") } else { Id::new("sb-play") };
            let p_resp = ui.interact(play_r, play_id, if is_preview { Sense::hover() } else { Sense::click() });
            ui.painter().circle_filled(play_r.center(), 13.0, accent);
            let p_sym = if is_playing { icon::PAUSE } else { icon::PLAY };
            ui.painter().text(play_r.center(), Align2::CENTER_CENTER, p_sym, solid(fs(13.0)), contrast_text_for(accent));
            if !is_preview && p_resp.clicked() {
                actions.push(Action::Toggle);
            }
            bot_rx -= 28.0;

            // Prev
            let prev_r = Rect::from_center_size(pos2(bot_rx - 10.0, bot_y), Vec2::splat(22.0));
            let prev_id = if is_preview { Id::new("sb-prev-prev") } else { Id::new("sb-prev") };
            let pr_resp = ui.interact(prev_r, prev_id, if is_preview { Sense::hover() } else { Sense::click() });
            ui.painter().text(prev_r.center(), Align2::CENTER_CENTER, icon::SKIP_BACK, solid(fs(13.0)), TEXT);
            if !is_preview && pr_resp.clicked() {
                actions.push(Action::Previous);
            }

            // Center: Title, Artist & Scrubber
            let text_left = art_rect.right() + 12.0;
            let text_avail = (rect.right() - 110.0 - text_left).max(60.0);
            if let Some(ref it) = item {
                label(ui, pos2(text_left, rect.top() + 20.0), Align2::LEFT_CENTER, &it.title, bold(fs(13.0)), TEXT, text_avail);
                label(ui, pos2(text_left, rect.top() + 38.0), Align2::LEFT_CENTER, &it.subtitle, sans(fs(10.5)), MUTED, text_avail);
            } else {
                label(ui, pos2(text_left, rect.top() + 28.0), Align2::LEFT_CENTER, "No track playing", medium(fs(12.0)), MUTED, text_avail);
            }

            if app.saved.game_hud_show_scrubber {
                let scrob_left = text_left;
                let scrob_right = (rect.right() - 120.0).max(text_left + 40.0);
                let scrob_y = rect.top() + 58.0;
                let frac = if dur_ms > 0 { (pos_ms as f32 / dur_ms as f32).clamp(0.0, 1.0) } else { 0.0 };
                ui.painter().hline(scrob_left..=scrob_right, scrob_y, Stroke::new(2.5_f32, veil(0.15)));
                let fill_x = scrob_left + (scrob_right - scrob_left) * frac;
                ui.painter().hline(scrob_left..=fill_x, scrob_y, Stroke::new(2.5_f32, accent));
                ui.painter().circle_filled(pos2(fill_x, scrob_y), 3.5, accent);
            }

            // Queue Drawer
            if app.game_hud_queue_open {
                render_hud_queue_drawer(ui, app, actions, rect, rect.top() + 84.0, is_preview, accent);
            }
        }

        GameHudVariant::CyberpunkBevel => {
            let neon_cyan = Color32::from_rgb(0, 240, 255);
            let neon_magenta = Color32::from_rgb(255, 0, 85);
            let header_mid_y = rect.top() + 18.0;

            // Tech badge "[SYS::AURI // 160k OPUS]"
            let badge_rect = Rect::from_min_size(pos2(rect.left() + 10.0, rect.top() + 7.0), vec2(148.0, 20.0));
            ui.painter().rect_filled(badge_rect, 2.0, neon_cyan.gamma_multiply(0.12));
            ui.painter().rect_stroke(badge_rect, 2.0, Stroke::new(1.0_f32, neon_cyan.gamma_multiply(0.40)), StrokeKind::Inside);
            ui.painter().text(
                badge_rect.center(),
                Align2::CENTER_CENTER,
                "[SYS::AURI // 160k OPUS]",
                bold(fs(9.0)),
                neon_cyan,
            );

            // Right header buttons
            let mut right_x = rect.right() - 8.0;

            // Close
            let close_r = Rect::from_center_size(pos2(right_x - 10.0, header_mid_y), Vec2::splat(22.0));
            let close_id = if is_preview { Id::new("cpb-close-prev") } else { Id::new("cpb-close") };
            let c_resp = ui.interact(close_r, close_id, if is_preview { Sense::hover() } else { Sense::click() });
            ui.painter().text(close_r.center(), Align2::CENTER_CENTER, icon::X, glyph(fs(13.0)), TEXT);
            if !is_preview && c_resp.clicked() {
                actions.push(Action::ToggleGameOverlay);
            }
            right_x -= 26.0;

            // Exit mode
            let exit_r = Rect::from_center_size(pos2(right_x - 10.0, header_mid_y), Vec2::splat(22.0));
            let exit_id = if is_preview { Id::new("cpb-exit-prev") } else { Id::new("cpb-exit") };
            let e_resp = ui.interact(exit_r, exit_id, if is_preview { Sense::hover() } else { Sense::click() });
            ui.painter().text(exit_r.center(), Align2::CENTER_CENTER, icon::SIGN_OUT, glyph(fs(13.0)), neon_magenta);
            if !is_preview && e_resp.clicked() {
                actions.push(Action::ExitGameMode);
            }
            right_x -= 26.0;

            // Queue toggle
            let q_r = Rect::from_center_size(pos2(right_x - 10.0, header_mid_y), Vec2::splat(22.0));
            let q_id = if is_preview { Id::new("cpb-queue-prev") } else { Id::new("cpb-queue") };
            let q_resp = ui.interact(q_r, q_id, if is_preview { Sense::hover() } else { Sense::click() });
            let q_open = app.game_hud_queue_open;
            ui.painter().text(q_r.center(), Align2::CENTER_CENTER, icon::QUEUE, glyph(fs(13.0)), if q_open { neon_cyan } else { MUTED });
            if !is_preview && q_resp.clicked() {
                actions.push(Action::ToggleGameHudQueue);
            }

            // Track details
            let art_rect = Rect::from_min_size(pos2(rect.left() + 10.0, rect.top() + 33.0), vec2(60.0, 60.0));
            if let Some(ref it) = item {
                artwork(ui, &app.art, app.saved.covers.of(it), art_rect, 2.0);
                ui.painter().rect_stroke(art_rect, 2.0, Stroke::new(1.0_f32, neon_cyan.gamma_multiply(0.50)), StrokeKind::Inside);
            } else {
                ui.painter().rect_filled(art_rect, 2.0, veil(0.08));
                ui.painter().text(art_rect.center(), Align2::CENTER_CENTER, icon::MUSIC_NOTE, glyph(fs(24.0)), neon_cyan);
            }

            let text_left = art_rect.right() + 10.0;
            let text_avail = rect.right() - text_left - 10.0;
            if let Some(ref it) = item {
                label(ui, pos2(text_left, rect.top() + 42.0), Align2::LEFT_CENTER, &it.title, bold(fs(12.5)), TEXT, text_avail);
                label(ui, pos2(text_left, rect.top() + 57.0), Align2::LEFT_CENTER, &it.subtitle, sans(fs(10.5)), neon_cyan.gamma_multiply(0.85), text_avail);
            } else {
                label(ui, pos2(text_left, rect.top() + 48.0), Align2::LEFT_CENTER, "No track playing", medium(fs(12.0)), MUTED, text_avail);
            }

            // Scrubber
            if app.saved.game_hud_show_scrubber {
                let scrob_y = rect.top() + 79.0;
                let scrob_left = text_left + 34.0;
                let scrob_right = rect.right() - 44.0;
                let pos_str = format_ms(pos_ms);
                let dur_str = format_ms(dur_ms);
                label(ui, pos2(text_left, scrob_y), Align2::LEFT_CENTER, &pos_str, sans(fs(9.0)), MUTED, 30.0);
                label(ui, pos2(rect.right() - 10.0, scrob_y), Align2::RIGHT_CENTER, &dur_str, sans(fs(9.0)), MUTED, 30.0);

                let frac = if dur_ms > 0 { (pos_ms as f32 / dur_ms as f32).clamp(0.0, 1.0) } else { 0.0 };
                ui.painter().hline(scrob_left..=scrob_right, scrob_y, Stroke::new(2.5_f32, veil(0.18)));
                let fill_x = scrob_left + (scrob_right - scrob_left) * frac;
                ui.painter().hline(scrob_left..=fill_x, scrob_y, Stroke::new(2.5_f32, neon_cyan));
                ui.painter().rect_filled(Rect::from_center_size(pos2(fill_x, scrob_y), Vec2::splat(7.0)), 1.0, neon_magenta);
            }

            // Controls row
            let ctrl_y = rect.top() + 117.0;
            let play_center_x = if app.saved.game_hud_show_volume { rect.left() + 115.0 } else { rect.center().x };

            // Prev
            let prev_r = Rect::from_center_size(pos2(play_center_x - 32.0, ctrl_y), Vec2::splat(24.0));
            let prev_id = if is_preview { Id::new("cpb-prev-prev") } else { Id::new("cpb-prev") };
            let pr_resp = ui.interact(prev_r, prev_id, if is_preview { Sense::hover() } else { Sense::click() });
            ui.painter().text(prev_r.center(), Align2::CENTER_CENTER, icon::SKIP_BACK, solid(fs(14.0)), TEXT);
            if !is_preview && pr_resp.clicked() {
                actions.push(Action::Previous);
            }

            // Play / Pause (Neon cyan tech box)
            let play_r = Rect::from_center_size(pos2(play_center_x, ctrl_y), Vec2::splat(28.0));
            let play_id = if is_preview { Id::new("cpb-play-prev") } else { Id::new("cpb-play") };
            let pl_resp = ui.interact(play_r, play_id, if is_preview { Sense::hover() } else { Sense::click() });
            ui.painter().rect_filled(play_r, 3.0, neon_cyan);
            let p_sym = if is_playing { icon::PAUSE } else { icon::PLAY };
            ui.painter().text(play_r.center(), Align2::CENTER_CENTER, p_sym, solid(fs(14.0)), Color32::BLACK);
            if !is_preview && pl_resp.clicked() {
                actions.push(Action::Toggle);
            }

            // Next
            let next_r = Rect::from_center_size(pos2(play_center_x + 32.0, ctrl_y), Vec2::splat(24.0));
            let next_id = if is_preview { Id::new("cpb-next-prev") } else { Id::new("cpb-next") };
            let nx_resp = ui.interact(next_r, next_id, if is_preview { Sense::hover() } else { Sense::click() });
            ui.painter().text(next_r.center(), Align2::CENTER_CENTER, icon::SKIP_FORWARD, solid(fs(14.0)), TEXT);
            if !is_preview && nx_resp.clicked() {
                actions.push(Action::Next);
            }

            // Volume
            if app.saved.game_hud_show_volume {
                let vol_icon_x = play_center_x + 58.0;
                let vol_bar_left = vol_icon_x + 14.0;
                let vol_bar_right = rect.right() - 44.0;
                let vol_frac = app.saved.volume.clamp(0.0, 1.0);
                ui.painter().hline(vol_bar_left..=vol_bar_right, ctrl_y, Stroke::new(2.5_f32, veil(0.18)));
                let v_fill = vol_bar_left + (vol_bar_right - vol_bar_left) * vol_frac;
                ui.painter().hline(vol_bar_left..=v_fill, ctrl_y, Stroke::new(2.5_f32, neon_cyan));
                ui.painter().rect_filled(Rect::from_center_size(pos2(v_fill, ctrl_y), Vec2::splat(6.0)), 1.0, neon_cyan);
                label(ui, pos2(rect.right() - 10.0, ctrl_y), Align2::RIGHT_CENTER, &format!("{:.0}%", vol_frac * 100.0), sans(fs(9.5)), neon_cyan, 30.0);
            }

            // Queue Drawer
            if app.game_hud_queue_open {
                render_hud_queue_drawer(ui, app, actions, rect, rect.top() + 144.0, is_preview, neon_cyan);
            }
        }

        GameHudVariant::GlassmorphismHud | GameHudVariant::ClassicCard => {
            // Header: mid_y around rect.top() + 18.0
            let header_mid_y = rect.top() + 18.0;

            // Badge
            let badge_rect = Rect::from_min_size(pos2(rect.left() + 10.0, rect.top() + 7.0), vec2(94.0, 20.0));
            let badge_label = if variant == GameHudVariant::GlassmorphismHud { "GLASS HUD" } else { "GAMING HUD" };
            ui.painter().rect_filled(badge_rect, 4.0, accent.gamma_multiply(0.18));
            ui.painter().text(
                pos2(badge_rect.left() + 8.0, badge_rect.center().y),
                Align2::LEFT_CENTER,
                if variant == GameHudVariant::GlassmorphismHud { icon::DROP } else { icon::LIGHTNING },
                glyph(fs(11.0)),
                accent,
            );
            ui.painter().text(
                pos2(badge_rect.left() + 22.0, badge_rect.center().y),
                Align2::LEFT_CENTER,
                badge_label,
                bold(fs(9.5)),
                accent,
            );

            // Drag grip "⋮⋮"
            ui.painter().text(
                pos2(rect.left() + 112.0, header_mid_y),
                Align2::LEFT_CENTER,
                "⋮⋮",
                bold(fs(12.0)),
                MUTED.gamma_multiply(0.6),
            );

            // Right header buttons
            let mut right_x = rect.right() - 8.0;

            // Close HUD button (X)
            let close_id = if is_preview { Id::new("game-hud-close-prev") } else { Id::new("game-hud-close") };
            let close_r = Rect::from_center_size(pos2(right_x - 10.0, header_mid_y), Vec2::splat(22.0));
            let c_resp = ui.interact(close_r, close_id, if is_preview { Sense::hover() } else { Sense::click() });
            let c_hov = hover_of(ui, &c_resp);
            ui.painter().circle_filled(close_r.center(), 11.0, veil(0.08 * c_hov));
            ui.painter().text(close_r.center(), Align2::CENTER_CENTER, icon::X, glyph(fs(13.0)), if c_hov > 0.1 { TEXT } else { MUTED });
            describe(&c_resp, if is_preview { "Close HUD (Ctrl+Shift+G in-game)" } else { "Hide HUD (Ctrl+Shift+G to reopen)" });
            if !is_preview && c_resp.clicked() {
                actions.push(Action::ToggleGameOverlay);
            }
            right_x -= 26.0;

            // Exit Gaming Mode button (SIGN_OUT)
            let exit_id = if is_preview { Id::new("game-hud-exit-prev") } else { Id::new("game-hud-exit-mode") };
            let exit_r = Rect::from_center_size(pos2(right_x - 10.0, header_mid_y), Vec2::splat(22.0));
            let e_resp = ui.interact(exit_r, exit_id, if is_preview { Sense::hover() } else { Sense::click() });
            let e_hov = hover_of(ui, &e_resp);
            ui.painter().circle_filled(exit_r.center(), 11.0, veil(0.08 * e_hov));
            ui.painter().text(exit_r.center(), Align2::CENTER_CENTER, icon::SIGN_OUT, glyph(fs(13.0)), if e_hov > 0.1 { Color32::from_rgb(239, 68, 68) } else { MUTED });
            describe(&e_resp, "Exit Gaming Mode (Restore Normal AURI)");
            if !is_preview && e_resp.clicked() {
                actions.push(Action::ExitGameMode);
            }
            right_x -= 26.0;

            // Audio Device Selector (Headphones vs Speakers)
            if app.saved.game_hud_show_audio_picker {
                let cur_dev = app.player.device_name();
                let dev_sym = device_icon(cur_dev.as_deref());
                let dev_id = if is_preview { Id::new("game-hud-audio-prev") } else { Id::new("game-hud-audio-dev-btn") };
                let dev_r = Rect::from_center_size(pos2(right_x - 10.0, header_mid_y), Vec2::splat(22.0));
                let dev_resp = ui.interact(dev_r, dev_id, if is_preview { Sense::hover() } else { Sense::click() });
                let dev_hov = hover_of(ui, &dev_resp);
                let dev_open = !is_preview && egui::Popup::menu(&dev_resp).is_open();
                ui.painter().circle_filled(dev_r.center(), 11.0, if dev_open { accent.gamma_multiply(0.25) } else { veil(0.08 * dev_hov) });
                ui.painter().text(dev_r.center(), Align2::CENTER_CENTER, dev_sym, glyph(fs(13.0)), if dev_open || dev_hov > 0.1 { accent } else { MUTED });
                describe(&dev_resp, if is_preview { "Switch Audio Output Device (Preview)" } else { "Switch Audio Output Device" });

                if !is_preview {
                    egui::Popup::menu(&dev_resp)
                        .gap(4.0)
                        .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
                        .show(|ui| {
                            let frame = Frame::new()
                                .fill(Color32::from_rgb(18, 20, 26))
                                .stroke(Stroke::new(1.0_f32, veil(0.20)))
                                .corner_radius(8.0)
                                .inner_margin(Margin::same(6));
                            frame.show(ui, |ui| {
                                let w = 220.0;
                                ui.set_width(w);
                                ui.horizontal(|ui| {
                                    ui.label(RichText::new("Audio Output").font(bold(fs(11.0))).color(TEXT));
                                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                        let (r_rect, r_resp) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::click());
                                        ui.painter().text(r_rect.center(), Align2::CENTER_CENTER, icon::ARROWS_CLOCKWISE, glyph(fs(11.0)), MUTED);
                                        describe(&r_resp, "Refresh devices");
                                        if r_resp.clicked() {
                                            actions.push(Action::RefreshAudioDevices);
                                        }
                                    });
                                });
                                ui.add_space(3.0);

                                // System default option
                                let is_def = app.saved.audio_device.is_none();
                                let (row_r, resp) = ui.allocate_exact_size(vec2(w, 24.0), Sense::click());
                                let hov = hover_of(ui, &resp);
                                let bg = if is_def { accent.gamma_multiply(0.20) } else { veil(0.04 * hov) };
                                ui.painter().rect_filled(row_r, 4.0, bg);
                                ui.painter().text(pos2(row_r.left() + 12.0, row_r.center().y), Align2::CENTER_CENTER, icon::SPEAKER_SIMPLE_HIGH, glyph(fs(12.0)), if is_def { accent } else { MUTED });
                                ui.painter().text(pos2(row_r.left() + 26.0, row_r.center().y), Align2::LEFT_CENTER, "System Default", medium(fs(11.0)), if is_def { accent } else { TEXT });
                                if is_def {
                                    ui.painter().text(pos2(row_r.right() - 12.0, row_r.center().y), Align2::CENTER_CENTER, icon::CHECK, glyph(fs(11.0)), accent);
                                }
                                if resp.clicked() {
                                    actions.push(Action::SetAudioDevice(None));
                                    ui.close();
                                }

                                // Other devices
                                for dev in &app.audio_devices {
                                    let is_active = app.saved.audio_device.as_deref() == Some(dev.as_str());
                                    let (row_r, resp) = ui.allocate_exact_size(vec2(w, 24.0), Sense::click());
                                    let hov = hover_of(ui, &resp);
                                    let bg = if is_active { accent.gamma_multiply(0.20) } else { veil(0.04 * hov) };
                                    ui.painter().rect_filled(row_r, 4.0, bg);
                                    let d_sym = device_icon(Some(dev.as_str()));
                                    ui.painter().text(pos2(row_r.left() + 12.0, row_r.center().y), Align2::CENTER_CENTER, d_sym, glyph(fs(12.0)), if is_active { accent } else { MUTED });
                                    label(ui, pos2(row_r.left() + 26.0, row_r.center().y), Align2::LEFT_CENTER, dev, medium(fs(11.0)), if is_active { accent } else { TEXT }, w - 44.0);
                                    if is_active {
                                        ui.painter().text(pos2(row_r.right() - 12.0, row_r.center().y), Align2::CENTER_CENTER, icon::CHECK, glyph(fs(11.0)), accent);
                                    }
                                    if resp.clicked() {
                                        actions.push(Action::SetAudioDevice(Some(dev.clone())));
                                        ui.close();
                                    }
                                }
                            });
                        });
                }
                right_x -= 26.0;
            }

            // Queue toggle button (icon::QUEUE)
            let q_id = if is_preview { Id::new("game-hud-queue-prev") } else { Id::new("game-hud-queue-btn") };
            let q_r = Rect::from_center_size(pos2(right_x - 10.0, header_mid_y), Vec2::splat(22.0));
            let q_resp = ui.interact(q_r, q_id, if is_preview { Sense::hover() } else { Sense::click() });
            let q_hov = hover_of(ui, &q_resp);
            let q_open = app.game_hud_queue_open;
            ui.painter().circle_filled(q_r.center(), 11.0, if q_open { accent.gamma_multiply(0.25) } else { veil(0.08 * q_hov) });
            ui.painter().text(q_r.center(), Align2::CENTER_CENTER, icon::QUEUE, glyph(fs(13.0)), if q_open || q_hov > 0.1 { accent } else { MUTED });
            describe(&q_resp, if is_preview { "View Queue (Preview)" } else if q_open { "Hide Queue" } else { "View & Manipulate Queue" });
            if !is_preview && q_resp.clicked() {
                actions.push(Action::ToggleGameHudQueue);
            }

            // Track Details: album art, song title & artist, progress scrubber
            let art_rect = Rect::from_min_size(pos2(rect.left() + 10.0, rect.top() + 33.0), vec2(60.0, 60.0));
            if app.saved.game_hud_show_art {
                if let Some(ref it) = item {
                    artwork(ui, &app.art, app.saved.covers.of(it), art_rect, 6.0);
                } else {
                    ui.painter().rect_filled(art_rect, 6.0, veil(0.08));
                    ui.painter().text(art_rect.center(), Align2::CENTER_CENTER, icon::MUSIC_NOTE, glyph(fs(24.0)), accent);
                }
            }

            let text_left = if app.saved.game_hud_show_art { art_rect.right() + 10.0 } else { rect.left() + 12.0 };
            let text_avail = rect.right() - text_left - 10.0;

            if let Some(ref it) = item {
                label(ui, pos2(text_left, rect.top() + 42.0), Align2::LEFT_CENTER, &it.title, bold(fs(12.5)), TEXT, text_avail);
                label(ui, pos2(text_left, rect.top() + 57.0), Align2::LEFT_CENTER, &it.subtitle, sans(fs(10.5)), MUTED, text_avail);
            } else {
                label(ui, pos2(text_left, rect.top() + 48.0), Align2::LEFT_CENTER, "No track playing", medium(fs(12.0)), MUTED, text_avail);
            }

            // Scrubber
            if app.saved.game_hud_show_scrubber {
                let scrob_y = rect.top() + 79.0;
                let time_w = 30.0;
                let scrob_left = text_left + time_w + 4.0;
                let scrob_right = rect.right() - 10.0 - time_w - 4.0;

                let pos_str = format_ms(pos_ms);
                let dur_str = format_ms(dur_ms);
                label(ui, pos2(text_left, scrob_y), Align2::LEFT_CENTER, &pos_str, sans(fs(9.0)), MUTED, time_w);
                label(ui, pos2(rect.right() - 10.0, scrob_y), Align2::RIGHT_CENTER, &dur_str, sans(fs(9.0)), MUTED, time_w);

                let scrob_id = if is_preview { Id::new("game-hud-scrubber-prev") } else { Id::new("game-hud-scrubber") };
                let bar_rect = Rect::from_min_max(pos2(scrob_left, scrob_y - 6.0), pos2(scrob_right, scrob_y + 6.0));
                let bar_resp = ui.interact(bar_rect, scrob_id, if is_preview { Sense::hover() } else { Sense::click_and_drag() });
                let bar_hov = hover_of(ui, &bar_resp);
                let pointed = bar_resp.interact_pointer_pos().map(|pos| ((pos.x - scrob_left) / (scrob_right - scrob_left)).clamp(0.0, 1.0));

                let mut scrub_pos_ms = pos_ms;
                if !is_preview {
                    if let (true, Some(frac)) = (bar_resp.dragged() || bar_resp.is_pointer_button_down_on(), pointed) {
                        if dur_ms > 0 {
                            scrub_pos_ms = (frac * dur_ms as f32) as u64;
                        }
                    }
                    let last_seek_id = Id::new("game-hud-scrub-last-seek");
                    let now = ui.input(|i| i.time);
                    let is_commit = bar_resp.clicked() || bar_resp.drag_stopped();
                    let should_drag_seek = bar_resp.dragged() && ui.data(|d| d.get_temp::<f64>(last_seek_id)).map_or(true, |t| now - t > 0.20);
                    if (is_commit || should_drag_seek) && dur_ms > 0 {
                        if let Some(frac) = pointed {
                            let target_ms = (frac * dur_ms as f32) as u64;
                            actions.push(Action::Seek(target_ms));
                            ui.data_mut(|d| d.insert_temp(last_seek_id, now));
                        }
                    }
                }

                let frac = if dur_ms > 0 { (scrub_pos_ms as f32 / dur_ms as f32).clamp(0.0, 1.0) } else { 0.0 };
                ui.painter().hline(scrob_left..=scrob_right, scrob_y, Stroke::new(2.5_f32, veil(0.15)));
                let fill_x = scrob_left + (scrob_right - scrob_left) * frac;
                ui.painter().hline(scrob_left..=fill_x, scrob_y, Stroke::new(2.5_f32, accent));
                ui.painter().circle_filled(pos2(fill_x, scrob_y), 3.5 + 1.0 * bar_hov, accent);
            }

            // Controls row
            let ctrl_y = rect.top() + 117.0;

            // Heart / Favorite button
            if app.saved.game_hud_show_heart {
                let heart_x = rect.left() + 20.0;
                let heart_r = Rect::from_center_size(pos2(heart_x, ctrl_y), Vec2::splat(24.0));
                let heart_id = if is_preview { Id::new("game-hud-heart-prev") } else { Id::new("game-hud-heart") };
                if let Some(ref it) = item {
                    let liked = it.is_song() && app.saved.liked.iter().any(|l| l.video_id == it.video_id);
                    let (heart_font, heart_col, hint) = if liked {
                        (solid(fs(15.0)), accent, "Remove from Liked")
                    } else {
                        (glyph(fs(15.0)), MUTED, "Add to Liked")
                    };
                    let resp = icon_button(ui, heart_r, heart_id, icon::HEART, heart_font, heart_col, if is_preview { "Favorite (Preview)" } else { hint });
                    if !is_preview && resp.clicked() {
                        actions.push(Action::Like(it.clone()));
                    }
                } else {
                    ui.painter().text(heart_r.center(), Align2::CENTER_CENTER, icon::HEART, glyph(fs(15.0)), FAINT.gamma_multiply(0.3));
                }
            }

            // Center Playback controls
            let play_center_x = if app.saved.game_hud_show_volume {
                if app.saved.game_hud_show_heart { rect.left() + 115.0 } else { rect.left() + 90.0 }
            } else {
                rect.center().x
            };

            // Prev
            let prev_r = Rect::from_center_size(pos2(play_center_x - 32.0, ctrl_y), Vec2::splat(24.0));
            let prev_id = if is_preview { Id::new("game-hud-prev-prev") } else { Id::new("game-hud-prev") };
            let pr_resp = icon_button(ui, prev_r, prev_id, icon::SKIP_BACK, solid(fs(14.0)), TEXT, if is_preview { "Prev (Preview)" } else { "Previous track" });
            if !is_preview && pr_resp.clicked() {
                actions.push(Action::Previous);
            }

            // Play / Pause
            let play_rect = Rect::from_center_size(pos2(play_center_x, ctrl_y), Vec2::splat(28.0));
            let play_id = if is_preview { Id::new("game-hud-play-prev") } else { Id::new("game-hud-play") };
            let play_resp = ui.interact(play_rect, play_id, if is_preview { Sense::hover() } else { Sense::click() });
            let play_hov = hover_of(ui, &play_resp);
            ui.painter().circle_filled(play_rect.center(), 14.0, accent.lerp_to_gamma(Color32::WHITE, 0.15 * play_hov));
            let p_sym = if is_playing { icon::PAUSE } else { icon::PLAY };
            ui.painter().text(play_rect.center(), Align2::CENTER_CENTER, p_sym, solid(fs(14.0)), contrast_text_for(accent));
            describe(&play_resp, if is_preview { "Play/Pause (Preview)" } else if is_playing { "Pause" } else { "Play" });
            if !is_preview && play_resp.clicked() {
                actions.push(Action::Toggle);
            }

            // Next
            let next_r = Rect::from_center_size(pos2(play_center_x + 32.0, ctrl_y), Vec2::splat(24.0));
            let next_id = if is_preview { Id::new("game-hud-next-prev") } else { Id::new("game-hud-next") };
            let nx_resp = icon_button(ui, next_r, next_id, icon::SKIP_FORWARD, solid(fs(14.0)), TEXT, if is_preview { "Next (Preview)" } else { "Next track" });
            if !is_preview && nx_resp.clicked() {
                actions.push(Action::Next);
            }

            // Volume slider & mute
            if app.saved.game_hud_show_volume {
                let vol_icon_x = play_center_x + 58.0;
                let vol_muted = app.saved.volume <= 0.001;
                let v_sym = if vol_muted { icon::SPEAKER_SLASH } else { icon::SPEAKER_HIGH };
                let v_icon_r = Rect::from_center_size(pos2(vol_icon_x, ctrl_y), Vec2::splat(22.0));
                let vi_id = if is_preview { Id::new("game-hud-vol-mute-prev") } else { Id::new("game-hud-vol-mute") };
                let vi_resp = ui.interact(v_icon_r, vi_id, if is_preview { Sense::hover() } else { Sense::click() });
                ui.painter().text(v_icon_r.center(), Align2::CENTER_CENTER, v_sym, glyph(fs(13.0)), if vol_muted { MUTED } else { accent });
                describe(&vi_resp, if is_preview { "Mute toggle (Preview)" } else if vol_muted { "Unmute" } else { "Mute" });
                if !is_preview && vi_resp.clicked() {
                    let last_vol_id = Id::new("game-hud-unmute-vol");
                    if vol_muted {
                        let restore_v = ui.data(|d| d.get_temp::<f32>(last_vol_id)).unwrap_or(0.8);
                        actions.push(Action::Volume(restore_v));
                    } else {
                        ui.data_mut(|d| d.insert_temp(last_vol_id, app.saved.volume));
                        actions.push(Action::Volume(0.0));
                    }
                }

                let vol_bar_left = vol_icon_x + 14.0;
                let vol_bar_right = rect.right() - 44.0;
                let vol_bar_r = Rect::from_min_max(pos2(vol_bar_left, ctrl_y - 6.0), pos2(vol_bar_right, ctrl_y + 6.0));
                let vol_id = if is_preview { Id::new("game-hud-vol-bar-prev") } else { Id::new("game-hud-vol-bar") };
                let vol_resp = ui.interact(vol_bar_r, vol_id, if is_preview { Sense::hover() } else { Sense::click_and_drag() });
                let vol_hov = hover_of(ui, &vol_resp);
                let vol_frac = app.saved.volume.clamp(0.0, 1.0);
                ui.painter().hline(vol_bar_left..=vol_bar_right, ctrl_y, Stroke::new(2.5_f32, veil(0.15)));
                let v_fill = vol_bar_left + (vol_bar_right - vol_bar_left) * vol_frac;
                ui.painter().hline(vol_bar_left..=v_fill, ctrl_y, Stroke::new(2.5_f32, accent));
                ui.painter().circle_filled(pos2(v_fill, ctrl_y), 3.5 + 1.0 * vol_hov, accent);

                label(ui, pos2(rect.right() - 10.0, ctrl_y), Align2::RIGHT_CENTER, &format!("{:.0}%", vol_frac * 100.0), sans(fs(9.5)), TEXT, 30.0);

                if !is_preview && (vol_resp.clicked() || vol_resp.dragged()) {
                    if let Some(pos) = vol_resp.interact_pointer_pos() {
                        let new_v = ((pos.x - vol_bar_left) / (vol_bar_right - vol_bar_left)).clamp(0.0, 1.0);
                        actions.push(Action::Volume(new_v));
                    }
                }
            }

            // Queue Drawer
            let base_h = if variant == GameHudVariant::GlassmorphismHud { 136.0 } else { 144.0 };
            if app.game_hud_queue_open {
                render_hud_queue_drawer(ui, app, actions, rect, rect.top() + base_h, is_preview, accent);
            }
        }
    }
}

pub fn draw_game_hud(app: &mut App, ctx: &egui::Context) -> Vec<Action> {
    let mut actions = Vec::new();
    egui::CentralPanel::default()
        .frame(Frame::NONE)
        .show(ctx, |ui| {
            let rect = ui.max_rect();
            render_quick_hud_card(ui, app, &mut actions, rect, false);
        });
    actions
}

fn toast_rand(state: &mut u64) -> f32 {
    // Fast xorshift64* PRNG for deterministic smooth particle generation
    let mut x = *state;
    x ^= x >> 12;
    x ^= x << 25;
    x ^= x >> 27;
    *state = x;
    ((x.wrapping_mul(0x2545_F491_4F6C_DD1Du64) >> 40) as f32) / (1u32 << 24) as f32
}

#[cfg(windows)]
fn apply_toast_colorkey(title: &str, cached_hwnd: &mut isize) {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        FindWindowW, GWL_EXSTYLE, GetWindowLongPtrW, HWND_TOPMOST, LWA_COLORKEY,
        SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SWP_SHOWWINDOW, SetLayeredWindowAttributes,
        SetWindowLongPtrW, SetWindowPos, WS_EX_LAYERED, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW,
        WS_EX_TOPMOST,
    };
    unsafe {
        let mut hwnd = *cached_hwnd as windows_sys::Win32::Foundation::HWND;
        if hwnd.is_null() {
            let wide: Vec<u16> = title.encode_utf16().chain(Some(0)).collect();
            hwnd = FindWindowW(std::ptr::null(), wide.as_ptr());
            if hwnd.is_null() {
                return;
            }
            *cached_hwnd = hwnd as isize;
        }
        let ex = GetWindowLongPtrW(hwnd, GWL_EXSTYLE) as u32;
        let wanted = WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE | WS_EX_TOPMOST;
        if (ex & wanted) != wanted {
            SetWindowLongPtrW(hwnd, GWL_EXSTYLE, (ex | wanted) as isize);
        }
        // Color-key pure magenta RGB(1, 0, 1) -> COLORREF 0x00010001 (invisible background!)
        SetLayeredWindowAttributes(hwnd, 0x0001_0001, 255, LWA_COLORKEY);
        // Ensure toast stays visible & topmost even when AURI's main window is hidden in tray or minimized.
        SetWindowPos(
            hwnd,
            HWND_TOPMOST,
            0,
            0,
            0,
            0,
            SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_SHOWWINDOW,
        );
    }
}

#[cfg(not(windows))]
fn apply_toast_colorkey(_title: &str, _cached_hwnd: &mut isize) {}

fn song_toast_anchor(canvas_size: Vec2, ppp: f32) -> Pos2 {
    let margin_r = -2.0;
    let margin_b = 1.0;
    #[cfg(windows)]
    {
        use windows_sys::Win32::Foundation::RECT;
        use windows_sys::Win32::UI::WindowsAndMessaging::{SPI_GETWORKAREA, SystemParametersInfoW};
        let mut work = RECT {
            left: 0,
            top: 0,
            right: 1920,
            bottom: 1040,
        };
        unsafe {
            SystemParametersInfoW(SPI_GETWORKAREA, 0, &mut work as *mut RECT as *mut _, 0);
        }
        let right = work.right as f32 / ppp.max(0.5);
        let bottom = work.bottom as f32 / ppp.max(0.5);
        return pos2(right - canvas_size.x - margin_r, bottom - canvas_size.y - margin_b);
    }
    #[cfg(not(windows))]
    {
        let _ = ppp;
        pos2(1280.0 - canvas_size.x - margin_r, 720.0 - canvas_size.y - margin_b)
    }
}

pub fn draw_song_toast(app: &mut App, ctx: &egui::Context) -> Vec<Action> {
    let mut actions = Vec::new();
    let Some(mut toast) = app.song_toast.take() else {
        return actions;
    };

    const ENTRY_S: f32 = 0.95;
    const HOLD_S: f32 = 4.5;
    const SNAP_WIPE_S: f32 = 2.0;
    const PARTICLE_COUNT: usize = 1200;
    const CHROMA_KEY: Color32 = Color32::from_rgb(1, 0, 1);

    // Keep card flush against the right and bottom work-area edges.
    // On Entry, the ENTIRE box slides in from behind the right screen edge.
    let card_size = vec2(376.0, 88.0);
    let pad_left = 24.0;
    let pad_right = 0.0;
    let pad_top = 56.0;
    let pad_bottom = 0.0;
    let canvas_size = vec2(
        card_size.x + pad_left + pad_right,
        card_size.y + pad_top + pad_bottom,
    );

    let now = std::time::Instant::now();
    let dt_s = (now - toast.last_frame).as_secs_f32().clamp(0.008, 0.034);
    toast.last_frame = now;

    let elapsed = toast.shown_at.elapsed().as_secs_f32();
    if toast.hovered && elapsed > ENTRY_S && elapsed < ENTRY_S + HOLD_S {
        // Keep the toast open while hovering to interact with controls
        toast.shown_at = now - Duration::from_secs_f32(ENTRY_S + 0.5);
    }

    let in_exit = elapsed >= ENTRY_S + HOLD_S;
    let exit_elapsed = (elapsed - (ENTRY_S + HOLD_S)).max(0.0);
    let p_exit = (exit_elapsed / SNAP_WIPE_S).clamp(0.0, 1.0);
    // C1-continuous smoothstep (zero discontinuity/jump at p=0.5)
    let eased_exit = p_exit * p_exit * (3.0 - 2.0 * p_exit);

    if in_exit && p_exit >= 1.0 && toast.particles.is_empty() {
        return actions;
    }

    // Entry: entire card slides smoothly from outside the screen edge into view (0.95s ease-out).
    // Keep card_alpha at 1.0 because Win32 LWA_COLORKEY is 1-bit transparency.
    let in_t = (elapsed / ENTRY_S).clamp(0.0_f32, 1.0_f32);
    let ease_in = 1.0_f32 - (1.0_f32 - in_t).powi(3);
    let entry_alpha = 1.0_f32;
    let slide_x = (1.0_f32 - ease_in) * (card_size.x + 8.0);

    // Force immediate repaint on both parent and toast contexts while animating
    ctx.request_repaint();

    let ppp = ctx
        .input(|i| i.viewport().native_pixels_per_point.unwrap_or(1.0))
        .max(0.5);
    let vp_pos = song_toast_anchor(canvas_size, ppp);
    let vp_title = "AURI Now Playing";
    let vp_id = egui::ViewportId::from_hash_of("auri-glass-song-toast");
    let builder = egui::ViewportBuilder::default()
        .with_title(vp_title)
        .with_decorations(false)
        .with_transparent(false)
        .with_always_on_top()
        .with_visible(true)
        .with_taskbar(false)
        .with_resizable(false)
        .with_active(false)
        .with_inner_size(canvas_size)
        .with_position(vp_pos);

    let mut is_hovered = false;
    let mut body_clicked = false;

    ctx.show_viewport_immediate(vp_id, builder, |ui_ctx, _class| {
        ui_ctx.request_repaint();
        apply_toast_colorkey(vp_title, &mut toast.colorkey_hwnd);
        if toast.colorkey_hwnd != 0 && !toast.first_painted {
            let t0 = std::time::Instant::now();
            toast.shown_at = t0;
            toast.last_frame = t0;
            toast.first_painted = true;
        }

        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(CHROMA_KEY))
            .show(ui_ctx, |ui| {
                // Full canvas cleared to pure chroma-key (100% transparent via Win32 LWA_COLORKEY!)
                ui.painter().rect_filled(ui.max_rect(), 0.0, CHROMA_KEY);

                let card_origin = pos2(
                    ui.max_rect().left() + pad_left + slide_x,
                    ui.max_rect().top() + pad_top,
                );
                let rect = Rect::from_min_size(card_origin, card_size);
                let rounding = 16.0;

                // Sample dominant album-art color + derive harmonic secondary color directly from the artwork
                let cover = app.saved.covers.of(&toast.item);
                let pic = app.art.get(ui_ctx, cover, 64.0);
                let art_col = pic
                    .map(|p| p.tint)
                    .unwrap_or_else(|| app.saved.theme_palette.color());
                // Harmonic hue-rotated companion color so dual-tone glass gradients always match the artwork
                let art_col2 = {
                    let [r, g, b, _] = art_col.to_array();
                    Color32::from_rgb(
                        ((b as u16 * 3 + r as u16 * 2) / 5) as u8,
                        ((r as u16 * 2 + g as u16 * 3) / 5) as u8,
                        ((g as u16 * 2 + b as u16 * 3) / 5) as u8,
                    )
                    .lerp_to_gamma(art_col, 0.25)
                };
                let accent_hi = art_col.lerp_to_gamma(Color32::WHITE, 0.46);
                let accent_btn = art_col;

                let sweep_x = if in_exit {
                    (eased_exit * rect.width()).clamp(0.0, rect.width())
                } else {
                    0.0
                };
                let visible_card = if in_exit {
                    Rect::from_min_max(pos2(rect.left() + sweep_x, rect.top()), rect.right_bottom())
                } else {
                    rect
                };

                // Spawn Thanos Snap particles directly along the [prev_sweep, sweep_x] seam
                if in_exit && p_exit <= 1.0 {
                    let target_spawn = ((sweep_x / rect.width()) * PARTICLE_COUNT as f32).round() as usize;
                    let to_spawn = target_spawn.saturating_sub(toast.spawned_total);
                    let seam_w = (sweep_x - toast.prev_sweep).max(1.5);
                    for _ in 0..to_spawn {
                        let px = toast.prev_sweep + toast_rand(&mut toast.rng_state) * seam_w;
                        let py = toast_rand(&mut toast.rng_state) * rect.height();
                        let frac = (px / rect.width()).clamp(0.0, 1.0);
                        let y_norm = (py / rect.height()) - 0.5;
                        let is_ember = toast_rand(&mut toast.rng_state) < 0.14;
                        let color = if is_ember {
                            art_col.lerp_to_gamma(Color32::WHITE, 0.80)
                        } else if frac < 0.28 {
                            art_col.lerp_to_gamma(accent_hi, toast_rand(&mut toast.rng_state) * 0.55)
                        } else if frac < 0.62 {
                            art_col
                                .lerp_to_gamma(Color32::from_rgb(56, 30, 36), 0.35 + toast_rand(&mut toast.rng_state) * 0.35)
                        } else {
                            Color32::from_rgb(64, 48, 56)
                                .lerp_to_gamma(accent_hi, toast_rand(&mut toast.rng_state) * 0.32)
                        };
                        toast.particles.push(crate::app::ToastParticle {
                            x: rect.left() + px,
                            y: rect.top() + py,
                            vx: 16.0 + toast_rand(&mut toast.rng_state) * 44.0,
                            vy: -18.0 - toast_rand(&mut toast.rng_state) * 20.0 + y_norm * 16.0,
                            size: if is_ember {
                                1.0 + toast_rand(&mut toast.rng_state) * 1.5
                            } else {
                                1.1 + toast_rand(&mut toast.rng_state) * 2.6
                            },
                            age: 0.0,
                            life: 1.1 + toast_rand(&mut toast.rng_state) * 0.9,
                            phase1: toast_rand(&mut toast.rng_state) * std::f32::consts::TAU,
                            phase2: toast_rand(&mut toast.rng_state) * std::f32::consts::TAU,
                            swirl_amp: 8.0 + toast_rand(&mut toast.rng_state) * 16.0,
                            is_ember,
                            color,
                        });
                    }
                    toast.spawned_total = toast.spawned_total.max(target_spawn);
                    toast.prev_sweep = sweep_x;
                }

                // Draw remaining card clipped to visible_card (100% synced with particle emission!)
                if visible_card.width() > 1.0 && (!in_exit || p_exit < 1.0) {
                    let clip_p = ui.painter().with_clip_rect(visible_card);
                    let card_alpha = if in_exit { 1.0 } else { entry_alpha };

                    // Deep obsidian base + artwork-driven 3D glassmorphic background
                    let obs_l = Color32::from_rgb(17, 19, 27);
                    let obs_r = Color32::from_rgb(11, 12, 18);
                    let bg_style = app.saved.toast_bg_style;
                    let mid_x = rect.left() + rect.width() * 0.48;
                    let mid_y = rect.top() + rect.height() * 0.50;

                    match bg_style {
                        crate::app::ToastBgStyle::FrostedAurora => {
                            // Smooth diagonal dual-tone album-art aurora gradient
                            let tl = art_col.lerp_to_gamma(obs_l, 0.30).gamma_multiply(card_alpha);
                            let tc = art_col2.lerp_to_gamma(obs_l, 0.46).gamma_multiply(card_alpha);
                            let tr = obs_r.gamma_multiply(card_alpha);
                            let bl = art_col.lerp_to_gamma(obs_l, 0.52).gamma_multiply(card_alpha);
                            let bc = art_col2.lerp_to_gamma(obs_r, 0.68).gamma_multiply(card_alpha);
                            let br = Color32::from_rgb(9, 10, 15).gamma_multiply(card_alpha);
                            clip_p.rect_filled(rect, 0.0, tr);
                            let mut mesh = egui::Mesh::default();
                            mesh.colored_vertex(pos2(rect.left(), rect.top()), tl);
                            mesh.colored_vertex(pos2(mid_x, rect.top()), tc);
                            mesh.colored_vertex(pos2(rect.right(), rect.top()), tr);
                            mesh.colored_vertex(pos2(rect.left(), rect.bottom()), bl);
                            mesh.colored_vertex(pos2(mid_x, rect.bottom()), bc);
                            mesh.colored_vertex(pos2(rect.right(), rect.bottom()), br);
                            mesh.add_triangle(0, 1, 4);
                            mesh.add_triangle(0, 4, 3);
                            mesh.add_triangle(1, 2, 5);
                            mesh.add_triangle(1, 5, 4);
                            clip_p.add(egui::Shape::mesh(mesh));
                        }
                        crate::app::ToastBgStyle::NeonCornerHalos => {
                            // Dark obsidian base with vibrant opposite-corner artwork halos
                            let base_dark = Color32::from_rgb(13, 13, 20).gamma_multiply(card_alpha);
                            let bl_glow = art_col.lerp_to_gamma(obs_l, 0.16).gamma_multiply(card_alpha);
                            let tr_glow = art_col2.lerp_to_gamma(obs_l, 0.24).gamma_multiply(card_alpha);
                            let mid_blend = art_col
                                .lerp_to_gamma(art_col2, 0.5)
                                .lerp_to_gamma(base_dark, 0.72)
                                .gamma_multiply(card_alpha);
                            let mut mesh = egui::Mesh::default();
                            // 3x3 grid for smooth dual-corner neon bloom with zero banding
                            mesh.colored_vertex(pos2(rect.left(), rect.top()), base_dark.lerp_to_gamma(bl_glow, 0.25));
                            mesh.colored_vertex(pos2(mid_x, rect.top()), base_dark.lerp_to_gamma(tr_glow, 0.35));
                            mesh.colored_vertex(pos2(rect.right(), rect.top()), tr_glow);
                            mesh.colored_vertex(pos2(rect.left(), mid_y), bl_glow.lerp_to_gamma(base_dark, 0.32));
                            mesh.colored_vertex(pos2(mid_x, mid_y), mid_blend);
                            mesh.colored_vertex(pos2(rect.right(), mid_y), base_dark.lerp_to_gamma(tr_glow, 0.32));
                            mesh.colored_vertex(pos2(rect.left(), rect.bottom()), bl_glow);
                            mesh.colored_vertex(pos2(mid_x, rect.bottom()), base_dark.lerp_to_gamma(bl_glow, 0.30));
                            mesh.colored_vertex(pos2(rect.right(), rect.bottom()), base_dark);
                            for (a, b, c, d) in [(0, 1, 4, 3), (1, 2, 5, 4), (3, 4, 7, 6), (4, 5, 8, 7)] {
                                mesh.add_triangle(a, b, c);
                                mesh.add_triangle(a, c, d);
                            }
                            clip_p.add(egui::Shape::mesh(mesh));
                        }
                    }

                    // 3D glossy top sheen band (bright specular glass reflection down to mid-card, subtle dark anchor at bottom)
                    let sheen_h = rect.height() * 0.44;
                    let mut sheen = egui::Mesh::default();
                    let s_top = Color32::from_white_alpha(44);
                    let s_mid = Color32::from_white_alpha(10);
                    let s_zero = Color32::from_white_alpha(0);
                    let s_bot = Color32::from_black_alpha(62);
                    sheen.colored_vertex(pos2(rect.left(), rect.top()), s_top);
                    sheen.colored_vertex(pos2(rect.right(), rect.top()), s_top);
                    sheen.colored_vertex(pos2(rect.left(), rect.top() + sheen_h), s_mid);
                    sheen.colored_vertex(pos2(rect.right(), rect.top() + sheen_h), s_mid);
                    sheen.colored_vertex(pos2(rect.left(), rect.top() + sheen_h + 12.0), s_zero);
                    sheen.colored_vertex(pos2(rect.right(), rect.top() + sheen_h + 12.0), s_zero);
                    sheen.colored_vertex(pos2(rect.left(), rect.bottom()), s_bot);
                    sheen.colored_vertex(pos2(rect.right(), rect.bottom()), s_bot);
                    sheen.add_triangle(0, 1, 3);
                    sheen.add_triangle(0, 3, 2);
                    sheen.add_triangle(2, 3, 5);
                    sheen.add_triangle(2, 5, 4);
                    sheen.add_triangle(4, 5, 7);
                    sheen.add_triangle(4, 7, 6);
                    clip_p.add(egui::Shape::mesh(sheen));

                    // Re-key ONLY the 2 left rounded corners strictly to CHROMA_KEY with smooth 28-segment arcs;
                    // the right edge stays cleanly flush flat against the monitor edge!
                    let r = rounding;
                    for (cx, cy, qx, qy) in [
                        (rect.left() - 1.0, rect.top() - 1.0, rect.left() + r, rect.top() + r),
                        (rect.left() - 1.0, rect.bottom() + 1.0, rect.left() + r, rect.bottom() - r),
                    ] {
                        let steps = 28;
                        let start_ang = if cy < qy {
                            std::f32::consts::PI
                        } else {
                            std::f32::consts::FRAC_PI_2
                        };
                        let mut pts = vec![pos2(cx, cy)];
                        for s in 0..=steps {
                            let a = start_ang + (s as f32 / steps as f32) * std::f32::consts::FRAC_PI_2;
                            pts.push(pos2(qx + a.cos() * r, qy + a.sin() * r));
                        }
                        let mut cp = egui::epaint::PathShape::convex_polygon(pts, CHROMA_KEY, Stroke::NONE);
                        cp.fill = CHROMA_KEY;
                        clip_p.add(egui::Shape::Path(cp));
                    }

                    // 3D inner bevel rim (opaque colors so ZERO alpha halo against CHROMA_KEY!)
                    let rim_hi = art_col.lerp_to_gamma(Color32::WHITE, 0.42);
                    let rim_left = art_col.lerp_to_gamma(Color32::WHITE, 0.24);
                    let rim_bot = Color32::from_rgb(7, 7, 11);
                    let inner_r = egui::CornerRadius {
                        nw: r as u8,
                        sw: r as u8,
                        ne: 0,
                        se: 0,
                    };
                    clip_p.rect_stroke(
                        rect.shrink(0.5),
                        inner_r,
                        Stroke::new(1.0_f32, rim_left),
                        StrokeKind::Inside,
                    );
                    // Crisp top specular lip & deep bottom shadow lip for tactile 3D glass depth
                    clip_p.line_segment(
                        [pos2(rect.left() + r, rect.top() + 1.0), pos2(rect.right(), rect.top() + 1.0)],
                        Stroke::new(1.2_f32, rim_hi),
                    );
                    clip_p.line_segment(
                        [pos2(rect.left() + r, rect.bottom() - 1.0), pos2(rect.right(), rect.bottom() - 1.0)],
                        Stroke::new(1.2_f32, rim_bot),
                    );

                    // Album cover thumbnail
                    let art_rect = Rect::from_min_size(pos2(rect.left() + 14.0, rect.center().y - 28.0), vec2(56.0, 56.0));
                    let mut ui_art = ui.new_child(egui::UiBuilder::new().max_rect(art_rect));
                    ui_art.set_clip_rect(art_rect.intersect(visible_card));
                    ui_art.set_opacity(card_alpha);
                    artwork(&mut ui_art, &app.art, cover, art_rect, 10.0);
                    clip_p.rect_stroke(
                        art_rect,
                        10.0,
                        Stroke::new(1.0_f32, Color32::from_white_alpha((32.0 * card_alpha) as u8)),
                        StrokeKind::Inside,
                    );

                    // Register card background interaction FIRST so buttons on top receive clicks properly!
                    let card_resp = ui.interact(rect, Id::new("glass-toast-card"), Sense::click());

                    // Right-side playback controls
                    let ctrl_y = rect.center().y - 1.0;
                    let next_r = Rect::from_center_size(pos2(rect.right() - 24.0, ctrl_y), vec2(26.0, 26.0));
                    let play_r = Rect::from_center_size(pos2(next_r.left() - 20.0, ctrl_y), vec2(32.0, 32.0));
                    let prev_r = Rect::from_center_size(pos2(play_r.left() - 20.0, ctrl_y), vec2(26.0, 26.0));

                    let prev_resp = ui.interact(prev_r, Id::new("toast-prev"), Sense::click());
                    let play_resp = ui.interact(play_r, Id::new("toast-play"), Sense::click());
                    let next_resp = ui.interact(next_r, Id::new("toast-next"), Sense::click());
                    let prev_h = hover_of(ui, &prev_resp);
                    let play_h = hover_of(ui, &play_resp);
                    let next_h = hover_of(ui, &next_resp);

                    if prev_h > 0.0 {
                        clip_p.circle_filled(prev_r.center(), 13.0, Color32::from_white_alpha((26.0 * prev_h * card_alpha) as u8));
                    }
                    clip_p.text(
                        prev_r.center(),
                        Align2::CENTER_CENTER,
                        icon::SKIP_BACK,
                        solid(14.0),
                        Color32::from_white_alpha(((188.0 + 67.0 * prev_h) * card_alpha) as u8),
                    );
                    let play_bg = accent_btn
                        .lerp_to_gamma(Color32::WHITE, 0.14 * play_h)
                        .gamma_multiply(card_alpha);
                    clip_p.circle_filled(play_r.center(), 15.5, play_bg);
                    clip_p.text(
                        play_r.center(),
                        Align2::CENTER_CENTER,
                        if app.playing() { icon::PAUSE } else { icon::PLAY },
                        solid(14.0),
                        Color32::from_white_alpha((255.0 * card_alpha) as u8),
                    );
                    if next_h > 0.0 {
                        clip_p.circle_filled(next_r.center(), 13.0, Color32::from_white_alpha((26.0 * next_h * card_alpha) as u8));
                    }
                    clip_p.text(
                        next_r.center(),
                        Align2::CENTER_CENTER,
                        icon::SKIP_FORWARD,
                        solid(14.0),
                        Color32::from_white_alpha(((188.0 + 67.0 * next_h) * card_alpha) as u8),
                    );

                    is_hovered = card_resp.hovered()
                        || prev_resp.hovered()
                        || play_resp.hovered()
                        || next_resp.hovered();

                    // Text stack clipped to visible_card
                    let text_l = art_rect.right() + 12.0;
                    let text_w = (prev_r.left() - 10.0 - text_l).max(60.0);
                    let mut ui_txt = ui.new_child(egui::UiBuilder::new().max_rect(visible_card));
                    ui_txt.set_clip_rect(visible_card);
                    let kicker = if app.playing() { "NOW PLAYING" } else { "PAUSED" };
                    label(
                        &ui_txt,
                        pos2(text_l, rect.center().y - 19.0),
                        Align2::LEFT_CENTER,
                        kicker,
                        bold(9.5),
                        accent_hi.gamma_multiply(card_alpha),
                        text_w,
                    );
                    label(
                        &ui_txt,
                        pos2(text_l, rect.center().y - 2.0),
                        Align2::LEFT_CENTER,
                        &toast.item.title,
                        bold(14.0),
                        Color32::from_white_alpha((255.0 * card_alpha) as u8),
                        text_w,
                    );
                    label(
                        &ui_txt,
                        pos2(text_l, rect.center().y + 16.0),
                        Align2::LEFT_CENTER,
                        &toast.item.subtitle,
                        sans(11.5),
                        Color32::from_rgba_unmultiplied(196, 198, 210, (215.0 * card_alpha) as u8),
                        text_w,
                    );

                    if prev_resp.clicked() {
                        actions.push(Action::Previous);
                    }
                    if play_resp.clicked() {
                        actions.push(Action::Toggle);
                    }
                    if next_resp.clicked() {
                        actions.push(Action::Next);
                    }
                    if card_resp.clicked()
                        && !prev_resp.clicked()
                        && !play_resp.clicked()
                        && !next_resp.clicked()
                    {
                        body_clicked = true;
                    }
                }

                // Update & draw swirling Thanos Snap dust particles cleanly over transparent canvas
                let pp = ui.painter();
                toast.particles.retain_mut(|pt| {
                    pt.age += dt_s;
                    if pt.age >= pt.life {
                        return false;
                    }
                    let u = pt.age / pt.life;
                    let gust_x = (pt.age * 2.1 + pt.phase1).sin() * pt.swirl_amp * 0.6;
                    let gust_y = (pt.age * 2.6 + pt.phase2).cos() * pt.swirl_amp;
                    let drag = if u < 0.25 { 1.0 } else { 0.986 };
                    pt.vx *= drag;
                    pt.vy *= 0.992;
                    pt.x += (pt.vx + gust_x) * dt_s;
                    pt.y += (pt.vy + gust_y) * dt_s;

                    let a = if pt.is_ember {
                        ((1.0 - u.powf(1.5)) * (0.7 + 0.3 * (pt.age * 12.0 + pt.phase1).sin())).clamp(0.0, 1.0)
                    } else {
                        (1.0 - u.powf(1.55)).clamp(0.0, 1.0)
                    };
                    let s = pt.size * (0.35 + 0.65 * a);
                    let col = pt.color.gamma_multiply(a);
                    if pt.is_ember {
                        pp.circle_filled(pos2(pt.x, pt.y), s * 0.65, col);
                    } else {
                        pp.rect_filled(Rect::from_center_size(pos2(pt.x, pt.y), vec2(s, s)), 0.0, col);
                    }
                    true
                });
            });
    });

    toast.hovered = is_hovered;
    if body_clicked {
        app.song_toast = None;
        app.hidden_in_tray = false;
        ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
        ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
        ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
    } else {
        app.song_toast = Some(toast);
    }

    actions
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::GameHudPosition;

    #[test]
    fn test_banner_alpha_blend() {
        let bytes = include_bytes!("../assets/banner_left.jpg");
        let img = image::load_from_memory(bytes).unwrap().to_rgba8();
        let (w, h) = img.dimensions();
        let mut transparent_count = 0;
        let mut opaque_count = 0;
        for y in 0..h {
            for x in 0..w {
                let p = img.get_pixel(x, y);
                let v = p[0].max(p[1]).max(p[2]);
                if v <= 16 {
                    transparent_count += 1;
                } else if v >= 32 {
                    opaque_count += 1;
                }
            }
        }
        println!("Transparent pixels: {}, Opaque pixels: {}, Total: {}", transparent_count, opaque_count, w * h);
        assert!(transparent_count > (w * h) / 2);
    }

    #[test]
    fn links_each_artist_name_to_its_own_page() {
        let credit = |name: &str, id: &str| (name.to_owned(), id.to_owned());
        let mut song = Item {
            subtitle: "Çağrı Sinci, Şehinşah & Çağrı Sinci Jr • 4.9M plays".to_owned(),
            artists: vec![
                credit("Çağrı Sinci", "UC1"),
                credit("Şehinşah", "UC2"),
                credit("Çağrı Sinci Jr", "UC3"),
            ],
            ..Item::default()
        };
        assert_eq!(artist_spans(&song), [(0..11, "UC1"), (13..21, "UC2"), (24..38, "UC3")]);

        song.artists = vec![credit("Çağrı Sinci Jr", "UC3"), credit("Şehinşah", "UC2"), credit("Nobody", "UC9")];
        assert_eq!(artist_spans(&song), [(24..38, "UC3"), (13..21, "UC2")]);

        song.artists.clear();
        assert!(artist_spans(&song).is_empty());
        song.artist_id = "UC1".to_owned();
        assert_eq!(artist_spans(&song), [(0..51, "UC1")]);
    }

    #[test]
    fn keeps_the_now_playing_tint_dark_enough_for_white_text() {
        let contrast = |ink: Color32, paper: Color32| (luminance(ink) + 0.05) / (luminance(paper) + 0.05);
        let pale = rgb(0x86917F);
        assert!(contrast(TEXT, pale) < 3.0);
        let tint = dimmed(pale, STAGE_LUMINANCE);
        assert!(contrast(TEXT, tint) > 4.5);
        assert!(tint.g() > tint.r() && tint.r() > tint.b());
        assert_eq!(dimmed(PANEL, STAGE_LUMINANCE), PANEL);
    }

    #[test]
    fn draws_text_with_every_system_font_it_finds() {
        for (name, bytes) in fallback_fonts() {
            let mut fonts = FontDefinitions::empty();
            fonts.font_data.insert(name.clone(), Arc::new(FontData::from_static(bytes)));
            fonts.families.insert(FontFamily::Proportional, vec![name.clone()]);
            fonts.families.insert(FontFamily::Monospace, vec![name.clone()]);
            let ctx = egui::Context::default();
            ctx.set_fonts(fonts);
            let _ = ctx.run(Default::default(), |_| {});
            let text: String = "A1中한กकبאঅத"
                .chars()
                .filter(|c| ctx.fonts_mut(|fonts| fonts.has_glyph(&sans(16.0), *c)))
                .collect();
            let galley = ctx.fonts_mut(|fonts| fonts.layout_no_wrap(text.clone(), sans(16.0), TEXT));
            let blank = galley
                .rows
                .iter()
                .flat_map(|row| &row.glyphs)
                .any(|glyph| glyph.uv_rect.size == Vec2::ZERO);
            assert!(!blank, "{name} cannot draw {text:?}");
        }
    }

    #[test]
    fn test_paint_glass_grain_generates_mesh() {
        let ctx = egui::Context::default();
        let _ = ctx.run(Default::default(), |ctx| {
            egui::CentralPanel::default().show(ctx, |ui| {
                paint_glass_grain(ui.painter(), Rect::from_min_size(pos2(0.0, 0.0), vec2(100.0, 40.0)), 6.0, 0.20);
                // Also test zero strength bypass
                paint_glass_grain(ui.painter(), Rect::from_min_size(pos2(0.0, 0.0), vec2(100.0, 40.0)), 6.0, 0.0);
            });
        });
    }

    #[test]
    fn test_device_icon_categorization() {
        assert_eq!(device_icon(Some("Realtek High Definition Audio")), icon::SPEAKER_HIGH);
        assert_eq!(device_icon(Some("SteelSeries Arctis Nova 7")), icon::HEADPHONES);
        assert_eq!(device_icon(Some("HyperX Cloud II Wireless")), icon::HEADPHONES);
        assert_eq!(device_icon(Some("Bluetooth Audio Receiver")), icon::BLUETOOTH);
        assert_eq!(device_icon(Some("NVIDIA High Definition Audio (HDMI/DisplayPort)")), icon::TELEVISION);
        assert_eq!(device_icon(None), icon::SPEAKER_HIGH);
    }

    #[test]
    fn test_app_icon_loads_cleanly() {
        let icon = app_icon();
        assert_eq!(icon.width, 64);
        assert_eq!(icon.height, 64);
        assert_eq!(icon.rgba.len(), 64 * 64 * 4);
        // Verify icon loaded non-empty pixels with solid alpha
        let has_content = icon.rgba.chunks(4).any(|c| c[0] > 0 || c[1] > 0 || c[2] > 0);
        let has_opaque = icon.rgba.chunks(4).any(|c| c[3] > 200);
        assert!(has_content && has_opaque);
    }

    #[test]
    fn test_game_hud_proportional_scaling_and_positions() {
        assert_eq!(GameHudPosition::ALL.len(), 8);
        assert_eq!(GameHudPosition::ALL[0], GameHudPosition::TopRight);
        assert_eq!(GameHudPosition::ALL[5], GameHudPosition::BottomLeft);
        assert_eq!(GameHudPosition::ALL[6], GameHudPosition::Center);
        assert_eq!(GameHudPosition::ALL[7], GameHudPosition::Custom);

        let calc_scale = |s: f32, fs: f32| (s * fs).clamp(0.70, 1.80);
        assert_eq!(calc_scale(1.0, 1.0), 1.0);
        assert_eq!(calc_scale(0.70, 0.80), 0.70);
        assert_eq!(calc_scale(1.60, 1.50), 1.80);
        assert_eq!(calc_scale(1.20, 1.10), 1.32);
    }

    #[test]
    fn test_history_date_bucketing_and_civil_conversion() {
        let (y, m, d) = civil_from_days(days_from_civil(2026, 12, 1));
        assert_eq!((y, m, d), (2026, 12, 1));
        assert_eq!(days_from_civil(1970, 1, 1), 0);

        let now = (days_from_civil(2026, 12, 1) * 86400 + 15 * 3600) as u64;
        assert_eq!(
            history_bucket_and_label(0, now, 0),
            (HistoryDayBucket::Earlier, "Earlier".to_owned())
        );
        assert_eq!(
            history_bucket_and_label(now - 30, now, 0),
            (HistoryDayBucket::Today, "Just now".to_owned())
        );
        assert_eq!(
            history_bucket_and_label(now - 900, now, 0),
            (HistoryDayBucket::Today, "15m ago".to_owned())
        );
        let (b_yday, lbl_yday) = history_bucket_and_label(now - 86400, now, 0);
        assert_eq!(b_yday, HistoryDayBucket::Yesterday);
        assert!(lbl_yday.starts_with("Yesterday · 3:00 PM"));

        let (b_week, lbl_week) = history_bucket_and_label(now - 3 * 86400, now, 0);
        assert_eq!(b_week, HistoryDayBucket::ThisWeek);
        assert!(lbl_week.contains("Nov 28"));

        let (b_older, lbl_older) = history_bucket_and_label(now - 10 * 86400, now, 0);
        assert_eq!(b_older, HistoryDayBucket::Older);
        assert!(lbl_older.contains("Nov 21"));
    }
}
