use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use eframe::egui::text::{LayoutJob, TextFormat, TextWrapping};
use eframe::egui::{self, Color32, ColorImage, FontId, Galley, Pos2, Rect, Ui, pos2, vec2};

/// Single-codepoint placeholder placed in `LayoutJob` for every parsed emoji cluster.
/// Exists in `seguiemj.ttf`, `Apple Color Emoji.ttc`, and `NotoEmoji-Regular`, giving
/// `egui` a uniform non-whitespace square-ish advance width across all font sizes.
pub const PLACEHOLDER_CHAR: char = '\u{1F600}';

const CACHE_ID: &str = "auri-color-emoji-cache";
const MAX_CACHED_EMOJIS: usize = 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Segment<'a> {
    Text(&'a str),
    Emoji(&'a str),
}

#[derive(Clone)]
struct EmojiTex {
    handle: egui::TextureHandle,
    size: [u32; 2],
}

#[derive(Clone, Default)]
struct EmojiCache(Arc<Mutex<HashMap<(String, u32), Option<EmojiTex>>>>);

#[inline]
fn is_emoji_presentation_bmp(c: char) -> bool {
    let u = c as u32;
    matches!(
        u,
        0x231A..=0x231B
            | 0x23E9..=0x23EC
            | 0x23F0
            | 0x23F3
            | 0x25FD..=0x25FE
            | 0x2614..=0x2615
            | 0x2648..=0x2653
            | 0x267F
            | 0x2693
            | 0x26A1
            | 0x26AA..=0x26AB
            | 0x26BD..=0x26BE
            | 0x26C4..=0x26C5
            | 0x26CE
            | 0x26D4
            | 0x26EA
            | 0x26F2..=0x26F3
            | 0x26F5
            | 0x26FA
            | 0x26FD
            | 0x2705
            | 0x270A..=0x270B
            | 0x2728
            | 0x274C
            | 0x274E
            | 0x2753..=0x2755
            | 0x2757
            | 0x2795..=0x2797
            | 0x27B0
            | 0x27BF
            | 0x2B1B..=0x2B1C
            | 0x2B50
            | 0x2B55
    )
}

#[inline]
fn is_emoji_presentation_supp(c: char) -> bool {
    let u = c as u32;
    matches!(
        u,
        0x1F004
            | 0x1F0CF
            | 0x1F18E
            | 0x1F191..=0x1F19A
            | 0x1F201..=0x1F202
            | 0x1F21A
            | 0x1F22F
            | 0x1F232..=0x1F23A
            | 0x1F250..=0x1F251
            | 0x1F300..=0x1FAFF
    )
}

#[inline]
fn is_regional_indicator(c: char) -> bool {
    ('\u{1F1E6}'..='\u{1F1FF}').contains(&c)
}

#[inline]
fn is_skin_tone_modifier(c: char) -> bool {
    ('\u{1F3FB}'..='\u{1F3FF}').contains(&c)
}

#[inline]
fn is_tag_char(c: char) -> bool {
    ('\u{E0020}'..='\u{E007E}').contains(&c)
}

#[inline]
fn is_keycap_base(c: char) -> bool {
    matches!(c, '0'..='9' | '#' | '*')
}

#[inline]
fn is_emoji_text_base(c: char) -> bool {
    let u = c as u32;
    matches!(
        u,
        0x00A9
            | 0x00AE
            | 0x203C
            | 0x2049
            | 0x2122
            | 0x2139
            | 0x2194..=0x2199
            | 0x21A9..=0x21AA
            | 0x2300..=0x27BF
            | 0x2934..=0x2935
            | 0x2B00..=0x2BFF
            | 0x3030
            | 0x303D
            | 0x3297
            | 0x3299
            | 0x1F000..=0x1FAFF
    )
}

#[inline]
fn is_emoji_zwj_member(c: char) -> bool {
    is_emoji_presentation_bmp(c)
        || is_emoji_presentation_supp(c)
        || is_regional_indicator(c)
        || is_emoji_text_base(c)
}

/// Fast zero-allocation check indicating whether `text` contains any emoji cluster
/// that should be laid out and painted via the color emoji pipeline.
pub fn contains_emoji(text: &str) -> bool {
    if text.is_ascii() {
        return false;
    }
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if is_emoji_presentation_supp(c)
            || is_emoji_presentation_bmp(c)
            || (is_regional_indicator(c) && chars.peek().copied().is_some_and(is_regional_indicator))
            || c == '\u{FE0F}'
            || c == '\u{20E3}'
        {
            return true;
        }
        if c == '\u{200D}' && chars.peek().copied().is_some_and(is_emoji_zwj_member) {
            return true;
        }
    }
    false
}

