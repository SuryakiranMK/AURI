use crate::auth;
use serde::de::{DeserializeSeed, Deserializer, IgnoredAny, MapAccess, SeqAccess, Visitor};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::HashSet;
use std::io::{BufReader, Read};
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const MUSIC_API: &str = "https://music.youtube.com/youtubei/v1/";
const MUSIC_VISITOR_API: &str = "https://music.youtube.com/youtubei/v1/visitor_id?prettyPrint=false";
const PLAYER_API: &str = "https://www.youtube.com/youtubei/v1/player?prettyPrint=false";
const VISITOR_API: &str = "https://www.youtube.com/youtubei/v1/visitor_id?prettyPrint=false";
const LANGUAGE: &str = "en";
const WEB_UA: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/140.0.0.0 Safari/537.36";
const REMIX_CLIENT_ID: &str = "67";
const BUNDLED_CLIENTS: &str = include_str!("../clients.json");
const LATEST_CLIENTS: &str = "https://raw.githubusercontent.com/SuryakiranMK/AURI/main/clients.json";
const CLIENTS_BYTES: u64 = 16 * 1024;
const CLIENTS_RETRY: Duration = Duration::from_secs(10 * 60);
const WATCH_API: &str = "https://www.youtube.com/youtubei/v1/next?prettyPrint=false";
const WEB_VERSION: &str = "2.20260707.00.00";
const MWEB_VERSION: &str = "2.20260708.05.00";
const MWEB_CLIENT_ID: &str = "2";
const MWEB_UA: &str = "Mozilla/5.0 (iPad; CPU OS 16_7_10 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/16.6 Mobile/15E148 Safari/604.1,gzip(gfe)";
const SONG_CARD_KEY: &str = "\"videoAttributeViewModel\"";
const COVER_HOST: &str = "googleusercontent.com";
const THUMB_WIDTH: u64 = 700;
const COVER_SIZE: &str = "=w544-h544-l90-rj";
pub const VIDEO_FRAME_HOST: &str = "i.ytimg.com";
pub const QUICK_PICKS: &str = "Quick picks";
const LISTED_FRAME_SIDE: u32 = 256;
const SHARP_FRAME: &str = "maxresdefault.jpg";
const LYRICS_TAB: &str = "MPLY";
const LYRICS_CLIENT: &str = "ANDROID_MUSIC";
const LYRICS_VERSION: &str = "7.21.50";
const LYRICS_CLIENT_ID: &str = "21";
const LYRICS_UA: &str = "com.google.android.apps.youtube.music/7.21.50 (Linux; U; Android 14) gzip";
const LRCLIB_API: &str = "https://lrclib.net/api/get";
const LRCLIB_SEARCH: &str = "https://lrclib.net/api/search";
const LRCLIB_UA: &str = concat!("AURI ", env!("CARGO_PKG_VERSION"), " (", env!("CARGO_PKG_REPOSITORY"), ")");
const LRCLIB_WAIT: Duration = Duration::from_secs(6);
const LRCLIB_SOURCE: &str = "Source: lrclib.net";
const LYRICS_PAUSE: &str = "♪";
const AAC_ITAG: u64 = 140;
const OPUS_ITAG: u64 = 251;
const RELATED_ITEMS: usize = 18;
const EXPLORE_ORDER: usize = 100;
const HOME_ORDER: usize = 200;
const PERSONAL_PAGES: usize = 3;
const LIKED_SONGS: &str = "VLLM";
const TRACK_PAGES: usize = 50;
const SESSION_REJECTED: &str = "YouTube did not accept this sign-in. Sign in again.";
const UNUSED_KEYS: [&str; 14] = [
    "counterpart",
    "menu",
    "thumbnailOverlay",
    "trackingParams",
    "clickTrackingParams",
    "loggingContext",
    "multiSelectCheckbox",
    "accessibility",
    "accessibilityData",
    "frameworkUpdates",
    "serviceTrackingParams",
    "buttons",
    "badges",
    "playerOverlays",
];

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Item {
    pub title: String,
    pub subtitle: String,
    pub extra: String,
    pub duration: String,
    pub thumb: String,
    pub video_id: String,
    pub browse_id: String,
    pub artist_id: String,
    pub album_id: String,
    pub is_artist: bool,
    #[serde(default)]
    pub artists: Vec<(String, String)>,
}

impl Item {
    pub fn is_song(&self) -> bool {
        !self.video_id.is_empty()
    }

