use crate::ytm::{self, Item};
use crate::{log_error, log_info, log_warn};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::io::{self, Read, Write};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const APPLICATION_ID: &str = "1558230893519306802";
const PROVIDER_ICON_URL: &str = "https://raw.githubusercontent.com/SuryakiranMK/AURI/main/assets/brand_64.png";
const PIPES: u8 = 10;
const HANDSHAKE: u32 = 0;
const FRAME: u32 = 1;
const CLOSE: u32 = 2;
const PING: u32 = 3;
const PONG: u32 = 4;
const LISTENING: u8 = 2;
const DISCONNECTED_RETRY: Duration = Duration::from_millis(1500);
const CONNECTED_TIMEOUT: Duration = Duration::from_secs(30);
const SEEK_TOLERANCE_MS: u64 = 2000;
const COVER_SIDE: u32 = 512;
const SHORTEST_LINE: usize = 2;
const LONGEST_LINE: usize = 128;

#[derive(Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub enum Headline {
    #[default]
    App,
    Artist,
    Song,
    Custom,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiscordFormat {
    pub show_when_paused: bool,
    pub hide_details: bool,
    pub status_text: crate::app::DiscordStatusField,
    pub app_name: String,
    pub line1: crate::app::DiscordLineContent,
    pub line2: crate::app::DiscordLineContent,
    pub line3: crate::app::DiscordLineContent,
    pub album_art: bool,
    pub provider_badge: bool,
    pub progress_bar: bool,
    pub line1_clickable: bool,
    pub line2_clickable: bool,
    pub art_clickable: bool,
    pub button1: crate::app::DiscordButtonOption,
    pub button2: crate::app::DiscordButtonOption,
}

impl Default for DiscordFormat {
    fn default() -> Self {
        Self {
            show_when_paused: false,
            hide_details: false,
            status_text: crate::app::DiscordStatusField::Line2Artist,
            app_name: String::new(),
            line1: crate::app::DiscordLineContent::Title,
            line2: crate::app::DiscordLineContent::Artist,
            line3: crate::app::DiscordLineContent::Album,
            album_art: true,
            provider_badge: true,
            progress_bar: true,
            line1_clickable: false,
            line2_clickable: false,
            art_clickable: false,
            button1: crate::app::DiscordButtonOption::ListenOnYtm,
            button2: crate::app::DiscordButtonOption::GetApp,
        }
    }
}

enum WorkerMsg {
    Update(Option<Value>),
    Disconnected(u64),
}

pub struct Discord {
    updates: Sender<WorkerMsg>,
    shown: Option<(String, String, Headline, String, u64, DiscordFormat, bool, Option<(String, usize)>)>,
}

impl Discord {
    pub fn start(
        report: impl Fn(bool) + Send + 'static,
        on_join: impl Fn(String) + Send + Sync + 'static,
    ) -> Self {
        let (updates, inbox) = mpsc::channel();
        let on_join = Arc::new(on_join);
        let worker_tx = updates.clone();
        std::thread::spawn(move || run(inbox, worker_tx, report, on_join));
        Self { updates, shown: None }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn show(
        &mut self,
        track: Option<(&Item, &str)>,
        headline: Headline,
        name: &str,
        position_ms: u64,
        duration_ms: u64,
        fmt: DiscordFormat,
        playing: bool,
        party: Option<(&str, usize)>,
    ) {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |elapsed| elapsed.as_millis() as u64);
        let started = now.saturating_sub(position_ms);
        let name = if fmt.status_text == crate::app::DiscordStatusField::Custom || headline == Headline::Custom {
            name
        } else {
            ""
        };
        let party_owned = party.map(|(room, size)| (room.to_owned(), size));
        let track_time = playing && fmt.progress_bar;
        let unchanged = match (&self.shown, track) {
            (Some((video_id, art, lead, named, shown, old_fmt, was_playing, old_party)), Some((item, cover))) => {
                *video_id == item.video_id
                    && art == cover
                    && *lead == headline
                    && named == name
                    && *old_fmt == fmt
                    && *was_playing == playing
                    && *old_party == party_owned
                    && (!track_time || shown.abs_diff(started) < SEEK_TOLERANCE_MS)
            }
            (None, None) => true,
            _ => false,
        };
        if unchanged {
            return;
        }
        self.shown = track.map(|(item, cover)| {
            (item.video_id.clone(), cover.to_owned(), headline, name.to_owned(), started, fmt.clone(), playing, party_owned.clone())
        });
        let _ = self
            .updates
            .send(WorkerMsg::Update(track.map(|(item, cover)| activity(item, cover, headline, name, started, duration_ms, fmt, playing, party))));
    }
}

