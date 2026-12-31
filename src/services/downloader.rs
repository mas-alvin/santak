//! Async streaming download manager using `tokio` and `reqwest`.

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;

use chrono::Utc;
use reqwest::Client;
use reqwest::header::ETAG;
use tokio::fs::{self, File};
use tokio::io::AsyncWriteExt;
use tokio::sync::mpsc;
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

    /// Streams an HTTP download to disk asynchronously, reporting progress via `progress_tx`.
    pub async fn execute_download(
        &self,
        mut task: DownloadTask,
        cancel_flag: Arc<AtomicBool>,
        progress_tx: Option<mpsc::UnboundedSender<DownloadTask>>,
    ) -> Result<DownloadTask> {
        let dir = PathBuf::from(&task.directory_path);
        fs::create_dir_all(&dir).await?;
        let target_path = dir.join(&task.file_name);

        let mut response = self.client.get(&task.url).send().await?.error_for_status()?;
        task.resource_url = response.url().to_string();
        task.total_bytes = response.content_length();
        task.etag = response
            .headers()
            .get(ETAG)
            .and_then(|v| v.to_str().ok())
            .map(str::to_owned);
        task.status = DownloadStatus::Downloading;
        task.updated_at = Utc::now();
        emit_progress(&progress_tx, &task);

        let mut file = File::create(&target_path).await?;
        let started_at = Instant::now();
        let mut last_emit = Instant::now();

        while let Some(chunk) = response.chunk().await? {
            if cancel_flag.load(Ordering::Relaxed) {
                task.status = DownloadStatus::Cancelled;
                task.speed_bps = 0;
                task.updated_at = Utc::now();
                emit_progress(&progress_tx, &task);
                drop(file);
                let _ = fs::remove_file(&target_path).await;
                return Ok(task);
            }

            file.write_all(&chunk).await?;
            task.downloaded_bytes = task.downloaded_bytes.saturating_add(chunk.len() as u64);

            let elapsed_secs = started_at.elapsed().as_secs_f64().max(0.001);
            task.speed_bps = (task.downloaded_bytes as f64 / elapsed_secs) as u64;
            task.updated_at = Utc::now();

            if last_emit.elapsed().as_millis() >= 150 {
                emit_progress(&progress_tx, &task);
                last_emit = Instant::now();
            }
        }

        file.flush().await?;
        task.status = DownloadStatus::Completed;
        task.speed_bps = 0;
        task.updated_at = Utc::now();
        emit_progress(&progress_tx, &task);
        Ok(task)
    }
}

fn emit_progress(tx: &Option<mpsc::UnboundedSender<DownloadTask>>, task: &DownloadTask) {
    if let Some(sender) = tx {
        let _ = sender.send(task.clone());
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
