use crate::app::{AlbumStat, ArtistStat, DailyActivity, Saved, StatsPeriod, TrackStat};
use crate::ytm::Item;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeSet, HashMap, HashSet};

pub const PLAY_QUALIFY_MS: u64 = 15_000;
const MONTH_TRACK_CAP: usize = 250;
const MONTH_ARTIST_CAP: usize = 100;
const MONTH_ALBUM_CAP: usize = 75;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct MonthlyWrap {
    pub month_key: u32,
    #[serde(default)]
    pub listen_ms: u64,
    #[serde(default)]
    pub plays: u32,
    #[serde(default)]
    pub active_days: Vec<u32>,
    #[serde(default)]
    pub hourly_ms: [u32; 24],
    #[serde(default)]
    pub tracks: Vec<TrackStat>,
    #[serde(default)]
    pub artists: Vec<ArtistStat>,
    #[serde(default)]
    pub albums: Vec<AlbumStat>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum StatsViewMode {
    #[default]
    Overview,
    Monthly,
    Yearly,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WrapScope {
    Period(StatsPeriod),
    Month(u32),
    Year(u32),
}

#[derive(Clone, Debug)]
pub struct WrapStoryState {
    pub scope: WrapScope,
    pub slide: usize,
    pub muted: bool,
    pub started_audio: bool,
}

#[derive(Clone, Debug, Default)]
pub struct MonthlyPeak {
    pub month: u32,
    pub listen_ms: u64,
    pub plays: u32,
    pub top_track: String,
    pub top_artist: String,
    pub thumb: String,
}

#[derive(Clone, Debug, Default)]
pub struct DailyBar {
    pub label: String,
    pub tooltip_date: String,
    pub listen_ms: u64,
    pub plays: u32,
}

#[derive(Clone, Debug, Default)]
pub struct WrapSummary {
    pub title: String,
    pub subtitle: String,
    pub total_listen_ms: u64,
    pub total_plays: u32,
    pub unique_songs: usize,
    pub unique_artists: usize,
    pub active_days: usize,
    pub avg_daily_mins: u64,
    pub current_streak_days: u32,
    pub longest_streak_days: u32,
    pub busiest_date_label: String,
    pub busiest_weekday: String,
    pub busiest_hour_label: String,
    pub daypart_ms: [u64; 4],
    pub hourly_heatmap: [[u32; 24]; 7],
    pub daily_bars: Vec<DailyBar>,
    pub top_tracks: Vec<TrackStat>,
    pub top_artists: Vec<ArtistStat>,
    pub top_albums: Vec<AlbumStat>,
    pub monthly_peaks: Vec<MonthlyPeak>,
    pub new_tracks_count: usize,
    pub new_artists_count: usize,
    pub discovery_pct: u32,
}

/// Howard Hinnant's civil-from-days conversion (days since 1970-01-01 -> (year, month 1..=12, day 1..=31)).
pub fn civil_from_days(z: i64) -> (i32, u32, u32) {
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
pub fn days_from_civil(y: i32, m: u32, d: u32) -> i64 {
    let y = y as i64 - if m <= 2 { 1 } else { 0 };
    let m = m as i64;
    let d = d as i64;
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let doy = (153 * (m + if m > 2 { -3 } else { 9 }) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}

pub fn local_utc_offset_secs() -> i64 {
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

pub fn unix_secs_now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

pub fn local_date_from_unix(unix_secs: u64, offset_secs: i64) -> (i32, u32, u32) {
    let local_secs = unix_secs as i64 + offset_secs;
    let day = local_secs.div_euclid(86400);
    civil_from_days(day)
}

pub fn month_key_from_unix(unix_secs: u64, offset_secs: i64) -> u32 {
    let (y, m, _) = local_date_from_unix(unix_secs, offset_secs);
    (y.max(1970) as u32) * 100 + m
}

pub fn month_key_from_utc_day(day_key: u32, offset_secs: i64) -> u32 {
    let noon_secs = (day_key as u64) * 86400 + 43200;
    month_key_from_unix(noon_secs, offset_secs)
}

pub fn local_hour_from_unix(unix_secs: u64, offset_secs: i64) -> usize {
    let local_secs = unix_secs as i64 + offset_secs;
    (local_secs.rem_euclid(86400) / 3600) as usize
}

pub fn weekday_index_from_day(day_key: u32) -> usize {
    // 1970-01-01 was Thursday (index 3 when Mon=0..Sun=6)
    (day_key as usize + 3) % 7
}

pub fn weekday_name(idx: usize) -> &'static str {
    const NAMES: [&str; 7] = [
        "Monday",
        "Tuesday",
        "Wednesday",
        "Thursday",
        "Friday",
        "Saturday",
        "Sunday",
    ];
    NAMES[idx % 7]
}

pub fn month_name(month: u32) -> &'static str {
    const MONTHS: [&str; 12] = [
        "January",
        "February",
        "March",
        "April",
        "May",
        "June",
        "July",
        "August",
        "September",
        "October",
        "November",
        "December",
    ];
    MONTHS[((month.saturating_sub(1)) as usize) % 12]
}

pub fn month_short(month: u32) -> &'static str {
    const MONTHS: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    MONTHS[((month.saturating_sub(1)) as usize) % 12]
}

pub fn format_month_key(month_key: u32) -> String {
    let y = month_key / 100;
    let m = month_key % 100;
    format!("{} {}", month_name(m), y)
}

pub fn format_month_short_key(month_key: u32) -> String {
    let y = month_key / 100;
    let m = month_key % 100;
    format!("{} {}", month_short(m), y)
}

pub fn days_in_month(year: i32, month: u32) -> u32 {
    let (ny, nm) = if month == 12 { (year + 1, 1) } else { (year, month + 1) };
    (days_from_civil(ny, nm, 1) - days_from_civil(year, month, 1)).clamp(28, 31) as u32
}

/// Returns `Some(YYYYMM)` during the Monthly Wrap window:
/// the last 2 days of month `M` (`d >= days_in_month - 1`) or the 1st day of month `M + 1` (`d == 1`).
pub fn active_monthly_wrap_window(unix_secs: u64, offset_secs: i64) -> Option<u32> {
    let (y, m, d) = local_date_from_unix(unix_secs, offset_secs);
    let last_day = days_in_month(y, m);
    if d >= last_day.saturating_sub(1) {
        Some((y.max(1970) as u32) * 100 + m)
    } else if d == 1 {
        let (py, pm) = if m == 1 { (y - 1, 12) } else { (y, m - 1) };
        Some((py.max(1970) as u32) * 100 + pm)
    } else {
        None
    }
}

/// Returns `Some(YYYY)` during the Yearly Wrap window:
/// the last week of year `Y` (`Dec 25..=31`) or the first week of year `Y + 1` (`Jan 1..=7`).
pub fn active_yearly_wrap_window(unix_secs: u64, offset_secs: i64) -> Option<u32> {
    let (y, m, d) = local_date_from_unix(unix_secs, offset_secs);
    if m == 12 && d >= 25 {
        Some(y.max(1970) as u32)
    } else if m == 1 && d <= 7 {
        Some((y - 1).max(1970) as u32)
    } else {
        None
    }
}

pub fn format_hour(h: usize) -> String {
    let h = h % 24;
    if h == 0 {
        "12 AM".to_owned()
    } else if h < 12 {
        format!("{h} AM")
    } else if h == 12 {
        "12 PM".to_owned()
    } else {
        format!("{} PM", h - 12)
    }
}

pub fn format_listen_duration(ms: u64) -> String {
    let total_mins = (ms / 1000) / 60;
    let hours = total_mins / 60;
    let mins = total_mins % 60;
    if hours > 0 {
        format!("{hours} h {mins} m")
    } else {
        format!("{mins} m")
    }
}

fn ensure_month_wrap<'a>(wraps: &'a mut Vec<MonthlyWrap>, month_key: u32) -> &'a mut MonthlyWrap {
    if let Some(idx) = wraps.iter().position(|w| w.month_key == month_key) {
        return &mut wraps[idx];
    }
    wraps.push(MonthlyWrap {
        month_key,
        ..Default::default()
    });
    wraps.sort_by_key(|w| std::cmp::Reverse(w.month_key));
    let idx = wraps.iter().position(|w| w.month_key == month_key).unwrap_or(0);
    &mut wraps[idx]
}