fn match_emoji_cluster(s: &str) -> Option<usize> {
    let mut iter = s.char_indices();
    let (_, first) = iter.next()?;

    // Case 1: Keycap sequence ([0-9#*] + optional U+FE0F + U+20E3)
    if is_keycap_base(first) {
        let rest = &s[first.len_utf8()..];
        if let Some(after_vs) = rest.strip_prefix('\u{FE0F}') {
            if after_vs.starts_with('\u{20E3}') {
                return Some(first.len_utf8() + '\u{FE0F}'.len_utf8() + '\u{20E3}'.len_utf8());
            }
        } else if rest.starts_with('\u{20E3}') {
            return Some(first.len_utf8() + '\u{20E3}'.len_utf8());
        }
        return None;
    }

    // Case 2: Regional Indicator Flag pair (🇮🇳, 🇺🇸, ...)
    if is_regional_indicator(first) {
        if let Some((idx2, second)) = iter.next() {
            if is_regional_indicator(second) {
                return Some(idx2 + second.len_utf8());
            }
        }
        return None;
    }

    // Case 3: Standard emoji / text-presentation + U+FE0F / skin-tone / tag / ZWJ sequence
    let mut end = first.len_utf8();
    let mut has_emoji_pres = is_emoji_presentation_supp(first) || is_emoji_presentation_bmp(first);

    // Optional variation selector or skin tone modifier on base character.
    let mut consumed_vs15 = false;
    if let Some(next_char) = s[end..].chars().next() {
        if next_char == '\u{FE0F}' {
            has_emoji_pres = true;
            end += next_char.len_utf8();
        } else if next_char == '\u{FE0E}' {
            // Explicit text presentation selector unless joined later with ZWJ.
            consumed_vs15 = true;
            end += next_char.len_utf8();
        } else if is_skin_tone_modifier(next_char) && is_emoji_zwj_member(first) {
            has_emoji_pres = true;
            end += next_char.len_utf8();
        }
    }

    // Subdivision flag tag sequence (e.g. 🏴󠁧󠁢󠁥󠁮󠁧󠁿)
    if first == '\u{1F3F4}' && s[end..].chars().next().is_some_and(is_tag_char) {
        while let Some(c) = s[end..].chars().next() {
            if is_tag_char(c) {
                end += c.len_utf8();
            } else if c == '\u{E007F}' {
                end += c.len_utf8();
                break;
            } else {
                break;
            }
        }
        return Some(end);
    }

    // Trailing U+FE0F after skin tone modifier isn't standard, but ZWJ chain is:
    // `(U+200D + emoji_member + optional(FE0F / skin_tone))*`
    let mut had_zwj = false;
    while s[end..].starts_with('\u{200D}') {
        let after_zwj = end + '\u{200D}'.len_utf8();
        let Some(member) = s[after_zwj..].chars().next() else {
            break;
        };
        if !is_emoji_zwj_member(member) {
            break;
        }
        had_zwj = true;
        has_emoji_pres = true;
        end = after_zwj + member.len_utf8();
        // Optional skin tone + optional U+FE0F (or reverse) after each ZWJ member.
        for _ in 0..2 {
            if let Some(modc) = s[end..].chars().next() {
                if modc == '\u{FE0F}' || is_skin_tone_modifier(modc) {
                    end += modc.len_utf8();
                } else {
                    break;
                }
            }
        }
    }

    if !has_emoji_pres {
        return None;
    }
    if consumed_vs15 && !had_zwj {
        return None;
    }
    if !is_emoji_zwj_member(first) && !has_emoji_pres {
        return None;
    }
    // Non-emoji characters with trailing U+FE0F are only valid emoji sequences if `first` is
    // an emoji base.
    if !(is_emoji_presentation_supp(first)
        || is_emoji_presentation_bmp(first)
        || is_emoji_text_base(first))
    {
        return None;
    }

    Some(end)
}

