//! Clean-room native client for resolving `uc-share.com` folders and MP4 video streams in-app.

use std::time::Duration;

use reqwest::Client;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use url::Url;

use crate::models::error::{Result, SantakError};
use crate::models::settings::UserAgentProfile;
use crate::services::ua::user_agent_for;

const M_INTLDRIVE_BASE: &str = "https://m-intldrive.ucweb.com";
const UC_SHARE_REFERER: &str = "https://uc-share.com/";

/// Single folder or media entry inside a resolved UC Share folder.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UcShareItem {
    pub fid: String,
    pub file_name: String,
    pub is_dir: bool,
    pub is_video: bool,
    pub size: u64,
    pub duration_secs: u64,
    pub share_fid_token: String,
    pub format_type: String,
}

/// Resolved share directory listing ready for Santak's native in-app media view.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UcShareListing {
    pub pwd_id: String,
    pub title: String,
    pub stoken: String,
    pub current_dir_fid: String,
    pub current_dir_name: String,
    pub is_root: bool,
    pub items: Vec<UcShareItem>,
}

/// Resolved direct MP4 stream metadata for Santak's native in-app video player.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UcSharePlayable {
    pub fid: String,
    pub title: String,
    pub stream_url: String,
    pub format: String,
    pub width: u32,
    pub height: u32,
    pub preview_duration_secs: u64,
    pub total_duration_secs: u64,
    pub size: u64,
}

/// Clean-room HTTP client that resolves `uc-share.com` folders and video streams
/// natively without opening an external browser or redirecting to UC Browser / Play Store.
pub struct UcShareService {
    client: Client,
}

impl UcShareService {
    /// Creates a configured client using the standard mobile browser identity.
    pub fn new() -> Result<Self> {
        let ua = user_agent_for(UserAgentProfile::StandardWeb, "id");
        let client = Client::builder()
            .user_agent(ua)
            .timeout(Duration::from_secs(20))
            .build()?;
        Ok(Self { client })
    }

    /// Extracts `<pwd_id>` when `raw_url` is a `uc-share.com/s/<id>` (or `ucshare.*/s/<id>`) link.
    #[must_use]
    pub fn extract_pwd_id(raw_url: &str) -> Option<String> {
        let parsed = Url::parse(raw_url.trim()).ok()?;
        let host = parsed.host_str()?.to_ascii_lowercase();
        let is_uc_share_domain = host == "uc-share.com"
            || host.ends_with(".uc-share.com")
            || host == "ucshare.app"
            || host.ends_with(".ucshare.app")
            || host.starts_with("ucshare.");
        if !is_uc_share_domain {
            return None;
        }
        let mut segments = parsed.path_segments()?;
        while let Some(seg) = segments.next() {
            if seg == "s" {
                let candidate = segments.next()?.trim();
                if !candidate.is_empty()
                    && candidate.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
                {
                    return Some(candidate.to_owned());
                }
                return None;
            }
        }
        None
    }

    /// Returns true if `raw_url` points to an inline-playable UC Share `/s/<id>` target.
    #[must_use]
    pub fn is_share_media_link(raw_url: &str) -> bool {
        Self::extract_pwd_id(raw_url).is_some()
    }

    /// Loads a share link and lists either `dir_fid`, the auto-opened single subfolder, or root items.
    pub async fn load_share(&self, raw_url: &str, dir_fid: Option<&str>) -> Result<UcShareListing> {
        let pwd_id = Self::extract_pwd_id(raw_url).ok_or_else(|| {
            SantakError::InvalidUrl(format!("not a valid uc-share.com/s/<id> URL: {raw_url}"))
        })?;
        let page_url = format!("https://uc-share.com/s/{pwd_id}?la=id");
        let html = self.client.get(&page_url).send().await?.text().await?;
        let props = extract_initial_props(&html)?;

        let stoken = props
            .pointer("/initialData/stokenDetail/stoken")
            .and_then(Value::as_str)
            .map(str::to_owned)
            .ok_or_else(|| {
                SantakError::InvalidUrl(String::from(
                    "missing stoken in share page (link may be expired or require passcode)",
                ))
            })?;

        let share_title = props
            .pointer("/initialData/shareDetail/share/title")
            .and_then(Value::as_str)
            .unwrap_or("UC Share Video")
            .to_owned();

        let root_items = props
            .pointer("/initialData/shareDetail/list")
            .and_then(Value::as_array)
            .map(|arr| arr.iter().filter_map(parse_share_item).collect::<Vec<_>>())
            .unwrap_or_default();

        if let Some(target_fid) = dir_fid.filter(|s| !s.trim().is_empty() && *s != "0") {
            let items = self.fetch_folder_items(&pwd_id, &stoken, target_fid).await?;
            let dir_name = root_items
                .iter()
                .find(|it| it.fid == target_fid)
                .map_or_else(|| share_title.clone(), |it| it.file_name.clone());
            return Ok(UcShareListing {
                pwd_id,
                title: share_title,
                stoken,
                current_dir_fid: target_fid.to_owned(),
                current_dir_name: dir_name,
                is_root: false,
                items,
            });
        }

        if root_items.len() == 1 && root_items[0].is_dir {
            let folder = &root_items[0];
            let items = self.fetch_folder_items(&pwd_id, &stoken, &folder.fid).await?;
            return Ok(UcShareListing {
                pwd_id,
                title: share_title,
                stoken,
                current_dir_fid: folder.fid.clone(),
                current_dir_name: folder.file_name.clone(),
                is_root: true,
                items,
            });
        }

        Ok(UcShareListing {
            pwd_id,
            title: share_title.clone(),
            stoken,
            current_dir_fid: String::from("0"),
            current_dir_name: share_title,
            is_root: true,
            items: root_items,
        })
    }

