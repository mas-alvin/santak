//! Browser tab, navigation stack, and video playback overlay state models.

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Unique identifier for a browser tab.
pub type TabId = Uuid;

/// Represents a single entry in a tab's navigation history stack.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NavigationEntry {
    pub url: String,
    pub title: String,
    pub visited_at: DateTime<Utc>,
}

/// Active media playback telemetry when a video page or UC Share player is open.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VideoPlaybackState {
    pub media_url: String,
    pub title: String,
    pub is_playing: bool,
    pub position_ms: u64,
    pub duration_ms: u64,
    pub playback_speed: f32,
    pub resolution: String,
    pub subtitle_track: Option<String>,
    pub audio_track: Option<String>,
    pub is_fullscreen: bool,
}

impl Default for VideoPlaybackState {
    fn default() -> Self {
        Self {
            media_url: String::new(),
            title: String::new(),
            is_playing: false,
            position_ms: 0,
            duration_ms: 0,
            playback_speed: 1.0,
            resolution: String::from("Auto"),
            subtitle_track: None,
            audio_track: None,
            is_fullscreen: false,
        }
    }
}

/// State of one browser tab (either normal persistent context or isolated Incognito).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BrowserTab {
    pub id: TabId,
    pub title: String,
    pub url: String,
    pub incognito: bool,
    pub is_home: bool,
    pub is_loading: bool,
    pub load_progress: f32,
    pub is_secure_https: bool,
    pub desktop_mode: bool,
    pub blocked_ads_on_page: u64,
    pub back_stack: Vec<NavigationEntry>,
    pub forward_stack: Vec<NavigationEntry>,
    pub video_state: Option<VideoPlaybackState>,
    pub last_error: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl BrowserTab {
    /// Creates a new tab starting on the Home / Speed Dial screen.
    #[must_use]
    pub fn new_home(incognito: bool) -> Self {
        let now = Utc::now();
        Self {
            id: Uuid::new_v4(),
            title: if incognito {
                String::from("Incognito")
            } else {
                String::from("Santak Home")
            },
            url: String::from("ucweb://home"),
            incognito,
            is_home: true,
            is_loading: false,
            load_progress: 0.0,
            is_secure_https: false,
            desktop_mode: false,
            blocked_ads_on_page: 0,
            back_stack: Vec::new(),
            forward_stack: Vec::new(),
            video_state: None,
            last_error: None,
            created_at: now,
            updated_at: now,
        }
    }

    /// Returns whether backward navigation is available for this tab.
    #[must_use]
    pub fn can_go_back(&self) -> bool {
        !self.back_stack.is_empty()
    }

    /// Returns whether forward navigation is available for this tab.
    #[must_use]
    pub fn can_go_forward(&self) -> bool {
        !self.forward_stack.is_empty()
    }
}
