use crate::cache;
use crate::ytm::{self, Item, Lyrics};
use eframe::egui;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet, VecDeque};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Condvar, Mutex, OnceLock, RwLock};
use std::time::{SystemTime, UNIX_EPOCH};
use symphonia::core::formats::FormatOptions;
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::{MetadataOptions, StandardTagKey};
use symphonia::core::probe::Hint;

const LOCAL_AUDIO_EXTS: &[&str] = &["mp3", "flac", "wav", "m4a", "opus", "ogg"];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum OfflineSource {
    Downloaded,
    LocalFile,
    ArchiveFlac,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct OfflineTrack {
    pub id: String,
    pub source: OfflineSource,
    pub title: String,
    pub artist: String,
    pub album: String,
    pub duration_secs: u64,
    pub duration_str: String,
    pub audio_path: String,
    pub art_path: Option<String>,
    pub art_url: String,
    pub ext: String,
    pub size_bytes: u64,
    pub added_at: u64,
    #[serde(default)]
    pub lyrics: Option<Lyrics>,
}

impl OfflineTrack {
    pub fn to_item(&self) -> Item {
        let subtitle = if !self.album.is_empty() && !self.artist.is_empty() {
            format!("{} • {}", self.artist, self.album)
        } else if !self.artist.is_empty() {
            self.artist.clone()
        } else if self.source == OfflineSource::LocalFile {
            "Local Music".to_owned()
        } else {
            "Downloaded".to_owned()
        };
        let artists = if self.artist.is_empty() {
            Vec::new()
        } else {
            vec![(self.artist.clone(), String::new())]
        };
        Item {
            title: self.title.clone(),
            subtitle,
            extra: match self.source {
                OfflineSource::LocalFile => {
                    if self.ext.eq_ignore_ascii_case("flac") {
                        "FLAC · Local".to_owned()
                    } else {
                        "Local".to_owned()
                    }
                }
                OfflineSource::ArchiveFlac => "FLAC · Archive".to_owned(),
                OfflineSource::Downloaded => "Offline".to_owned(),
            },
            duration: self.duration_str.clone(),
            thumb: self.art_url.clone(),
            video_id: self.id.clone(),
            browse_id: String::new(),
            artist_id: String::new(),
            album_id: String::new(),
            is_artist: false,
            artists,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct OfflinePlaylist {
    pub id: String,
    pub title: String,
    pub author: String,
    pub art_url: String,
    pub art_path: Option<String>,
    pub track_ids: Vec<String>,
    pub is_album: bool,
    pub updated_at: u64,
}

impl OfflinePlaylist {
    pub fn to_item(&self) -> Item {
        let count = self.track_ids.len();
        let kind = if self.is_album { "Album" } else { "Playlist" };
        let subtitle = if self.author.is_empty() {
            format!("{kind} • {count} tracks • Offline")
        } else {
            format!("{} • {count} tracks • Offline", self.author)
        };
        Item {
            title: self.title.clone(),
            subtitle,
            extra: "Offline".to_owned(),
            duration: String::new(),
            thumb: self.art_url.clone(),
            video_id: String::new(),
            browse_id: self.id.clone(),
            artist_id: String::new(),
            album_id: if self.is_album { self.id.clone() } else { String::new() },
            is_artist: false,
            artists: Vec::new(),
        }
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct OfflineIndex {
    #[serde(default)]
    pub tracks: HashMap<String, OfflineTrack>,
    #[serde(default)]
    pub playlists: HashMap<String, OfflinePlaylist>,
    #[serde(default)]
    pub local_folders: Vec<String>,
    #[serde(default)]
    pub local_files: Vec<String>,
}

static OFFLINE_STORE: OnceLock<RwLock<OfflineIndex>> = OnceLock::new();
static OFFLINE_MODE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

pub fn set_offline_mode(enabled: bool) {
    OFFLINE_MODE.store(enabled, std::sync::atomic::Ordering::Relaxed);
}

pub fn is_offline_mode() -> bool {
    OFFLINE_MODE.load(std::sync::atomic::Ordering::Relaxed)
}

pub fn get_offline_dir() -> PathBuf {
    #[cfg(windows)]
    {
        if let Some(user_profile) = std::env::var_os("USERPROFILE") {
            let dir = PathBuf::from(user_profile).join("Music").join("AURI").join("offline");
            let _ = std::fs::create_dir_all(&dir);
            return dir;
        }
    }
    let dir = std::env::temp_dir().join("auri_offline");
    let _ = std::fs::create_dir_all(&dir);
    dir
}

pub fn get_offline_audio_dir() -> PathBuf {
    let dir = get_offline_dir().join("audio");
    let _ = std::fs::create_dir_all(&dir);
    dir
}

pub fn get_offline_flac_dir() -> PathBuf {
    let dir = get_offline_dir().join("flac");
    let _ = std::fs::create_dir_all(&dir);
    dir
}

pub fn get_offline_art_dir() -> PathBuf {
    let dir = get_offline_dir().join("art");
    let _ = std::fs::create_dir_all(&dir);
    dir
}

fn offline_index_path() -> PathBuf {
    get_offline_dir().join("index.json")
}

fn store() -> &'static RwLock<OfflineIndex> {
    OFFLINE_STORE.get_or_init(|| {
        let path = offline_index_path();
        let loaded = std::fs::read_to_string(&path)
            .ok()
            .and_then(|s| serde_json::from_str::<OfflineIndex>(&s).ok())
            .unwrap_or_default();
        RwLock::new(loaded)
    })
}

fn save_index(index: &OfflineIndex) {
    let path = offline_index_path();
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    if let Ok(json) = serde_json::to_string_pretty(index) {
        let tmp = path.with_extension("json.tmp");
        if std::fs::write(&tmp, json).is_ok() {
            let _ = std::fs::rename(&tmp, &path);
        }
    }
}

fn now_unix() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn format_duration(secs: u64) -> String {
    if secs == 0 {
        return String::new();
    }
    let h = secs / 3600;
    let m = (secs % 3600) / 60;
    let s = secs % 60;
    if h > 0 {
        format!("{h}:{m:02}:{s:02}")
    } else {
        format!("{m}:{s:02}")
    }
}

fn hash_hex16(input: &str) -> String {
    let digest = ring::digest::digest(&ring::digest::SHA256, input.as_bytes());
    digest.as_ref().iter().take(8).map(|b| format!("{b:02x}")).collect()
}

pub fn is_local_id(id: &str) -> bool {
    id.starts_with("local:")
}

pub fn is_archive_id(id: &str) -> bool {
    id.starts_with("archive:")
}

pub fn archive_track_id(identifier: &str, filename: &str) -> String {
    format!("archive:{}", hash_hex16(&format!("{identifier}/{filename}")))
}

pub fn is_flac_track(id: &str) -> bool {
    if id.is_empty() {
        return false;
    }
    store()
        .read()
        .ok()
        .and_then(|g| g.tracks.get(id).map(|t| t.ext.eq_ignore_ascii_case("flac")))
        .unwrap_or(false)
}

pub fn is_track_offline(id: &str) -> bool {
    if id.is_empty() {
        return false;
    }
    get_offline_audio_path(id).is_some()
}

pub fn get_offline_audio_path(id: &str) -> Option<PathBuf> {
    if id.is_empty() {
        return None;
    }
    let guard = store().read().ok()?;
    let track = guard.tracks.get(id)?;
    let path = PathBuf::from(&track.audio_path);
    if path.is_file() {
        Some(path)
    } else {
        None
    }
}

pub fn get_offline_track(id: &str) -> Option<OfflineTrack> {
    store().read().ok()?.tracks.get(id).cloned()
}

pub fn get_offline_lyrics(id: &str) -> Option<Lyrics> {
    store().read().ok()?.tracks.get(id)?.lyrics.clone()
}

pub fn get_offline_playlist(id: &str) -> Option<OfflinePlaylist> {
    store().read().ok()?.playlists.get(id).cloned()
}

pub fn get_pinned_art_path(url_or_id: &str) -> Option<PathBuf> {
    if url_or_id.is_empty() {
        return None;
    }
    if let Some(local_id) = url_or_id.strip_prefix("auri-offline-art://") {
        let guard = store().read().ok()?;
        if let Some(track) = guard.tracks.get(local_id) {
            if let Some(p) = &track.art_path {
                let pb = PathBuf::from(p);
                if pb.is_file() {
                    return Some(pb);
                }
            }
        }
        return None;
    }

    let guard = store().read().ok()?;
    for track in guard.tracks.values() {
        if !track.art_url.is_empty() && same_art_base(&track.art_url, url_or_id) {
            if let Some(p) = &track.art_path {
                let pb = PathBuf::from(p);
                if pb.is_file() {
                    return Some(pb);
                }
            }
        }
    }
    for pl in guard.playlists.values() {
        if !pl.art_url.is_empty() && same_art_base(&pl.art_url, url_or_id) {
            if let Some(p) = &pl.art_path {
                let pb = PathBuf::from(p);
                if pb.is_file() {
                    return Some(pb);
                }
            }
        }
    }
    None
}

fn same_art_base(a: &str, b: &str) -> bool {
    fn strip(s: &str) -> &str {
        s.split('=').next().unwrap_or(s)
    }
    strip(a) == strip(b)
}

pub fn snapshot_tracks() -> Vec<OfflineTrack> {
    let Ok(guard) = store().read() else { return Vec::new() };
    let mut list: Vec<OfflineTrack> = guard
        .tracks
        .values()
        .filter(|t| Path::new(&t.audio_path).is_file())
        .cloned()
        .collect();
    list.sort_by(|a, b| b.added_at.cmp(&a.added_at).then_with(|| a.title.cmp(&b.title)));
    list
}

pub fn snapshot_playlists() -> Vec<OfflinePlaylist> {
    let Ok(guard) = store().read() else { return Vec::new() };
    let mut list: Vec<OfflinePlaylist> = guard.playlists.values().cloned().collect();
    list.sort_by(|a, b| b.updated_at.cmp(&a.updated_at).then_with(|| a.title.cmp(&b.title)));
    list
}

pub fn snapshot_local_folders() -> Vec<String> {
    store()
        .read()
        .map(|g| g.local_folders.clone())
        .unwrap_or_default()
}

pub fn playlist_offline_counts(track_ids: &[String]) -> (usize, usize) {
    let Ok(guard) = store().read() else { return (0, track_ids.len()) };
    let total = track_ids.len();
    let offline = track_ids
        .iter()
        .filter(|id| {
            guard
                .tracks
                .get(*id)
                .is_some_and(|t| Path::new(&t.audio_path).is_file())
        })
        .count();
    (offline, total)
}

pub fn vault_size_bytes() -> u64 {
    let Ok(guard) = store().read() else { return 0 };
    guard
        .tracks
        .values()
        .filter(|t| t.source == OfflineSource::Downloaded && Path::new(&t.audio_path).is_file())
        .map(|t| t.size_bytes)
        .sum()
}

pub fn offline_counts() -> (usize, usize, usize) {
    let Ok(guard) = store().read() else { return (0, 0, 0) };
    let mut downloaded = 0usize;
    let mut local = 0usize;
    for t in guard.tracks.values() {
        if Path::new(&t.audio_path).is_file() {
            match t.source {
                OfflineSource::Downloaded | OfflineSource::ArchiveFlac => downloaded += 1,
                OfflineSource::LocalFile => local += 1,
            }
        }
    }
    (downloaded, local, guard.playlists.len())
}

pub fn flac_count() -> usize {
    let Ok(guard) = store().read() else { return 0 };
    guard
        .tracks
        .values()
        .filter(|t| t.ext.eq_ignore_ascii_case("flac") && Path::new(&t.audio_path).is_file())
        .count()
}

pub fn archive_flac_count() -> usize {
    let Ok(guard) = store().read() else { return 0 };
    guard
        .tracks
        .values()
        .filter(|t| t.source == OfflineSource::ArchiveFlac && Path::new(&t.audio_path).is_file())
        .count()
}

pub fn archive_flac_size_bytes() -> u64 {
    let Ok(guard) = store().read() else { return 0 };
    guard
        .tracks
        .values()
        .filter(|t| t.source == OfflineSource::ArchiveFlac && Path::new(&t.audio_path).is_file())
        .map(|t| t.size_bytes)
        .sum()
}

pub fn clear_archive_flac() {
    let mut guard = store().write().unwrap();
    let ids: Vec<String> = guard
        .tracks
        .iter()
        .filter(|(_, t)| t.source == OfflineSource::ArchiveFlac)
        .map(|(id, _)| id.clone())
        .collect();
    for id in ids {
        if let Some(t) = guard.tracks.remove(&id) {
            let _ = std::fs::remove_file(&t.audio_path);
            if let Some(art) = &t.art_path {
                let _ = std::fs::remove_file(art);
            }
        }
    }
    save_index(&guard);
}

pub fn remove_offline_track(id: &str) {
    let mut guard = store().write().unwrap();
    if let Some(removed) = guard.tracks.remove(id) {
        if matches!(removed.source, OfflineSource::Downloaded | OfflineSource::ArchiveFlac) {
            let _ = std::fs::remove_file(&removed.audio_path);
        } else {
            guard.local_files.retain(|p| p != &removed.audio_path);
        }
        if let Some(art) = &removed.art_path {
            let _ = std::fs::remove_file(art);
        }
        for pl in guard.playlists.values_mut() {
            pl.track_ids.retain(|tid| tid != id);
        }
        guard.playlists.retain(|_, pl| !pl.track_ids.is_empty());
        save_index(&guard);
    }
}

pub fn remove_offline_playlist(playlist_id: &str) {
    let mut guard = store().write().unwrap();
    if let Some(pl) = guard.playlists.remove(playlist_id) {
        let referenced: HashSet<String> = guard
            .playlists
            .values()
            .flat_map(|p| p.track_ids.iter().cloned())
            .collect();
        for tid in pl.track_ids {
            if !referenced.contains(&tid) {
                if let Some(track) = guard.tracks.get(&tid) {
                    if track.source == OfflineSource::Downloaded {
                        let _ = std::fs::remove_file(&track.audio_path);
                        if let Some(art) = &track.art_path {
                            let _ = std::fs::remove_file(art);
                        }
                        guard.tracks.remove(&tid);
                    }
                }
            }
        }
        if let Some(art) = &pl.art_path {
            let still_used = guard
                .playlists
                .values()
                .any(|p| p.art_path.as_deref() == Some(art.as_str()))
                || guard
                    .tracks
                    .values()
                    .any(|t| t.art_path.as_deref() == Some(art.as_str()));
            if !still_used {
                let _ = std::fs::remove_file(art);
            }
        }
        save_index(&guard);
    }
}

pub fn clear_all_downloads() {
    let mut guard = store().write().unwrap();
    let downloaded_ids: Vec<String> = guard
        .tracks
        .iter()
        .filter(|(_, t)| t.source == OfflineSource::Downloaded)
        .map(|(id, _)| id.clone())
        .collect();
    for id in downloaded_ids {
        if let Some(t) = guard.tracks.remove(&id) {
            let _ = std::fs::remove_file(&t.audio_path);
            if let Some(art) = &t.art_path {
                let _ = std::fs::remove_file(art);
            }
        }
    }
    let playlist_arts: Vec<String> = guard
        .playlists
        .values()
        .filter_map(|p| p.art_path.clone())
        .collect();
    guard.playlists.clear();
    for art in playlist_arts {
        let still_used = guard
            .tracks
            .values()
            .any(|t| t.art_path.as_deref() == Some(art.as_str()));
        if !still_used {
            let _ = std::fs::remove_file(&art);
        }
    }
    save_index(&guard);
}

// ---------------------------------------------------------------------------
// Local Music Import & Metadata Scanner
// ---------------------------------------------------------------------------

fn is_supported_audio_file(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .map(|e| LOCAL_AUDIO_EXTS.contains(&e.to_ascii_lowercase().as_str()))
        .unwrap_or(false)
}

fn collect_audio_files_recursive(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect_audio_files_recursive(&path, out);
        } else if path.is_file() && is_supported_audio_file(&path) {
            out.push(path);
        }
    }
}

fn open_symphonia_format(
    path: &Path,
    ext: &str,
) -> Option<symphonia::core::probe::ProbeResult> {
    let mut file = std::fs::File::open(path).ok()?;
    let hint_ext = if ext == "opus" {
        let mut magic = [0u8; 4];
        let is_ogg = std::io::Read::read_exact(&mut file, &mut magic).is_ok() && &magic == b"OggS";
        let _ = std::io::Seek::seek(&mut file, std::io::SeekFrom::Start(0));
        if is_ogg { "ogg" } else { "webm" }
    } else {
        ext
    };
    let mss = MediaSourceStream::new(Box::new(file), Default::default());
    let mut hint = Hint::new();
    if !hint_ext.is_empty() {
        hint.with_extension(hint_ext);
    }
    symphonia::default::get_probe()
        .format(
            &hint,
            mss,
            &FormatOptions::default(),
            &MetadataOptions::default(),
        )
        .ok()
}

fn track_duration_secs(track: &symphonia::core::formats::Track) -> u64 {
    if let Some(frames) = track.codec_params.n_frames {
        if let Some(tb) = track.codec_params.time_base {
            return tb.calc_time(frames).seconds;
        } else if let Some(rate) = track.codec_params.sample_rate {
            if rate > 0 {
                return frames / rate as u64;
            }
        }
    }
    0
}

fn probe_audio_duration_secs(path: &Path, ext: &str) -> u64 {
    open_symphonia_format(path, ext)
        .and_then(|probed| probed.format.default_track().map(track_duration_secs))
        .unwrap_or(0)
}

fn probe_local_track(path: &Path) -> Option<OfflineTrack> {
    let meta = std::fs::metadata(path).ok()?;
    if !meta.is_file() {
        return None;
    }
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    let path_str = path.to_string_lossy().to_string();
    let id = format!("local:{}", hash_hex16(&path_str.to_ascii_lowercase()));

    let mut title = String::new();
    let mut artist = String::new();
    let mut album = String::new();
    let mut duration_secs = 0u64;
    let mut art_path: Option<String> = None;

    if let Some(mut probed) = open_symphonia_format(path, &ext) {
        if let Some(track) = probed.format.default_track() {
            duration_secs = track_duration_secs(track);
        }
            let mut apply_rev = |rev: &symphonia::core::meta::MetadataRevision| {
                for tag in rev.tags() {
                    let val = tag.value.to_string();
                    let val = val.trim();
                    if val.is_empty() {
                        continue;
                    }
                    match tag.std_key {
                        Some(StandardTagKey::TrackTitle) if title.is_empty() => {
                            title = val.to_owned();
                        }
                        Some(StandardTagKey::Artist) | Some(StandardTagKey::AlbumArtist)
                            if artist.is_empty() =>
                        {
                            artist = val.to_owned();
                        }
                        Some(StandardTagKey::Album) if album.is_empty() => {
                            album = val.to_owned();
                        }
                        _ => {}
                    }
                }
                if art_path.is_none() {
                    if let Some(visual) = rev.visuals().first() {
                        if !visual.data.is_empty() {
                            let art_file = get_offline_art_dir()
                                .join(format!("{}.img", id.replace(':', "_")));
                            if std::fs::write(&art_file, &visual.data).is_ok() {
                                art_path = Some(art_file.to_string_lossy().to_string());
                            }
                        }
                    }
                }
            };

            if let Some(rev) = probed.format.metadata().current() {
                apply_rev(rev);
            }
            if let Some(meta_log) = probed.metadata.get() {
                if let Some(rev) = meta_log.current() {
                    apply_rev(rev);
                }
            }
    }

    if title.is_empty() {
        let stem = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("Unknown Track");
        if let Some((left, right)) = stem.split_once(" - ") {
            if artist.is_empty() {
                artist = left.trim().to_owned();
            }
            title = right.trim().to_owned();
        } else {
            title = stem.to_owned();
        }
    }
    if artist.is_empty() {
        artist = "Local Music".to_owned();
    }

    let art_url = if art_path.is_some() {
        format!("auri-offline-art://{id}")
    } else {
        String::new()
    };

    Some(OfflineTrack {
        id,
        source: OfflineSource::LocalFile,
        title,
        artist,
        album,
        duration_secs,
        duration_str: format_duration(duration_secs),
        audio_path: path_str,
        art_path,
        art_url,
        ext,
        size_bytes: meta.len(),
        added_at: now_unix(),
        lyrics: None,
    })
}

pub fn import_local_folder(folder: PathBuf) -> usize {
    if !folder.is_dir() {
        return 0;
    }
    let folder_str = folder.to_string_lossy().to_string();
    {
        let mut guard = store().write().unwrap();
        if !guard.local_folders.iter().any(|f| f.eq_ignore_ascii_case(&folder_str)) {
            guard.local_folders.push(folder_str);
            save_index(&guard);
        }
    }
    rescan_local_library()
}

pub fn import_local_files(paths: Vec<PathBuf>) -> usize {
    if paths.is_empty() {
        return 0;
    }
    {
        let mut guard = store().write().unwrap();
        for p in paths {
            if p.is_file() && is_supported_audio_file(&p) {
                let s = p.to_string_lossy().to_string();
                if !guard.local_files.iter().any(|f| f.eq_ignore_ascii_case(&s)) {
                    guard.local_files.push(s);
                }
            }
        }
        save_index(&guard);
    }
    rescan_local_library()
}

pub fn remove_local_folder(folder: &str) {
    {
        let mut guard = store().write().unwrap();
        guard.local_folders.retain(|f| !f.eq_ignore_ascii_case(folder));
        save_index(&guard);
    }
    rescan_local_library();
}

pub fn rescan_local_library() -> usize {
    let (folders, individual_files) = {
        let guard = store().read().unwrap();
        (guard.local_folders.clone(), guard.local_files.clone())
    };

    let mut discovered = Vec::new();
    for f in &folders {
        let p = PathBuf::from(f);
        if p.is_dir() {
            collect_audio_files_recursive(&p, &mut discovered);
        }
    }
    for f in &individual_files {
        let p = PathBuf::from(f);
        if p.is_file() && is_supported_audio_file(&p) {
            discovered.push(p);
        }
    }

    let mut seen_paths = HashSet::new();
    let mut probed_tracks = Vec::new();
    for path in discovered {
        let key = path.to_string_lossy().to_ascii_lowercase();
        if seen_paths.insert(key) {
            if let Some(track) = probe_local_track(&path) {
                probed_tracks.push(track);
            }
        }
    }

    let count = probed_tracks.len();
    let mut guard = store().write().unwrap();
    let old_local_ids: Vec<String> = guard
        .tracks
        .iter()
        .filter(|(_, t)| t.source == OfflineSource::LocalFile)
        .map(|(id, _)| id.clone())
        .collect();
    let new_ids: HashSet<String> = probed_tracks.iter().map(|t| t.id.clone()).collect();
    for old_id in old_local_ids {
        if !new_ids.contains(&old_id) {
            if let Some(removed) = guard.tracks.remove(&old_id) {
                if let Some(art) = &removed.art_path {
                    let _ = std::fs::remove_file(art);
                }
            }
        }
    }
    for mut track in probed_tracks {
        if let Some(existing) = guard.tracks.get(&track.id) {
            if existing.source == OfflineSource::LocalFile && existing.size_bytes == track.size_bytes {
                track.added_at = existing.added_at;
                if track.lyrics.is_none() {
                    track.lyrics = existing.lyrics.clone();
                }
            }
        }
        guard.tracks.insert(track.id.clone(), track);
    }
    guard.local_files.retain(|f| {
        let p = Path::new(f);
        p.is_file() && is_supported_audio_file(p)
    });
    save_index(&guard);
    count
}

#[cfg(windows)]
pub fn pick_local_folder() -> Option<PathBuf> {
    use windows::Win32::System::Com::{
        CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx,
        CoTaskMemFree, CoUninitialize,
    };
    use windows::Win32::UI::Shell::{
        FOS_FORCEFILESYSTEM, FOS_PICKFOLDERS, FileOpenDialog, IFileOpenDialog, SIGDN_FILESYSPATH,
    };
    unsafe {
        let hr_init = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let result = (|| {
            let dialog: IFileOpenDialog =
                CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER).ok()?;
            let opts = dialog.GetOptions().ok()?;
            dialog
                .SetOptions(opts | FOS_PICKFOLDERS | FOS_FORCEFILESYSTEM)
                .ok()?;
            dialog.SetTitle(windows::core::w!("Select Music Folder")).ok()?;
            if dialog.Show(None).is_err() {
                return None;
            }
            let item = dialog.GetResult().ok()?;
            let pwstr = item.GetDisplayName(SIGDN_FILESYSPATH).ok()?;
            let path_str = pwstr.to_string().ok();
            CoTaskMemFree(Some(pwstr.0 as *const _));
            path_str.map(PathBuf::from)
        })();
        if hr_init.is_ok() {
            CoUninitialize();
        }
        result
    }
}

#[cfg(not(windows))]
pub fn pick_local_folder() -> Option<PathBuf> {
    None
}

#[cfg(windows)]
pub fn pick_local_audio_files() -> Vec<PathBuf> {
    use windows::Win32::System::Com::{
        CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx,
        CoTaskMemFree, CoUninitialize,
    };
    use windows::Win32::UI::Shell::Common::COMDLG_FILTERSPEC;
    use windows::Win32::UI::Shell::{
        FOS_ALLOWMULTISELECT, FOS_FORCEFILESYSTEM, FileOpenDialog, IFileOpenDialog,
        SIGDN_FILESYSPATH,
    };
    unsafe {
        let hr_init = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let result = (|| -> Vec<PathBuf> {
            let Ok(dialog) =
                CoCreateInstance::<_, IFileOpenDialog>(&FileOpenDialog, None, CLSCTX_INPROC_SERVER)
            else {
                return Vec::new();
            };
            let Ok(opts) = dialog.GetOptions() else {
                return Vec::new();
            };
            let _ = dialog.SetOptions(opts | FOS_ALLOWMULTISELECT | FOS_FORCEFILESYSTEM);
            let _ = dialog.SetTitle(windows::core::w!("Import Audio Files"));
            let specs = [COMDLG_FILTERSPEC {
                pszName: windows::core::w!("Audio Files"),
                pszSpec: windows::core::w!("*.mp3;*.flac;*.wav;*.m4a;*.opus;*.ogg"),
            }];
            let _ = dialog.SetFileTypes(&specs);
            if dialog.Show(None).is_err() {
                return Vec::new();
            }
            let Ok(items) = dialog.GetResults() else {
                return Vec::new();
            };
            let count = items.GetCount().unwrap_or(0);
            let mut out = Vec::with_capacity(count as usize);
            for i in 0..count {
                if let Ok(item) = items.GetItemAt(i) {
                    if let Ok(pwstr) = item.GetDisplayName(SIGDN_FILESYSPATH) {
                        if let Ok(s) = pwstr.to_string() {
                            out.push(PathBuf::from(s));
                        }
                        CoTaskMemFree(Some(pwstr.0 as *const _));
                    }
                }
            }
            out
        })();
        if hr_init.is_ok() {
            CoUninitialize();
        }
        result
    }
}

#[cfg(not(windows))]
pub fn pick_local_audio_files() -> Vec<PathBuf> {
    Vec::new()
}

// ---------------------------------------------------------------------------
// Background Download Manager
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, Default)]
pub struct DownloadProgress {
    pub active_title: Option<String>,
    pub queued_count: usize,
    pub completed_count: usize,
    pub failed_count: usize,
    pub current_done: u64,
    pub current_total: u64,
    pub active_playlists: HashSet<String>,
}

