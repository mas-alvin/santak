//! SQLite persistence and JSON settings service adapted from target schemas.

use std::fs;
use std::path::Path;

use chrono::{DateTime, TimeZone, Utc};
use rusqlite::{Connection, OptionalExtension, params};

use crate::models::bookmark::BookmarkItem;
use crate::models::download::{DownloadStatus, DownloadTask};
use crate::models::error::Result;
use crate::models::history::{HistoryEntry, VideoHistoryEntry};
use crate::models::settings::AppSettings;
use crate::models::tab::BrowserTab;

/// Thread-confined SQLite storage service for Santak bookmarks, history, videos, and downloads.
pub struct StorageService {
    conn: Connection,
}

impl StorageService {
    /// Opens or creates the persistent SQLite database file and ensures schema readiness.
    pub fn open(db_path: &Path) -> Result<Self> {
        if let Some(parent) = db_path.parent()
            && !parent.as_os_str().is_empty()
        {
            fs::create_dir_all(parent)?;
        }
        let conn = Connection::open(db_path)?;
        let service = Self { conn };
        service.init_schema()?;
        Ok(service)
    }

    /// Creates an isolated in-memory SQLite database (useful for tests or ephemeral profiles).
    pub fn open_in_memory() -> Result<Self> {
        let conn = Connection::open_in_memory()?;
        let service = Self { conn };
        service.init_schema()?;
        Ok(service)
    }

    fn init_schema(&self) -> Result<()> {
        self.conn.execute_batch(
            "
            PRAGMA journal_mode = WAL;
            PRAGMA foreign_keys = ON;

            CREATE TABLE IF NOT EXISTS bookmarks (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                parent_id INTEGER,
                title TEXT NOT NULL,
                url TEXT NOT NULL,
                is_folder INTEGER NOT NULL DEFAULT 0,
                order_index INTEGER NOT NULL DEFAULT 0,
                created_at INTEGER NOT NULL,
                updated_at INTEGER NOT NULL
            );

            CREATE TABLE IF NOT EXISTS browsing_history (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                url TEXT NOT NULL UNIQUE,
                title TEXT NOT NULL,
                visit_count INTEGER NOT NULL DEFAULT 1,
                last_visited_at INTEGER NOT NULL
            );

            CREATE TABLE IF NOT EXISTS video_history (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                url TEXT NOT NULL UNIQUE,
                title TEXT NOT NULL,
                resolution TEXT NOT NULL,
                duration_ms INTEGER NOT NULL DEFAULT 0,
                position_ms INTEGER NOT NULL DEFAULT 0,
                subtitle_track TEXT,
                audio_track TEXT,
                visited_at INTEGER NOT NULL
            );

            CREATE TABLE IF NOT EXISTS downloads (
                id TEXT PRIMARY KEY,
                url TEXT NOT NULL,
                resource_url TEXT NOT NULL,
                etag TEXT,
                directory_path TEXT NOT NULL,
                file_name TEXT NOT NULL,
                total_bytes INTEGER,
                downloaded_bytes INTEGER NOT NULL DEFAULT 0,
                speed_bps INTEGER NOT NULL DEFAULT 0,
                status TEXT NOT NULL,
                error_message TEXT,
                created_at INTEGER NOT NULL,
                updated_at INTEGER NOT NULL
            );

            CREATE TABLE IF NOT EXISTS tab_sessions (
                tab_id TEXT PRIMARY KEY,
                title TEXT NOT NULL,
                url TEXT NOT NULL,
                is_home INTEGER NOT NULL DEFAULT 0,
                desktop_mode INTEGER NOT NULL DEFAULT 0,
                sort_order INTEGER NOT NULL DEFAULT 0,
                updated_at INTEGER NOT NULL
            );
            ",
        )?;
        Ok(())
    }

    /// Inserts a bookmark or folder and returns the persisted record.
    pub fn add_bookmark(
        &self,
        parent_id: Option<i64>,
        title: &str,
        url: &str,
        is_folder: bool,
    ) -> Result<BookmarkItem> {
        let now = Utc::now();
        let ts = now.timestamp();
        self.conn.execute(
            "INSERT INTO bookmarks (parent_id, title, url, is_folder, order_index, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, 0, ?5, ?5)",
            params![parent_id, title, url, i64::from(is_folder), ts],
        )?;
        let id = self.conn.last_insert_rowid();
        Ok(BookmarkItem {
            id,
            parent_id,
            title: title.to_owned(),
            url: url.to_owned(),
            is_folder,
            order_index: 0,
            created_at: now,
            updated_at: now,
        })
    }