fn run(
    inbox: Receiver<WorkerMsg>,
    tx: Sender<WorkerMsg>,
    report: impl Fn(bool),
    on_join: Arc<dyn Fn(String) + Send + Sync>,
) {
    let mut pipe: Option<Arc<Mutex<PipeWriter>>> = None;
    let mut current_activity: Option<Value> = None;
    let mut delivered = false;
    let mut nonce = 0u64;
    let mut conn_id = 0u64;
    let mut linked = None;

    loop {
        if pipe.is_none() {
            if let Some(new_pipe) = connect() {
                if let Ok((mut reader, pipe_writer)) = split_pipe(new_pipe) {
                    conn_id += 1;
                    let writer = Arc::new(Mutex::new(pipe_writer));
                    let reader_writer = Arc::clone(&writer);
                    let reader_on_join = Arc::clone(&on_join);
                    let reader_tx = tx.clone();
                    let current_conn = conn_id;

                    log_info!("Discord", "Connected to Discord IPC pipe (conn={current_conn})");
                    std::thread::spawn(move || {
                        reader_loop(&mut reader, reader_writer, move |s| reader_on_join(s));
                        let _ = reader_tx.send(WorkerMsg::Disconnected(current_conn));
                    });

                    pipe = Some(writer);
                    delivered = false;
                }
            }
        }

        if let Some(writer) = pipe.take() {
            let mut keep = true;
            if !delivered {
                nonce += 1;
                let args = json!({ "pid": std::process::id(), "activity": current_activity });
                let sent = {
                    if let Ok(mut w) = writer.lock() {
                        let res = send_frame(
                            &mut *w,
                            FRAME,
                            &json!({ "cmd": "SET_ACTIVITY", "args": args, "nonce": nonce.to_string() }),
                        );
                        if let Err(ref err) = res {
                            log_warn!("Discord", "IPC SET_ACTIVITY write failed: {err}");
                            cancel_writer(&*w);
                        }
                        res
                    } else {
                        Err(io::ErrorKind::Other.into())
                    }
                };
                delivered = sent.is_ok();
                if !delivered {
                    keep = false;
                }
            }
            if keep {
                pipe = Some(writer);
            }
        }

        if linked != Some(pipe.is_some()) {
            linked = Some(pipe.is_some());
            report(pipe.is_some());
        }

        let wait_time = if pipe.is_none() {
            DISCONNECTED_RETRY
        } else {
            CONNECTED_TIMEOUT
        };

        match inbox.recv_timeout(wait_time) {
            Ok(WorkerMsg::Update(new_act)) => {
                let mut latest = new_act;
                while let Ok(msg) = inbox.try_recv() {
                    match msg {
                        WorkerMsg::Update(u) => latest = u,
                        WorkerMsg::Disconnected(id) => {
                            if id == conn_id {
                                log_info!("Discord", "Discord IPC disconnected (conn={id})");
                                if let Some(w) = pipe.take() {
                                    if let Ok(guard) = w.lock() {
                                        cancel_writer(&*guard);
                                    }
                                }
                            }
                        }
                    }
                }
                current_activity = latest;
                delivered = false;
            }
            Ok(WorkerMsg::Disconnected(id)) => {
                if id == conn_id {
                    log_info!("Discord", "Discord IPC disconnected (conn={id})");
                    if let Some(w) = pipe.take() {
                        if let Ok(guard) = w.lock() {
                            cancel_writer(&*guard);
                        }
                    }
                }
            }
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => {
                if let Some(w) = pipe.take() {
                    if let Ok(guard) = w.lock() {
                        cancel_writer(&*guard);
                    }
                }
                return;
            }
        }
    }
}

fn handle_frame(
    opcode: u32,
    payload: &Value,
    writer: &mut impl Write,
    on_join: &(impl Fn(String) + ?Sized),
) -> bool {
    match opcode {
        CLOSE => false,
        PING => {
            let _ = send_frame(writer, PONG, payload);
            true
        }
        FRAME => {
            let cmd = payload.get("cmd").and_then(|c| c.as_str());
            let evt = payload.get("evt").and_then(|e| e.as_str());
            if evt == Some("ERROR") {
                let code = payload.get("data").and_then(|d| d.get("code")).and_then(|c| c.as_i64()).unwrap_or(-1);
                let msg = payload.get("data").and_then(|d| d.get("message")).and_then(|m| m.as_str()).unwrap_or("unknown");
                log_error!("Discord", "RPC error {code} on cmd={:?}: {msg}", cmd);
            } else if cmd == Some("PING") {
                let nonce = payload.get("nonce").cloned().unwrap_or(Value::Null);
                let _ = send_frame(writer, FRAME, &json!({ "cmd": "PONG", "nonce": nonce }));
            } else if cmd == Some("DISPATCH") && evt == Some("ACTIVITY_JOIN") {
                let secret_opt = payload
                    .get("data")
                    .and_then(|d| d.get("secret").and_then(|s| s.as_str()).or_else(|| d.as_str()));
                if let Some(secret) = secret_opt {
                    on_join(secret.to_string());
                }
            }
            true
        }
        _ => true,
    }
}