const DL_RANGE_BYTES: u64 = 1024 * 1024;
const FLAC_RANGE_BYTES: u64 = 4 * 1024 * 1024;
const DL_WORKERS: usize = 3;

#[derive(Clone)]
struct DownloadJob {
    item: Item,
    playlist_id: Option<String>,
    archive: Option<crate::archive::ArchiveTrack>,
}

struct DownloadQueueState {
    queue: VecDeque<DownloadJob>,
    queued_ids: HashSet<String>,
    active_jobs: HashMap<String, (String, u64, u64)>,
    pending_playlists: HashMap<String, OfflinePlaylist>,
    progress: DownloadProgress,
    cancelled: bool,
}

#[derive(Clone)]
pub struct DownloadManager {
    state: Arc<(Mutex<DownloadQueueState>, Condvar)>,
}

impl DownloadManager {
    pub fn start(
        yt: Arc<ytm::Client>,
        agent: ureq::Agent,
        ctx: egui::Context,
        low_quality: Arc<std::sync::atomic::AtomicBool>,
        force_lrclib: Arc<std::sync::atomic::AtomicBool>,
        prefer_latin: Arc<std::sync::atomic::AtomicBool>,
    ) -> Self {
        let state = Arc::new((
            Mutex::new(DownloadQueueState {
                queue: VecDeque::new(),
                queued_ids: HashSet::new(),
                active_jobs: HashMap::new(),
                pending_playlists: HashMap::new(),
                progress: DownloadProgress::default(),
                cancelled: false,
            }),
            Condvar::new(),
        ));
        for worker_idx in 0..DL_WORKERS {
            let worker_state = Arc::clone(&state);
            let yt = Arc::clone(&yt);
            let agent = agent.clone();
            let ctx = ctx.clone();
            let low_quality = Arc::clone(&low_quality);
            let force_lrclib = Arc::clone(&force_lrclib);
            let prefer_latin = Arc::clone(&prefer_latin);
            std::thread::Builder::new()
                .name(format!("auri-offline-dl-{worker_idx}"))
                .spawn(move || {
                    download_worker(
                        worker_state,
                        yt,
                        agent,
                        ctx,
                        low_quality,
                        force_lrclib,
                        prefer_latin,
                    );
                })
                .ok();
        }
        Self { state }
    }