fn insert_active_day(days: &mut Vec<u32>, day_key: u32) {
    if let Err(pos) = days.binary_search(&day_key) {
        days.insert(pos, day_key);
    }
}

fn sort_tracks(tracks: &mut [TrackStat]) {
    tracks.sort_by(|a, b| {
        b.listen_ms
            .cmp(&a.listen_ms)
            .then(b.plays.cmp(&a.plays))
            .then(b.last_played.cmp(&a.last_played))
            .then_with(|| a.title.cmp(&b.title))
            .then_with(|| a.video_id.cmp(&b.video_id))
    });
}

fn sort_artists(artists: &mut [ArtistStat]) {
    artists.sort_by(|a, b| {
        b.listen_ms
            .cmp(&a.listen_ms)
            .then(b.plays.cmp(&a.plays))
            .then_with(|| a.artist.cmp(&b.artist))
    });
}

fn sort_albums(albums: &mut [AlbumStat]) {
    albums.sort_by(|a, b| {
        b.listen_ms
            .cmp(&a.listen_ms)
            .then(b.plays.cmp(&a.plays))
            .then_with(|| a.title.cmp(&b.title))
            .then_with(|| a.artist.cmp(&b.artist))
    });
}

fn sort_and_cap_wrap(wrap: &mut MonthlyWrap) {
    sort_tracks(&mut wrap.tracks);
    wrap.tracks.truncate(MONTH_TRACK_CAP);
    sort_artists(&mut wrap.artists);
    wrap.artists.truncate(MONTH_ARTIST_CAP);
    sort_albums(&mut wrap.albums);
    wrap.albums.truncate(MONTH_ALBUM_CAP);
}

fn upsert_track(list: &mut Vec<TrackStat>, item: &Item, cover: &str, add_plays: u32, add_ms: u64, now_secs: u64) {
    if item.video_id.is_empty() {
        return;
    }
    if let Some(entry) = list.iter_mut().find(|t| t.video_id == item.video_id) {
        entry.plays = entry.plays.saturating_add(add_plays);
        entry.listen_ms = entry.listen_ms.saturating_add(add_ms);
        if now_secs > entry.last_played {
            entry.last_played = now_secs;
        }
        if entry.thumb.is_empty() && !cover.is_empty() {
            entry.thumb = cover.to_owned();
        }
        if entry.duration.is_empty() && !item.duration.is_empty() {
            entry.duration = item.duration.clone();
        }
    } else {
        list.push(TrackStat {
            video_id: item.video_id.clone(),
            title: item.title.clone(),
            artist: item.subtitle.clone(),
            thumb: cover.to_owned(),
            duration: item.duration.clone(),
            plays: add_plays,
            listen_ms: add_ms,
            last_played: now_secs,
        });
    }
}