    pub fn key(&self) -> &str {
        if self.is_song() { &self.video_id } else { &self.browse_id }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Layout {
    Cards,
    Compact,
    Tracks,
    Top,
}

#[derive(Clone, Debug)]
pub struct Section {
    pub title: String,
    pub layout: Layout,
    pub items: Vec<Item>,
}

#[derive(Clone, Debug, Default)]
pub struct Page {
    pub header: Option<Item>,
    pub sections: Vec<Section>,
    pub partial: bool,
}

impl Page {
    pub fn songs(&self) -> Vec<Item> {
        self.sections
            .iter()
            .flat_map(|s| &s.items)
            .filter(|i| i.is_song())
            .cloned()
            .collect()
    }
}

#[derive(Clone)]
pub struct Stream {
    pub url: String,
    pub len: u64,
    pub duration_ms: u64,
    pub opus: bool,
    pub loudness_db: Option<f64>,
    pub fallback: Option<Box<Stream>>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Lyrics {
    pub lines: Vec<(u64, String)>,
    pub synced: bool,
    pub source: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Account {
    pub name: String,
    pub photo: String,
    #[serde(default)]
    pub page: String,
}

#[derive(Deserialize, PartialEq)]
struct Clients {
    remix_version: String,
    player: PlayerClient,
}

#[derive(Deserialize, PartialEq)]
struct PlayerClient {
    id: String,
    user_agent: String,
    client: Value,
}

impl Clients {
    fn parse(json: &str) -> Option<Clients> {
        let clients: Clients = serde_json::from_str(json).ok()?;
        let named = |key: &str| clients.player.client[key].as_str().is_some_and(|value| !value.is_empty());
        let complete = named("clientName") && named("clientVersion");
        let filled = [&clients.remix_version, &clients.player.id, &clients.player.user_agent]
            .iter()
            .all(|value| !value.is_empty());
        (complete && filled).then_some(clients)
    }
}

pub struct Client {
    pub agent: ureq::Agent,
    visitor: Mutex<String>,
    player_visitor: Mutex<String>,
    session: Mutex<Option<String>>,
    page: Mutex<String>,
    expired: AtomicBool,
    clients: Mutex<Clients>,
    clients_checked: Mutex<Option<Instant>>,
    low_quality: AtomicBool,
}

impl Client {
    pub fn new(visitor: String) -> Self {
        let agent = ureq::AgentBuilder::new()
            .try_proxy_from_env(true)
            .timeout_connect(Duration::from_secs(10))
            .timeout_read(Duration::from_secs(30))
            .user_agent(WEB_UA)
            .build();
        Self {
            agent,
            visitor: Mutex::new(visitor),
            player_visitor: Mutex::new(String::new()),
            session: Mutex::new(None),
            page: Mutex::default(),
            expired: AtomicBool::new(false),
            clients: Mutex::new(Clients::parse(BUNDLED_CLIENTS).expect("the bundled clients.json should be complete")),
            clients_checked: Mutex::new(None),
            low_quality: AtomicBool::new(false),
        }
    }

    pub fn set_low_quality(&self, low: bool) {
        self.low_quality.store(low, std::sync::atomic::Ordering::Relaxed);
    }

    pub fn refresh_clients(&self) -> bool {
        let mut checked = self.clients_checked.lock().unwrap();
        if checked.is_some_and(|at| at.elapsed() < CLIENTS_RETRY) {
            return false;
        }
        *checked = Some(Instant::now());
        crate::log_info!("YTM", "Checking remote clients for updates from {LATEST_CLIENTS}...");
        let latest = self.agent.get(LATEST_CLIENTS).call().ok().and_then(|response| {
            let mut json = String::new();
            response.into_reader().take(CLIENTS_BYTES).read_to_string(&mut json).ok()?;
            Clients::parse(&json)
        });
        let mut clients = self.clients.lock().unwrap();
        match latest {
            Some(latest) if latest != *clients => {
                let name = latest.player.client["clientName"].as_str().unwrap_or("?");
                crate::log_info!("YTM", "Updated player client to latest remote version: {name}");
                *clients = latest;
                true
            }
            Some(_) => {
                crate::log_info!("YTM", "Remote clients are identical to current configuration");
                false
            }
            None => {
                crate::log_warn!("YTM", "Could not fetch remote clients from GitHub; keeping bundled fallback");
                false
            }
        }
    }

    pub fn player_agent(&self) -> String {
        self.clients.lock().unwrap().player.user_agent.clone()
    }

    pub fn reset_player_visitor(&self) {
        self.player_visitor.lock().unwrap().clear();
    }

    pub fn visitor(&self) -> String {
        self.visitor.lock().unwrap().clone()
    }

    pub fn set_session(&self, cookie: Option<String>) {
        *self.session.lock().unwrap() = cookie;
    }

    pub fn act_as(&self, page: &str) {
        *self.page.lock().unwrap() = page.to_owned();
    }

    pub fn signed_in(&self) -> bool {
        self.session.lock().unwrap().is_some()
    }

    pub fn take_expired(&self) -> bool {
        self.expired.swap(false, Relaxed)
    }

    pub fn sign_in(&self, cookie: String) -> Result<Account, String> {
        self.set_session(Some(cookie));
        self.act_as("");
        let account = self.account();
        if account.is_err() {
            self.set_session(None);
            self.expired.store(false, Relaxed);
        }
        account
    }

    fn account(&self) -> Result<Account, String> {
        let used = self.session.lock().unwrap().clone().unwrap_or_default();
        let response = self.music("account/account_menu", json!({}), &[])?;
        let Some(header) = find(&response, "activeAccountHeaderRenderer") else {
            self.end_session(&used);
            return Err(SESSION_REJECTED.to_owned());
        };
        Ok(Account {
            name: text(&header["accountName"]),
            photo: thumb(&header["accountPhoto"]),
            page: self.page.lock().unwrap().clone(),
        })
    }

    pub fn accounts(&self) -> Result<Vec<Account>, String> {
        let body = json!({
            "context": { "client": { "clientName": "WEB", "clientVersion": WEB_VERSION, "hl": LANGUAGE } },
            "requestType": "ACCOUNTS_LIST_REQUEST_TYPE_CHANNEL_SWITCHER",
            "callCircumstance": "SWITCHING_USERS_FULL",
        });
        Ok(channels(&self.music("account/accounts_list", body, &[])?))
    }

    fn end_session(&self, rejected: &str) {
        let mut session = self.session.lock().unwrap();
        if session.as_deref() == Some(rejected) {
            *session = None;
            self.expired.store(true, Relaxed);
        }
    }

    pub fn cover(&self, video_id: &str) -> Result<String, String> {
        let body = json!({
            "context": { "client": { "clientName": "MWEB", "clientVersion": MWEB_VERSION, "hl": LANGUAGE } },
            "videoId": video_id,
        });
        let request = self
            .agent
            .post(WATCH_API)
            .set("User-Agent", MWEB_UA)
            .set("X-YouTube-Client-Name", MWEB_CLIENT_ID)
            .set("X-YouTube-Client-Version", MWEB_VERSION);
        let watch_page = request
            .send_json(body)
            .map_err(describe)?
            .into_string()
            .map_err(|e| e.to_string())?;
        Ok(single_song_cover(&watch_page))
    }

    pub fn library(&self) -> Result<Vec<Item>, String> {
        let page = self.browse("FEmusic_liked_playlists", &|_| {})?;
        let saved: Vec<Item> = page
            .sections
            .into_iter()
            .flat_map(|section| section.items)
            .filter(|item| !item.is_song())
            .collect();
        if saved.is_empty() {
            self.account()?;
        }
        Ok(saved)
    }

    fn feed(&self, order: usize, pages: usize, emit: &(dyn Fn(usize, Vec<Section>) + Sync)) -> Result<(), String> {
        let mut response = self.music("browse", json!({ "browseId": "FEmusic_home" }), &[])?;
        let mut seen = HashSet::new();
        for step in 0..pages {
            let mut sections = parse_page(&response).sections;
            sections.retain(|section| seen.insert(section.title.clone()));
            emit(order + step, sections);
            let Some(token) = continuation(&response).filter(|_| step + 1 < pages) else {
                break;
            };
            response = self.more(&token)?;
        }
        Ok(())
    }

    fn more(&self, token: &str) -> Result<Value, String> {
        let params = [("ctoken", token), ("continuation", token), ("type", "next")];
        self.music("browse", json!({ "continuation": token }), &params)
    }

    pub fn liked(&self) -> Result<Vec<Item>, String> {
        let mut response = self.music("browse", json!({ "browseId": LIKED_SONGS }), &[])?;
        let mut token = tracks_continuation(&response);
        let mut songs = parse_page(&response).songs();
        for _ in 1..TRACK_PAGES {
            let Some(next) = token else { break };
            response = self.more(&next)?;
            songs.extend(parse_page(&response).songs());
            token = continuation(&response);
        }
        Ok(songs)
    }

    pub fn rate(&self, video_id: &str, liked: bool) -> Result<(), String> {
        let endpoint = if liked { "like/like" } else { "like/removelike" };
        self.music(endpoint, json!({ "target": { "videoId": video_id } }), &[]).map(drop)
    }

    pub fn home(&self, seeds: &[Item], emit: &(dyn Fn(usize, Vec<Section>) + Sync)) -> Result<(), String> {
        let (explore_order, home_order, pages) = if self.signed_in() {
            (HOME_ORDER, EXPLORE_ORDER, PERSONAL_PAGES)
        } else {
            (EXPLORE_ORDER, HOME_ORDER, 1)
        };
        std::thread::scope(|scope| {
            let related: Vec<_> = seeds
                .iter()
                .enumerate()
                .map(|(order, seed)| {
                    scope.spawn(move || {
                        let radio = self.radio(&seed.video_id)?;
                        let items: Vec<Item> = radio
                            .into_iter()
                            .filter(|item| item.video_id != seed.video_id)
                            .take(RELATED_ITEMS)
                            .collect();
                        if !items.is_empty() {
                            emit(
                                order,
                                vec![Section {
                                    title: format!("More like {}", seed.title),
                                    layout: Layout::Compact,
                                    items,
                                }],
                            );
                        }
                        Ok(())
                    })
                })
                .collect();
            let explore = scope.spawn(move || {
                self.browse("FEmusic_explore", &|_| {})
                    .map(|page| emit(explore_order, page.sections))
            });
            let home = self.feed(home_order, pages, emit);
            let finished = related.into_iter().chain([explore]).map(|task| task.join().unwrap()).chain([home]);
            let mut outcome = Err(String::new());
            for result in finished {
                if outcome.is_err() {
                    outcome = result;
                }
            }
            outcome
        })
    }

    pub fn browse(&self, browse_id: &str, progress: &dyn Fn(&Page)) -> Result<Page, String> {
        let response = self.music("browse", json!({ "browseId": browse_id }), &[])?;
        let mut token = tracks_continuation(&response);
        let mut page = parse_page(&response);
        if let Some(header) = &mut page.header {
            header.browse_id = browse_id.to_owned();
            header.is_artist = browse_id.starts_with("UC");
        }
        let tracks = page.sections.iter().position(|section| section.layout == Layout::Tracks);
        for _ in 1..TRACK_PAGES {
            let (Some(next), Some(at)) = (token.take(), tracks) else { break };
            page.partial = true;
            inherit_header(&mut page);
            progress(&page);
            let Ok(response) = self.more(&next) else { break };
            page.sections[at].items.extend(parse_page(&response).songs());
            token = continuation(&response);
        }
        page.partial = false;
        inherit_header(&mut page);
        Ok(page)
    }

    pub fn search(&self, query: &str) -> Result<Page, String> {
        let response = self.music("search", json!({ "query": query }), &[])?;
        let mut page = parse_page(&response);
        page.header = None;
        for section in page.sections.iter_mut().filter(|section| section.title.is_empty()) {
            section.title = "Results".to_owned();
        }
        Ok(page)
    }

    /// Instant search suggestions from the lightweight autocomplete endpoint.
    pub fn suggestions(&self, query: &str) -> Result<Vec<String>, String> {
        let response = self.music("music/get_search_suggestions", json!({ "input": query }), &[])?;
        let mut list = Vec::new();
        collect_suggestions(&response, &mut list);
        list.truncate(8);
        Ok(list)
    }

    pub fn radio(&self, video_id: &str) -> Result<Vec<Item>, String> {
        let body = json!({
            "videoId": video_id,
            "playlistId": format!("RDAMVM{video_id}"),
            "isAudioOnly": true,
        });
        Ok(parse_page(&self.music("next", body, &[])?).songs())
    }

    /// Fetches lyrics with optional preference for LRCLIB over YouTube and Latin-script synced candidates.
    pub fn lyrics_with_prefs(
        &self,
        song: &Item,
        seconds: u64,
        force_lrclib: bool,
        prefer_latin: bool,
    ) -> Result<Option<Lyrics>, String> {
        if force_lrclib {
            if let Some(found) = self.lrclib_lyrics(song, seconds, prefer_latin) {
                return Ok(Some(found));
            }
            return self.youtube_lyrics(&song.video_id);
        }
        let known = self.youtube_lyrics(&song.video_id);
        if matches!(&known, Ok(Some(lyrics)) if lyrics.synced && (!prefer_latin || is_lyrics_latin(lyrics))) {
            return known;
        }
        match self.lrclib_lyrics(song, seconds, prefer_latin) {
            Some(found) if found.synced || !matches!(known, Ok(Some(_))) => Ok(Some(found)),
            _ => known,
        }
    }

    fn lrclib_lyrics(&self, song: &Item, seconds: u64, prefer_latin: bool) -> Option<Lyrics> {
        let mut seconds = if seconds > 0 {
            seconds
        } else {
            parse_duration_secs(&song.duration).unwrap_or(0)
        };
        if seconds == 0 {
            seconds = self.stream(&song.video_id).ok().map_or(0, |s| s.duration_ms / 1000);
        }
        let raw_artist = song
            .artists
            .first()
            .map(|(name, _)| name.as_str())
            .or_else(|| {
                song.subtitle
                    .split(" • ")
                    .map(str::trim)
                    .find(|part| !part.is_empty() && !matches!(*part, "Video" | "Song" | "Single" | "Album" | "EP"))
            })
            .unwrap_or_default();
        let (clean_name, _) = clean_title(&song.title);
        let track_raw = if clean_name.is_empty() { song.title.as_str() } else { clean_name.as_str() };
        let core_track = strip_title_decorators(track_raw);
        let artist = clean_artist_name(raw_artist);

        if seconds > 0 && !artist.is_empty() {
            for title_cand in [track_raw, core_track].into_iter().filter(|t| !t.is_empty()) {
                let request = self
                    .agent
                    .get(LRCLIB_API)
                    .set("User-Agent", LRCLIB_UA)
                    .timeout(LRCLIB_WAIT)
                    .query("track_name", title_cand)
                    .query("artist_name", artist)
                    .query("duration", &seconds.to_string());
                let exact = request.clone().call().or_else(|refused| match refused {
                    ureq::Error::Status(500.., _) => request.call(),
                    other => Err(other),
                });
                if let Some(parsed) = exact.ok().and_then(|r| r.into_json::<Value>().ok()).and_then(|v| lrclib_lyrics(&v))
                {
                    if parsed.synced && (!prefer_latin || is_lyrics_latin(&parsed)) {
                        return Some(parsed);
                    }
                }
            }
        }

        let title_key = core_track.to_lowercase();
        let artist_key = artist.to_lowercase();
        let mut all_candidates: Vec<Value> = Vec::new();
        let query_variants: [(&str, String, Option<&str>); 3] = [
            ("track_name", track_raw.to_owned(), (!artist.is_empty()).then_some(artist)),
            ("q", format!("{core_track} {artist}").trim().to_owned(), None),
            ("q", core_track.to_owned(), None),
        ];

        for (param, value, artist_opt) in query_variants {
            if value.is_empty() {
                continue;
            }
            let mut req = self
                .agent
                .get(LRCLIB_SEARCH)
                .set("User-Agent", LRCLIB_UA)
                .timeout(LRCLIB_WAIT)
                .query(param, &value);
            if let Some(a) = artist_opt {
                req = req.query("artist_name", a);
            }
            if let Some(list) = req
                .call()
                .ok()
                .and_then(|r| r.into_json::<Value>().ok())
                .and_then(|v| v.as_array().cloned())
            {
                all_candidates.extend(list);
                let has_strong_sync = all_candidates.iter().any(|c| {
                    c["syncedLyrics"].as_str().is_some_and(|s| !s.trim().is_empty())
                        && (!prefer_latin
                            || c["syncedLyrics"].as_str().is_some_and(is_mostly_latin))
                });
                if has_strong_sync {
                    break;
                }
            }
        }

        all_candidates
            .iter()
            .filter_map(|cand| {
                let lyr = lrclib_lyrics(cand)?;
                let cand_dur = cand["duration"].as_f64().unwrap_or(seconds as f64).round() as u64;
                let diff = if seconds > 0 { cand_dur.abs_diff(seconds) } else { 0 };
                let cand_track = cand["trackName"].as_str().unwrap_or_default().to_lowercase();
                let cand_artist = cand["artistName"].as_str().unwrap_or_default().to_lowercase();
                let track_mismatch = !title_key.is_empty() && !cand_track.contains(&title_key) && !title_key.contains(&cand_track);
                let artist_mismatch = !artist_key.is_empty() && !cand_artist.contains(&artist_key) && !artist_key.contains(&cand_artist);
                let latin_bonus = if prefer_latin && is_lyrics_latin(&lyr) { 0 } else if prefer_latin { 25 } else { 0 };
                let dur_penalty = if diff > 35 { 5_000 + diff } else { diff };
                let rank = (!lyr.synced as u64) * 100_000
                    + (track_mismatch as u64) * 2_000
                    + (artist_mismatch as u64) * 300
                    + dur_penalty
                    + latin_bonus;
                Some((rank, lyr))
            })
            .min_by_key(|(rank, _)| *rank)
            .map(|(_, lyr)| lyr)
    }

    fn youtube_lyrics(&self, video_id: &str) -> Result<Option<Lyrics>, String> {
        let watch = self.music("next", json!({ "videoId": video_id }), &[])?;
        let tabs = find(&watch, "tabs").and_then(Value::as_array);
        let Some(id) = tabs
            .into_iter()
            .flatten()
            .map(|tab| &tab["tabRenderer"])
            .filter(|tab| tab["unselectable"] != true)
            .filter_map(|tab| tab.pointer("/endpoint/browseEndpoint/browseId")?.as_str())
            .find(|id| id.starts_with(LYRICS_TAB))
        else {
            return Ok(None);
        };
        let body = json!({
            "context": { "client": { "clientName": LYRICS_CLIENT, "clientVersion": LYRICS_VERSION, "hl": LANGUAGE } },
            "browseId": id,
        });
        let request = self
            .agent
            .post(&format!("{MUSIC_API}browse?prettyPrint=false"))
            .set("User-Agent", LYRICS_UA)
            .set("X-YouTube-Client-Name", LYRICS_CLIENT_ID)
            .set("X-YouTube-Client-Version", LYRICS_VERSION);
        if let Some(timed) = send(request, body).ok().as_ref().and_then(timed_lyrics) {
            return Ok(Some(timed));
        }
        Ok(plain_lyrics(&self.music("browse", json!({ "browseId": id }), &[])?))
    }

    pub fn stream(&self, video_id: &str) -> Result<Stream, String> {
        let low = self.low_quality.load(std::sync::atomic::Ordering::Relaxed);
        self.stream_with_quality(video_id, low)
    }

    pub fn stream_with_quality(&self, video_id: &str, low: bool) -> Result<Stream, String> {
        crate::log_stream!("YTM", "Resolving stream for video_id={video_id} (low_quality={low})");
        let mut response = self.player(video_id)?;
        if audio_with_quality(&response, low).is_none() {
            crate::log_warn!("YTM", "No audio stream returned with current player visitor data for {video_id}. Resetting player visitor...");
            self.reset_player_visitor();
            response = self.player(video_id)?;
        }
        if audio_with_quality(&response, low).is_none() && self.refresh_clients() {
            crate::log_warn!("YTM", "Retrying player API after remote client refresh for {video_id}...");
            response = self.player(video_id)?;
        }
        match audio_with_quality(&response, low) {
            Some(stream) => {
                crate::log_stream!(
                    "YTM",
                    "Resolved audio stream for {video_id}: len={} bytes, opus={}",
                    stream.len,
                    stream.opus
                );
                Ok(stream)
            }
            None => {
                let status = &response["playabilityStatus"];
                let status_str = status["status"].as_str().unwrap_or("UNKNOWN");
                let reason = status["reason"].as_str().unwrap_or("No reason provided");
                crate::log_error!(
                    "YTM",
                    "Audio stream resolution failed for {video_id}: playabilityStatus={status_str}, reason={reason}"
                );
                let err_msg = if playable(&response) {
                    "No compatible audio stream found in YouTube response".to_string()
                } else {
                    format!("{status_str}: {reason}")
                };
                Err(err_msg)
            }
        }
    }

    fn player(&self, video_id: &str) -> Result<Value, String> {
        let visitor = self.ensure_player_visitor()?;
        let (mut client, id, user_agent) = {
            let player = &self.clients.lock().unwrap().player;
            (player.client.clone(), player.id.clone(), player.user_agent.clone())
        };
        let client_name = client["clientName"].as_str().unwrap_or("?");
        let version = client["clientVersion"].as_str().unwrap_or_default().to_owned();
        crate::log_stream!("YTM", "Requesting player API for {video_id} with client={client_name} v={version} id={id}");
        client["hl"] = LANGUAGE.into();
        client["visitorData"] = visitor.as_str().into();
        let body = json!({
            "context": { "client": client },
            "videoId": video_id,
            "contentCheckOk": true,
            "racyCheckOk": true,
        });
        let request = self
            .agent
            .post(PLAYER_API)
            .set("User-Agent", &user_agent)
            .set("X-YouTube-Client-Name", &id)
            .set("X-YouTube-Client-Version", &version)
            .set("X-Goog-Visitor-Id", &visitor);
        let response_val = match request.send_json(body) {
            Ok(response) => read(response)?,
            Err(ureq::Error::Status(code, _)) => {
                return Ok(json!({ "playabilityStatus": { "reason": format!("YouTube answered with HTTP {code}") } }));
            }
            Err(error) => return Err(describe(error)),
        };
        self.update_player_visitor(&response_val);
        Ok(response_val)
    }

    fn update_visitor(&self, response: &Value) {
        if let Some(visitor) = response["responseContext"]["visitorData"].as_str() {
            if !visitor.is_empty() {
                let mut known = self.visitor.lock().unwrap();
                if *known != visitor {
                    crate::log_info!("YTM", "Updated visitorData token from YouTube responseContext");
                    *known = visitor.to_owned();
                }
            }
        }
    }

    fn update_player_visitor(&self, response: &Value) {
        if let Some(visitor) = response["responseContext"]["visitorData"].as_str() {
            if !visitor.is_empty() {
                let mut known = self.player_visitor.lock().unwrap();
                if *known != visitor {
                    *known = visitor.to_owned();
                }
            }
        }
    }

    fn ensure_player_visitor(&self) -> Result<String, String> {
        let known = self.player_visitor.lock().unwrap().clone();
        if !known.is_empty() {
            return Ok(known);
        }
        let version = self.clients.lock().unwrap().remix_version.clone();
        let body = json!({
            "context": {
                "client": {
                    "clientName": "WEB_REMIX",
                    "clientVersion": version,
                    "hl": LANGUAGE
                }
            }
        });
        let response = send(self.agent.post(MUSIC_VISITOR_API), body)?;
        let visitor = response["responseContext"]["visitorData"]
            .as_str()
            .ok_or("YouTube Music did not issue a visitor id")?
            .to_owned();
        *self.player_visitor.lock().unwrap() = visitor.clone();
        Ok(visitor)
    }

    #[allow(dead_code)]
    fn ensure_visitor(&self) -> Result<String, String> {
        let known = self.visitor();
        if !known.is_empty() {
            return Ok(known);
        }
        let body = json!({ "context": { "client": { "clientName": "WEB", "clientVersion": WEB_VERSION, "hl": LANGUAGE } } });
        let response = send(self.agent.post(VISITOR_API), body)?;
        let visitor = response["responseContext"]["visitorData"]
            .as_str()
            .ok_or("YouTube did not issue a visitor id")?
            .to_owned();
        *self.visitor.lock().unwrap() = visitor.clone();
        Ok(visitor)
    }

    fn music(&self, endpoint: &str, mut body: Value, params: &[(&str, &str)]) -> Result<Value, String> {
        let version = self.clients.lock().unwrap().remix_version.clone();
        let client = match body["context"]["client"].take() {
            Value::Null => json!({ "clientName": "WEB_REMIX", "clientVersion": version, "hl": LANGUAGE }),
            chosen => chosen,
        };
        body["context"] = json!({ "client": client });
        let page = self.page.lock().unwrap().clone();
        if !page.is_empty() {
            body["context"]["user"] = json!({ "onBehalfOfUser": page });
        }
        let mut request = self
            .agent
            .post(&format!("{MUSIC_API}{endpoint}?prettyPrint=false"))
            .set("Origin", auth::ORIGIN)
            .set("X-YouTube-Client-Name", REMIX_CLIENT_ID)
            .set("X-YouTube-Client-Version", &version);
        for (name, value) in params {
            request = request.query(name, value);
        }
        let cookie = self.session.lock().unwrap().clone();
        if let Some(cookie) = &cookie {
            let now = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |elapsed| elapsed.as_secs());
            let signature = auth::authorization(cookie, now).unwrap_or_default();
            request = request
                .set("Cookie", cookie)
                .set("Authorization", &signature)
                .set("X-Origin", auth::ORIGIN)
                .set("X-Goog-AuthUser", "0");
        }
        let response = match request.send_json(body) {
            Ok(response) => read(response)?,
            Err(ureq::Error::Status(401, _)) if cookie.is_some() => {
                self.end_session(&cookie.unwrap_or_default());
                return Err(SESSION_REJECTED.to_owned());
            }
            Err(error) => return Err(describe(error)),
        };
        self.update_visitor(&response);
        Ok(response)
    }
}

fn send(request: ureq::Request, body: Value) -> Result<Value, String> {
    read(request.send_json(body).map_err(describe)?)
}

fn read(response: ureq::Response) -> Result<Value, String> {
    let reader = BufReader::new(response.into_reader());
    Lean.deserialize(&mut serde_json::Deserializer::from_reader(reader))
        .map_err(|e| e.to_string())
}

fn find<'a>(node: &'a Value, key: &str) -> Option<&'a Value> {
    match node {
        Value::Array(list) => list.iter().find_map(|child| find(child, key)),
        Value::Object(map) => map.get(key).or_else(|| map.values().find_map(|child| find(child, key))),
        _ => None,
    }
}

/// Walks a search-suggestions response for suggestion strings. The endpoint
/// has two shapes (a plain string array and a rendered-parts object), so the
/// parser stays lenient and only descends the keys it knows.
fn collect_suggestions(value: &Value, out: &mut Vec<String>) {
    const KEYS: [&str; 5] = ["suggestions", "searchSuggestionsPartRendered", "contents", "query", "text"];
    match value {
        Value::Array(list) => {
            for item in list {
                collect_suggestions(item, out);
            }
        }
        Value::Object(map) => {
            for (key, item) in map {
                if KEYS.contains(&key.as_str()) {
                    collect_suggestions(item, out);
                }
            }
        }
        Value::String(text) => {
            if !text.is_empty() && out.len() < 8 && !out.iter().any(|known| known == text) {
                out.push(text.clone());
            }
        }
        _ => {}
    }
}

fn channels(response: &Value) -> Vec<Account> {
    let mut found = Vec::new();
    let mut pending = vec![response];
    while let Some(node) = pending.pop() {
        match node {
            Value::Array(list) => pending.extend(list.iter().rev()),
            Value::Object(map) if map.contains_key("accountName") => {
                let datasync = find(node, "datasyncIdToken").and_then(|token| token["datasyncIdToken"].as_str());
                let Some((first, owner)) = datasync.and_then(|token| token.split_once("||")) else {
                    continue;
                };
                found.push(Account {
                    name: node["accountName"]["simpleText"]
                        .as_str()
                        .map_or_else(|| text(&node["accountName"]), str::to_owned),
                    photo: thumb(&node["accountPhoto"]),
                    page: if owner.is_empty() { String::new() } else { first.to_owned() },
                });
            }
            Value::Object(map) => pending.extend(map.values().rev()),
            _ => {}
        }
    }
    found
}

fn timed_lyrics(response: &Value) -> Option<Lyrics> {
    let cues = find(response, "timedLyricsData")?.as_array()?;
    let mut lines: Vec<(u64, String)> = cues
        .iter()
        .filter_map(|cue| {
            let start = cue.pointer("/cueRange/startTimeMilliseconds")?.as_str()?.parse().ok()?;
            Some((start, cue["lyricLine"].as_str()?.to_owned()))
        })
        .collect();
    lines.sort_by_key(|(start, _)| *start);
    let source = find(response, "sourceMessage").and_then(Value::as_str).unwrap_or_default();
    (!lines.is_empty()).then(|| Lyrics {
        lines,
        synced: true,
        source: source.to_owned(),
    })
}

fn parse_lrc_stamp(stamp: &str) -> Option<u64> {
    let (minutes, rest) = stamp.split_once(':')?;
    let minutes = minutes.trim().parse::<u64>().ok()?;
    let secs = if let Some((s, frac)) = rest.trim().split_once(':') {
        let base = s.parse::<u64>().ok()? as f64;
        let frac_ms = format!("0.{frac}").parse::<f64>().ok()?;
        base + frac_ms
    } else {
        rest.trim().parse::<f64>().ok()?
    };
    Some(minutes * 60_000 + (secs * 1000.0).round() as u64)
}

fn lrclib_lyrics(found: &Value) -> Option<Lyrics> {
    let mut lines: Vec<(u64, String)> = Vec::new();
    for raw in found["syncedLyrics"].as_str().unwrap_or_default().lines() {
        let mut rest = raw.trim();
        let mut stamps = Vec::new();
        while let Some(after_open) = rest.strip_prefix('[') {
            let Some((tag, rem)) = after_open.split_once(']') else { break };
            let Some(ms) = parse_lrc_stamp(tag) else {
                stamps.clear();
                break;
            };
            stamps.push(ms);
            rest = rem.trim_start();
        }
        if stamps.is_empty() {
            continue;
        }
        let text = if rest.is_empty() { LYRICS_PAUSE } else { rest };
        for start in stamps {
            lines.push((start, text.to_owned()));
        }
    }
    let synced = !lines.is_empty();
    if synced {
        lines.sort_by_key(|(start, _)| *start);
    } else {
        let plain = found["plainLyrics"].as_str().unwrap_or_default();
        lines = plain.lines().map(|line| (0, line.trim().to_owned())).collect();
    }
    (!lines.is_empty()).then(|| Lyrics {
        lines,
        synced,
        source: LRCLIB_SOURCE.to_owned(),
    })
}

/// Parses a `m:ss` or `h:mm:ss` duration string into total seconds.
pub fn parse_duration_secs(text: &str) -> Option<u64> {
    let mut total = 0u64;
    let mut parts = 0usize;
    for part in text.trim().split(':') {
        total = total.checked_mul(60)?.checked_add(part.trim().parse::<u64>().ok()?)?;
        parts += 1;
    }
    (parts >= 2).then_some(total)
}

fn strip_title_decorators(title: &str) -> &str {
    let title = title.trim();
    let cut = [" | ", " - From ", " - from ", " • "]
        .into_iter()
        .filter_map(|sep| title.find(sep))
        .min();
    cut.map_or(title, |idx| title[..idx].trim())
}

fn clean_artist_name(raw: &str) -> &str {
    let first = raw.split([',', '&', '•']).next().unwrap_or(raw).trim();
    first.strip_suffix("- Topic").or_else(|| first.strip_suffix("VEVO")).unwrap_or(first).trim()
}

/// Returns `true` when most alphabetic characters in `text` belong to the Latin script.
pub fn is_mostly_latin(text: &str) -> bool {
    let mut alpha = 0usize;
    let mut latin = 0usize;
    for ch in text.chars().filter(|c| c.is_alphabetic()) {
        alpha += 1;
        if ch.is_ascii_alphabetic() || ('\u{00C0}'..='\u{024F}').contains(&ch) {
            latin += 1;
        }
    }
    alpha == 0 || latin * 5 >= alpha * 4
}

fn is_lyrics_latin(lyrics: &Lyrics) -> bool {
    let mut total = 0usize;
    let mut latin = 0usize;
    for (_, line) in lyrics.lines.iter().take(12) {
        if line == LYRICS_PAUSE || line.is_empty() {
            continue;
        }
        total += 1;
        if is_mostly_latin(line) {
            latin += 1;
        }
    }
    total == 0 || latin * 2 >= total
}

/// Converts non-Latin scripts into readable phonetic English/Latin characters without translating meaning.
pub fn romanize_line(text: &str) -> String {
    if text.is_ascii() || is_mostly_latin(text) {
        return text.to_owned();
    }
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len() + 16);
    let mut i = 0;
    while i < chars.len() {
        let ch = chars[i];
        if let Some(syllable) = romanize_hangul(ch) {
            out.push_str(&syllable);
            i += 1;
        } else if is_kana(ch) {
            let next = chars.get(i + 1).copied();
            let (rom, step) = romanize_kana(ch, next);
            if rom == "\u{0001}" {
                // Small tsu (geminate following consonant)
                if let Some((next_rom, _)) = next.map(|n| romanize_kana(n, chars.get(i + 2).copied())) {
                    if let Some(first) = next_rom.chars().find(|c| c.is_ascii_alphabetic()) {
                        out.push(first);
                    }
                }
            } else {
                out.push_str(&rom);
            }
            i += step;
        } else if let Some((rom, step)) = try_romanize_indic(&chars, i) {
            out.push_str(&rom);
            i += step;
        } else if let Some(rom) = romanize_cyrillic(ch) {
            out.push_str(rom);
            i += 1;
        } else if let Some(rom) = romanize_arabic(ch) {
            out.push_str(rom);
            i += 1;
        } else {
            out.push(ch);
            i += 1;
        }
    }
    out
}