/// Splits `text` into contiguous plain-text runs and single emoji grapheme clusters.
pub fn split_emoji_runs(text: &str) -> Vec<Segment<'_>> {
    if !contains_emoji(text) {
        return if text.is_empty() {
            Vec::new()
        } else {
            vec![Segment::Text(text)]
        };
    }

    let mut out = Vec::new();
    let mut text_start = 0usize;
    let mut i = 0usize;
    while i < text.len() {
        if let Some(cluster_len) = match_emoji_cluster(&text[i..]) {
            if text_start < i {
                out.push(Segment::Text(&text[text_start..i]));
            }
            out.push(Segment::Emoji(&text[i..i + cluster_len]));
            i += cluster_len;
            text_start = i;
        } else if let Some(ch) = text[i..].chars().next() {
            i += ch.len_utf8();
        } else {
            break;
        }
    }
    if text_start < text.len() {
        out.push(Segment::Text(&text[text_start..]));
    }
    out
}

/// Maps a char index in `original` to the corresponding char index inside the compacted
/// placeholder string used in `layout_text`.
pub fn compacted_char_index(original: &str, orig_char_idx: usize) -> usize {
    if !contains_emoji(original) {
        return orig_char_idx;
    }
    let mut remaining = orig_char_idx;
    let mut compacted = 0usize;
    for seg in split_emoji_runs(original) {
        match seg {
            Segment::Text(t) => {
                let count = t.chars().count();
                if remaining <= count {
                    return compacted + remaining;
                }
                remaining -= count;
                compacted += count;
            }
            Segment::Emoji(e) => {
                let count = e.chars().count();
                if remaining == 0 {
                    return compacted;
                }
                if remaining < count {
                    return compacted;
                }
                remaining -= count;
                compacted += 1;
            }
        }
    }
    compacted
}

/// Builds a `LayoutJob` substituting each emoji cluster with one `Color32::TRANSPARENT`
/// `PLACEHOLDER_CHAR` slot so wrapping, truncation, centering, and line heights match native metrics.
pub fn build_layout_job(
    text: &str,
    font: FontId,
    color: Color32,
    halign: egui::Align,
    wrap: TextWrapping,
) -> LayoutJob {
    if !contains_emoji(text) {
        let mut job = LayoutJob::simple_singleline(text.to_owned(), font, color);
        job.halign = halign;
        job.wrap = wrap;
        return job;
    }

    let mut job = LayoutJob::default();
    job.halign = halign;
    job.wrap = wrap;
    job.break_on_newline = false;

    let normal_fmt = TextFormat::simple(font.clone(), color);
    let placeholder_fmt = TextFormat::simple(font, Color32::TRANSPARENT);
    let placeholder = PLACEHOLDER_CHAR.to_string();

    for seg in split_emoji_runs(text) {
        match seg {
            Segment::Text(run) => job.append(run, 0.0, normal_fmt.clone()),
            Segment::Emoji(_) => job.append(&placeholder, 0.0, placeholder_fmt.clone()),
        }
    }
    job
}

/// Lays out text cleanly via `ui.painter().layout_job` using transparent emoji slots when needed.
pub fn layout_text(
    ui: &Ui,
    text: &str,
    font: FontId,
    color: Color32,
    halign: egui::Align,
    wrap: TextWrapping,
) -> Arc<Galley> {
    let job = build_layout_job(text, font, color, halign, wrap);
    ui.painter().layout_job(job)
}