fn reader_loop(
    reader: &mut impl Read,
    writer: Arc<Mutex<impl Write>>,
    on_join: impl Fn(String),
) {
    loop {
        match read_frame(reader) {
            Ok((opcode, payload)) => {
                let cont = if let Ok(mut w) = writer.lock() {
                    handle_frame(opcode, &payload, &mut *w, &on_join)
                } else {
                    false
                };
                if !cont {
                    break;
                }
            }
            Err(_) => break,
        }
    }
}

fn connect() -> Option<Pipe> {
    (0..PIPES).find_map(|number| {
        let mut pipe = open(number)?;
        exchange(&mut pipe, HANDSHAKE, &json!({ "v": 1, "client_id": APPLICATION_ID })).ok()?;
        send_frame(
            &mut pipe,
            FRAME,
            &json!({ "cmd": "SUBSCRIBE", "evt": "ACTIVITY_JOIN", "nonce": "sub_join" }),
        ).ok()?;
        send_frame(
            &mut pipe,
            FRAME,
            &json!({ "cmd": "SUBSCRIBE", "evt": "ACTIVITY_JOIN_REQUEST", "nonce": "sub_join_req" }),
        ).ok()?;
        Some(pipe)
    })
}

#[cfg(windows)]
mod win_pipe {
    use std::ffi::OsStr;
    use std::io;
    use std::os::windows::ffi::OsStrExt;
    use std::sync::Arc;
    use windows_sys::Win32::Foundation::{
        CloseHandle, ERROR_BROKEN_PIPE, ERROR_IO_PENDING, ERROR_OPERATION_ABORTED,
        ERROR_PIPE_NOT_CONNECTED, GENERIC_READ, GENERIC_WRITE, GetLastError, HANDLE,
        INVALID_HANDLE_VALUE, WAIT_OBJECT_0, WAIT_TIMEOUT,
    };
    use windows_sys::Win32::Storage::FileSystem::{
        CreateFileW, FILE_FLAG_OVERLAPPED, OPEN_EXISTING, ReadFile, WriteFile,
    };
    use windows_sys::Win32::System::IO::{CancelIoEx, GetOverlappedResult, OVERLAPPED};
    use windows_sys::Win32::System::Threading::{CreateEventW, WaitForSingleObject};

    pub struct InnerPipe {
        handle: HANDLE,
    }

    // Overlapped Windows named pipe handles support concurrent ReadFile and WriteFile
    // across threads when each operation uses its own OVERLAPPED and event handle.
    unsafe impl Send for InnerPipe {}
    unsafe impl Sync for InnerPipe {}

    impl Drop for InnerPipe {
        fn drop(&mut self) {
            unsafe {
                CancelIoEx(self.handle, std::ptr::null());
                CloseHandle(self.handle);
            }
        }
    }

    struct EventGuard(HANDLE);

    impl EventGuard {
        fn new() -> io::Result<Self> {
            let h = unsafe { CreateEventW(std::ptr::null(), 1, 0, std::ptr::null()) };
            if h.is_null() {
                Err(io::Error::last_os_error())
            } else {
                Ok(Self(h))
            }
        }
    }

    impl Drop for EventGuard {
        fn drop(&mut self) {
            unsafe {
                CloseHandle(self.0);
            }
        }
    }

    pub struct Pipe {
        inner: Arc<InnerPipe>,
        read_timeout_ms: Option<u32>,
    }

    pub struct PipeReader {
        inner: Arc<InnerPipe>,
    }

    pub struct PipeWriter {
        inner: Arc<InnerPipe>,
    }

    pub fn open(number: u8) -> Option<Pipe> {
        let path: Vec<u16> = OsStr::new(&format!(r"\\.\pipe\discord-ipc-{number}"))
            .encode_wide()
            .chain(std::iter::once(0))
            .collect();
        let handle = unsafe {
            CreateFileW(
                path.as_ptr(),
                GENERIC_READ | GENERIC_WRITE,
                0,
                std::ptr::null(),
                OPEN_EXISTING,
                FILE_FLAG_OVERLAPPED,
                std::ptr::null_mut(),
            )
        };
        if handle == INVALID_HANDLE_VALUE || handle.is_null() {
            None
        } else {
            Some(Pipe {
                inner: Arc::new(InnerPipe { handle }),
                read_timeout_ms: Some(5000),
            })
        }
    }

    pub fn split_pipe(pipe: Pipe) -> io::Result<(PipeReader, PipeWriter)> {
        Ok((
            PipeReader { inner: Arc::clone(&pipe.inner) },
            PipeWriter { inner: pipe.inner },
        ))
    }

    pub fn cancel_writer(writer: &PipeWriter) {
        unsafe {
            CancelIoEx(writer.inner.handle, std::ptr::null());
        }
    }