    pub fn enqueue_track(&self, item: Item) {
        if item.video_id.is_empty() || is_local_id(&item.video_id) {
            return;
        }
        let (lock, cvar) = &*self.state;
        let mut g = lock.lock().unwrap();
        if g.queued_ids.insert(item.video_id.clone()) {
            if g.queue.is_empty() && g.active_jobs.is_empty() {
                g.progress.completed_count = 0;
                g.progress.failed_count = 0;
            }
            g.cancelled = false;
            g.queue.push_back(DownloadJob {
                item,
                playlist_id: None,
                archive: None,
            });
            g.progress.queued_count = g.queue.len();
            cvar.notify_all();
        }
    }

    pub fn enqueue_archive_track(&self, track: crate::archive::ArchiveTrack) {
        self.enqueue_archive_tracks(vec![track]);
    }

    pub fn enqueue_archive_tracks(&self, tracks: Vec<crate::archive::ArchiveTrack>) {
        if tracks.is_empty() {
            return;
        }
        let (lock, cvar) = &*self.state;
        let mut g = lock.lock().unwrap();
        if g.queue.is_empty() && g.active_jobs.is_empty() {
            g.progress.completed_count = 0;
            g.progress.failed_count = 0;
        }
        g.cancelled = false;
        for track in tracks {
            let id = archive_track_id(&track.identifier, &track.filename);
            if is_track_offline(&id) {
                continue;
            }
            if g.queued_ids.insert(id.clone()) {
                let item = Item {
                    title: track.title.clone(),
                    subtitle: track.artist.clone(),
                    extra: track.format_label.clone(),
                    duration: format_duration(track.duration_secs),
                    thumb: track.thumb_url.clone(),
                    video_id: id,
                    ..Item::default()
                };
                g.queue.push_back(DownloadJob {
                    item,
                    playlist_id: None,
                    archive: Some(track),
                });
            }
        }
        g.progress.queued_count = g.queue.len();
        cvar.notify_all();
    }