    async fn fetch_folder_items(
        &self,
        pwd_id: &str,
        stoken: &str,
        pdir_fid: &str,
    ) -> Result<Vec<UcShareItem>> {
        let mut endpoint = parse_endpoint("/1/clouddrive/share/sharepage/detail")?;
        endpoint
            .query_pairs_mut()
            .append_pair("pr", "UCBrowser")
            .append_pair("fr", "h5")
            .append_pair("pwd_id", pwd_id)
            .append_pair("stoken", stoken)
            .append_pair("pdir_fid", pdir_fid)
            .append_pair("force", "0")
            .append_pair("_page", "1")
            .append_pair("_size", "50")
            .append_pair("_fetch_banner", "0")
            .append_pair("_fetch_share", "0")
            .append_pair("_fetch_total", "1")
            .append_pair("_sort", "");

        let body: Value = self
            .client
            .get(endpoint)
            .header("Origin", "https://uc-share.com")
            .header("Referer", UC_SHARE_REFERER)
            .send()
            .await?
            .json()
            .await?;

        let items = body
            .pointer("/data/list")
            .and_then(Value::as_array)
            .map(|arr| arr.iter().filter_map(parse_share_item).collect::<Vec<_>>())
            .unwrap_or_default();
        Ok(items)
    }

    /// Resolves a direct MP4 playback stream URL for an item inside a UC Share link.
    pub async fn resolve_video_stream(
        &self,
        pwd_id: &str,
        stoken: &str,
        fid: &str,
        fid_token: &str,
        title: &str,
        total_duration_secs: u64,
    ) -> Result<UcSharePlayable> {
        let mut endpoint = parse_endpoint("/1/clouddrive/share/sharepage/video_preview")?;
        endpoint
            .query_pairs_mut()
            .append_pair("pr", "UCBrowser")
            .append_pair("fr", "h5")
            .append_pair("pwd_id", pwd_id)
            .append_pair("stoken", stoken)
            .append_pair("fid", fid)
            .append_pair("fid_token", fid_token);

        let body: Value = self
            .client
            .get(endpoint)
            .header("Origin", "https://uc-share.com")
            .header("Referer", UC_SHARE_REFERER)
            .header("x-clouddrive-st", "")
            .send()
            .await?
            .json()
            .await?;

        parse_video_preview_response(fid, title, total_duration_secs, &body)
    }
}

fn parse_endpoint(path: &str) -> Result<Url> {
    Url::parse(&format!("{M_INTLDRIVE_BASE}{path}"))
        .map_err(|err| SantakError::InvalidUrl(err.to_string()))
}

/// Extracts `window.__INITIAL_PROPS__ = {...}` JSON safely using brace matching.
pub fn extract_initial_props(html: &str) -> Result<Value> {
    let marker = "window.__INITIAL_PROPS__";
    let marker_idx = html.find(marker).ok_or_else(|| {
        SantakError::InvalidUrl(String::from("missing __INITIAL_PROPS__ in UC Share page"))
    })?;
    let after = &html[marker_idx + marker.len()..];
    let brace_offset = after.find('{').ok_or_else(|| {
        SantakError::InvalidUrl(String::from("malformed __INITIAL_PROPS__ JSON start"))
    })?;
    let json_slice = &after[brace_offset..];

    let mut depth = 0usize;
    let mut in_string = false;
    let mut escaped = false;
    let mut end_idx = None;

    for (idx, ch) in json_slice.char_indices() {
        if in_string {
            if escaped {
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == '"' {
                in_string = false;
            }
            continue;
        }
        match ch {
            '"' => in_string = true,
            '{' => depth += 1,
            '}' => {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    end_idx = Some(idx);
                    break;
                }
            }
            _ => {}
        }
    }

    let end = end_idx.ok_or_else(|| {
        SantakError::InvalidUrl(String::from("unterminated __INITIAL_PROPS__ JSON block"))
    })?;
    Ok(serde_json::from_str(&json_slice[..=end])?)
}