    fn read_overlapped(handle: HANDLE, buf: &mut [u8], timeout_ms: Option<u32>) -> io::Result<usize> {
        if buf.is_empty() {
            return Ok(0);
        }
        let ev = EventGuard::new()?;
        let mut ov: OVERLAPPED = unsafe { std::mem::zeroed() };
        ov.hEvent = ev.0;
        let len = buf.len().min(u32::MAX as usize) as u32;
        let mut bytes = 0u32;
        let ok = unsafe { ReadFile(handle, buf.as_mut_ptr(), len, &mut bytes, &mut ov) };
        if ok != 0 {
            return Ok(bytes as usize);
        }
        let err = unsafe { GetLastError() };
        if err != ERROR_IO_PENDING {
            return Err(map_pipe_error(err));
        }
        if let Some(ms) = timeout_ms {
            let wait = unsafe { WaitForSingleObject(ov.hEvent, ms) };
            if wait == WAIT_TIMEOUT {
                unsafe {
                    CancelIoEx(handle, &ov);
                    let _ = GetOverlappedResult(handle, &ov, &mut bytes, 1);
                }
                return Err(io::Error::new(io::ErrorKind::TimedOut, "Discord pipe read timed out"));
            }
            if wait != WAIT_OBJECT_0 {
                unsafe {
                    CancelIoEx(handle, &ov);
                    let _ = GetOverlappedResult(handle, &ov, &mut bytes, 1);
                }
                return Err(io::Error::last_os_error());
            }
        }
        let res = unsafe { GetOverlappedResult(handle, &ov, &mut bytes, 1) };
        if res != 0 {
            Ok(bytes as usize)
        } else {
            Err(map_pipe_error(unsafe { GetLastError() }))
        }
    }

    fn write_overlapped(handle: HANDLE, buf: &[u8]) -> io::Result<usize> {
        if buf.is_empty() {
            return Ok(0);
        }
        let ev = EventGuard::new()?;
        let mut ov: OVERLAPPED = unsafe { std::mem::zeroed() };
        ov.hEvent = ev.0;
        let len = buf.len().min(u32::MAX as usize) as u32;
        let mut bytes = 0u32;
        let ok = unsafe { WriteFile(handle, buf.as_ptr(), len, &mut bytes, &mut ov) };
        if ok != 0 {
            return Ok(bytes as usize);
        }
        let err = unsafe { GetLastError() };
        if err != ERROR_IO_PENDING {
            return Err(map_pipe_error(err));
        }
        let wait = unsafe { WaitForSingleObject(ov.hEvent, 5000) };
        if wait != WAIT_OBJECT_0 {
            unsafe {
                CancelIoEx(handle, &ov);
                let _ = GetOverlappedResult(handle, &ov, &mut bytes, 1);
            }
            return Err(io::Error::new(io::ErrorKind::TimedOut, "Discord pipe write timed out"));
        }
        let res = unsafe { GetOverlappedResult(handle, &ov, &mut bytes, 1) };
        if res != 0 {
            Ok(bytes as usize)
        } else {
            Err(map_pipe_error(unsafe { GetLastError() }))
        }
    }

    fn map_pipe_error(code: u32) -> io::Error {
        match code {
            ERROR_BROKEN_PIPE | ERROR_PIPE_NOT_CONNECTED | ERROR_OPERATION_ABORTED => {
                io::Error::new(io::ErrorKind::BrokenPipe, format!("Discord pipe closed ({code})"))
            }
            _ => io::Error::from_raw_os_error(code as i32),
        }
    }

    impl io::Read for Pipe {
        fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
            read_overlapped(self.inner.handle, buf, self.read_timeout_ms)
        }
    }

    impl io::Write for Pipe {
        fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
            write_overlapped(self.inner.handle, buf)
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    impl io::Read for PipeReader {
        fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
            read_overlapped(self.inner.handle, buf, None)
        }
    }

    impl io::Write for PipeWriter {
        fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
            write_overlapped(self.inner.handle, buf)
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }
}

#[cfg(windows)]
use win_pipe::{Pipe, PipeWriter, cancel_writer, open, split_pipe};

#[cfg(unix)]
type Pipe = std::os::unix::net::UnixStream;
#[cfg(unix)]
type PipeReader = std::os::unix::net::UnixStream;
#[cfg(unix)]
type PipeWriter = std::os::unix::net::UnixStream;

#[cfg(unix)]
const SANDBOXES: [&str; 3] = ["", "app/com.discordapp.Discord", "snap.discord"];

#[cfg(unix)]
fn open(number: u8) -> Option<Pipe> {
    let folder = ["XDG_RUNTIME_DIR", "TMPDIR", "TMP", "TEMP"]
        .into_iter()
        .find_map(std::env::var_os)
        .unwrap_or_else(|| "/tmp".into());
    let folder = std::path::Path::new(&folder);
    SANDBOXES
        .iter()
        .find_map(|sandbox| Pipe::connect(folder.join(sandbox).join(format!("discord-ipc-{number}"))).ok())
}

