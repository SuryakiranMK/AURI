use serde::{Deserialize, Serialize};
use serde_json::Value;

const SEARCH_API: &str = "https://archive.org/advancedsearch.php";
const METADATA_API: &str = "https://archive.org/metadata/";
const DOWNLOAD_BASE: &str = "https://archive.org/download/";
const IMG_BASE: &str = "https://archive.org/services/img/";

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArchiveItem {
    pub identifier: String,
    pub title: String,
    pub creator: String,
    pub year: String,
    pub downloads: u64,
    pub thumb_url: String,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArchiveTrack {
    pub identifier: String,
    pub filename: String,
    pub title: String,
    pub artist: String,
    pub album: String,
    pub track_num: u32,
    pub duration_secs: u64,
    pub size_bytes: u64,
    pub format_label: String,
    pub download_url: String,
    pub thumb_url: String,
}

pub fn encode_path_component(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for byte in input.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' | b'/' => {
                out.push(byte as char);
            }
            _ => {
                out.push_str(&format!("%{byte:02X}"));
            }
        }
    }
    out
}

pub fn search_flac(agent: &ureq::Agent, query: &str) -> Result<Vec<ArchiveItem>, String> {
    if crate::offline::is_offline_mode() {
        return Err("Offline Mode is active.".to_owned());
    }
    let clean = query.trim();
    if clean.is_empty() {
        return Ok(Vec::new());
    }
    let q = format!("({clean}) AND mediatype:audio AND format:Flac");
    let resp = agent
        .get(SEARCH_API)
        .query("q", &q)
        .query("fl[]", "identifier")
        .query("fl[]", "title")
        .query("fl[]", "creator")
        .query("fl[]", "year")
        .query("fl[]", "downloads")
        .query("sort[]", "downloads desc")
        .query("rows", "25")
        .query("output", "json")
        .call()
        .map_err(|e| format!("Archive search failed: {e}"))?;
    let json: Value = resp
        .into_json()
        .map_err(|e| format!("Invalid Archive response: {e}"))?;

    let docs = json
        .get("response")
        .and_then(|r| r.get("docs"))
        .and_then(|d| d.as_array())
        .cloned()
        .unwrap_or_default();

    let mut items = Vec::with_capacity(docs.len());
    for doc in docs {
        let Some(identifier) = doc.get("identifier").and_then(|v| v.as_str()) else {
            continue;
        };
        let title = doc
            .get("title")
            .and_then(value_to_string)
            .unwrap_or_else(|| identifier.to_owned());
        let creator = doc
            .get("creator")
            .and_then(value_to_string)
            .unwrap_or_default();
        let year = doc
            .get("year")
            .and_then(value_to_string)
            .unwrap_or_default();
        let downloads = doc.get("downloads").and_then(|v| v.as_u64()).unwrap_or(0);
        items.push(ArchiveItem {
            thumb_url: format!("{IMG_BASE}{identifier}"),
            identifier: identifier.to_owned(),
            title,
            creator,
            year,
            downloads,
        });
    }
    Ok(items)
}

pub fn fetch_item_tracks(
    agent: &ureq::Agent,
    item: &ArchiveItem,
) -> Result<Vec<ArchiveTrack>, String> {
    if crate::offline::is_offline_mode() {
        return Err("Offline Mode is active.".to_owned());
    }
    let url = format!("{METADATA_API}{}", item.identifier);
    let resp = agent
        .get(&url)
        .call()
        .map_err(|e| format!("Archive metadata failed: {e}"))?;
    let json: Value = resp
        .into_json()
        .map_err(|e| format!("Invalid Archive metadata: {e}"))?;

    let files = json
        .get("files")
        .and_then(|f| f.as_array())
        .cloned()
        .unwrap_or_default();

    let meta_title = json
        .get("metadata")
        .and_then(|m| m.get("title"))
        .and_then(value_to_string)
        .unwrap_or_else(|| item.title.clone());
    let meta_creator = json
        .get("metadata")
        .and_then(|m| m.get("creator"))
        .and_then(value_to_string)
        .unwrap_or_else(|| item.creator.clone());

    let mut tracks = Vec::new();
    for f in files {
        let Some(name) = f.get("name").and_then(|v| v.as_str()) else {
            continue;
        };
        let fmt = f
            .get("format")
            .and_then(|v| v.as_str())
            .unwrap_or("");
        let is_flac = name.to_ascii_lowercase().ends_with(".flac")
            || fmt.to_ascii_lowercase().contains("flac");
        if !is_flac {
            continue;
        }
        let title = f
            .get("title")
            .and_then(value_to_string)
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| {
                let stem = name.rsplit('/').next().unwrap_or(name);
                stem.strip_suffix(".flac")
                    .or_else(|| stem.strip_suffix(".FLAC"))
                    .unwrap_or(stem)
                    .to_owned()
            });
        let artist = f
            .get("artist")
            .or_else(|| f.get("creator"))
            .and_then(value_to_string)
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| meta_creator.clone());
        let album = f
            .get("album")
            .and_then(value_to_string)
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| meta_title.clone());
        let track_num = f
            .get("track")
            .and_then(value_to_string)
            .and_then(|s| s.split('/').next()?.trim().parse::<u32>().ok())
            .unwrap_or(0);
        let duration_secs = f
            .get("length")
            .and_then(value_to_string)
            .map(|s| parse_archive_length(&s))
            .unwrap_or(0);
        let size_bytes = f
            .get("size")
            .and_then(value_to_string)
            .and_then(|s| s.parse::<u64>().ok())
            .unwrap_or(0);
        let format_label = if fmt.to_ascii_lowercase().contains("24") {
            "24-bit FLAC".to_owned()
        } else {
            "FLAC".to_owned()
        };
        let encoded = encode_path_component(name);
        tracks.push(ArchiveTrack {
            identifier: item.identifier.clone(),
            filename: name.to_owned(),
            title,
            artist,
            album,
            track_num,
            duration_secs,
            size_bytes,
            format_label,
            download_url: format!("{DOWNLOAD_BASE}{}/{encoded}", item.identifier),
            thumb_url: item.thumb_url.clone(),
        });
    }

    tracks.sort_by(|a, b| {
        let ta = if a.track_num == 0 { u32::MAX } else { a.track_num };
        let tb = if b.track_num == 0 { u32::MAX } else { b.track_num };
        ta.cmp(&tb).then_with(|| a.filename.cmp(&b.filename))
    });
    Ok(tracks)
}

fn value_to_string(v: &Value) -> Option<String> {
    match v {
        Value::String(s) => Some(s.trim().to_owned()),
        Value::Number(n) => Some(n.to_string()),
        Value::Array(arr) => arr.first().and_then(value_to_string),
        _ => None,
    }
}

fn parse_archive_length(s: &str) -> u64 {
    let trimmed = s.trim();
    if let Ok(secs) = trimmed.parse::<f64>() {
        return secs.round().max(0.0) as u64;
    }
    let parts: Vec<u64> = trimmed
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
    fn test_encode_path_component() {
        assert_eq!(encode_path_component("01 My Song.flac"), "01%20My%20Song.flac");
        assert_eq!(encode_path_component("dir/a&b.flac"), "dir/a%26b.flac");
    }

    #[test]
    fn test_parse_archive_length() {
        assert_eq!(parse_archive_length("245.6"), 246);
        assert_eq!(parse_archive_length("4:05"), 245);
        assert_eq!(parse_archive_length("1:02:03"), 3723);
    }
}