    pub fn enqueue_playlist(
        &self,
        playlist_id: String,
        title: String,
        author: String,
        art_url: String,
        is_album: bool,
        items: Vec<Item>,
    ) {
        let songs: Vec<Item> = items
            .into_iter()
            .filter(|i| !i.video_id.is_empty() && !is_local_id(&i.video_id))
            .collect();
        if songs.is_empty() {
            return;
        }
        let track_ids: Vec<String> = songs.iter().map(|s| s.video_id.clone()).collect();
        let art_path = pin_art_if_cached(&playlist_id, &art_url);
        let playlist = OfflinePlaylist {
            id: playlist_id.clone(),
            title,
            author,
            art_url,
            art_path,
            track_ids,
            is_album,
            updated_at: now_unix(),
        };
        let already_persisted = store().read().unwrap().playlists.contains_key(&playlist_id);
        if already_persisted {
            let mut idx = store().write().unwrap();
            idx.playlists.insert(playlist_id.clone(), playlist.clone());
            save_index(&idx);
        }

        let (lock, cvar) = &*self.state;
        let mut g = lock.lock().unwrap();
        if g.queue.is_empty() && g.active_jobs.is_empty() {
            g.progress.completed_count = 0;
            g.progress.failed_count = 0;
        }
        if !already_persisted {
            g.pending_playlists.insert(playlist_id.clone(), playlist);
        }
        g.cancelled = false;
        g.progress.active_playlists.insert(playlist_id.clone());
        for song in songs {
            if g.queued_ids.insert(song.video_id.clone()) {
                g.queue.push_back(DownloadJob {
                    item: song,
                    playlist_id: Some(playlist_id.clone()),
                    archive: None,
                });
            }
        }
        g.progress.queued_count = g.queue.len();
        cvar.notify_all();
    }