fn parse_share_item(raw: &Value) -> Option<UcShareItem> {
    let fid = raw.get("fid").and_then(Value::as_str)?.to_owned();
    let file_name = raw
        .get("file_name")
        .and_then(Value::as_str)
        .unwrap_or("Media")
        .to_owned();
    let file_type = raw.get("file_type").and_then(Value::as_u64).unwrap_or(1);
    let is_dir = file_type == 0 || raw.get("dir").and_then(Value::as_bool) == Some(true);
    let format_type = raw
        .get("format_type")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_owned();
    let category = raw.get("category").and_then(Value::as_u64).unwrap_or(0);
    let is_video = !is_dir
        && (format_type.starts_with("video/")
            || category == 1
            || category == 6
            || matches_video_ext(&file_name));

    Some(UcShareItem {
        fid,
        file_name,
        is_dir,
        is_video,
        size: raw.get("size").and_then(Value::as_u64).unwrap_or(0),
        duration_secs: raw.get("duration").and_then(Value::as_u64).unwrap_or(0),
        share_fid_token: raw
            .get("share_fid_token")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_owned(),
        format_type,
    })
}

fn parse_video_preview_response(
    fid: &str,
    title: &str,
    fallback_total_secs: u64,
    body: &Value,
) -> Result<UcSharePlayable> {
    let play_info = body.pointer("/data/play_info").ok_or_else(|| {
        let msg = body
            .get("message")
            .and_then(Value::as_str)
            .unwrap_or("video stream unavailable");
        SantakError::InvalidUrl(format!("UC Share video error: {msg}"))
    })?;
    let stream_url = play_info
        .get("url")
        .and_then(Value::as_str)
        .filter(|u| !u.is_empty())
        .ok_or_else(|| SantakError::InvalidUrl(String::from("empty play_info.url")))?
        .to_owned();

    let preview_duration_secs = play_info.get("duration").and_then(Value::as_u64).unwrap_or(0);
    let total_duration_secs = body
        .pointer("/data/duration")
        .and_then(Value::as_u64)
        .unwrap_or(fallback_total_secs);

    Ok(UcSharePlayable {
        fid: fid.to_owned(),
        title: title.to_owned(),
        stream_url,
        format: play_info
            .get("format")
            .and_then(Value::as_str)
            .unwrap_or("mp4")
            .to_owned(),
        width: play_info.get("width").and_then(Value::as_u64).unwrap_or(0) as u32,
        height: play_info.get("height").and_then(Value::as_u64).unwrap_or(0) as u32,
        preview_duration_secs,
        total_duration_secs,
        size: play_info.get("size").and_then(Value::as_u64).unwrap_or(0),
    })
}

fn matches_video_ext(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    lower.ends_with(".mp4")
        || lower.ends_with(".mkv")
        || lower.ends_with(".webm")
        || lower.ends_with(".mov")
        || lower.ends_with(".m3u8")
        || lower.ends_with(".avi")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_pwd_id_from_uc_share_links_only() {
        assert_eq!(
            UcShareService::extract_pwd_id("https://uc-share.com/s/c19d075651be4?la=id").as_deref(),
            Some("c19d075651be4")
        );
        assert_eq!(
            UcShareService::extract_pwd_id("https://drive.uc-share.com/s/abc123").as_deref(),
            Some("abc123")
        );
        assert_eq!(UcShareService::extract_pwd_id("https://uc-share.com/"), None);
        assert_eq!(UcShareService::extract_pwd_id("https://example.org/s/abc"), None);
    }

    #[test]
    fn parses_initial_props_and_video_preview_payload() -> Result<()> {
        let html = r#"<html><body><script>window.__INITIAL_PROPS__ = {"initialData":{"stokenDetail":{"stoken":"tok=="},"shareDetail":{"share":{"title":"Test {braces}"},"list":[{"fid":"dir1","file_name":"Folder","file_type":0,"dir":true}]}}};</script></body></html>"#;
        let parsed = extract_initial_props(html)?;
        assert_eq!(
            parsed.pointer("/initialData/stokenDetail/stoken").and_then(Value::as_str),
            Some("tok==")
        );

        let vp = serde_json::json!({
            "status": 200,
            "code": 0,
            "data": {
                "duration": 148,
                "play_info": {
                    "duration": 120,
                    "size": 5843861,
                    "format": "mp4",
                    "width": 262,
                    "height": 480,
                    "url": "https://cdn.example.invalid/video.mp4"
                }
            }
        });
        let playable = parse_video_preview_response("f1", "Clip", 148, &vp)?;
        assert_eq!(playable.stream_url, "https://cdn.example.invalid/video.mp4");
        assert_eq!(playable.preview_duration_secs, 120);
        assert_eq!(playable.total_duration_secs, 148);
        Ok(())
    }
}