/// Paints `galley` at `pos` and overlays full-color rasterized emoji textures over placeholder slots.
pub fn paint_galley(
    painter: &egui::Painter,
    pos: Pos2,
    galley: Arc<Galley>,
    fallback_color: Color32,
    original_text: &str,
) {
    if !contains_emoji(original_text) {
        painter.galley(pos, galley, fallback_color);
        return;
    }
    painter.galley(pos, galley.clone(), fallback_color);
    paint_emoji_overlays(painter, pos, &galley, original_text, fallback_color.a());
}

/// Variant of `paint_galley` that safely overrides text color (e.g. hover transitions / fade animations)
/// while keeping emoji placeholder slots invisible and modulating the emoji overlay alpha cleanly.
pub fn paint_galley_override(
    painter: &egui::Painter,
    pos: Pos2,
    mut galley: Arc<Galley>,
    override_color: Color32,
    original_text: &str,
) {
    if !contains_emoji(original_text) {
        painter.galley_with_override_text_color(pos, galley, override_color);
        return;
    }

    {
        let g = Arc::make_mut(&mut galley);
        for placed_row in &mut g.rows {
            let row = Arc::make_mut(&mut placed_row.row);
            let mut masked = Vec::new();
            for glyph in &row.glyphs {
                if glyph.chr == PLACEHOLDER_CHAR {
                    let start = glyph.first_vertex as usize;
                    let end = (start + 4).min(row.visuals.mesh.vertices.len());
                    masked.push(start..end);
                }
            }
            let verts = &mut row.visuals.mesh.vertices;
            for v in verts.iter_mut() {
                v.color = override_color;
            }
            for range in masked {
                for v in &mut verts[range] {
                    v.color = Color32::TRANSPARENT;
                }
            }
        }
    }

    painter.galley(pos, galley.clone(), override_color);
    paint_emoji_overlays(painter, pos, &galley, original_text, override_color.a());
}

fn paint_emoji_overlays(painter: &egui::Painter, pos: Pos2, galley: &Galley, original_text: &str, alpha: u8) {
    let mut clusters = split_emoji_runs(original_text).into_iter().filter_map(|seg| match seg {
        Segment::Emoji(cluster) => Some(cluster),
        Segment::Text(_) => None,
    });

    let Some(mut next_cluster) = clusters.next() else {
        return;
    };

    let ctx = painter.ctx();
    let ppp = ctx.pixels_per_point();
    let tint = Color32::from_rgba_premultiplied(alpha, alpha, alpha, alpha);

    for placed_row in &galley.rows {
        for glyph in &placed_row.row.glyphs {
            if glyph.chr != PLACEHOLDER_CHAR {
                continue;
            }
            let target_px = bucket_px((glyph.font_height * ppp).round().max(16.0) as u32);
            if let Some(tex) = get_or_rasterize(ctx, next_cluster, target_px) {
                let cell = Rect::from_min_size(
                    pos + placed_row.pos.to_vec2() + vec2(glyph.pos.x, 0.0),
                    vec2(glyph.advance_width, placed_row.row.size.y.max(glyph.font_height)),
                );
                let max_h = glyph.font_height * 0.92;
                let max_w = glyph.advance_width * 0.96;
                let aspect = (tex.size[0] as f32 / tex.size[1].max(1) as f32).clamp(0.5, 2.0);
                let draw_h = max_h.min(max_w / aspect);
                let draw_w = draw_h * aspect;
                let center_y = pos.y + placed_row.pos.y + glyph.pos.y - glyph.font_impl_ascent
                    + glyph.font_impl_height * 0.5;
                let draw_rect = Rect::from_center_size(pos2(cell.center().x, center_y), vec2(draw_w, draw_h));
                painter.image(
                    tex.handle.id(),
                    draw_rect,
                    Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
                    tint,
                );
            }
            let Some(more) = clusters.next() else {
                return;
            };
            next_cluster = more;
        }
    }
}

#[inline]
fn bucket_px(px: u32) -> u32 {
    match px {
        0..=28 => 32,
        29..=44 => 48,
        45..=60 => 64,
        61..=88 => 96,
        _ => 128,
    }
}