    pub fn cancel_all(&self) {
        let (lock, _) = &*self.state;
        let mut g = lock.lock().unwrap();
        g.cancelled = true;
        g.queue.clear();
        g.queued_ids.clear();
        g.active_jobs.clear();
        g.pending_playlists.clear();
        g.progress.queued_count = 0;
        g.progress.active_title = None;
        g.progress.current_done = 0;
        g.progress.current_total = 0;
        g.progress.active_playlists.clear();
    }

    pub fn snapshot(&self) -> DownloadProgress {
        self.state.0.lock().unwrap().progress.clone()
    }
}

fn sync_active_progress(g: &mut DownloadQueueState) {
    if g.active_jobs.is_empty() {
        g.progress.active_title = None;
        g.progress.current_done = 0;
        g.progress.current_total = 0;
        return;
    }
    let mut total_done = 0u64;
    let mut total_bytes = 0u64;
    let mut label: Option<String> = None;
    for (_, (title, done, tot)) in &g.active_jobs {
        if label.is_none() {
            label = Some(title.clone());
        }
        total_done = total_done.saturating_add(*done);
        total_bytes = total_bytes.saturating_add(*tot);
    }
    let count = g.active_jobs.len();
    g.progress.active_title = if count > 1 {
        label.map(|t| format!("{t} (+{} active)", count - 1))
    } else {
        label
    };
    g.progress.current_done = total_done;
    g.progress.current_total = total_bytes;
}

fn pin_art_if_cached(id: &str, url: &str) -> Option<String> {
    if url.is_empty() {
        return None;
    }
    let target = get_offline_art_dir().join(format!("{}.img", id.replace(':', "_")));
    if target.is_file() {
        return Some(target.to_string_lossy().to_string());
    }
    let cache_art_dir = cache::get_cache_dir().join("art");
    let sized = ytm::sized(url, 512);
    for candidate_url in [sized.as_str(), url] {
        if candidate_url.is_empty() {
            continue;
        }
        let digest = ring::digest::digest(&ring::digest::SHA256, candidate_url.as_bytes());
        let hex: String = digest
            .as_ref()
            .iter()
            .take(16)
            .map(|b| format!("{b:02x}"))
            .collect();
        let cached = cache_art_dir.join(format!("{hex}.img"));
        if cached.is_file() && std::fs::copy(&cached, &target).is_ok() {
            return Some(target.to_string_lossy().to_string());
        }
    }
    None
}