fn romanize_hangul(ch: char) -> Option<String> {
    let code = ch as u32;
    if !(0xAC00..=0xD7A3).contains(&code) {
        return None;
    }
    const INITIALS: [&str; 19] = [
        "g", "kk", "n", "d", "tt", "r", "m", "b", "pp", "s", "ss", "", "j", "jj", "ch", "k", "t", "p", "h",
    ];
    const MEDIALS: [&str; 21] = [
        "a", "ae", "ya", "yae", "eo", "e", "yeo", "ye", "o", "wa", "wae", "oe", "yo", "u", "wo", "we", "wi",
        "yu", "eu", "ui", "i",
    ];
    const FINALS: [&str; 28] = [
        "", "k", "k", "k", "n", "n", "n", "t", "l", "l", "l", "l", "l", "l", "l", "l", "m", "p", "p", "t",
        "t", "ng", "t", "t", "k", "t", "p", "t",
    ];
    let s = (code - 0xAC00) as usize;
    let l = s / 588;
    let v = (s % 588) / 28;
    let t = s % 28;
    Some(format!("{}{}{}", INITIALS[l], MEDIALS[v], FINALS[t]))
}

fn is_kana(ch: char) -> bool {
    ('\u{3040}'..='\u{30FF}').contains(&ch)
}