#[cfg(unix)]
fn split_pipe(pipe: Pipe) -> io::Result<(PipeReader, PipeWriter)> {
    let reader = pipe.try_clone()?;
    Ok((reader, pipe))
}

#[cfg(unix)]
fn cancel_writer(writer: &PipeWriter) {
    let _ = writer.shutdown(std::net::Shutdown::Both);
}

fn frame(opcode: u32, payload: &Value) -> Vec<u8> {
    let body = payload.to_string();
    [&opcode.to_le_bytes()[..], &(body.len() as u32).to_le_bytes(), body.as_bytes()].concat()
}

fn send_frame(pipe: &mut impl Write, opcode: u32, payload: &Value) -> io::Result<()> {
    pipe.write_all(&frame(opcode, payload))?;
    pipe.flush()
}

fn read_frame(pipe: &mut impl Read) -> io::Result<(u32, Value)> {
    let mut header = [0u8; 8];
    pipe.read_exact(&mut header)?;
    let opcode = u32::from_le_bytes(header[0..4].try_into().unwrap());
    let length = u32::from_le_bytes(header[4..8].try_into().unwrap()) as usize;
    if length > 16 * 1024 * 1024 {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "Frame length too large"));
    }
    let mut buffer = vec![0u8; length];
    pipe.read_exact(&mut buffer)?;
    let val = if buffer.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&buffer)
            .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?
    };
    Ok((opcode, val))
}

fn exchange(pipe: &mut (impl Read + Write), opcode: u32, payload: &Value) -> io::Result<()> {
    send_frame(pipe, opcode, payload)?;
    let (answer, _) = read_frame(pipe)?;
    if answer == CLOSE {
        return Err(io::ErrorKind::ConnectionAborted.into());
    }
    Ok(())
}

fn format_content(content: crate::app::DiscordLineContent, title: &str, artist: &str, album: &str) -> Option<String> {
    match content {
        crate::app::DiscordLineContent::Title => line(title),
        crate::app::DiscordLineContent::Artist => line(artist),
        crate::app::DiscordLineContent::Album => line(album),
        crate::app::DiscordLineContent::ArtistAlbum => {
            if !artist.is_empty() && !album.is_empty() {
                line(&format!("{artist} • {album}"))
            } else if !artist.is_empty() {
                line(artist)
            } else {
                line(album)
            }
        }
        crate::app::DiscordLineContent::Off => None,
    }
}

fn album_of(item: &Item) -> &str {
    if !item.extra.is_empty() {
        &item.extra
    } else {
        let parts: Vec<&str> = item.subtitle.split(" • ").collect();
        if parts.len() >= 2 {
            parts[1].trim()
        } else {
            ""
        }
    }
}

fn track_url(item: &Item) -> Option<String> {
    (!item.video_id.is_empty() && !crate::offline::is_local_id(&item.video_id))
        .then(|| format!("https://music.youtube.com/watch?v={}", item.video_id))
}

fn artist_url(item: &Item) -> Option<String> {
    let channel_id = (!item.artist_id.is_empty())
        .then_some(item.artist_id.as_str())
        .or_else(|| {
            item.artists
                .iter()
                .find_map(|(_, id)| (!id.is_empty()).then_some(id.as_str()))
        });
    channel_id
        .map(|id| format!("https://music.youtube.com/channel/{id}"))
        .or_else(|| track_url(item))
}

fn content_url(content: crate::app::DiscordLineContent, item: &Item) -> Option<String> {
    match content {
        crate::app::DiscordLineContent::Artist => artist_url(item),
        crate::app::DiscordLineContent::Title
        | crate::app::DiscordLineContent::Album
        | crate::app::DiscordLineContent::ArtistAlbum => track_url(item),
        crate::app::DiscordLineContent::Off => None,
    }
}

fn status_display_field(fmt: &DiscordFormat, headline: Headline) -> Option<u8> {
    match fmt.status_text {
        crate::app::DiscordStatusField::Line2Artist => Some(1),
        crate::app::DiscordStatusField::Line1Title => Some(2),
        crate::app::DiscordStatusField::Line3Album => {
            if fmt.line1 == crate::app::DiscordLineContent::Album {
                Some(2)
            } else {
                Some(1)
            }
        }
        crate::app::DiscordStatusField::ListeningToApp => Some(0),
        crate::app::DiscordStatusField::Custom => Some(0),
        crate::app::DiscordStatusField::None => None,
    }
    .or_else(|| {
        if fmt.status_text == crate::app::DiscordStatusField::None {
            None
        } else {
            Some(match headline {
                Headline::App | Headline::Custom => 0,
                Headline::Artist => 1,
                Headline::Song => 2,
            })
        }
    })
}