fn get_or_rasterize(ctx: &egui::Context, cluster: &str, px: u32) -> Option<EmojiTex> {
    let cache = ctx.data_mut(|d| d.get_temp_mut_or_default::<EmojiCache>(egui::Id::new(CACHE_ID)).clone());
    let key = (cluster.to_owned(), px);
    if let Ok(guard) = cache.0.lock() {
        if let Some(existing) = guard.get(&key) {
            return existing.clone();
        }
    }

    let rendered = rasterize_emoji_rgba(cluster, px).map(|(w, h, rgba)| {
        let image = ColorImage::from_rgba_premultiplied([w as usize, h as usize], &rgba);
        let name = format!("emoji-{:x}-{}", fnv1a(cluster.as_bytes()), px);
        let handle = ctx.load_texture(name, image, egui::TextureOptions::LINEAR);
        EmojiTex { handle, size: [w, h] }
    });

    if let Ok(mut guard) = cache.0.lock() {
        if guard.len() >= MAX_CACHED_EMOJIS {
            guard.clear();
        }
        guard.insert(key, rendered.clone());
    }
    rendered
}

#[inline]
fn fnv1a(bytes: &[u8]) -> u64 {
    let mut hash = 0xcbf29ce484222325u64;
    for &b in bytes {
        hash ^= b as u64;
        hash = hash.wrapping_mul(0x100000001b3);
    }
    hash
}

#[cfg(windows)]
fn rasterize_emoji_rgba(cluster: &str, px: u32) -> Option<(u32, u32, Vec<u8>)> {
    win_raster::rasterize(cluster, px)
}

#[cfg(not(windows))]
fn rasterize_emoji_rgba(_cluster: &str, _px: u32) -> Option<(u32, u32, Vec<u8>)> {
    None
}

#[cfg(windows)]
mod win_raster {
    use std::cell::RefCell;