fn download_and_pin_art(agent: &ureq::Agent, id: &str, url: &str) -> Option<String> {
    if url.is_empty() {
        return None;
    }
    if let Some(cached) = pin_art_if_cached(id, url) {
        return Some(cached);
    }
    let target = get_offline_art_dir().join(format!("{}.img", id.replace(':', "_")));
    let sized_url = ytm::sized(url, 512);
    let mut bytes = Vec::new();
    let resp = agent.get(&sized_url).call().ok()?;
    resp.into_reader()
        .take(6 * 1024 * 1024)
        .read_to_end(&mut bytes)
        .ok()?;
    if !bytes.is_empty() && image::load_from_memory(&bytes).is_ok() {
        let _ = std::fs::write(&target, &bytes);
        return Some(target.to_string_lossy().to_string());
    }
    None
}

fn range_chunk_url(base_url: &str, from: u64, to: u64) -> String {
    let sep = if base_url.contains('?') { '&' } else { '?' };
    format!("{base_url}{sep}range={from}-{to}")
}

fn download_worker(
    state: Arc<(Mutex<DownloadQueueState>, Condvar)>,
    yt: Arc<ytm::Client>,
    agent: ureq::Agent,
    ctx: egui::Context,
    low_quality: Arc<std::sync::atomic::AtomicBool>,
    force_lrclib: Arc<std::sync::atomic::AtomicBool>,
    prefer_latin: Arc<std::sync::atomic::AtomicBool>,
) {
    let (lock, cvar) = &*state;
    loop {
        let job = {
            let mut g = lock.lock().unwrap();
            while g.queue.is_empty() {
                if g.active_jobs.is_empty() {
                    g.progress.active_title = None;
                    g.progress.queued_count = 0;
                    g.progress.current_done = 0;
                    g.progress.current_total = 0;
                    g.progress.active_playlists.clear();
                    ctx.request_repaint();
                }
                g = cvar.wait(g).unwrap();
            }
            let job = g.queue.pop_front().unwrap();
            g.active_jobs
                .insert(job.item.video_id.clone(), (job.item.title.clone(), 0, 0));
            g.progress.queued_count = g.queue.len();
            sync_active_progress(&mut g);
            ctx.request_repaint();
            job
        };

        let low = low_quality.load(std::sync::atomic::Ordering::Relaxed);
        let lrclib = force_lrclib.load(std::sync::atomic::Ordering::Relaxed);
        let latin = prefer_latin.load(std::sync::atomic::Ordering::Relaxed);

        let res = if let Some(arch) = &job.archive {
            process_archive_flac_job(&state, &agent, arch, &job.item.video_id, &ctx)
        } else {
            process_download_job(&state, &yt, &agent, &job.item, low, lrclib, latin, &ctx)
        };

        let mut promote_playlist: Option<OfflinePlaylist> = None;
        {
            let mut g = lock.lock().unwrap();
            g.queued_ids.remove(&job.item.video_id);
            g.active_jobs.remove(&job.item.video_id);
            match res {
                Ok(()) => {
                    g.progress.completed_count += 1;
                    if let Some(pid) = &job.playlist_id {
                        promote_playlist = g.pending_playlists.remove(pid);
                    }
                }
                Err(_) => {
                    if !g.cancelled {
                        g.progress.failed_count += 1;
                    }
                }
            }
            if let Some(pid) = &job.playlist_id {
                let still_queued = g.queue.iter().any(|q| q.playlist_id.as_ref() == Some(pid));
                if !still_queued {
                    g.progress.active_playlists.remove(pid);
                    g.pending_playlists.remove(pid);
                }
            }
            g.progress.queued_count = g.queue.len();
            sync_active_progress(&mut g);
        }
        if let Some(mut pl) = promote_playlist {
            if pl.art_path.is_none() {
                let fallback_art = get_offline_track(&job.item.video_id).and_then(|t| t.art_path);
                if !pl.art_url.is_empty() {
                    pl.art_path =
                        download_and_pin_art(&agent, &pl.id, &pl.art_url).or(fallback_art);
                } else {
                    pl.art_path = fallback_art;
                }
            }
            let mut idx = store().write().unwrap();
            idx.playlists.insert(pl.id.clone(), pl);
            save_index(&idx);
        }
        ctx.request_repaint();
    }
}

fn update_job_progress(
    state: &Arc<(Mutex<DownloadQueueState>, Condvar)>,
    vid: &str,
    done: u64,
    total: u64,
    ctx: &egui::Context,
    last_paint: &mut std::time::Instant,
) {
    {
        let mut g = state.0.lock().unwrap();
        if let Some(entry) = g.active_jobs.get_mut(vid) {
            entry.1 = done;
            entry.2 = total;
            sync_active_progress(&mut g);
        }
    }
    if last_paint.elapsed() >= std::time::Duration::from_millis(100) {
        *last_paint = std::time::Instant::now();
        ctx.request_repaint();
    }
}

fn download_stream_to_part(
    state: &Arc<(Mutex<DownloadQueueState>, Condvar)>,
    agent: &ureq::Agent,
    user_agent: &str,
    vid: &str,
    stream: &ytm::Stream,
    part_path: &Path,
    ctx: &egui::Context,
) -> Result<(), String> {
    let mut file =
        std::fs::File::create(part_path).map_err(|e| format!("Create file failed: {e}"))?;
    let mut buf = [0u8; 64 * 1024];
    let mut done = 0u64;
    let mut last_paint = std::time::Instant::now();
    let total = stream.len;

    update_job_progress(state, vid, 0, total, ctx, &mut last_paint);

    if total > 0 {
        while done < total {
            if state.0.lock().unwrap().cancelled {
                drop(file);
                let _ = std::fs::remove_file(part_path);
                return Err("Cancelled".to_owned());
            }
            let from = done;
            let to = (from + DL_RANGE_BYTES).min(total) - 1;
            let chunk_url = range_chunk_url(&stream.url, from, to);
            let resp = agent
                .get(&chunk_url)
                .set("User-Agent", user_agent)
                .call()
                .map_err(|e| {
                    let _ = std::fs::remove_file(part_path);
                    format!("Chunk request failed ({from}-{to}): {e}")
                })?;
            let mut reader = resp.into_reader();
            let mut chunk_read = 0u64;
            let expected_chunk = (to - from) + 1;
            while chunk_read < expected_chunk {
                if state.0.lock().unwrap().cancelled {
                    drop(file);
                    let _ = std::fs::remove_file(part_path);
                    return Err("Cancelled".to_owned());
                }
                let n = reader.read(&mut buf).map_err(|e| {
                    let _ = std::fs::remove_file(part_path);
                    format!("Read failed: {e}")
                })?;
                if n == 0 {
                    break;
                }
                file.write_all(&buf[..n]).map_err(|e| {
                    let _ = std::fs::remove_file(part_path);
                    format!("Write failed: {e}")
                })?;
                chunk_read += n as u64;
                done += n as u64;
                update_job_progress(state, vid, done, total, ctx, &mut last_paint);
            }
            if chunk_read == 0 {
                break;
            }
        }
    } else {
        let resp = agent
            .get(&stream.url)
            .set("User-Agent", user_agent)
            .call()
            .map_err(|e| {
                let _ = std::fs::remove_file(part_path);
                format!("Download request failed: {e}")
            })?;
        let mut reader = resp.into_reader();
        loop {
            if state.0.lock().unwrap().cancelled {
                drop(file);
                let _ = std::fs::remove_file(part_path);
                return Err("Cancelled".to_owned());
            }
            let n = reader.read(&mut buf).map_err(|e| {
                let _ = std::fs::remove_file(part_path);
                format!("Read failed: {e}")
            })?;
            if n == 0 {
                break;
            }
            file.write_all(&buf[..n]).map_err(|e| {
                let _ = std::fs::remove_file(part_path);
                format!("Write failed: {e}")
            })?;
            done += n as u64;
            update_job_progress(state, vid, done, total, ctx, &mut last_paint);
        }
    }

    file.flush().ok();
    drop(file);
    Ok(())
}