fn to_hiragana(ch: char) -> char {
    let u = ch as u32;
    if (0x30A1..=0x30F6).contains(&u) {
        char::from_u32(u - 0x60).unwrap_or(ch)
    } else {
        ch
    }
}

fn romanize_kana(ch: char, next: Option<char>) -> (String, usize) {
    if ch == 'ー' {
        return ("-".to_owned(), 1);
    }
    let h = to_hiragana(ch);
    if h == 'っ' {
        return ("\u{0001}".to_owned(), 1);
    }
    if let Some(n) = next.map(to_hiragana) {
        let diag = match (h, n) {
            ('き', 'ゃ') => Some("kya"), ('き', 'ゅ') => Some("kyu"), ('き', 'ょ') => Some("kyo"),
            ('し', 'ゃ') => Some("sha"), ('し', 'ゅ') => Some("shu"), ('し', 'ょ') => Some("sho"),
            ('ち', 'ゃ') => Some("cha"), ('ち', 'ゅ') => Some("chu"), ('ち', 'ょ') => Some("cho"),
            ('に', 'ゃ') => Some("nya"), ('に', 'ゅ') => Some("nyu"), ('に', 'ょ') => Some("nyo"),
            ('ひ', 'ゃ') => Some("hya"), ('ひ', 'ゅ') => Some("hyu"), ('ひ', 'ょ') => Some("hyo"),
            ('み', 'ゃ') => Some("mya"), ('み', 'ゅ') => Some("myu"), ('み', 'ょ') => Some("myo"),
            ('り', 'ゃ') => Some("rya"), ('り', 'ゅ') => Some("ryu"), ('り', 'ょ') => Some("ryo"),
            ('ぎ', 'ゃ') => Some("gya"), ('ぎ', 'ゅ') => Some("gyu"), ('ぎ', 'ょ') => Some("gyo"),
            ('じ', 'ゃ') => Some("ja"),  ('じ', 'ゅ') => Some("ju"),  ('じ', 'ょ') => Some("jo"),
            ('び', 'ゃ') => Some("bya"), ('び', 'ゅ') => Some("byu"), ('び', 'ょ') => Some("byo"),
            ('ぴ', 'ゃ') => Some("pya"), ('ぴ', 'ゅ') => Some("pyu"), ('ぴ', 'ょ') => Some("pyo"),
            _ => None,
        };
        if let Some(d) = diag {
            return (d.to_owned(), 2);
        }
    }
    let single = match h {
        'あ' | 'ぁ' => "a", 'い' | 'ぃ' => "i", 'う' | 'ぅ' => "u", 'え' | 'ぇ' => "e", 'お' | 'ぉ' => "o",
        'か' => "ka", 'き' => "ki", 'く' => "ku", 'け' => "ke", 'こ' => "ko",
        'さ' => "sa", 'し' => "shi", 'す' => "su", 'せ' => "se", 'そ' => "so",
        'た' => "ta", 'ち' => "chi", 'つ' => "tsu", 'て' => "te", 'と' => "to",
        'な' => "na", 'に' => "ni", 'ぬ' => "nu", 'ね' => "ne", 'の' => "no",
        'は' => "ha", 'ひ' => "hi", 'ふ' => "fu", 'へ' => "he", 'ほ' => "ho",
        'ま' => "ma", 'み' => "mi", 'む' => "mu", 'め' => "me", 'も' => "mo",
        'や' | 'ゃ' => "ya", 'ゆ' | 'ゅ' => "yu", 'よ' | 'ょ' => "yo",
        'ら' => "ra", 'り' => "ri", 'る' => "ru", 'れ' => "re", 'ろ' => "ro",
        'わ' | 'ゎ' => "wa", 'を' => "wo", 'ん' => "n",
        'が' => "ga", 'ぎ' => "gi", 'ぐ' => "gu", 'げ' => "ge", 'ご' => "go",
        'ざ' => "za", 'じ' => "ji", 'ず' => "zu", 'ぜ' => "ze", 'ぞ' => "zo",
        'だ' => "da", 'ぢ' => "ji", 'づ' => "zu", 'で' => "de", 'ど' => "do",
        'ば' => "ba", 'び' => "bi", 'ぶ' => "bu", 'べ' => "be", 'ぼ' => "bo",
        'ぱ' => "pa", 'ぴ' => "pi", 'ぷ' => "pu", 'ぺ' => "pe", 'ぽ' => "po",
        '・' => " ", '　' => " ",
        _ => "",
    };
    if single.is_empty() {
        (ch.to_string(), 1)
    } else {
        (single.to_owned(), 1)
    }
}