fn upsert_artist(list: &mut Vec<ArtistStat>, name: &str, cover: &str, add_plays: u32, add_ms: u64) {
    if name.is_empty() {
        return;
    }
    if let Some(entry) = list.iter_mut().find(|a| a.artist == name) {
        entry.plays = entry.plays.saturating_add(add_plays);
        entry.listen_ms = entry.listen_ms.saturating_add(add_ms);
        if entry.thumb.is_empty() && !cover.is_empty() {
            entry.thumb = cover.to_owned();
        }
    } else {
        list.push(ArtistStat {
            artist: name.to_owned(),
            thumb: cover.to_owned(),
            plays: add_plays,
            listen_ms: add_ms,
        });
    }
}

fn upsert_album(list: &mut Vec<AlbumStat>, title: &str, artist: &str, cover: &str, add_plays: u32, add_ms: u64) {
    if title.is_empty() {
        return;
    }
    if let Some(entry) = list.iter_mut().find(|a| a.title == title) {
        entry.plays = entry.plays.saturating_add(add_plays);
        entry.listen_ms = entry.listen_ms.saturating_add(add_ms);
        if entry.thumb.is_empty() && !cover.is_empty() {
            entry.thumb = cover.to_owned();
        }
    } else {
        list.push(AlbumStat {
            title: title.to_owned(),
            artist: artist.to_owned(),
            thumb: cover.to_owned(),
            plays: add_plays,
            listen_ms: add_ms,
        });
    }
}

pub fn record_qualified_play(saved: &mut Saved, item: &Item, unix_secs: u64, offset_secs: i64) {
    if !saved.history_enabled {
        return;
    }
    saved.stats_total_plays = saved.stats_total_plays.saturating_add(1);
    let day_key = (unix_secs / 86400) as u32;
    let local_hour = local_hour_from_unix(unix_secs, offset_secs);
    let month_key = month_key_from_unix(unix_secs, offset_secs);
    let cover = saved.covers.of(item).to_owned();

    if let Some(day) = saved.stats_daily.iter_mut().find(|d| d.day_key == day_key) {
        day.plays = day.plays.saturating_add(1);
    } else {
        saved.stats_daily.push(DailyActivity {
            day_key,
            listen_ms: 0,
            plays: 1,
            hourly_ms: [0u32; 24],
        });
    }

    upsert_track(&mut saved.stats_top_tracks, item, &cover, 1, 0, unix_secs);
    saved.stats_top_tracks.sort_by(|a, b| {
        b.plays
            .cmp(&a.plays)
            .then(b.listen_ms.cmp(&a.listen_ms))
            .then(b.last_played.cmp(&a.last_played))
            .then_with(|| a.title.cmp(&b.title))
            .then_with(|| a.video_id.cmp(&b.video_id))
    });
    saved.stats_top_tracks.truncate(50);

    upsert_artist(&mut saved.stats_top_artists, &item.subtitle, &cover, 1, 0);
    saved.stats_top_artists.sort_by(|a, b| {
        b.plays
            .cmp(&a.plays)
            .then(b.listen_ms.cmp(&a.listen_ms))
            .then_with(|| a.artist.cmp(&b.artist))
    });
    saved.stats_top_artists.truncate(30);

    upsert_album(&mut saved.stats_top_albums, &item.extra, &item.subtitle, &cover, 1, 0);
    saved.stats_top_albums.sort_by(|a, b| {
        b.plays
            .cmp(&a.plays)
            .then(b.listen_ms.cmp(&a.listen_ms))
            .then_with(|| a.title.cmp(&b.title))
            .then_with(|| a.artist.cmp(&b.artist))
    });
    saved.stats_top_albums.truncate(20);

    let wrap = ensure_month_wrap(&mut saved.monthly_wraps, month_key);
    wrap.plays = wrap.plays.saturating_add(1);
    insert_active_day(&mut wrap.active_days, day_key);
    wrap.hourly_ms[local_hour] = wrap.hourly_ms[local_hour].saturating_add(1000);
    upsert_track(&mut wrap.tracks, item, &cover, 1, 0, unix_secs);
    upsert_artist(&mut wrap.artists, &item.subtitle, &cover, 1, 0);
    upsert_album(&mut wrap.albums, &item.extra, &item.subtitle, &cover, 1, 0);
    sort_and_cap_wrap(wrap);
}

pub fn record_listen_tick(saved: &mut Saved, item: &Item, delta_ms: u64, unix_secs: u64, offset_secs: i64) {
    if !saved.history_enabled || delta_ms == 0 {
        return;
    }
    saved.stats_total_listen_ms = saved.stats_total_listen_ms.saturating_add(delta_ms);
    let day_key = (unix_secs / 86400) as u32;
    let local_hour = local_hour_from_unix(unix_secs, offset_secs);
    let month_key = month_key_from_unix(unix_secs, offset_secs);
    let cover = saved.covers.of(item).to_owned();

    if let Some(day) = saved.stats_daily.iter_mut().find(|d| d.day_key == day_key) {
        day.listen_ms = day.listen_ms.saturating_add(delta_ms);
        day.hourly_ms[local_hour] = day.hourly_ms[local_hour].saturating_add(delta_ms as u32);
    } else {
        let mut hourly_ms = [0u32; 24];
        hourly_ms[local_hour] = delta_ms as u32;
        saved.stats_daily.push(DailyActivity {
            day_key,
            listen_ms: delta_ms,
            plays: 0,
            hourly_ms,
        });
    }

    upsert_track(&mut saved.stats_top_tracks, item, &cover, 0, delta_ms, unix_secs);
    upsert_artist(&mut saved.stats_top_artists, &item.subtitle, &cover, 0, delta_ms);
    upsert_album(&mut saved.stats_top_albums, &item.extra, &item.subtitle, &cover, 0, delta_ms);

    let wrap = ensure_month_wrap(&mut saved.monthly_wraps, month_key);
    wrap.listen_ms = wrap.listen_ms.saturating_add(delta_ms);
    insert_active_day(&mut wrap.active_days, day_key);
    wrap.hourly_ms[local_hour] = wrap.hourly_ms[local_hour].saturating_add(delta_ms as u32);
    upsert_track(&mut wrap.tracks, item, &cover, 0, delta_ms, unix_secs);
    upsert_artist(&mut wrap.artists, &item.subtitle, &cover, 0, delta_ms);
    upsert_album(&mut wrap.albums, &item.extra, &item.subtitle, &cover, 0, delta_ms);
    if wrap.tracks.len() > MONTH_TRACK_CAP + 25
        || wrap.artists.len() > MONTH_ARTIST_CAP + 15
        || wrap.albums.len() > MONTH_ALBUM_CAP + 15
    {
        sort_and_cap_wrap(wrap);
    }
}