fn process_download_job(
    state: &Arc<(Mutex<DownloadQueueState>, Condvar)>,
    yt: &Arc<ytm::Client>,
    agent: &ureq::Agent,
    item: &Item,
    low_quality: bool,
    force_lrclib: bool,
    prefer_latin: bool,
    ctx: &egui::Context,
) -> Result<(), String> {
    let vid = &item.video_id;

    // If already offline, ensure art/lyrics are pinned and return.
    if is_track_offline(vid) {
        let existing_art = get_offline_track(vid).and_then(|t| t.art_path);
        if existing_art.is_none() && !item.thumb.is_empty() {
            if let Some(art) = download_and_pin_art(agent, vid, &item.thumb) {
                let mut idx = store().write().unwrap();
                if let Some(t) = idx.tracks.get_mut(vid) {
                    t.art_path = Some(art);
                    save_index(&idx);
                }
            }
        }
        return Ok(());
    }

    let mut target_audio_path: Option<PathBuf> = None;
    let mut ext = "opus".to_owned();
    let mut duration_secs = parse_item_duration_secs(&item.duration);

    // Zero-copy promotion if valid in stream cache (high quality only)
    if !low_quality {
        if let Some(cached) = cache::get_cached_track_path(vid) {
            ext = cached
                .extension()
                .and_then(|e| e.to_str())
                .unwrap_or("opus")
                .to_owned();
            let dest = get_offline_audio_dir().join(format!("{vid}.{ext}"));
            if std::fs::copy(&cached, &dest).is_ok() {
                let len = std::fs::metadata(&dest).map(|m| m.len()).unwrap_or(0);
                let mut last_paint = std::time::Instant::now();
                update_job_progress(state, vid, len, len, ctx, &mut last_paint);
                ctx.request_repaint();
                if duration_secs == 0 {
                    duration_secs = probe_audio_duration_secs(&dest, &ext);
                }
                target_audio_path = Some(dest);
            }
        }
    }

    // Otherwise download stream directly into offline/audio/ using un-throttled &range= chunks
    if target_audio_path.is_none() {
        if state.0.lock().unwrap().cancelled {
            return Err("Cancelled".to_owned());
        }
        let stream = yt.stream_with_quality(vid, low_quality)?;
        if duration_secs == 0 && stream.duration_ms > 0 {
            duration_secs = stream.duration_ms / 1000;
        }
        let player_ua = yt.player_agent();
        let candidates: Vec<&ytm::Stream> = match stream.fallback.as_deref() {
            Some(fb) => vec![&stream, fb],
            None => vec![&stream],
        };

        let mut last_err = String::from("Download failed");
        for cand in candidates {
            let cand_ext = if cand.opus { "opus" } else { "m4a" }.to_owned();
            let part_path = get_offline_audio_dir().join(format!("{vid}.{cand_ext}.part"));
            let dest_path = get_offline_audio_dir().join(format!("{vid}.{cand_ext}"));
            match download_stream_to_part(state, agent, &player_ua, vid, cand, &part_path, ctx) {
                Ok(()) => {
                    if cache::is_valid_track_file(&part_path) {
                        std::fs::rename(&part_path, &dest_path)
                            .map_err(|e| format!("Rename failed: {e}"))?;
                        ext = cand_ext;
                        target_audio_path = Some(dest_path);
                        break;
                    } else {
                        let _ = std::fs::remove_file(&part_path);
                        last_err = "Downloaded file failed validation".to_owned();
                    }
                }
                Err(e) => {
                    if e == "Cancelled" {
                        return Err(e);
                    }
                    if e.contains("403") {
                        yt.reset_player_visitor();
                    }
                    last_err = e;
                }
            }
        }
        if target_audio_path.is_none() {
            return Err(last_err);
        }
    }

    let audio_path = target_audio_path.ok_or_else(|| "Missing audio path".to_owned())?;
    let size_bytes = std::fs::metadata(&audio_path).map(|m| m.len()).unwrap_or(0);
    if state.0.lock().unwrap().cancelled {
        let _ = std::fs::remove_file(&audio_path);
        return Err("Cancelled".to_owned());
    }
    let art_path = download_and_pin_art(agent, vid, &item.thumb);
    if state.0.lock().unwrap().cancelled {
        let _ = std::fs::remove_file(&audio_path);
        if let Some(art) = &art_path {
            let _ = std::fs::remove_file(art);
        }
        return Err("Cancelled".to_owned());
    }

    let artist = if !item.artists.is_empty() {
        item.artists
            .iter()
            .map(|(n, _)| n.as_str())
            .collect::<Vec<_>>()
            .join(", ")
    } else {
        item.subtitle
            .split(" • ")
            .next()
            .unwrap_or("")
            .trim()
            .to_owned()
    };

    let track = OfflineTrack {
        id: vid.clone(),
        source: OfflineSource::Downloaded,
        title: item.title.clone(),
        artist,
        album: String::new(),
        duration_secs,
        duration_str: if !item.duration.is_empty() {
            item.duration.clone()
        } else {
            format_duration(duration_secs)
        },
        audio_path: audio_path.to_string_lossy().to_string(),
        art_path,
        art_url: item.thumb.clone(),
        ext,
        size_bytes,
        added_at: now_unix(),
        lyrics: None,
    };

    {
        let mut idx = store().write().unwrap();
        idx.tracks.insert(vid.clone(), track);
        // Also pin playlist art if any playlist references this track and lacks art_path
        let fallback_art = idx.tracks.get(vid).and_then(|t| t.art_path.clone());
        for pl in idx.playlists.values_mut() {
            if pl.art_path.is_none() && pl.track_ids.contains(vid) {
                if !pl.art_url.is_empty() {
                    pl.art_path = download_and_pin_art(agent, &pl.id, &pl.art_url)
                        .or_else(|| fallback_art.clone());
                } else {
                    pl.art_path = fallback_art.clone();
                }
            }
        }
        save_index(&idx);
    }

    // Fetch lyrics asynchronously so the download worker can immediately proceed to the next track
    if !is_offline_mode() {
        let yt_lyr = Arc::clone(yt);
        let item_lyr = item.clone();
        let vid_lyr = vid.clone();
        std::thread::spawn(move || {
            if is_offline_mode() {
                return;
            }
            if let Ok(Some(lyrics)) =
                yt_lyr.lyrics_with_prefs(&item_lyr, duration_secs, force_lrclib, prefer_latin)
            {
                let mut idx = store().write().unwrap();
                if let Some(t) = idx.tracks.get_mut(&vid_lyr) {
                    t.lyrics = Some(lyrics);
                    save_index(&idx);
                }
            }
        });
    }

    Ok(())
}