/// Maps all 8 major Indic Unicode blocks using their shared phonetic offset layout (U+0900..U+0D7F).
fn try_romanize_indic(chars: &[char], idx: usize) -> Option<(String, usize)> {
    let ch = chars[idx];
    let code = ch as u32;
    let base = match code {
        0x0900..=0x097F => 0x0900, // Devanagari (Hindi/Marathi)
        0x0980..=0x09FF => 0x0980, // Bengali
        0x0A00..=0x0A7F => 0x0A00, // Gurmukhi (Punjabi)
        0x0A80..=0x0AFF => 0x0A80, // Gujarati
        0x0B80..=0x0BFF => 0x0B80, // Tamil
        0x0C00..=0x0C7F => 0x0C00, // Telugu
        0x0C80..=0x0CFF => 0x0C80, // Kannada
        0x0D00..=0x0D7F => 0x0D00, // Malayalam
        _ => return None,
    };
    let off = code - base;
    let next = chars.get(idx + 1).copied();
    let next_off = next.and_then(|n| (n as u32).checked_sub(base)).filter(|&o| o < 0x80);

    // Anusvara / Visarga / Chandrabindu / Nukta
    match off {
        0x01..=0x02 => return Some(("n".to_owned(), 1)),
        0x03 => return Some(("h".to_owned(), 1)),
        0x3C => return Some((String::new(), 1)), // Nukta modifier
        0x4D => return Some((String::new(), 1)), // Stray virama
        _ => {}
    }
    // Independent vowels (0x05..=0x14)
    if let Some(v) = indic_independent_vowel(off) {
        return Some((v.to_owned(), 1));
    }
    // Vowel signs / matras (0x3E..=0x4C)
    if let Some(m) = indic_matra(off) {
        return Some((m.to_owned(), 1));
    }
    // Consonants (0x15..=0x39)
    if let Some(mut cons) = indic_consonant(off, base) {
        let mut step = 1;
        // Absorb Gurmukhi/Devanagari Nukta dot if present right after consonant
        if next_off == Some(0x3C) {
            cons = match cons {
                "k" | "kh" => "kh",
                "g" => "gh",
                "j" => "z",
                "d" | "dd" => "r",
                "dh" => "rh",
                "ph" => "f",
                other => other,
            };
            step = 2;
        }
        let after = chars.get(idx + step).copied();
        let after_off = after.and_then(|a| (a as u32).checked_sub(base)).filter(|&o| o < 0x80);
        if after_off == Some(0x4D) {
            // Virama suppresses inherent 'a'
            return Some((cons.to_owned(), step + 1));
        }
        if let Some(matra) = after_off.and_then(indic_matra) {
            return Some((format!("{cons}{matra}"), step + 1));
        }
        // In North Indian scripts (Devanagari/Bengali/Gurmukhi/Gujarati), word-final consonant drops schwa 'a'
        let north_indic = base <= 0x0A80;
        let word_end = after.is_none_or(|c| !c.is_alphabetic());
        let inherent = if north_indic && word_end { "" } else { "a" };
        return Some((format!("{cons}{inherent}"), step));
    }
    // Digits 0..9 in Indic blocks (0x66..=0x6F)
    if (0x66..=0x6F).contains(&off) {
        return Some(((off - 0x66).to_string(), 1));
    }
    None
}

fn indic_independent_vowel(off: u32) -> Option<&'static str> {
    Some(match off {
        0x05 => "a", 0x06 => "aa", 0x07 => "i", 0x08 => "ee", 0x09 => "u", 0x0A => "oo",
        0x0B => "ri", 0x0E => "e", 0x0F => "e", 0x10 => "ai", 0x12 => "o", 0x13 => "o", 0x14 => "au",
        _ => return None,
    })
}

fn indic_matra(off: u32) -> Option<&'static str> {
    Some(match off {
        0x3E => "aa", 0x3F => "i", 0x40 => "ee", 0x41 => "u", 0x42 => "oo", 0x43 => "ri",
        0x46 => "e", 0x47 => "e", 0x48 => "ai", 0x4A => "o", 0x4B => "o", 0x4C => "au",
        _ => return None,
    })
}

fn indic_consonant(off: u32, base: u32) -> Option<&'static str> {
    Some(match off {
        0x15 => "k", 0x16 => "kh", 0x17 => "g", 0x18 => "gh", 0x19 => "ng",
        0x1A => "ch", 0x1B => "chh", 0x1C => "j", 0x1D => "jh", 0x1E => "ny",
        0x1F => "t", 0x20 => "th", 0x21 => "d", 0x22 => "dh", 0x23 => "n",
        0x24 => "t", 0x25 => "th", 0x26 => "d", 0x27 => "dh", 0x28 => "n", 0x29 => "n",
        0x2A => "p", 0x2B => "ph", 0x2C => "b", 0x2D => "bh", 0x2E => "m",
        0x2F => "y", 0x30 => "r", 0x31 => "r", 0x32 => "l", 0x33 => "l", 0x34 => if base >= 0x0B80 { "zh" } else { "l" },
        0x35 => "v", 0x36 => "sh", 0x37 => "sh", 0x38 => "s", 0x39 => "h",
        _ => return None,
    })
}

fn romanize_cyrillic(ch: char) -> Option<&'static str> {
    Some(match ch {
        'А' | 'а' => "a", 'Б' | 'б' => "b", 'В' | 'в' => "v", 'Г' | 'г' => "g", 'Д' | 'д' => "d",
        'Е' | 'е' => "e", 'Ё' | 'ё' => "yo", 'Ж' | 'ж' => "zh", 'З' | 'з' => "z", 'И' | 'и' => "i",
        'Й' | 'й' => "y", 'К' | 'к' => "k", 'Л' | 'л' => "l", 'М' | 'м' => "m", 'Н' | 'н' => "n",
        'О' | 'о' => "o", 'П' | 'п' => "p", 'Р' | 'р' => "r", 'С' | 'с' => "s", 'Т' | 'т' => "t",
        'У' | 'у' => "u", 'Ф' | 'ф' => "f", 'Х' | 'х' => "kh", 'Ц' | 'ц' => "ts", 'Ч' | 'ч' => "ch",
        'Ш' | 'ш' => "sh", 'Щ' | 'щ' => "shch", 'Ъ' | 'ъ' | 'Ь' | 'ь' => "", 'Ы' | 'ы' => "y",
        'Э' | 'э' => "e", 'Ю' | 'ю' => "yu", 'Я' | 'я' => "ya",
        _ => return None,
    })
}

fn romanize_arabic(ch: char) -> Option<&'static str> {
    Some(match ch {
        'ا' | 'أ' | 'إ' | 'آ' | 'ى' => "a", 'ب' => "b", 'ت' | 'ة' => "t", 'ث' => "th",
        'ج' => "j", 'ح' | 'ه' => "h", 'خ' => "kh", 'د' => "d", 'ذ' => "dh",
        'ر' => "r", 'ز' => "z", 'س' => "s", 'ش' => "sh", 'ص' => "s", 'ض' => "d",
        'ط' => "t", 'ظ' => "z", 'ع' => "a", 'غ' => "gh", 'ف' => "f", 'ق' => "q",
        'ك' => "k", 'ل' => "l", 'م' => "m", 'ن' => "n", 'و' | 'ؤ' => "w", 'ي' | 'ئ' => "y",
        '\u{064E}' => "a", '\u{0650}' => "i", '\u{064F}' => "u", // Harakat vowels
        _ => return None,
    })
}

fn plain_lyrics(response: &Value) -> Option<Lyrics> {
    let shelf = find(response, "musicDescriptionShelfRenderer")?;
    let words = text(&shelf["description"]);
    let lines: Vec<(u64, String)> = words.lines().map(|line| (0, line.trim().to_owned())).collect();
    (!lines.is_empty()).then(|| Lyrics {
        lines,
        synced: false,
        source: text(&shelf["footer"]),
    })
}

fn single_song_cover(watch_page: &str) -> String {
    let mut mentions = watch_page
        .match_indices(SONG_CARD_KEY)
        .map(|(at, key)| &watch_page[at + key.len()..]);
    let song = match (mentions.next(), mentions.next()) {
        (Some(only), None) => only.find('{').map(|open| &only[open..]),
        _ => None,
    };
    let song: Value = song
        .and_then(|json| serde_json::Deserializer::from_str(json).into_iter().next()?.ok())
        .unwrap_or_default();
    let image = song.pointer("/image/sources/0/url").and_then(Value::as_str).unwrap_or_default();
    match (image.contains(COVER_HOST), image.contains('=')) {
        (false, _) => String::new(),
        (true, true) => image.to_owned(),
        (true, false) => format!("{image}{COVER_SIZE}"),
    }
}

fn continuation(response: &Value) -> Option<String> {
    let classic = find(response, "nextContinuationData").map(|data| &data["continuation"]);
    let token = classic.or_else(|| find(response, "continuationCommand").map(|command| &command["token"]))?;
    token.as_str().map(str::to_owned)
}

fn tracks_continuation(playlist: &Value) -> Option<String> {
    find(playlist, "musicPlaylistShelfRenderer").and_then(continuation)
}

fn inherit_header(page: &mut Page) {
    let Some(header) = &page.header else { return };
    let (thumb, artist) = (header.thumb.clone(), header.extra.clone());
    for item in page.sections.iter_mut().flat_map(|s| &mut s.items) {
        if item.thumb.is_empty() {
            item.thumb = thumb.clone();
        }
        if item.subtitle.is_empty() {
            item.subtitle = artist.clone();
        }
    }
}

struct Lean;

impl<'de> DeserializeSeed<'de> for Lean {
    type Value = Value;

    fn deserialize<D: Deserializer<'de>>(self, deserializer: D) -> Result<Value, D::Error> {
        deserializer.deserialize_any(self)
    }
}

impl<'de> Visitor<'de> for Lean {
    type Value = Value;

    fn expecting(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
        formatter.write_str("a JSON value")
    }

    fn visit_bool<E>(self, value: bool) -> Result<Value, E> {
        Ok(Value::Bool(value))
    }

    fn visit_i64<E>(self, value: i64) -> Result<Value, E> {
        Ok(value.into())
    }

    fn visit_u64<E>(self, value: u64) -> Result<Value, E> {
        Ok(value.into())
    }

    fn visit_f64<E>(self, value: f64) -> Result<Value, E> {
        Ok(value.into())
    }

    fn visit_str<E>(self, value: &str) -> Result<Value, E> {
        Ok(Value::String(value.to_owned()))
    }