/// Seeds initial `MonthlyWrap` buckets once from legacy pre-v2.5.12 `stats_daily` & `stats_top_*`.
pub fn seed_initial_wraps_from_legacy(saved: &mut Saved, now_secs: u64, offset_secs: i64) {
    if !saved.monthly_wraps.is_empty() {
        return;
    }
    let has_legacy = !saved.stats_daily.is_empty()
        || !saved.stats_top_tracks.is_empty()
        || !saved.stats_top_artists.is_empty()
        || !saved.listen_history.is_empty();
    if !has_legacy {
        return;
    }

    let fallback_mk = month_key_from_unix(now_secs, offset_secs);
    for day in &saved.stats_daily {
        if day.listen_ms == 0 && day.plays == 0 {
            continue;
        }
        let mk = month_key_from_utc_day(day.day_key, offset_secs);
        let wrap = ensure_month_wrap(&mut saved.monthly_wraps, mk);
        wrap.listen_ms = wrap.listen_ms.saturating_add(day.listen_ms);
        wrap.plays = wrap.plays.saturating_add(day.plays);
        insert_active_day(&mut wrap.active_days, day.day_key);
        for h in 0..24 {
            wrap.hourly_ms[h] = wrap.hourly_ms[h].saturating_add(day.hourly_ms[h]);
        }
    }

    let latest_mk = saved
        .monthly_wraps
        .first()
        .map_or(fallback_mk, |w| w.month_key);

    for tr in &saved.stats_top_tracks {
        let mk = if tr.last_played > 0 {
            month_key_from_unix(tr.last_played, offset_secs)
        } else {
            latest_mk
        };
        let wrap = ensure_month_wrap(&mut saved.monthly_wraps, mk);
        wrap.tracks.push(tr.clone());
    }
    for art in &saved.stats_top_artists {
        let mk = saved
            .stats_top_tracks
            .iter()
            .find(|t| t.artist == art.artist && t.last_played > 0)
            .map_or(latest_mk, |t| month_key_from_unix(t.last_played, offset_secs));
        let wrap = ensure_month_wrap(&mut saved.monthly_wraps, mk);
        wrap.artists.push(art.clone());
    }
    for alb in &saved.stats_top_albums {
        let mk = saved
            .stats_top_tracks
            .iter()
            .find(|t| t.artist == alb.artist && t.last_played > 0)
            .map_or(latest_mk, |t| month_key_from_unix(t.last_played, offset_secs));
        let wrap = ensure_month_wrap(&mut saved.monthly_wraps, mk);
        wrap.albums.push(alb.clone());
    }
    for entry in &saved.listen_history {
        let mk = if entry.played_at > 0 {
            month_key_from_unix(entry.played_at, offset_secs)
        } else {
            latest_mk
        };
        let cover = saved.covers.of(&entry.item).to_owned();
        let wrap = ensure_month_wrap(&mut saved.monthly_wraps, mk);
        let needs_track = !wrap.tracks.iter().any(|t| t.video_id == entry.item.video_id);
        if needs_track {
            upsert_track(&mut wrap.tracks, &entry.item, &cover, 1, 0, entry.played_at);
            upsert_artist(&mut wrap.artists, &entry.item.subtitle, &cover, 1, 0);
            upsert_album(&mut wrap.albums, &entry.item.extra, &entry.item.subtitle, &cover, 1, 0);
        }
    }

    for wrap in &mut saved.monthly_wraps {
        sort_and_cap_wrap(wrap);
    }
    saved.monthly_wraps.sort_by_key(|w| std::cmp::Reverse(w.month_key));
}

pub fn available_months(saved: &Saved, now_secs: u64, offset_secs: i64) -> Vec<u32> {
    let mut months: BTreeSet<u32> = saved
        .monthly_wraps
        .iter()
        .filter(|w| w.listen_ms > 0 || w.plays > 0 || !w.tracks.is_empty())
        .map(|w| w.month_key)
        .collect();
    for d in &saved.stats_daily {
        if d.listen_ms > 0 || d.plays > 0 {
            months.insert(month_key_from_utc_day(d.day_key, offset_secs));
        }
    }
    if months.is_empty() {
        months.insert(month_key_from_unix(now_secs, offset_secs));
    }
    months.into_iter().rev().collect()
}

pub fn available_years(saved: &Saved, now_secs: u64, offset_secs: i64) -> Vec<u32> {
    let years: BTreeSet<u32> = available_months(saved, now_secs, offset_secs)
        .into_iter()
        .map(|mk| mk / 100)
        .collect();
    years.into_iter().rev().collect()
}

