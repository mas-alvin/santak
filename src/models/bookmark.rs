//! Bookmark model adapted cleanly from target `bookmark` SQLite schema.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// A user bookmark or bookmark folder stored in SQLite.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BookmarkItem {
    pub id: i64,
    pub parent_id: Option<i64>,
    pub title: String,
    pub url: String,
    pub is_folder: bool,
    pub order_index: i32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}
