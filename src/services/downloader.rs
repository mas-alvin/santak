//! Async download manager foundation using `tokio` and `reqwest`.

use chrono::Utc;
use reqwest::Client;
use url::Url;
use uuid::Uuid;

use crate::models::download::{DownloadStatus, DownloadTask};
use crate::models::error::{Result, SantakError};

/// Manages HTTP downloads and builds safe local filenames.
#[derive(Debug, Clone)]
pub struct DownloadService {
    client: Client,
}

impl DownloadService {
    /// Initializes an HTTP client with rustls TLS and custom Santak/UC User-Agent.
    pub fn new(user_agent: &str) -> Result<Self> {
        let client = Client::builder().user_agent(user_agent).build()?;
        Ok(Self { client })
    }

    /// Returns a reference to the underlying `reqwest::Client`.
    #[must_use]
    pub fn client(&self) -> &Client {
        &self.client
    }

    /// Creates a new queued [`DownloadTask`] with sanitized target filename.
    pub fn prepare_task(
        &self,
        url: &str,
        directory_path: &str,
        suggested_name: Option<&str>,
    ) -> Result<DownloadTask> {
        let parsed = Url::parse(url)
            .map_err(|err| SantakError::InvalidUrl(format!("{url}: {err}")))?;
        let file_name = suggested_name
            .map(sanitize_filename)
            .filter(|name| !name.is_empty())
            .unwrap_or_else(|| derive_filename_from_url(&parsed));
        let now = Utc::now();

        Ok(DownloadTask {
            id: Uuid::new_v4().to_string(),
            url: parsed.to_string(),
            resource_url: parsed.to_string(),
            etag: None,
            directory_path: directory_path.to_owned(),
            file_name,
            total_bytes: None,
            downloaded_bytes: 0,
            speed_bps: 0,
            status: DownloadStatus::Queued,
            error_message: None,
            created_at: now,
            updated_at: now,
        })
    }
}

/// Derives a safe fallback filename from a URL path segment.
#[must_use]
pub fn derive_filename_from_url(url: &Url) -> String {
    let seg = url
        .path_segments()
        .and_then(|mut segments| segments.rfind(|s| !s.is_empty()))
        .unwrap_or("download.bin");
    let cleaned = sanitize_filename(seg);
    if cleaned.is_empty() {
        String::from("download.bin")
    } else {
        cleaned
    }
}

/// Strips path traversal and control characters from user-supplied filenames.
#[must_use]
pub fn sanitize_filename(raw: &str) -> String {
    raw.chars()
        .filter(|ch| !ch.is_control() && !matches!(ch, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|'))
        .collect::<String>()
        .trim_matches('.')
        .trim()
        .to_owned()
}