fn activity(
    item: &Item,
    cover: &str,
    headline: Headline,
    name: &str,
    started: u64,
    duration_ms: u64,
    fmt: DiscordFormat,
    playing: bool,
    party: Option<(&str, usize)>,
) -> Value {
    let app_name = if !fmt.app_name.is_empty() {
        fmt.app_name.as_str()
    } else if !name.is_empty() {
        name
    } else {
        "AURI"
    };

    if fmt.hide_details {
        let mut act = json!({
            "type": LISTENING,
            "name": app_name,
            "details": "Playing music",
        });
        act["assets"] = json!({
            "large_text": app_name,
        });
        apply_party(&mut act, party);
        return act;
    }

    let activity_name = if fmt.status_text == crate::app::DiscordStatusField::Custom && !name.is_empty() {
        name
    } else {
        app_name
    };

    let art_name = artist(item);
    let alb_name = album_of(item);
    let details_str = format_content(fmt.line1, &item.title, art_name, alb_name);
    let state_str = format_content(fmt.line2, &item.title, art_name, alb_name);
    let large_txt = format_content(fmt.line3, &item.title, art_name, alb_name).unwrap_or_else(|| app_name.to_string());

    let mut activity = json!({
        "type": LISTENING,
        "name": activity_name,
    });
    if let Some(field) = status_display_field(&fmt, headline) {
        activity["status_display_type"] = json!(field);
    }
    if let Some(details) = &details_str {
        activity["details"] = json!(details);
        if fmt.line1_clickable {
            if let Some(url) = content_url(fmt.line1, item) {
                activity["details_url"] = json!(url);
            }
        }
    }
    if let Some(state) = &state_str {
        activity["state"] = json!(state);
        if fmt.line2_clickable {
            if let Some(url) = content_url(fmt.line2, item) {
                activity["state_url"] = json!(url);
            }
        }
    }

    if fmt.progress_bar && playing {
        let start_secs = started / 1000;
        if duration_ms > 0 {
            let end_secs = (started + duration_ms) / 1000;
            activity["timestamps"] = json!({ "start": start_secs, "end": end_secs });
        } else {
            activity["timestamps"] = json!({ "start": start_secs });
        }
    }

    let mut assets = json!({
        "large_text": large_txt
    });
    if fmt.album_art && cover.starts_with("https://") {
        assets["large_image"] = json!(ytm::sized(cover, COVER_SIDE));
        if fmt.art_clickable {
            if let Some(url) = track_url(item) {
                assets["large_url"] = json!(url);
            }
        }
    }
    if fmt.provider_badge {
        assets["small_image"] = json!(PROVIDER_ICON_URL);
        assets["small_text"] = json!(app_name);
    }
    activity["assets"] = assets;

    // Discord RPC forbids combining custom URL `buttons` with `party` + `secrets` in the same
    // activity; prioritize native Join (`secrets` + `party`) while Listen Together is active.
    if party.is_some() {
        apply_party(&mut activity, party);
    } else {
        let mut buttons = Vec::new();
        let add_button = |b: crate::app::DiscordButtonOption, btns: &mut Vec<Value>| {
            match b {
                crate::app::DiscordButtonOption::ListenOnYtm => {
                    if let Some(url) = track_url(item) {
                        btns.push(json!({
                            "label": "Listen on YouTube Music",
                            "url": url
                        }));
                    }
                }
                crate::app::DiscordButtonOption::GetApp => {
                    btns.push(json!({
                        "label": format!("Get {}", app_name),
                        "url": "https://github.com/SuryakiranMK/AURI"
                    }));
                }
                crate::app::DiscordButtonOption::None => {}
            }
        };
        add_button(fmt.button1, &mut buttons);
        if buttons.len() < 2 {
            add_button(fmt.button2, &mut buttons);
        }
        if buttons.len() > 2 {
            buttons.truncate(2);
        }
        if !buttons.is_empty() {
            activity["buttons"] = json!(buttons);
        }
    }

    activity
}

/// The Listen Together party presence: sets the party size and native Discord
/// secrets so friends can click the native Discord "Join" / "Listen Together" button.
fn apply_party(activity: &mut Value, party: Option<(&str, usize)>) {
    if let Some((room, size)) = party {
        activity["party"] = json!({ "id": format!("party_{room}"), "size": [size.max(1), 20] });
        activity["secrets"] = json!({ "join": room });
    }
}

fn artist(item: &Item) -> &str {
    let mut parts = item.subtitle.split(" • ");
    let named = item
        .artists
        .first()
        .and_then(|(name, _)| parts.clone().find(|part| part.contains(name.as_str())));
    named.or_else(|| parts.next()).unwrap_or_default()
}