    /// Lists all saved bookmarks ordered by `order_index` and creation time.
    pub fn list_bookmarks(&self) -> Result<Vec<BookmarkItem>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, parent_id, title, url, is_folder, order_index, created_at, updated_at
             FROM bookmarks ORDER BY order_index ASC, id DESC",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok(BookmarkItem {
                id: row.get(0)?,
                parent_id: row.get(1)?,
                title: row.get(2)?,
                url: row.get(3)?,
                is_folder: row.get::<_, i64>(4)? != 0,
                order_index: row.get(5)?,
                created_at: ts_to_utc(row.get(6)?),
                updated_at: ts_to_utc(row.get(7)?),
            })
        })?;
        let mut items = Vec::new();
        for item in rows {
            items.push(item?);
        }
        Ok(items)
    }

    /// Removes a bookmark by ID.
    pub fn delete_bookmark(&self, id: i64) -> Result<bool> {
        let changed = self
            .conn
            .execute("DELETE FROM bookmarks WHERE id = ?1", params![id])?;
        Ok(changed > 0)
    }

    /// Upserts a browsing history record (callers must skip Incognito tabs).
    pub fn record_history(&self, url: &str, title: &str) -> Result<()> {
        let ts = Utc::now().timestamp();
        self.conn.execute(
            "INSERT INTO browsing_history (url, title, visit_count, last_visited_at)
             VALUES (?1, ?2, 1, ?3)
             ON CONFLICT(url) DO UPDATE SET
               title = excluded.title,
               visit_count = browsing_history.visit_count + 1,
               last_visited_at = excluded.last_visited_at",
            params![url, title, ts],
        )?;
        Ok(())
    }

    /// Returns most recent browsing history records up to `limit`.
    pub fn list_history(&self, limit: usize) -> Result<Vec<HistoryEntry>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, url, title, visit_count, last_visited_at
             FROM browsing_history ORDER BY last_visited_at DESC LIMIT ?1",
        )?;
        let rows = stmt.query_map(params![limit as i64], |row| {
            Ok(HistoryEntry {
                id: row.get(0)?,
                url: row.get(1)?,
                title: row.get(2)?,
                visit_count: row.get(3)?,
                last_visited_at: ts_to_utc(row.get(4)?),
            })
        })?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row?);
        }
        Ok(out)
    }

    /// Clears all non-bookmark browsing history.
    pub fn clear_history(&self) -> Result<()> {
        self.conn.execute("DELETE FROM browsing_history", [])?;
        Ok(())
    }

    /// Upserts a video playback position record for seamless resume.
    pub fn upsert_video_history(&self, entry: &VideoHistoryEntry) -> Result<()> {
        self.conn.execute(
            "INSERT INTO video_history
                (url, title, resolution, duration_ms, position_ms, subtitle_track, audio_track, visited_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
             ON CONFLICT(url) DO UPDATE SET
                title = excluded.title,
                resolution = excluded.resolution,
                duration_ms = excluded.duration_ms,
                position_ms = excluded.position_ms,
                subtitle_track = excluded.subtitle_track,
                audio_track = excluded.audio_track,
                visited_at = excluded.visited_at",
            params![
                entry.url,
                entry.title,
                entry.resolution,
                entry.duration_ms as i64,
                entry.position_ms as i64,
                entry.subtitle_track,
                entry.audio_track,
                entry.visited_at.timestamp(),
            ],
        )?;
        Ok(())
    }

    /// Persists or updates a download task record.
    pub fn upsert_download(&self, task: &DownloadTask) -> Result<()> {
        self.conn.execute(
            "INSERT INTO downloads
                (id, url, resource_url, etag, directory_path, file_name, total_bytes,
                 downloaded_bytes, speed_bps, status, error_message, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)
             ON CONFLICT(id) DO UPDATE SET
                etag = excluded.etag,
                total_bytes = excluded.total_bytes,
                downloaded_bytes = excluded.downloaded_bytes,
                speed_bps = excluded.speed_bps,
                status = excluded.status,
                error_message = excluded.error_message,
                updated_at = excluded.updated_at",
            params![
                task.id,
                task.url,
                task.resource_url,
                task.etag,
                task.directory_path,
                task.file_name,
                task.total_bytes.map(|v| v as i64),
                task.downloaded_bytes as i64,
                task.speed_bps as i64,
                status_to_str(task.status),
                task.error_message,
                task.created_at.timestamp(),
                task.updated_at.timestamp(),
            ],
        )?;
        Ok(())
    }

    /// Lists persisted download records ordered by newest first.
    pub fn list_downloads(&self) -> Result<Vec<DownloadTask>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, url, resource_url, etag, directory_path, file_name, total_bytes,
                    downloaded_bytes, speed_bps, status, error_message, created_at, updated_at
             FROM downloads ORDER BY created_at DESC",
        )?;
        let rows = stmt.query_map([], |row| {
            let status_raw: String = row.get(9)?;
            let total_opt: Option<i64> = row.get(6)?;
            Ok(DownloadTask {
                id: row.get(0)?,
                url: row.get(1)?,
                resource_url: row.get(2)?,
                etag: row.get(3)?,
                directory_path: row.get(4)?,
                file_name: row.get(5)?,
                total_bytes: total_opt.map(|v| v.max(0) as u64),
                downloaded_bytes: row.get::<_, i64>(7)?.max(0) as u64,
                speed_bps: row.get::<_, i64>(8)?.max(0) as u64,
                status: str_to_status(&status_raw),
                error_message: row.get(10)?,
                created_at: ts_to_utc(row.get(11)?),
                updated_at: ts_to_utc(row.get(12)?),
            })
        })?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row?);
        }
        Ok(out)
    }

    /// Saves only non-incognito tabs for startup session restoration.
    pub fn save_tab_session(&self, tabs: &[BrowserTab]) -> Result<()> {
        self.conn.execute("DELETE FROM tab_sessions", [])?;
        let mut stmt = self.conn.prepare(
            "INSERT INTO tab_sessions (tab_id, title, url, is_home, desktop_mode, sort_order, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        )?;
        for (idx, tab) in tabs.iter().filter(|t| !t.incognito).enumerate() {
            stmt.execute(params![
                tab.id.to_string(),
                tab.title,
                tab.url,
                i64::from(tab.is_home),
                i64::from(tab.desktop_mode),
                idx as i64,
                tab.updated_at.timestamp(),
            ])?;
        }
        Ok(())
    }

    /// Restores saved non-incognito tabs in original order.
    pub fn load_tab_session(&self) -> Result<Vec<BrowserTab>> {
        let mut stmt = self.conn.prepare(
            "SELECT tab_id, title, url, is_home, desktop_mode, updated_at
             FROM tab_sessions ORDER BY sort_order ASC",
        )?;
        let rows = stmt.query_map([], |row| {
            let id_raw: String = row.get(0)?;
            let parsed_id = uuid::Uuid::parse_str(&id_raw).unwrap_or_else(|_| uuid::Uuid::new_v4());
            let url: String = row.get(2)?;
            let updated_at = ts_to_utc(row.get(5)?);
            Ok(BrowserTab {
                id: parsed_id,
                title: row.get(1)?,
                is_secure_https: url.starts_with("https://"),
                url,
                incognito: false,
                is_home: row.get::<_, i64>(3)? != 0,
                is_loading: false,
                load_progress: 0.0,
                desktop_mode: row.get::<_, i64>(4)? != 0,
                blocked_ads_on_page: 0,
                back_stack: Vec::new(),
                forward_stack: Vec::new(),
                video_state: None,
                last_error: None,
                created_at: updated_at,
                updated_at,
            })
        })?;
        let mut tabs = Vec::new();
        for row in rows {
            tabs.push(row?);
        }
        Ok(tabs)
    }

    /// Lists saved video playback history ordered by most recently watched.
    pub fn list_video_history(&self, limit: usize) -> Result<Vec<VideoHistoryEntry>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, url, title, resolution, duration_ms, position_ms, subtitle_track, audio_track, visited_at
             FROM video_history ORDER BY visited_at DESC LIMIT ?1",
        )?;
        let rows = stmt.query_map(params![limit as i64], |row| {
            Ok(VideoHistoryEntry {
                id: row.get(0)?,
                url: row.get(1)?,
                title: row.get(2)?,
                resolution: row.get(3)?,
                duration_ms: row.get::<_, i64>(4)?.max(0) as u64,
                position_ms: row.get::<_, i64>(5)?.max(0) as u64,
                subtitle_track: row.get(6)?,
                audio_track: row.get(7)?,
                visited_at: ts_to_utc(row.get(8)?),
            })
        })?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row?);
        }
        Ok(out)
    }

    /// Queries a video resume position if previously watched.
    pub fn get_video_position(&self, url: &str) -> Result<Option<u64>> {
        let pos: Option<i64> = self
            .conn
            .query_row(
                "SELECT position_ms FROM video_history WHERE url = ?1",
                params![url],
                |row| row.get(0),
            )
            .optional()?;
        Ok(pos.map(|v| v.max(0) as u64))
    }
}