fn is_valid_flac_file(path: &Path) -> bool {
    let Ok(mut f) = std::fs::File::open(path) else {
        return false;
    };
    let Ok(meta) = f.metadata() else {
        return false;
    };
    if meta.len() < 4096 {
        return false;
    }
    let mut magic = [0u8; 4];
    std::io::Read::read_exact(&mut f, &mut magic).is_ok() && &magic == b"fLaC"
}

fn process_archive_flac_job(
    state: &Arc<(Mutex<DownloadQueueState>, Condvar)>,
    agent: &ureq::Agent,
    track: &crate::archive::ArchiveTrack,
    id: &str,
    ctx: &egui::Context,
) -> Result<(), String> {
    if is_track_offline(id) {
        return Ok(());
    }
    if state.0.lock().unwrap().cancelled {
        return Err("Cancelled".to_owned());
    }

    let safe_base: String = format!("{} - {}", track.artist, track.title)
        .chars()
        .map(|c| match c {
            '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|' => '_',
            _ => c,
        })
        .collect();
    let short_hash = id.strip_prefix("archive:").unwrap_or(id);
    let safe_name = format!("{} [{}]", safe_base.trim().trim_matches('.'), short_hash);
    let part_path = get_offline_flac_dir().join(format!("{safe_name}.flac.part"));
    let dest_path = get_offline_flac_dir().join(format!("{safe_name}.flac"));

    // Automatic resume if an interrupted .part file exists
    let mut done = std::fs::metadata(&part_path)
        .map(|m| m.len())
        .unwrap_or(0);
    let total = track.size_bytes;
    let mut last_paint = std::time::Instant::now();
    update_job_progress(state, id, done, total, ctx, &mut last_paint);

    let mut file = std::fs::OpenOptions::new()
        .create(true)
        .append(done > 0)
        .write(true)
        .open(&part_path)
        .map_err(|e| format!("Open FLAC part failed: {e}"))?;

    let mut buf = [0u8; 128 * 1024];
    if total > 0 && done < total {
        while done < total {
            if state.0.lock().unwrap().cancelled {
                return Err("Cancelled".to_owned());
            }
            let from = done;
            let to = (from + FLAC_RANGE_BYTES).min(total) - 1;
            let range_hdr = format!("bytes={from}-{to}");
            let resp = agent
                .get(&track.download_url)
                .set("Range", &range_hdr)
                .call()
                .map_err(|e| format!("FLAC chunk failed ({from}-{to}): {e}"))?;
            let status = resp.status();
            let mut reader = resp.into_reader();
            let mut read_this_chunk = 0u64;
            loop {
                if state.0.lock().unwrap().cancelled {
                    return Err("Cancelled".to_owned());
                }
                let n = reader
                    .read(&mut buf)
                    .map_err(|e| format!("FLAC read failed: {e}"))?;
                if n == 0 {
                    break;
                }
                file.write_all(&buf[..n])
                    .map_err(|e| format!("FLAC write failed: {e}"))?;
                read_this_chunk += n as u64;
                done += n as u64;
                update_job_progress(state, id, done, total, ctx, &mut last_paint);
            }
            // If server ignored Range (200 OK instead of 206), we got the whole file in one pass
            if status == 200 || read_this_chunk == 0 {
                break;
            }
        }
    } else if total == 0 {
        let resp = agent
            .get(&track.download_url)
            .call()
            .map_err(|e| format!("FLAC download failed: {e}"))?;
        let mut reader = resp.into_reader();
        loop {
            if state.0.lock().unwrap().cancelled {
                return Err("Cancelled".to_owned());
            }
            let n = reader
                .read(&mut buf)
                .map_err(|e| format!("FLAC read failed: {e}"))?;
            if n == 0 {
                break;
            }
            file.write_all(&buf[..n])
                .map_err(|e| format!("FLAC write failed: {e}"))?;
            done += n as u64;
            update_job_progress(state, id, done, total, ctx, &mut last_paint);
        }
    }

    file.flush().ok();
    drop(file);

    if !is_valid_flac_file(&part_path) {
        let _ = std::fs::remove_file(&part_path);
        return Err("Downloaded file is not a valid FLAC".to_owned());
    }
    std::fs::rename(&part_path, &dest_path).map_err(|e| format!("Rename FLAC failed: {e}"))?;

    let size_bytes = std::fs::metadata(&dest_path).map(|m| m.len()).unwrap_or(0);
    let probed_dur = probe_audio_duration_secs(&dest_path, "flac");
    let duration_secs = if probed_dur > 0 {
        probed_dur
    } else {
        track.duration_secs
    };
    let art_path = download_and_pin_art(agent, id, &track.thumb_url);

    let off_track = OfflineTrack {
        id: id.to_owned(),
        source: OfflineSource::ArchiveFlac,
        title: track.title.clone(),
        artist: track.artist.clone(),
        album: track.album.clone(),
        duration_secs,
        duration_str: format_duration(duration_secs),
        audio_path: dest_path.to_string_lossy().to_string(),
        art_path,
        art_url: track.thumb_url.clone(),
        ext: "flac".to_owned(),
        size_bytes,
        added_at: now_unix(),
        lyrics: None,
    };
    {
        let mut idx = store().write().unwrap();
        idx.tracks.insert(id.to_owned(), off_track);
        save_index(&idx);
    }
    Ok(())
}

fn parse_item_duration_secs(s: &str) -> u64 {
    let parts: Vec<u64> = s
        .trim()
        .split(':')
        .filter_map(|p| p.parse::<u64>().ok())
        .collect();
    match parts.as_slice() {
        [m, s] => m * 60 + s,
        [h, m, s] => h * 3600 + m * 60 + s,
        _ => 0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_format_and_parse_duration() {
        assert_eq!(format_duration(0), "");
        assert_eq!(format_duration(65), "1:05");
        assert_eq!(format_duration(3661), "1:01:01");
        assert_eq!(parse_item_duration_secs("3:45"), 225);
        assert_eq!(parse_item_duration_secs("1:02:03"), 3723);
    }

    #[test]
    fn test_supported_audio_extensions() {
        assert!(is_supported_audio_file(Path::new("song.mp3")));
        assert!(is_supported_audio_file(Path::new("song.FLAC")));
        assert!(is_supported_audio_file(Path::new("song.opus")));
        assert!(is_supported_audio_file(Path::new("song.ogg")));
        assert!(!is_supported_audio_file(Path::new("cover.jpg")));
    }

    #[test]
    fn test_range_chunk_url() {
        assert_eq!(
            range_chunk_url("https://rr1.googlevideo.com/videoplayback?id=abc", 0, 1023),
            "https://rr1.googlevideo.com/videoplayback?id=abc&range=0-1023"
        );
        assert_eq!(
            range_chunk_url("https://example.com/audio", 1024, 2047),
            "https://example.com/audio?range=1024-2047"
        );
    }
}