fn line(text: &str) -> Option<String> {
    let mut units = 0;
    let line: String = text
        .trim()
        .chars()
        .take_while(|letter| {
            units += letter.len_utf16();
            units <= LONGEST_LINE
        })
        .collect();
    (!line.is_empty()).then(|| format!("{line:<SHORTEST_LINE$}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    struct FakePipe {
        answer: io::Cursor<Vec<u8>>,
        written: Vec<u8>,
    }

    impl Read for FakePipe {
        fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
            self.answer.read(buffer)
        }
    }

    impl Write for FakePipe {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            self.written.write(bytes)
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    #[test]
    fn frames_are_an_opcode_a_length_and_json() {
        let talk = |answer: Vec<u8>| {
            let mut pipe = FakePipe {
                answer: io::Cursor::new(answer),
                written: Vec::new(),
            };
            let accepted = exchange(&mut pipe, HANDSHAKE, &json!({ "v": 1 })).is_ok();
            (accepted, pipe.written, pipe.answer.position())
        };
        let ready = frame(FRAME, &json!({ "evt": "READY" }));
        let (accepted, written, read) = talk(ready.clone());
        assert!(accepted);
        assert_eq!(written, b"\0\0\0\0\x07\0\0\0{\"v\":1}");
        assert_eq!(read, ready.len() as u64);
        assert!(!talk(frame(CLOSE, &json!({ "code": 4000 }))).0);
        assert!(!talk(ready[..ready.len() - 1].to_vec()).0);
        assert!(!talk(Vec::new()).0);
    }

    #[test]
    fn activity_names_the_song_its_artist_and_its_time_bar() {
        let song = |title: &str, subtitle: &str, artists: &[&str]| Item {
            title: title.to_owned(),
            subtitle: subtitle.to_owned(),
            artists: artists.iter().map(|name| (name.to_string(), String::new())).collect(),
            ..Item::default()
        };
        let cover = "https://lh3.googleusercontent.com/abc=w120-h120-l90-rj";
        let lucky = song("Get Lucky", "Daft Punk • Random Access Memories", &[]);
        let mut fmt = DiscordFormat::default();
        fmt.status_text = crate::app::DiscordStatusField::ListeningToApp;
        let shown = activity(&lucky, cover, Headline::App, "", 1000, 248_000, fmt.clone(), true, None);
        assert_eq!(shown["type"], 2);
        assert_eq!(shown["status_display_type"], 0);
        assert_eq!(shown["name"], "AURI");
        assert_eq!(activity(&lucky, cover, Headline::Artist, "", 0, 1, fmt.clone(), true, None)["status_display_type"], 0);
        assert_eq!(activity(&lucky, cover, Headline::Song, "", 0, 1, fmt.clone(), true, None)["status_display_type"], 0);
        assert_eq!(shown["details"], "Get Lucky");
        assert_eq!(shown["state"], "Daft Punk");
        assert_eq!(shown["timestamps"], json!({ "start": 1, "end": 249 }));
        assert_eq!(
            shown["assets"]["large_image"],
            "https://lh3.googleusercontent.com/abc=w512-h512-l90-rj"
        );
        assert_eq!(shown["assets"]["large_text"], "Random Access Memories");
        assert_eq!(shown["assets"]["small_image"], PROVIDER_ICON_URL);

        let video = activity(&song("7", "Video • Prince • 12M views", &["Prince"]), "", Headline::App, "", 0, 1, fmt.clone(), true, None);
        assert_eq!(video["details"], "7 ");
        assert_eq!(video["state"], "Prince");
        assert_eq!(video["assets"]["large_text"], "Prince");

        let mut fmt_off = fmt.clone();
        fmt_off.line3 = crate::app::DiscordLineContent::Off;
        let video_off = activity(&song("7", "Video • Prince • 12M views", &["Prince"]), "", Headline::App, "", 0, 1, fmt_off, true, None);
        assert_eq!(video_off["assets"]["large_text"], "AURI");

        let mut fmt_links = DiscordFormat::default();
        fmt_links.line1_clickable = true;
        fmt_links.line2_clickable = true;
        fmt_links.art_clickable = true;
        fmt_links.line1 = crate::app::DiscordLineContent::Off;
        let mut linked_item = song("Get Lucky", "Daft Punk • Random Access Memories", &[]);
        linked_item.video_id = "abc123".to_owned();
        linked_item.artist_id = "UCdaft".to_owned();
        let linked = activity(&linked_item, cover, Headline::App, "", 0, 248_000, fmt_links, true, None);
        assert!(linked.get("details").is_none());
        assert!(linked.get("details_url").is_none());
        assert_eq!(linked["state_url"], "https://music.youtube.com/channel/UCdaft");
        assert_eq!(linked["assets"]["large_url"], "https://music.youtube.com/watch?v=abc123");

        let unnamed = activity(&song(&"é😀".repeat(100), "", &[]), "", Headline::App, "", 0, 1, fmt.clone(), true, None);
        assert_eq!(unnamed["details"].as_str().unwrap().encode_utf16().count(), 127);
        assert!(unnamed.get("state").is_none());

        let (updates, inbox) = mpsc::channel();
        let mut discord = Discord { updates, shown: None };
        discord.show(Some((&lucky, cover)), Headline::App, "", 0, 248_000, fmt.clone(), true, None);
        discord.show(Some((&lucky, cover)), Headline::App, "", 0, 248_000, fmt.clone(), true, None);
        discord.show(Some((&lucky, cover)), Headline::Artist, "mine", 0, 248_000, fmt.clone(), true, None);
        discord.show(Some((&lucky, cover)), Headline::Custom, "mine", 0, 248_000, fmt.clone(), true, None);
        discord.show(Some((&lucky, cover)), Headline::Custom, "m", 0, 248_000, fmt.clone(), true, None);
        // Paused state should not resend every 2s as wall-clock advances.
        let mut fmt_paused = fmt.clone();
        fmt_paused.show_when_paused = true;
        discord.show(Some((&lucky, cover)), Headline::App, "", 5_000, 248_000, fmt_paused.clone(), false, None);
        std::thread::sleep(Duration::from_millis(5));
        discord.show(Some((&lucky, cover)), Headline::App, "", 5_000, 248_000, fmt_paused, false, None);
        let sent: Vec<_> = inbox
            .try_iter()
            .filter_map(|msg| match msg {
                WorkerMsg::Update(Some(shown)) => Some((shown["status_display_type"].clone(), shown["name"].clone())),
                _ => None,
            })
            .collect();
        let expected = [
            (json!(0), json!("AURI")),
            (json!(0), json!("AURI")),
            (json!(0), json!("mine")),
            (json!(0), json!("m")),
            (json!(0), json!("AURI")),
        ];
        assert_eq!(sent, expected);
    }

    #[test]
    fn listen_together_party_adds_a_join_invite_without_buttons() {
        let fmt = DiscordFormat::default();
        let lucky = Item {
            title: "Get Lucky".to_owned(),
            subtitle: "Daft Punk • Random Access Memories".to_owned(),
            video_id: "5NV6Rdv1a3I".to_owned(),
            ..Item::default()
        };
        let act = activity(&lucky, "", Headline::App, "", 0, 248_000, fmt, true, Some(("K7QX-9M2T-B4", 3)));
        assert_eq!(act["party"]["id"], "party_K7QX-9M2T-B4");
        assert_eq!(act["party"]["size"][0], 3);
        assert_eq!(act["party"]["size"][1], 20);
        assert_eq!(act["secrets"]["join"], "K7QX-9M2T-B4");
        assert!(act.get("buttons").is_none());
        let without = activity(&lucky, "", Headline::App, "", 0, 248_000, DiscordFormat::default(), true, None);
        assert!(without["party"].is_null());
        assert!(without["secrets"].is_null());
        assert_eq!(without["buttons"].as_array().map(Vec::len), Some(2));
    }

    #[test]
    fn reader_loop_handles_ping_join_and_close() {
        let mut stream = Vec::new();
        stream.extend_from_slice(&frame(PING, &json!({ "nonce": "ping123" })));
        stream.extend_from_slice(&frame(
            FRAME,
            &json!({
                "cmd": "DISPATCH",
                "evt": "ACTIVITY_JOIN",
                "data": { "secret": "ABCD-EFGH-JK" }
            }),
        ));
        stream.extend_from_slice(&frame(CLOSE, &json!({ "code": 4000 })));

        let mut cursor = io::Cursor::new(stream);
        let writer = Arc::new(Mutex::new(Vec::new()));
        let joined = Arc::new(Mutex::new(Vec::new()));
        let joined_clone = Arc::clone(&joined);

        reader_loop(
            &mut cursor,
            Arc::clone(&writer),
            move |secret| {
                joined_clone.lock().unwrap().push(secret);
            },
        );

        assert_eq!(*joined.lock().unwrap(), vec!["ABCD-EFGH-JK".to_string()]);

        let written = writer.lock().unwrap().clone();
        assert!(written.len() >= 8);
        let opcode = u32::from_le_bytes(written[0..4].try_into().unwrap());
        assert_eq!(opcode, PONG);
    }

    #[test]
    fn reader_loop_handles_frame_ping() {
        let mut stream = Vec::new();
        stream.extend_from_slice(&frame(FRAME, &json!({ "cmd": "PING", "nonce": "abc" })));
        stream.extend_from_slice(&frame(CLOSE, &json!({})));

        let mut cursor = io::Cursor::new(stream);
        let writer = Arc::new(Mutex::new(Vec::new()));

        reader_loop(&mut cursor, Arc::clone(&writer), |_| {});

        let written = writer.lock().unwrap().clone();
        assert!(written.len() >= 8);
        let opcode = u32::from_le_bytes(written[0..4].try_into().unwrap());
        assert_eq!(opcode, FRAME);
        let length = u32::from_le_bytes(written[4..8].try_into().unwrap()) as usize;
        let payload: Value = serde_json::from_slice(&written[8..8 + length]).unwrap();
        assert_eq!(payload["cmd"], "PONG");
        assert_eq!(payload["nonce"], "abc");
    }
}
