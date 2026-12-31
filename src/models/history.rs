//! Browsing and video playback history models.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// Standard webpage visit history record (never persisted for Incognito tabs).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HistoryEntry {
    pub id: i64,
    pub url: String,
    pub title: String,
    pub visit_count: u32,
    pub last_visited_at: DateTime<Utc>,
}

/// Video resume and metadata record adapted from target `video` and `history` tables.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct VideoHistoryEntry {
    pub id: i64,
    pub url: String,
    pub title: String,
    pub resolution: String,
    pub duration_ms: u64,
    pub position_ms: u64,
    pub subtitle_track: Option<String>,
    pub audio_track: Option<String>,
    pub visited_at: DateTime<Utc>,
}