fn streaks_from_days(days: &BTreeSet<u32>, cur_day_key: u32) -> (u32, u32) {
    if days.is_empty() {
        return (0, 0);
    }
    let mut current = 0u32;
    let mut check = if days.contains(&cur_day_key) {
        cur_day_key
    } else if cur_day_key > 0 && days.contains(&(cur_day_key - 1)) {
        cur_day_key - 1
    } else {
        0
    };
    if check > 0 || days.contains(&0) {
        while days.contains(&check) {
            current += 1;
            if check == 0 {
                break;
            }
            check -= 1;
        }
    }
    let mut longest = 0u32;
    let mut run = 0u32;
    let mut prev: Option<u32> = None;
    for &d in days {
        if prev.is_some_and(|p| p + 1 == d) {
            run += 1;
        } else {
            run = 1;
        }
        longest = longest.max(run);
        prev = Some(d);
    }
    (current, longest)
}

pub fn compute_wrap_summary(saved: &Saved, scope: WrapScope, now_secs: u64, offset_secs: i64) -> WrapSummary {
    let cur_day_key = (now_secs / 86400) as u32;

    let day_matches = |day_key: u32| -> bool {
        match scope {
            WrapScope::Period(StatsPeriod::SevenDays) => day_key >= cur_day_key.saturating_sub(6),
            WrapScope::Period(StatsPeriod::ThirtyDays) => day_key >= cur_day_key.saturating_sub(29),
            WrapScope::Period(StatsPeriod::TwelveMonths) => day_key >= cur_day_key.saturating_sub(364),
            WrapScope::Period(StatsPeriod::AllTime) => true,
            WrapScope::Month(mk) => month_key_from_utc_day(day_key, offset_secs) == mk,
            WrapScope::Year(year) => month_key_from_utc_day(day_key, offset_secs) / 100 == year,
        }
    };

    let wrap_matches = |mk: u32| -> bool {
        let now_mk = month_key_from_unix(now_secs, offset_secs);
        let y = (mk / 100) as i32;
        let m = (mk % 100) as i32;
        let ny = (now_mk / 100) as i32;
        let nm = (now_mk % 100) as i32;
        let months_ago = (ny - y) * 12 + (nm - m);
        match scope {
            WrapScope::Period(StatsPeriod::SevenDays | StatsPeriod::ThirtyDays) => months_ago <= 1,
            WrapScope::Period(StatsPeriod::TwelveMonths) => (0..=11).contains(&months_ago),
            WrapScope::Period(StatsPeriod::AllTime) => true,
            WrapScope::Month(target_mk) => mk == target_mk,
            WrapScope::Year(year) => mk / 100 == year,
        }
    };

    let mut summary = WrapSummary::default();
    let (title, subtitle) = match scope {
        WrapScope::Period(p) => ("Listening stats".to_owned(), format!("listened {}", p.subtitle_period())),
        WrapScope::Month(mk) => (format_month_key(mk), "Monthly Recap".to_owned()),
        WrapScope::Year(y) => (format!("{y} Wrap"), "Yearly Listening Recap".to_owned()),
    };
    summary.title = title;
    summary.subtitle = subtitle;

    let mut active_set = BTreeSet::new();
    let mut weekday_ms = [0u64; 7];
    let mut hour_totals = [0u64; 24];
    let mut best_day: Option<(u32, u64)> = None;
    let mut daily_map: HashMap<u32, (u64, u32)> = HashMap::new();

    for d in &saved.stats_daily {
        if !day_matches(d.day_key) {
            continue;
        }
        summary.total_listen_ms = summary.total_listen_ms.saturating_add(d.listen_ms);
        summary.total_plays = summary.total_plays.saturating_add(d.plays);
        if d.listen_ms > 0 || d.plays > 0 {
            active_set.insert(d.day_key);
        }
        let wd = weekday_index_from_day(d.day_key);
        weekday_ms[wd] = weekday_ms[wd].saturating_add(d.listen_ms);
        if d.listen_ms > best_day.map_or(0, |(_, ms)| ms) {
            best_day = Some((d.day_key, d.listen_ms));
        }
        let entry = daily_map.entry(d.day_key).or_insert((0, 0));
        entry.0 = entry.0.saturating_add(d.listen_ms);
        entry.1 = entry.1.saturating_add(d.plays);

        for h in 0..24 {
            let ms = d.hourly_ms[h];
            summary.hourly_heatmap[wd][h] = summary.hourly_heatmap[wd][h].saturating_add(ms);
            hour_totals[h] = hour_totals[h].saturating_add(ms as u64);
            if (6..12).contains(&h) {
                summary.daypart_ms[0] += ms as u64;
            } else if (12..17).contains(&h) {
                summary.daypart_ms[1] += ms as u64;
            } else if (17..21).contains(&h) {
                summary.daypart_ms[2] += ms as u64;
            } else {
                summary.daypart_ms[3] += ms as u64;
            }
        }
    }

    // Aggregate tracks, artists, and albums from matching MonthlyWraps (and fallback/merge AllTime)
    let mut tracks_map: HashMap<String, TrackStat> = HashMap::new();
    let mut artists_map: HashMap<String, ArtistStat> = HashMap::new();
    let mut albums_map: HashMap<String, AlbumStat> = HashMap::new();

    for w in &saved.monthly_wraps {
        if !wrap_matches(w.month_key) {
            continue;
        }
        for &dk in &w.active_days {
            if day_matches(dk) {
                active_set.insert(dk);
            }
        }
        for tr in &w.tracks {
            if let Some(ex) = tracks_map.get_mut(&tr.video_id) {
                ex.plays = ex.plays.saturating_add(tr.plays);
                ex.listen_ms = ex.listen_ms.saturating_add(tr.listen_ms);
                ex.last_played = ex.last_played.max(tr.last_played);
                if ex.thumb.is_empty() && !tr.thumb.is_empty() {
                    ex.thumb = tr.thumb.clone();
                }
            } else {
                tracks_map.insert(tr.video_id.clone(), tr.clone());
            }
        }
        for art in &w.artists {
            if let Some(ex) = artists_map.get_mut(&art.artist) {
                ex.plays = ex.plays.saturating_add(art.plays);
                ex.listen_ms = ex.listen_ms.saturating_add(art.listen_ms);
                if ex.thumb.is_empty() && !art.thumb.is_empty() {
                    ex.thumb = art.thumb.clone();
                }
            } else {
                artists_map.insert(art.artist.clone(), art.clone());
            }
        }
        for alb in &w.albums {
            if let Some(ex) = albums_map.get_mut(&alb.title) {
                ex.plays = ex.plays.saturating_add(alb.plays);
                ex.listen_ms = ex.listen_ms.saturating_add(alb.listen_ms);
                if ex.thumb.is_empty() && !alb.thumb.is_empty() {
                    ex.thumb = alb.thumb.clone();
                }
            } else {
                albums_map.insert(alb.title.clone(), alb.clone());
            }
        }
    }

    // AllTime fallback if monthly_wraps are partial vs legacy totals
    if matches!(scope, WrapScope::Period(StatsPeriod::AllTime)) {
        summary.total_listen_ms = summary.total_listen_ms.max(saved.stats_total_listen_ms);
        summary.total_plays = summary.total_plays.max(saved.stats_total_plays);
        if tracks_map.is_empty() {
            for tr in &saved.stats_top_tracks {
                tracks_map.insert(tr.video_id.clone(), tr.clone());
            }
        }
        if artists_map.is_empty() {
            for art in &saved.stats_top_artists {
                artists_map.insert(art.artist.clone(), art.clone());
            }
        }
        if albums_map.is_empty() {
            for alb in &saved.stats_top_albums {
                albums_map.insert(alb.title.clone(), alb.clone());
            }
        }
    }

    // Month / Year wrap fallback directly to wrap totals if daily breakdown wasn't recorded for an older seeded month
    if let WrapScope::Month(mk) = scope {
        if let Some(w) = saved.monthly_wraps.iter().find(|w| w.month_key == mk) {
            if summary.total_listen_ms == 0 {
                summary.total_listen_ms = w.listen_ms;
            }
            if summary.total_plays == 0 {
                summary.total_plays = w.plays;
            }
            if hour_totals.iter().all(|&v| v == 0) {
                for h in 0..24 {
                    hour_totals[h] = w.hourly_ms[h] as u64;
                    if (6..12).contains(&h) {
                        summary.daypart_ms[0] += w.hourly_ms[h] as u64;
                    } else if (12..17).contains(&h) {
                        summary.daypart_ms[1] += w.hourly_ms[h] as u64;
                    } else if (17..21).contains(&h) {
                        summary.daypart_ms[2] += w.hourly_ms[h] as u64;
                    } else {
                        summary.daypart_ms[3] += w.hourly_ms[h] as u64;
                    }
                }
            }
        }
    }

    summary.top_tracks = tracks_map.into_values().collect();
    sort_tracks(&mut summary.top_tracks);
    summary.unique_songs = summary.top_tracks.len();

    summary.top_artists = artists_map.into_values().collect();
    sort_artists(&mut summary.top_artists);
    summary.unique_artists = summary.top_artists.len();

    summary.top_albums = albums_map.into_values().collect();
    sort_albums(&mut summary.top_albums);

    summary.active_days = active_set.len();
    let window_days = match scope {
        WrapScope::Period(StatsPeriod::SevenDays) => 7,
        WrapScope::Period(StatsPeriod::ThirtyDays) => 30,
        WrapScope::Period(StatsPeriod::TwelveMonths) => 365,
        _ => summary.active_days.max(1) as u64,
    };
    summary.avg_daily_mins = (summary.total_listen_ms / 1000 / 60) / window_days.max(1);

    let (cur_streak, longest_streak) = streaks_from_days(&active_set, cur_day_key);
    summary.current_streak_days = if cur_streak == 0 && summary.total_plays > 0 && matches!(scope, WrapScope::Period(StatsPeriod::AllTime)) {
        1
    } else {
        cur_streak
    };
    summary.longest_streak_days = longest_streak.max(summary.current_streak_days);

    // Real busiest weekday & hour & busiest calendar date
    let best_wd = weekday_ms
        .iter()
        .enumerate()
        .max_by_key(|&(_, ms)| *ms)
        .filter(|&(_, ms)| *ms > 0)
        .map(|(i, _)| weekday_name(i).to_owned())
        .unwrap_or_else(|| "—".to_owned());
    summary.busiest_weekday = best_wd;

    let best_hr = hour_totals
        .iter()
        .enumerate()
        .max_by_key(|&(_, ms)| *ms)
        .filter(|&(_, ms)| *ms > 0)
        .map(|(h, _)| format_hour(h))
        .unwrap_or_else(|| "—".to_owned());
    summary.busiest_hour_label = best_hr;

    summary.busiest_date_label = if let Some((dk, ms)) = best_day.filter(|(_, ms)| *ms > 0) {
        let mins = (ms / 1000 / 60).max(1);
        let (_, m, d) = civil_from_days(dk as i64);
        if dk == cur_day_key {
            format!("Today · {mins} min")
        } else {
            format!("{} {d} · {mins} min", month_short(m))
        }
    } else if summary.total_listen_ms > 0 {
        format!("Today · {} min", (summary.total_listen_ms / 1000 / 60).max(1))
    } else {
        "None yet".to_owned()
    };

    // Build real date-labeled activity chart bars
    let num_bars = match scope {
        WrapScope::Period(StatsPeriod::SevenDays) => 7,
        WrapScope::Period(StatsPeriod::ThirtyDays | StatsPeriod::AllTime) => 30,
        WrapScope::Period(StatsPeriod::TwelveMonths) => 12,
        WrapScope::Month(mk) => {
            let y = (mk / 100) as i32;
            let m = mk % 100;
            let next_m = if m == 12 { (y + 1, 1) } else { (y, m + 1) };
            (days_from_civil(next_m.0, next_m.1, 1) - days_from_civil(y, m, 1)).clamp(28, 31) as usize
        }
        WrapScope::Year(_) => 12,
    };

    match scope {
        WrapScope::Period(StatsPeriod::TwelveMonths) => {
            let now_mk = month_key_from_unix(now_secs, offset_secs);
            let ny = (now_mk / 100) as i32;
            let nm = (now_mk % 100) as i32;
            for offset in (0..12i32).rev() {
                let total_m = ny * 12 + (nm - 1) - offset;
                let y = total_m.div_euclid(12) as u32;
                let m = (total_m.rem_euclid(12) + 1) as u32;
                let mk = y * 100 + m;
                let ms: u64 = saved
                    .stats_daily
                    .iter()
                    .filter(|d| month_key_from_utc_day(d.day_key, offset_secs) == mk)
                    .map(|d| d.listen_ms)
                    .sum();
                let plays: u32 = saved
                    .stats_daily
                    .iter()
                    .filter(|d| month_key_from_utc_day(d.day_key, offset_secs) == mk)
                    .map(|d| d.plays)
                    .sum();
                summary.daily_bars.push(DailyBar {
                    label: month_short(m).to_owned(),
                    tooltip_date: format!("{} {y}", month_name(m)),
                    listen_ms: ms,
                    plays,
                });
            }
        }
        WrapScope::Month(mk) => {
            let y = (mk / 100) as i32;
            let m = mk % 100;
            let start_day = days_from_civil(y, m, 1) as u32;
            for d_idx in 0..num_bars {
                let dk = start_day + d_idx as u32;
                let (ms, plays) = daily_map.get(&dk).copied().unwrap_or((0, 0));
                summary.daily_bars.push(DailyBar {
                    label: format!("{}", d_idx + 1),
                    tooltip_date: format!("{} {}", month_short(m), d_idx + 1),
                    listen_ms: ms,
                    plays,
                });
            }
        }
        WrapScope::Year(year) => {
            for m in 1..=12 {
                let mk = year * 100 + m;
                let w_opt = saved.monthly_wraps.iter().find(|w| w.month_key == mk);
                let ms = w_opt.map_or(0, |w| w.listen_ms);
                let plays = w_opt.map_or(0, |w| w.plays);
                let top_track = w_opt.and_then(|w| w.tracks.first()).map(|t| t.title.clone()).unwrap_or_default();
                let top_artist = w_opt.and_then(|w| w.artists.first()).map(|a| a.artist.clone()).unwrap_or_default();
                let thumb = w_opt
                    .and_then(|w| w.tracks.first().map(|t| t.thumb.clone()).filter(|s| !s.is_empty()))
                    .or_else(|| w_opt.and_then(|w| w.artists.first().map(|a| a.thumb.clone())))
                    .unwrap_or_default();
                summary.monthly_peaks.push(MonthlyPeak {
                    month: m,
                    listen_ms: ms,
                    plays,
                    top_track,
                    top_artist,
                    thumb,
                });
                summary.daily_bars.push(DailyBar {
                    label: month_short(m).to_owned(),
                    tooltip_date: format!("{} {year}", month_name(m)),
                    listen_ms: ms,
                    plays,
                });
            }
        }
        _ => {
            for idx in 0..num_bars {
                let offset = (num_bars - 1 - idx) as u32;
                let target_day = cur_day_key.saturating_sub(offset);
                let (ms, plays) = daily_map.get(&target_day).copied().unwrap_or((0, 0));
                let (_, m, d) = civil_from_days(target_day as i64);
                summary.daily_bars.push(DailyBar {
                    label: format!("{} {d}", month_short(m)),
                    tooltip_date: format!("{} {d}", month_short(m)),
                    listen_ms: ms,
                    plays,
                });
            }
        }
    }

    // Discovery vs Comfort Replays math (comparing against earlier MonthlyWraps)
    let cutoff_mk = match scope {
        WrapScope::Month(mk) => Some(mk),
        WrapScope::Year(y) => Some(y * 100 + 1),
        _ => None,
    };
    if let Some(cutoff) = cutoff_mk {
        let mut prior_tracks = HashSet::new();
        let mut prior_artists = HashSet::new();
        for w in &saved.monthly_wraps {
            if w.month_key < cutoff {
                for t in &w.tracks {
                    prior_tracks.insert(t.video_id.as_str());
                }
                for a in &w.artists {
                    prior_artists.insert(a.artist.as_str());
                }
            }
        }
        if !prior_tracks.is_empty() {
            summary.new_tracks_count = summary
                .top_tracks
                .iter()
                .filter(|t| !prior_tracks.contains(t.video_id.as_str()))
                .count();
            summary.new_artists_count = summary
                .top_artists
                .iter()
                .filter(|a| !prior_artists.contains(a.artist.as_str()))
                .count();
            summary.discovery_pct = if summary.unique_songs > 0 {
                ((summary.new_tracks_count * 100) / summary.unique_songs) as u32
            } else {
                0
            };
        } else {
            summary.new_tracks_count = summary.unique_songs;
            summary.new_artists_count = summary.unique_artists;
            summary.discovery_pct = if summary.unique_songs > 0 { 100 } else { 0 };
        }
    } else {
        summary.new_tracks_count = summary.unique_songs;
        summary.new_artists_count = summary.unique_artists;
        summary.discovery_pct = if summary.unique_songs > 0 { 100 } else { 0 };
    }

    summary
}