    fn visit_unit<E>(self) -> Result<Value, E> {
        Ok(Value::Null)
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut seq: A) -> Result<Value, A::Error> {
        let mut list = Vec::new();
        while let Some(value) = seq.next_element_seed(Lean)? {
            list.push(value);
        }
        Ok(Value::Array(list))
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Value, A::Error> {
        let mut object = serde_json::Map::new();
        while let Some(key) = map.next_key::<String>()? {
            if UNUSED_KEYS.contains(&key.as_str()) {
                map.next_value::<IgnoredAny>()?;
            } else {
                object.insert(key, map.next_value_seed(Lean)?);
            }
        }
        Ok(Value::Object(object))
    }
}

fn playable(response: &Value) -> bool {
    response["playabilityStatus"]["status"] == "OK"
}

#[cfg(test)]
fn audio(response: &Value) -> Option<Stream> {
    audio_with_quality(response, false)
}

fn audio_with_quality(response: &Value, low_quality: bool) -> Option<Stream> {
    let formats = response["streamingData"]["adaptiveFormats"]
        .as_array()
        .filter(|_| playable(response))?;
    let loudness_db = response["playerConfig"]["audioConfig"]["loudnessDb"].as_f64();
    let find = |itag| {
        let format = formats.iter().find(|f| f["itag"].as_u64() == Some(itag))?;
        let number = |key: &str| format[key].as_str().and_then(|s| s.parse::<u64>().ok()).unwrap_or(0);
        Some(Stream {
            url: format["url"].as_str()?.to_owned(),
            len: number("contentLength"),
            duration_ms: number("approxDurationMs"),
            opus: itag == OPUS_ITAG || itag == 250,
            loudness_db,
            fallback: None,
        })
    };
    let aac = find(AAC_ITAG);
    let preferred = if low_quality {
        find(250).or_else(|| find(OPUS_ITAG))
    } else {
        find(OPUS_ITAG).or_else(|| find(250))
    };
    match preferred {
        Some(opus) => Some(Stream {
            fallback: aac.map(Box::new),
            ..opus
        }),
        None => aac,
    }
}

fn describe(error: ureq::Error) -> String {
    match error {
        ureq::Error::Status(code, _) => format!("YouTube answered with HTTP {code}"),
        ureq::Error::Transport(_) => "Could not reach YouTube. Check your connection.".to_owned(),
    }
}

pub fn sized(url: &str, px: u32) -> String {
    let Some(at) = url.rfind('=') else { return url.to_owned() };
    let (base, params) = url.split_at(at);
    if params.starts_with("=w") {
        let rest = params.splitn(3, '-').nth(2).map(|r| format!("-{r}")).unwrap_or_default();
        format!("{base}=w{px}-h{px}{rest}")
    } else if params.starts_with("=s") {
        format!("{base}=s{px}")
    } else {
        url.to_owned()
    }
}

pub fn sharper(url: &str, px: u32) -> Option<String> {
    let id = url.split_once(VIDEO_FRAME_HOST)?.1.strip_prefix("/vi/")?.split('/').next()?;
    (px > LISTED_FRAME_SIDE).then(|| format!("https://{VIDEO_FRAME_HOST}/vi/{id}/{SHARP_FRAME}"))
}

pub fn parse_page(response: &Value) -> Page {
    let mut page = Page::default();
    collect(response, &mut page);
    page.sections.retain(|s| !s.items.is_empty());
    page
}

const SHELVES: [&str; 5] = [
    "musicCarouselShelfRenderer",
    "musicShelfRenderer",
    "musicPlaylistShelfRenderer",
    "musicCardShelfRenderer",
    "gridRenderer",
];
const ITEMS: [&str; 3] = [
    "musicResponsiveListItemRenderer",
    "musicTwoRowItemRenderer",
    "playlistPanelVideoRenderer",
];
const HEADERS: [&str; 4] = [
    "musicResponsiveHeaderRenderer",
    "musicImmersiveHeaderRenderer",
    "musicVisualHeaderRenderer",
    "musicDetailHeaderRenderer",
];

fn collect(node: &Value, page: &mut Page) {
    match node {
        Value::Array(list) => list.iter().for_each(|child| collect(child, page)),
        Value::Object(map) => {
            for (key, child) in map {
                let key = key.as_str();
                if SHELVES.contains(&key) {
                    page.sections.push(shelf(key, child));
                } else if ITEMS.contains(&key) {
                    let loose = matches!(page.sections.last(), Some(s) if s.title.is_empty() && s.layout == Layout::Tracks);
                    if !loose {
                        page.sections.push(Section {
                            title: String::new(),
                            layout: Layout::Tracks,
                            items: Vec::new(),
                        });
                    }
                    page.sections.last_mut().unwrap().items.extend(item(child));
                } else if HEADERS.contains(&key) {
                    page.header = Some(header(child));
                } else {
                    collect(child, page);
                }
            }
        }
        _ => {}
    }
}

fn shelf(kind: &str, node: &Value) -> Section {
    let children = node["contents"].as_array().or(node["items"].as_array());
    let entries = || children.into_iter().flatten().filter_map(Value::as_object).flat_map(|o| o.iter());
    let mut items: Vec<Item> = entries()
        .filter(|(k, _)| ITEMS.contains(&k.as_str()))
        .filter_map(|(_, v)| item(v))
        .collect();
    let cards = entries().next().is_some_and(|(k, _)| k == "musicTwoRowItemRenderer");
    let (title, layout) = match kind {
        "musicCardShelfRenderer" => {
            let top = card(node);
            for item in items.iter_mut().filter(|item| top.is_artist && item.subtitle.is_empty()) {
                item.subtitle = top.title.clone();
            }
            items.insert(0, top);
            ("Top result".to_owned(), Layout::Top)
        }
        "musicCarouselShelfRenderer" | "gridRenderer" => {
            let basic = &node["header"]["musicCarouselShelfBasicHeaderRenderer"]["title"];
            let grid = &node["header"]["gridHeaderRenderer"]["title"];
            (text(basic) + &text(grid), if cards { Layout::Cards } else { Layout::Compact })
        }
        _ => (text(&node["title"]), Layout::Tracks),
    };
    Section { title, layout, items }
}

fn card(node: &Value) -> Item {
    let mut it = Item {
        title: text(&node["title"]),
        subtitle: text(&node["subtitle"]),
        thumb: thumb(&node["thumbnail"]),
        video_id: first_str(
            node,
            &[
                "/onTap/watchEndpoint/videoId",
                "/title/runs/0/navigationEndpoint/watchEndpoint/videoId",
            ],
        ),
        browse_id: first_str(
            node,
            &[
                "/onTap/browseEndpoint/browseId",
                "/title/runs/0/navigationEndpoint/browseEndpoint/browseId",
            ],
        ),
        ..Item::default()
    };
    it.is_artist = !it.is_song() && it.browse_id.starts_with("UC");
    tidy(&mut it);
    it
}

fn tidy(it: &mut Item) {
    let mut parts: Vec<&str> = it.subtitle.split(" • ").collect();
    if parts.first() == Some(&"Song") {
        parts.remove(0);
    }
    let timed = parts
        .last()
        .is_some_and(|last| last.contains(':') && last.chars().all(|c| c.is_ascii_digit() || c == ':'));
    if timed && it.duration.is_empty() {
        it.duration = parts.pop().unwrap_or_default().to_owned();
    }
    let credited;
    if it.is_song()
        && let Some(slot) = parts.iter().position(|part| *part != "Video")
    {
        let (title, featured) = clean_title(&it.title);
        let prefix = format!("{} - ", parts[slot]).to_ascii_lowercase();
        it.title = match title.to_ascii_lowercase().starts_with(&prefix) {
            true if title.len() > prefix.len() => title[prefix.len()..].to_owned(),
            _ => title,
        };
        let first = featured.split([',', '&']).next().unwrap_or_default().trim();
        if !first.is_empty() && !it.subtitle.contains(first) {
            credited = format!("{}, {featured}", parts[slot]);
            parts[slot] = &credited;
        }
    }
    it.subtitle = parts.join(" • ");
}

/// Drops the "(Official Video)" style noise from a song title and returns the
/// featured artists it named separately, so the byline can carry them.
fn clean_title(title: &str) -> (String, String) {
    let credit = |inner: &str| {
        let inner = inner.trim();
        let lower = inner.to_ascii_lowercase();
        ["featuring ", "feat.", "feat ", "ft.", "ft "]
            .into_iter()
            .find(|mark| lower.starts_with(mark))
            .map(|mark| inner[mark.len()..].trim().to_owned())
    };
    let noise = |inner: &str| {
        let lower = inner.to_ascii_lowercase();
        let tagged = ["official", "oficial", "officiel", "lyric"].iter().any(|word| lower.contains(word));
        let words = [
            "audio",
            "video",
            "music",
            "visualizer",
            "visualiser",
            "hd",
            "hq",
            "4k",
            "mv",
            "clip",
            "videoclip",
        ];
        let bare = !lower.trim().is_empty() && lower.split_whitespace().all(|word| words.contains(&word));
        let kept = ["remix", "live", "version", "edit", "cover", "acoustic", "mix"]
            .iter()
            .any(|word| lower.contains(word));
        (tagged || bare) && !kept
    };
    let (mut kept, mut featured, mut rest) = (String::new(), String::new(), title);
    while let Some(open) = rest.find(['(', '[']) {
        let close = if rest.as_bytes()[open] == b'(' { ')' } else { ']' };
        let Some(length) = rest[open..].find(close) else { break };
        let inner = &rest[open + 1..open + length];
        kept.push_str(&rest[..open]);
        match credit(inner) {
            Some(names) if featured.is_empty() => featured = names,
            Some(_) => {}
            None if noise(inner) => {}
            None => kept.push_str(&rest[open..=open + length]),
        }
        rest = &rest[open + length + 1..];
    }
    kept.push_str(rest);
    let lower = kept.to_ascii_lowercase();
    let inline = [" featuring ", " feat. ", " ft. "]
        .into_iter()
        .filter_map(|mark| lower.find(mark).map(|at| (at, mark.len())))
        .min();
    if let Some((at, length)) = inline.filter(|_| featured.is_empty()) {
        let tail = &kept[at + length..];
        let end = tail.find(['(', '[']).unwrap_or(tail.len());
        featured = tail[..end].trim().to_owned();
        kept = format!("{} {}", &kept[..at], &tail[end..]);
    }
    let clean = kept.split_whitespace().collect::<Vec<_>>().join(" ");
    let clean = clean.trim_end_matches([' ', '-', '|', '–']).to_owned();
    if clean.is_empty() {
        (title.to_owned(), String::new())
    } else {
        (clean, featured)
    }
}

fn header(node: &Value) -> Item {
    let details = [
        text(&node["subtitle"]),
        text(&node["secondSubtitle"]),
        text(&node["monthlyListenerCount"]),
    ];
    Item {
        title: text(&node["title"]),
        subtitle: details.into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>().join(" • "),
        extra: text(&node["straplineTextOne"]),
        thumb: thumb(&node["thumbnail"]),
        ..Item::default()
    }
}

fn item(node: &Value) -> Option<Item> {
    let column = |index: usize| text(&node["flexColumns"][index]["musicResponsiveListItemFlexColumnRenderer"]["text"]);
    let title = [text(&node["title"]), column(0)].into_iter().find(|s| !s.is_empty())?;
    let bylines = [
        text(&node["subtitle"]),
        text(&node["shortBylineText"]),
        text(&node["longBylineText"]),
        column(1),
    ];
    let subtitle = bylines.into_iter().find(|s| !s.is_empty());
    let fixed = text(&node["fixedColumns"][0]["musicResponsiveListItemFixedColumnRenderer"]["text"]);
    let mut it = Item {
        title,
        subtitle: subtitle.unwrap_or_default(),
        extra: [column(2), column(3)]
            .into_iter()
            .filter(|s| !s.is_empty())
            .collect::<Vec<_>>()
            .join(" • "),
        duration: fixed + &text(&node["lengthText"]),
        thumb: thumb(node),
        video_id: first_str(
            node,
            &[
                "/playlistItemData/videoId",
                "/videoId",
                "/navigationEndpoint/watchEndpoint/videoId",
                "/flexColumns/0/musicResponsiveListItemFlexColumnRenderer/text/runs/0/navigationEndpoint/watchEndpoint/videoId",
                "/overlay/musicItemThumbnailOverlayRenderer/content/musicPlayButtonRenderer/playNavigationEndpoint/watchEndpoint/videoId",
            ],
        ),
        browse_id: first_str(
            node,
            &[
                "/navigationEndpoint/browseEndpoint/browseId",
                "/title/runs/0/navigationEndpoint/browseEndpoint/browseId",
                "/flexColumns/0/musicResponsiveListItemFlexColumnRenderer/text/runs/0/navigationEndpoint/browseEndpoint/browseId",
            ],
        ),
        ..Item::default()
    };
    links(node, "", &mut it);
    it.is_artist = !it.is_song() && it.browse_id.starts_with("UC");
    tidy(&mut it);
    (it.is_song() || !it.browse_id.is_empty()).then_some(it)
}

fn links(node: &Value, run_text: &str, it: &mut Item) {
    match node {
        Value::Array(list) => list.iter().for_each(|child| links(child, run_text, it)),
        Value::Object(map) => {
            let run_text = map.get("text").and_then(Value::as_str).unwrap_or(run_text);
            for (key, child) in map {
                if key == "browseEndpoint" {
                    let kind = child.pointer("/browseEndpointContextSupportedConfigs/browseEndpointContextMusicConfig/pageType");
                    let id = child["browseId"].as_str().unwrap_or_default();
                    match kind.and_then(Value::as_str) {
                        Some("MUSIC_PAGE_TYPE_ARTIST" | "MUSIC_PAGE_TYPE_USER_CHANNEL") => {
                            if it.artist_id.is_empty() {
                                it.artist_id = id.to_owned();
                            }
                            if !run_text.is_empty() && it.artists.iter().all(|(_, known)| known != id) {
                                it.artists.push((run_text.to_owned(), id.to_owned()));
                            }
                        }
                        Some("MUSIC_PAGE_TYPE_ALBUM") if it.album_id.is_empty() => it.album_id = id.to_owned(),
                        _ => {}
                    }
                } else if key != "menu" {
                    links(child, run_text, it);
                }
            }
        }
        _ => {}
    }
}

fn text(node: &Value) -> String {
    node["runs"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|run| run["text"].as_str())
        .collect()
}

fn first_str(node: &Value, pointers: &[&str]) -> String {
    pointers
        .iter()
        .find_map(|p| node.pointer(p)?.as_str())
        .unwrap_or_default()
        .to_owned()
}

fn thumb(node: &Value) -> String {
    match node {
        Value::Array(list) => list.iter().map(thumb).find(|url| !url.is_empty()).unwrap_or_default(),
        Value::Object(map) => {
            let sizes = map.get("thumbnails").and_then(Value::as_array);
            let enough = |size: &&Value| size["width"].as_u64().is_some_and(|width| width >= THUMB_WIDTH);
            if let Some(url) = sizes
                .and_then(|sizes| sizes.iter().find(enough).or(sizes.last()))
                .and_then(|size| size["url"].as_str())
            {
                return url.to_owned();
            }
            map.iter()
                .filter(|(key, _)| *key != "menu")
                .map(|(_, child)| thumb(child))
                .find(|url| !url.is_empty())
                .unwrap_or_default()
        }
        _ => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_visitor_data_updates_when_rotated() {
        let client = Client::new("initial_visitor".to_string());
        assert_eq!(client.visitor(), "initial_visitor");

        let response = serde_json::json!({
            "responseContext": {
                "visitorData": "new_rotated_visitor_token"
            }
        });
        client.update_visitor(&response);
        assert_eq!(client.visitor(), "new_rotated_visitor_token");

        let empty_response = serde_json::json!({
            "responseContext": {
                "visitorData": ""
            }
        });
        client.update_visitor(&empty_response);
        assert_eq!(client.visitor(), "new_rotated_visitor_token");
    }

    #[test]
    fn suggestions_parse_both_response_shapes() {
        let plain = json!({ "suggestions": ["daft punk", "daft punk songs"] });
        let mut list = Vec::new();
        collect_suggestions(&plain, &mut list);
        assert_eq!(list, vec!["daft punk".to_owned(), "daft punk songs".to_owned()]);

        let rendered = json!({ "suggestions": [
            { "from": "history", "query": "daft punk one more time" },
            { "from": "you", "query": "daft punk alive" },
        ]});
        let mut list = Vec::new();
        collect_suggestions(&rendered, &mut list);
        assert_eq!(list.len(), 2);
        assert!(list.contains(&"daft punk one more time".to_owned()));

        let mut capped = Vec::new();
        let many: Vec<String> = (0..20).map(|i| i.to_string()).collect();
        collect_suggestions(&json!({ "suggestions": many }), &mut capped);
        assert_eq!(capped.len(), 8);
    }

    #[test]
    fn prefers_opus_and_falls_back_to_aac() {
        let format = |itag: u64| json!({ "itag": itag, "url": format!("https://x/{itag}"), "contentLength": "10" });
        let response = |itags: &[u64]| {
            json!({ "playabilityStatus": { "status": "OK" },
                "streamingData": { "adaptiveFormats": itags.iter().map(|i| format(*i)).collect::<Vec<_>>() } })
        };
        let both = audio(&response(&[140, 251])).unwrap();
        assert!(both.opus && both.url.ends_with("/251"));
        assert!(both.fallback.is_some_and(|aac| !aac.opus && aac.url.ends_with("/140")));
        let aac = audio(&response(&[140])).unwrap();
        assert!(!aac.opus && aac.url.ends_with("/140") && aac.fallback.is_none());
        assert!(audio(&response(&[18])).is_none());
        let ciphered = json!({ "playabilityStatus": { "status": "OK" },
            "streamingData": { "adaptiveFormats": [{ "itag": 251, "signatureCipher": "s=1" }, format(140)] } });
        let ciphered = audio(&ciphered).unwrap();
        assert!(!ciphered.opus && ciphered.fallback.is_none());
    }

    #[test]
    fn lists_the_own_channel_and_brand_channels_from_the_switcher() {
        let channel = |name: &str, datasync: &str| {
            json!({ "accountItemRenderer": {
                "accountName": { "simpleText": name },
                "accountPhoto": { "thumbnails": [{ "url": format!("https://yt3.ggpht.com/{name}"), "width": 40 }] },
                "serviceEndpoint": { "selectActiveIdentityEndpoint": { "supportedTokens": [
                    { "accountStateToken": { "hasChannel": true } },
                    { "datasyncIdToken": { "datasyncIdToken": datasync } },
                ] } },
            } })
        };
        let response = json!({ "actions": [{ "updateChannelSwitcherPageAction": { "page": { "channelSwitcherPageRenderer": {
            "contents": [
                { "buttonRenderer": { "text": { "runs": [{ "text": "Create a channel" }] } } },
                channel("Own", "1036||"),
                channel("Music", "1172||1036"),
            ],
        } } } }] });
        let accounts = channels(&response);
        let summary: Vec<(&str, &str)> = accounts.iter().map(|a| (a.name.as_str(), a.page.as_str())).collect();
        assert_eq!(summary, [("Own", ""), ("Music", "1172")]);
        assert_eq!(accounts[1].photo, "https://yt3.ggpht.com/Music");
    }

    #[test]
    fn ends_only_the_session_that_youtube_rejected() {
        let yt = Client::new(String::new());
        yt.set_session(Some("newer".to_owned()));
        yt.end_session("older");
        assert!(yt.signed_in() && !yt.take_expired());
        yt.end_session("newer");
        assert!(!yt.signed_in() && yt.take_expired());
        yt.end_session("");
        assert!(!yt.take_expired());
    }

    #[test]
    fn resizes_thumbnails_without_touching_other_hosts() {
        assert_eq!(
            sized("https://lh3.googleusercontent.com/abc=w60-h60-l90-rj", 240),
            "https://lh3.googleusercontent.com/abc=w240-h240-l90-rj"
        );
        assert_eq!(
            sized("https://yt3.googleusercontent.com/abc=s192", 512),
            "https://yt3.googleusercontent.com/abc=s512"
        );
        assert_eq!(
            sized("https://i.ytimg.com/vi/x/hq720.jpg?sqp=a&rs=b", 240),
            "https://i.ytimg.com/vi/x/hq720.jpg?sqp=a&rs=b"
        );
    }

    #[test]
    fn reads_timed_lyrics_and_falls_back_to_plain_text() {
        let timed = json!({ "contents": { "timedLyricsModel": { "lyricsData": {
            "timedLyricsData": [
                { "lyricLine": "♪", "cueRange": { "startTimeMilliseconds": "0", "endTimeMilliseconds": "14940" } },
                { "lyricLine": "Our ends were beginnings", "cueRange": { "startTimeMilliseconds": "19180" } },
                { "lyricLine": "no start time" },
            ],
            "sourceMessage": "Source: Musixmatch",
        } } } });
        let lyrics = timed_lyrics(&timed).unwrap();
        assert_eq!(lyrics.lines, [(0, "♪".to_owned()), (19180, "Our ends were beginnings".to_owned())]);
        assert!(lyrics.synced);
        assert_eq!(lyrics.source, "Source: Musixmatch");
        assert_eq!(timed_lyrics(&json!({ "contents": {} })), None);

        let plain = json!({ "musicDescriptionShelfRenderer": {
            "description": { "runs": [{ "text": "First line\r\n\r\nSecond line" }] },
            "footer": { "runs": [{ "text": "Source: LyricFind" }] },
        } });
        let lyrics = plain_lyrics(&plain).unwrap();
        let lines: Vec<&str> = lyrics.lines.iter().map(|(_, line)| line.as_str()).collect();
        assert_eq!(lines, ["First line", "", "Second line"]);
        assert!(!lyrics.synced);
        assert_eq!(plain_lyrics(&json!({ "messageRenderer": {} })), None);
    }

    #[test]
    fn reads_lrclib_lines_by_their_time_stamps_and_plain_text_without_them() {
        let stamped =
            "[ar:Daft Punk]\n[00:31.48] Like the legend of the phoenix\n[01:05.5]\n[62:03.250] All ends with beginnings\nno time stamp";
        let timed = json!({ "plainLyrics": "ignored when there are time stamps", "syncedLyrics": stamped });
        let lyrics = lrclib_lyrics(&timed).unwrap();
        let lines = [
            (31_480, "Like the legend of the phoenix"),
            (65_500, "♪"),
            (3_723_250, "All ends with beginnings"),
        ];
        assert_eq!(lyrics.lines, lines.map(|(start, line)| (start, line.to_owned())));
        assert!(lyrics.synced);
        assert_eq!(lyrics.source, "Source: lrclib.net");

        let plain = json!({ "plainLyrics": "First line\n\nSecond line", "syncedLyrics": null });
        let lyrics = lrclib_lyrics(&plain).unwrap();
        let lines: Vec<&str> = lyrics.lines.iter().map(|(_, line)| line.as_str()).collect();
        assert_eq!(lines, ["First line", "", "Second line"]);
        assert!(!lyrics.synced);
        assert_eq!(
            lrclib_lyrics(&json!({ "instrumental": true, "plainLyrics": null, "syncedLyrics": null })),
            None
        );
        assert_eq!(lrclib_lyrics(&json!({ "code": 404, "name": "TrackNotFound" })), None);
    }

    #[test]
    fn links_a_video_to_its_uploader_when_it_names_no_artist() {
        let byline = |kind: &str| {
            json!({
                "title": { "runs": [{ "text": "Get Lucky (10 min loop)" }] },
                "videoId": "video",
                "subtitle": { "runs": [{ "text": "nTOURIST", "navigationEndpoint": { "browseEndpoint": {
                    "browseId": "UCuploader",
                    "browseEndpointContextSupportedConfigs": { "browseEndpointContextMusicConfig": { "pageType": kind } },
                } } }] },
            })
        };
        assert_eq!(item(&byline("MUSIC_PAGE_TYPE_USER_CHANNEL")).unwrap().artist_id, "UCuploader");
        assert_eq!(item(&byline("MUSIC_PAGE_TYPE_ARTIST")).unwrap().artist_id, "UCuploader");
        assert_eq!(item(&byline("MUSIC_PAGE_TYPE_PLAYLIST")).unwrap().artist_id, "");
    }

    #[test]
    fn keeps_every_artist_of_a_song_with_its_own_page() {
        let artist = |name: &str, id: &str| {
            json!({ "text": name, "navigationEndpoint": { "browseEndpoint": {
                "browseId": id,
                "browseEndpointContextSupportedConfigs": { "browseEndpointContextMusicConfig": { "pageType": "MUSIC_PAGE_TYPE_ARTIST" } },
            } } })
        };
        let runs = json!([artist("ERAY067", "UC1"), { "text": ", " }, artist("MANSUR", "UC2"), { "text": " & " }, artist("Yung Ouzo", "UC3"), { "text": " • " }, { "text": "1.8M plays" }]);
        let song = item(&json!({
            "title": { "runs": [{ "text": "olm was rap mep" }] },
            "videoId": "song",
            "subtitle": { "runs": runs },
            "shortBylineText": { "runs": [artist("ERAY067", "UC1")] },
        }))
        .unwrap();
        let pair = |name: &str, id: &str| (name.to_owned(), id.to_owned());
        assert_eq!(song.subtitle, "ERAY067, MANSUR & Yung Ouzo • 1.8M plays");
        assert_eq!(
            song.artists,
            [pair("ERAY067", "UC1"), pair("MANSUR", "UC2"), pair("Yung Ouzo", "UC3")]
        );
        assert_eq!(song.artist_id, "UC1");
    }

    #[test]
    fn pages_through_a_playlist_by_its_own_token_not_the_suggestions_one() {
        let track = |id: &str| json!({ "musicResponsiveListItemRenderer": { "title": { "runs": [{ "text": id }] }, "videoId": id } });
        let first = json!({ "sectionListRenderer": {
            "continuations": [{ "nextContinuationData": { "continuation": "suggestions" } }],
            "contents": [{ "musicPlaylistShelfRenderer": { "contents": [
                track("a"),
                { "continuationItemRenderer": { "continuationEndpoint": { "continuationCommand": { "token": "tracks" } } } },
            ] } }],
        } });
        assert_eq!(continuation(&first).as_deref(), Some("suggestions"));
        assert_eq!(tracks_continuation(&first).as_deref(), Some("tracks"));

        let last = json!({ "onResponseReceivedActions": [{ "appendContinuationItemsAction": {
            "continuationItems": [track("b"), track("c")],
        } }] });
        let songs: Vec<String> = parse_page(&last).songs().into_iter().map(|song| song.video_id).collect();
        assert_eq!(songs, ["b", "c"]);
        assert_eq!(continuation(&last), None);
    }

    #[test]
    fn queues_a_song_once_when_it_also_has_a_video() {
        let watch = r#"{ "contents": [{ "playlistPanelVideoWrapperRenderer": {
            "primaryRenderer": { "playlistPanelVideoRenderer": {
                "title": { "runs": [{ "text": "RANDEVU" }] }, "videoId": "song"
            } },
            "counterpart": [{ "counterpartRenderer": { "playlistPanelVideoRenderer": {
                "title": { "runs": [{ "text": "MOTIVE - RANDEVU (Official Music Video)" }] }, "videoId": "video"
            } } }]
        } }] }"#;
        let response = Lean.deserialize(&mut serde_json::Deserializer::from_str(watch)).unwrap();
        let queued: Vec<String> = parse_page(&response).songs().into_iter().map(|song| song.video_id).collect();
        assert_eq!(queued, ["song"]);
    }

    #[test]
    fn asks_for_a_sharper_video_frame_only_at_large_sizes() {
        let frame = "https://i.ytimg.com/vi/x/hqdefault.jpg?sqp=a&rs=b";
        assert_eq!(sharper(frame, 512).as_deref(), Some("https://i.ytimg.com/vi/x/maxresdefault.jpg"));
        assert_eq!(sharper(frame, 256), None);
        assert_eq!(sharper("https://lh3.googleusercontent.com/abc=w60-h60-l90-rj", 512), None);
    }

    #[test]
    fn accepts_only_a_complete_client_list() {
        assert!(Clients::parse(BUNDLED_CLIENTS).is_some());
        assert!(Clients::parse("{}").is_none());
        assert!(Clients::parse(&BUNDLED_CLIENTS.replace("\"clientName\"", "\"name\"")).is_none());
        assert!(Clients::parse(&BUNDLED_CLIENTS.replace("\"101\"", "\"\"")).is_none());
    }

    #[test]
    fn takes_a_cover_only_when_youtube_names_exactly_one_song() {
        let song = |url: &str| json!({ "videoAttributeViewModel": { "title": "Loser", "image": { "sources": [{ "url": url }] } } });
        let art = "https://yt3.googleusercontent.com/abc";
        assert_eq!(
            single_song_cover(&json!({ "cards": [song(art)] }).to_string()),
            "https://yt3.googleusercontent.com/abc=w544-h544-l90-rj"
        );
        assert_eq!(
            single_song_cover(&json!({ "cards": [song("https://lh3.googleusercontent.com/abc=w60-h60")] }).to_string()),
            "https://lh3.googleusercontent.com/abc=w60-h60"
        );
        assert_eq!(single_song_cover(&json!({ "cards": [song(art), song(art)] }).to_string()), "");
        assert_eq!(
            single_song_cover(&json!({ "cards": [song("https://www.youtube.com/img/watch/yt_music_channel.jpeg")] }).to_string()),
            ""
        );
        assert_eq!(single_song_cover("{\"cards\":[]}"), "");
    }

    #[test]
    fn parses_shelves_loose_results_and_headers() {
        let song = json!({ "musicResponsiveListItemRenderer": {
            "playlistItemData": { "videoId": "abcdefghijk" },
            "thumbnail": { "musicThumbnailRenderer": { "thumbnail": { "thumbnails": [{ "url": "small" }, { "url": "large" }] } } },
            "menu": { "items": [{ "browseEndpoint": { "browseId": "UCmenu", "browseEndpointContextSupportedConfigs": { "browseEndpointContextMusicConfig": { "pageType": "MUSIC_PAGE_TYPE_ARTIST" } } } }] },
            "flexColumns": [
                { "musicResponsiveListItemFlexColumnRenderer": { "text": { "runs": [{ "text": "Kuzu Kuzu" }] } } },
                { "musicResponsiveListItemFlexColumnRenderer": { "text": { "runs": [
                    { "text": "Song" }, { "text": " • " },
                    { "text": "Tarkan", "navigationEndpoint": { "browseEndpoint": { "browseId": "UCartist", "browseEndpointContextSupportedConfigs": { "browseEndpointContextMusicConfig": { "pageType": "MUSIC_PAGE_TYPE_ARTIST" } } } } },
                    { "text": " • " }, { "text": "3:52" }
                ] } } }
            ]
        }});
        let album = json!({ "musicTwoRowItemRenderer": {
            "title": { "runs": [{ "text": "Karma" }] },
            "subtitle": { "runs": [{ "text": "Album" }] },
            "navigationEndpoint": { "browseEndpoint": { "browseId": "MPREb_album" } }
        }});
        let response = json!({ "contents": [
            { "musicResponsiveHeaderRenderer": { "title": { "runs": [{ "text": "Karma" }] }, "straplineTextOne": { "runs": [{ "text": "Tarkan" }] } } },
            { "musicCarouselShelfRenderer": { "header": { "musicCarouselShelfBasicHeaderRenderer": { "title": { "runs": [{ "text": "Albums" }] } } }, "contents": [album] } },
            { "itemSectionRenderer": { "contents": [song.clone()] } },
            { "itemSectionRenderer": { "contents": [song] } }
        ]});
        let page = parse_page(&response);
        assert_eq!(page.header.as_ref().unwrap().extra, "Tarkan");
        assert_eq!(page.sections.len(), 2);
        assert_eq!(
            (page.sections[0].title.as_str(), page.sections[0].layout),
            ("Albums", Layout::Cards)
        );
        assert_eq!(page.sections[0].items[0].browse_id, "MPREb_album");
        let track = &page.sections[1].items[0];
        assert_eq!(page.sections[1].items.len(), 2);
        assert_eq!(
            (track.title.as_str(), track.subtitle.as_str(), track.duration.as_str()),
            ("Kuzu Kuzu", "Tarkan", "3:52")
        );
        assert_eq!(
            (track.video_id.as_str(), track.artist_id.as_str(), track.thumb.as_str()),
            ("abcdefghijk", "UCartist", "large")
        );
        assert_eq!(page.songs().len(), 2);
    }

    #[test]
    fn strips_title_noise_and_moves_featured_artists_to_the_byline() {
        let song = |title: &str, subtitle: &str| {
            let mut it = Item {
                title: title.to_owned(),
                subtitle: subtitle.to_owned(),
                video_id: "v".to_owned(),
                ..Item::default()
            };
            tidy(&mut it);
            (it.title, it.subtitle)
        };
        let pair = |title: &str, subtitle: &str| (title.to_owned(), subtitle.to_owned());
        assert_eq!(
            song(
                "Get Lucky (Official Audio) (feat. Pharrell Williams & Nile Rodgers)",
                "Video • Daft Punk • 879M views"
            ),
            pair("Get Lucky", "Video • Daft Punk, Pharrell Williams & Nile Rodgers • 879M views")
        );
        assert_eq!(
            song("I Feel It Coming ft. Daft Punk (Official Video)", "The Weeknd • 3:58"),
            pair("I Feel It Coming", "The Weeknd, Daft Punk")
        );
        assert_eq!(song("Daft Punk - Voyager [Lyrics]", "Daft Punk"), pair("Voyager", "Daft Punk"));
        assert_eq!(
            song("Feels (feat. Pharrell Williams)", "Calvin Harris, Pharrell Williams"),
            pair("Feels", "Calvin Harris, Pharrell Williams")
        );
        assert_eq!(
            song("Lady (Official Remix) (Live)", "Modjo"),
            pair("Lady (Official Remix) (Live)", "Modjo")
        );
        assert_eq!(song("(Official Video)", "Someone"), pair("(Official Video)", "Someone"));
        assert_eq!(song("Çağrı (Lyric Video)", "Şehinşah"), pair("Çağrı", "Şehinşah"));
    }

    #[test]
    fn parses_multi_timestamp_lrc_and_romanizes_scripts() {
        let multi = json!({
            "syncedLyrics": "[01:05.00][00:12.50] Chorus line\n[00:30:25] Colon millis",
            "plainLyrics": null
        });
        let lyrics = lrclib_lyrics(&multi).unwrap();
        assert!(lyrics.synced);
        assert_eq!(lyrics.lines[0], (12_500, "Chorus line".to_owned()));
        assert_eq!(lyrics.lines[1], (30_250, "Colon millis".to_owned()));
        assert_eq!(lyrics.lines[2], (65_000, "Chorus line".to_owned()));

        assert_eq!(parse_duration_secs("3:45"), Some(225));
        assert_eq!(parse_duration_secs("1:02:03"), Some(3723));
        assert_eq!(parse_duration_secs("bad"), None);

        assert_eq!(romanize_line("Already English lyrics"), "Already English lyrics");
        assert_eq!(romanize_line("दिल तू जान तू"), "dil too jaan too");
        assert_eq!(romanize_line("사랑"), "sarang");
        assert_eq!(romanize_line("さくら"), "sakura");
        assert!(is_mostly_latin("Hello world"));
        assert!(!is_mostly_latin("दिल तू जान तू"));
    }
}