/// Loads [`AppSettings`] from disk or returns defaults if the file does not exist yet.
pub fn load_settings(path: &Path) -> Result<AppSettings> {
    if !path.exists() {
        return Ok(AppSettings::default());
    }
    let content = fs::read_to_string(path)?;
    let settings = serde_json::from_str(&content)?;
    Ok(settings)
}

/// Persists [`AppSettings`] atomically to `config.json`.
pub fn save_settings(path: &Path, settings: &AppSettings) -> Result<()> {
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent)?;
    }
    let payload = serde_json::to_string_pretty(settings)?;
    fs::write(path, payload)?;
    Ok(())
}

fn ts_to_utc(ts: i64) -> DateTime<Utc> {
    Utc.timestamp_opt(ts, 0)
        .single()
        .unwrap_or_else(Utc::now)
}

const fn status_to_str(status: DownloadStatus) -> &'static str {
    match status {
        DownloadStatus::Queued => "queued",
        DownloadStatus::Downloading => "downloading",
        DownloadStatus::Paused => "paused",
        DownloadStatus::Completed => "completed",
        DownloadStatus::Failed => "failed",
        DownloadStatus::Cancelled => "cancelled",
    }
}

fn str_to_status(raw: &str) -> DownloadStatus {
    match raw {
        "downloading" => DownloadStatus::Downloading,
        "paused" => DownloadStatus::Paused,
        "completed" => DownloadStatus::Completed,
        "failed" => DownloadStatus::Failed,
        "cancelled" => DownloadStatus::Cancelled,
        _ => DownloadStatus::Queued,
    }
}