pub fn top_tracks_as_items(tracks: &[TrackStat], limit: usize) -> Vec<Item> {
    tracks
        .iter()
        .take(limit)
        .map(|t| Item {
            title: t.title.clone(),
            subtitle: t.artist.clone(),
            thumb: t.thumb.clone(),
            duration: t.duration.clone(),
            video_id: t.video_id.clone(),
            ..Default::default()
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_item(id: &str, title: &str, artist: &str, album: &str) -> Item {
        Item {
            video_id: id.to_owned(),
            title: title.to_owned(),
            subtitle: artist.to_owned(),
            extra: album.to_owned(),
            duration: "3:30".to_owned(),
            ..Default::default()
        }
    }

    #[test]
    fn month_rollup_respects_privacy_gate_and_yearly_aggregation() {
        let mut saved = Saved::default();
        let item_a = sample_item("vid_a", "Midnight City", "M83", "Hurry Up");
        let item_b = sample_item("vid_b", "Genesis", "Grimes", "Visions");

        // Dec 1, 2026 & Nov 15, 2026 in UTC
        let nov_secs = (days_from_civil(2026, 11, 15) as u64) * 86400 + 12 * 3600;
        let dec_secs = (days_from_civil(2026, 12, 1) as u64) * 86400 + 21 * 3600;

        record_listen_tick(&mut saved, &item_a, 90_000, nov_secs, 0);
        record_qualified_play(&mut saved, &item_a, nov_secs, 0);
        record_listen_tick(&mut saved, &item_b, 120_000, dec_secs, 0);
        record_qualified_play(&mut saved, &item_b, dec_secs, 0);

        // Disabled history must ignore both ticks and plays
        saved.history_enabled = false;
        record_listen_tick(&mut saved, &item_b, 60_000, dec_secs, 0);
        record_qualified_play(&mut saved, &item_b, dec_secs, 0);
        saved.history_enabled = true;

        assert_eq!(saved.monthly_wraps.len(), 2);
        let nov = compute_wrap_summary(&saved, WrapScope::Month(202611), dec_secs, 0);
        assert_eq!(nov.total_listen_ms, 90_000);
        assert_eq!(nov.total_plays, 1);
        assert_eq!(nov.top_tracks[0].video_id, "vid_a");

        let dec = compute_wrap_summary(&saved, WrapScope::Month(202612), dec_secs, 0);
        assert_eq!(dec.new_tracks_count, 1);
        assert_eq!(dec.new_artists_count, 1);

        let yr = compute_wrap_summary(&saved, WrapScope::Year(2026), dec_secs, 0);
        assert_eq!(yr.total_listen_ms, 210_000);
        assert_eq!(yr.total_plays, 2);
        assert_eq!(yr.unique_songs, 2);
        assert_eq!(yr.monthly_peaks.len(), 12);
        assert_eq!(yr.monthly_peaks[10].listen_ms, 90_000);
        assert_eq!(yr.monthly_peaks[11].listen_ms, 120_000);
    }

    #[test]
    fn monthly_and_yearly_wrap_windows_match_schedule() {
        let ts = |y: i32, m: u32, d: u32| -> u64 { (days_from_civil(y, m, d) as u64) * 86400 + 3600 };

        // Monthly: last 2 days of month + 1st day of next month
        assert_eq!(active_monthly_wrap_window(ts(2026, 11, 28), 0), None);
        assert_eq!(active_monthly_wrap_window(ts(2026, 11, 29), 0), Some(202611));
        assert_eq!(active_monthly_wrap_window(ts(2026, 11, 30), 0), Some(202611));
        assert_eq!(active_monthly_wrap_window(ts(2026, 12, 1), 0), Some(202611));
        assert_eq!(active_monthly_wrap_window(ts(2026, 12, 2), 0), None);

        // Leap Feb 2024 vs non-leap Feb 2026
        assert_eq!(active_monthly_wrap_window(ts(2024, 2, 27), 0), None);
        assert_eq!(active_monthly_wrap_window(ts(2024, 2, 28), 0), Some(202402));
        assert_eq!(active_monthly_wrap_window(ts(2024, 2, 29), 0), Some(202402));
        assert_eq!(active_monthly_wrap_window(ts(2024, 3, 1), 0), Some(202402));

        // Yearly: Dec 25..=31 + Jan 1..=7
        assert_eq!(active_yearly_wrap_window(ts(2026, 12, 24), 0), None);
        assert_eq!(active_yearly_wrap_window(ts(2026, 12, 25), 0), Some(2026));
        assert_eq!(active_yearly_wrap_window(ts(2026, 12, 31), 0), Some(2026));
        assert_eq!(active_yearly_wrap_window(ts(2027, 1, 1), 0), Some(2026));
        assert_eq!(active_yearly_wrap_window(ts(2027, 1, 7), 0), Some(2026));
        assert_eq!(active_yearly_wrap_window(ts(2027, 1, 8), 0), None);
    }

    #[test]
    fn tied_top_tracks_and_artists_sort_deterministically() {
        let mut saved = Saved::default();
        let ts = (days_from_civil(2026, 12, 2) as u64) * 86400 + 3600;
        for (id, title, artist) in [
            ("id3", "Zeta", "Artist C"),
            ("id1", "Alpha", "Artist A"),
            ("id2", "Beta", "Artist B"),
        ] {
            let it = sample_item(id, title, artist, "Album");
            record_qualified_play(&mut saved, &it, ts, 0);
        }
        let first = compute_wrap_summary(&saved, WrapScope::Period(StatsPeriod::AllTime), ts, 0);
        for _ in 0..10 {
            let next = compute_wrap_summary(&saved, WrapScope::Period(StatsPeriod::AllTime), ts, 0);
            assert_eq!(next.top_tracks, first.top_tracks);
            assert_eq!(next.top_artists, first.top_artists);
            assert_eq!(next.top_albums, first.top_albums);
        }
    }
}