    use windows::Win32::Graphics::Direct2D::Common::{
        D2D_RECT_F, D2D1_ALPHA_MODE_PREMULTIPLIED, D2D1_COLOR_F, D2D1_PIXEL_FORMAT,
    };
    use windows::Win32::Graphics::Direct2D::{
        D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT, D2D1_FACTORY_TYPE_SINGLE_THREADED,
        D2D1_FEATURE_LEVEL_DEFAULT, D2D1_RENDER_TARGET_PROPERTIES, D2D1_RENDER_TARGET_TYPE_DEFAULT,
        D2D1_RENDER_TARGET_USAGE_NONE, D2D1CreateFactory, ID2D1Factory,
    };
    use windows::Win32::Graphics::DirectWrite::{
        DWRITE_FACTORY_TYPE_SHARED, DWRITE_FONT_STRETCH_NORMAL, DWRITE_FONT_STYLE_NORMAL,
        DWRITE_FONT_WEIGHT_NORMAL, DWRITE_MEASURING_MODE_NATURAL, DWRITE_TEXT_METRICS,
        DWriteCreateFactory, IDWriteFactory, IDWriteTextFormat,
    };
    use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM;
    use windows::Win32::Graphics::Imaging::{
        CLSID_WICImagingFactory, GUID_WICPixelFormat32bppPBGRA, IWICImagingFactory,
        WICBitmapCacheOnLoad, WICBitmapLockRead, WICRect,
    };
    use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx};
    use windows::core::PCWSTR;

    struct RasterCtx {
        wic: IWICImagingFactory,
        d2d: ID2D1Factory,
        dwrite: IDWriteFactory,
        font_name: Vec<u16>,
        locale: Vec<u16>,
    }

    thread_local! {
        static RASTER_CTX: RefCell<Option<RasterCtx>> = const { RefCell::new(None) };
    }

    impl RasterCtx {
        fn new() -> Option<Self> {
            unsafe {
                let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
                let wic: IWICImagingFactory =
                    CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER).ok()?;
                let d2d: ID2D1Factory =
                    D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None).ok()?;
                let dwrite: IDWriteFactory =
                    DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED).ok()?;
                let font_name = "Segoe UI Emoji\0".encode_utf16().collect();
                let locale = "\0".encode_utf16().collect();
                Some(Self { wic, d2d, dwrite, font_name, locale })
            }
        }

        fn render(&self, cluster: &str, px: u32) -> Option<(u32, u32, Vec<u8>)> {
            let pad = (px / 2).max(16);
            let canvas = px + pad * 2;
            let font_size = px as f32 * 0.90;
            let utf16: Vec<u16> = cluster.encode_utf16().collect();
            if utf16.is_empty() {
                return None;
            }

            unsafe {
                let format: IDWriteTextFormat = self
                    .dwrite
                    .CreateTextFormat(
                        PCWSTR(self.font_name.as_ptr()),
                        None,
                        DWRITE_FONT_WEIGHT_NORMAL,
                        DWRITE_FONT_STYLE_NORMAL,
                        DWRITE_FONT_STRETCH_NORMAL,
                        font_size,
                        PCWSTR(self.locale.as_ptr()),
                    )
                    .ok()?;

                let layout = self
                    .dwrite
                    .CreateTextLayout(&utf16, &format, canvas as f32, canvas as f32)
                    .ok()?;

                let mut metrics = DWRITE_TEXT_METRICS::default();
                layout.GetMetrics(&mut metrics).ok()?;

                let bitmap = self
                    .wic
                    .CreateBitmap(canvas, canvas, &GUID_WICPixelFormat32bppPBGRA, WICBitmapCacheOnLoad)
                    .ok()?;

                let rt_props = D2D1_RENDER_TARGET_PROPERTIES {
                    r#type: D2D1_RENDER_TARGET_TYPE_DEFAULT,
                    pixelFormat: D2D1_PIXEL_FORMAT {
                        format: DXGI_FORMAT_B8G8R8A8_UNORM,
                        alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED,
                    },
                    dpiX: 96.0,
                    dpiY: 96.0,
                    usage: D2D1_RENDER_TARGET_USAGE_NONE,
                    minLevel: D2D1_FEATURE_LEVEL_DEFAULT,
                };

                let rt = self.d2d.CreateWicBitmapRenderTarget(&bitmap, &rt_props).ok()?;
                let white = D2D1_COLOR_F { r: 1.0, g: 1.0, b: 1.0, a: 1.0 };
                let brush = rt.CreateSolidColorBrush(&white, None).ok()?;

                let ox = (canvas as f32 - metrics.width) * 0.5 - metrics.left;
                let oy = (canvas as f32 - metrics.height) * 0.5 - metrics.top;

                rt.BeginDraw();
                let clear = D2D1_COLOR_F { r: 0.0, g: 0.0, b: 0.0, a: 0.0 };
                rt.Clear(Some(&clear));
                let layout_rect = D2D_RECT_F {
                    left: ox,
                    top: oy,
                    right: ox + canvas as f32,
                    bottom: oy + canvas as f32,
                };
                rt.DrawText(
                    &utf16,
                    &format,
                    &layout_rect,
                    &brush,
                    D2D1_DRAW_TEXT_OPTIONS_ENABLE_COLOR_FONT,
                    DWRITE_MEASURING_MODE_NATURAL,
                );
                rt.EndDraw(None, None).ok()?;

                let rect = WICRect {
                    X: 0,
                    Y: 0,
                    Width: canvas as i32,
                    Height: canvas as i32,
                };
                let lock = bitmap.Lock(&rect, WICBitmapLockRead.0 as u32).ok()?;
                let stride = lock.GetStride().ok()? as usize;
                let mut buf_len = 0u32;
                let mut ptr = std::ptr::null_mut();
                lock.GetDataPointer(&mut buf_len, &mut ptr).ok()?;
                if ptr.is_null() || (buf_len as usize) < stride * canvas as usize {
                    return None;
                }
                let raw = std::slice::from_raw_parts(ptr, buf_len as usize);

                // Find tight non-zero alpha bounding box while converting PBGRA -> premultiplied RGBA.
                let mut min_x = canvas;
                let mut min_y = canvas;
                let mut max_x = 0u32;
                let mut max_y = 0u32;
                for y in 0..canvas {
                    let row = &raw[y as usize * stride..y as usize * stride + canvas as usize * 4];
                    for x in 0..canvas {
                        let a = row[x as usize * 4 + 3];
                        if a > 0 {
                            min_x = min_x.min(x);
                            min_y = min_y.min(y);
                            max_x = max_x.max(x);
                            max_y = max_y.max(y);
                        }
                    }
                }
                if max_x < min_x || max_y < min_y {
                    return None;
                }

                // Expand crop by 1px for bilinear sampling safety.
                let x0 = min_x.saturating_sub(1);
                let y0 = min_y.saturating_sub(1);
                let x1 = (max_x + 1).min(canvas - 1);
                let y1 = (max_y + 1).min(canvas - 1);
                let crop_w = x1 - x0 + 1;
                let crop_h = y1 - y0 + 1;

                let mut rgba = Vec::with_capacity((crop_w * crop_h * 4) as usize);
                for y in y0..=y1 {
                    let row = &raw[y as usize * stride..y as usize * stride + canvas as usize * 4];
                    for x in x0..=x1 {
                        let off = x as usize * 4;
                        let b = row[off];
                        let g = row[off + 1];
                        let r = row[off + 2];
                        let a = row[off + 3];
                        rgba.extend_from_slice(&[r, g, b, a]);
                    }
                }
                Some((crop_w, crop_h, rgba))
            }
        }
    }

    pub fn rasterize(cluster: &str, px: u32) -> Option<(u32, u32, Vec<u8>)> {
        RASTER_CTX.with(|cell| {
            let mut slot = cell.borrow_mut();
            if slot.is_none() {
                *slot = RasterCtx::new();
            }
            slot.as_ref()?.render(cluster, px)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fast_path_plain_text() {
        assert!(!contains_emoji("Liked Music"));
        assert!(!contains_emoji("Suryakiran M K • 100 tracks"));
        assert!(!contains_emoji("▶ Playing ♪"));
        assert!(!contains_emoji("12345#*"));
    }

    #[test]
    fn splits_modern_zwj_flags_and_keycaps() {
        assert_eq!(
            split_emoji_runs("🫥🫠"),
            vec![Segment::Emoji("🫥"), Segment::Emoji("🫠")]
        );
        assert_eq!(
            split_emoji_runs("❤️‍🔥 🔥 Mix"),
            vec![
                Segment::Emoji("❤️‍🔥"),
                Segment::Text(" "),
                Segment::Emoji("🔥"),
                Segment::Text(" Mix"),
            ]
        );
        assert_eq!(
            split_emoji_runs("🇮🇳 1️⃣ Hi"),
            vec![
                Segment::Emoji("🇮🇳"),
                Segment::Text(" "),
                Segment::Emoji("1️⃣"),
                Segment::Text(" Hi"),
            ]
        );
    }

    #[test]
    fn compacted_cursor_index_accounts_for_multi_char_zwj() {
        let s = "❤️‍🔥 Artist";
        assert_eq!(compacted_char_index(s, 0), 0);
        assert_eq!(compacted_char_index(s, "❤️‍🔥 ".chars().count()), 2);
    }

    #[cfg(windows)]
    #[test]
    fn rasterizes_modern_and_zwj_color_emojis() {
        for sample in ["🫥", "😶", "❤️‍🔥", "🔥", "🇮🇳", "1️⃣"] {
            let rendered = rasterize_emoji_rgba(sample, 48).expect("emoji must rasterize");
            let (w, h, rgba) = rendered;
            assert!(w > 12 && h > 12, "unexpected dimensions {w}x{h} for {sample}");
            let has_color = rgba
                .chunks_exact(4)
                .any(|p| p[3] > 20 && (p[0] != p[1] || p[1] != p[2] || p[0] < 245));
            assert!(has_color, "expected colored non-blank pixels for {sample}");
        }
    }
}
