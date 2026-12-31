//! Home / Speed Dial tiles and TopCard models derived from `assets/top_sites.html`.

use serde::{Deserialize, Serialize};

/// Quick-launch tile displayed on the Santak Home / Speed Dial grid.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SpeedDialTile {
    pub id: String,
    pub title: String,
    pub url: String,
    pub badge_text: Option<String>,
    pub accent_hex: String,
}

/// Category card displayed below the Speed Dial grid.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TopCardItem {
    pub id: String,
    pub title: String,
    pub url: String,
    pub tag: Option<String>,
}
