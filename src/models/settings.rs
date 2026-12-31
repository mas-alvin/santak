//! User settings, search engine choices, UA profiles, and Google/UC web account state.

use serde::{Deserialize, Serialize};

use super::theme::{ThemeMode, WebpageTheme};

/// Default search engine selected in settings.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SearchEngine {
    #[default]
    Google,
    DuckDuckGo,
    Bing,
}

impl SearchEngine {
    /// Formats a search query URL safely.
    #[must_use]
    pub fn build_query_url(self, encoded_query: &str) -> String {
        match self {
            Self::Google => format!("https://www.google.com/search?q={encoded_query}"),
            Self::DuckDuckGo => format!("https://duckduckgo.com/?q={encoded_query}"),
            Self::Bing => format!("https://www.bing.com/search?q={encoded_query}"),
        }
    }
}

/// User-Agent compatibility profile for WebView requests.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UserAgentProfile {
    /// Mobile UC Browser identity (default for mobile-first experience and `uc-share.com`).
    #[default]
    UcMobile,
    /// Desktop UC Browser identity for desktop-mode sites.
    UcDesktop,
    /// Standard Chromium/WebView identity (fallback for strict OAuth portals like Google Sign-In).
    StandardWeb,
}

/// Persistent user configuration persisted in `config.json`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AppSettings {
    pub theme_mode: ThemeMode,
    pub webpage_theme: WebpageTheme,
    pub search_engine: SearchEngine,
    pub user_agent_profile: UserAgentProfile,
    pub adblock_enabled: bool,
    pub block_third_party_trackers: bool,
    pub restore_tabs_on_startup: bool,
    pub preferred_language: String,
    pub download_directory: String,
    #[serde(default)]
    pub active_account: Option<UserAccountProfile>,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            theme_mode: ThemeMode::Default,
            webpage_theme: WebpageTheme::Classic,
            search_engine: SearchEngine::Google,
            user_agent_profile: UserAgentProfile::UcMobile,
            adblock_enabled: true,
            block_third_party_trackers: true,
            restore_tabs_on_startup: true,
            preferred_language: String::from("id"),
            download_directory: String::from("Downloads/Santak"),
            active_account: None,
        }
    }
}

/// Active web account session metadata observed inside the persistent `WebContext`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UserAccountProfile {
    pub provider: String,
    pub display_name: String,
    pub email: Option<String>,
    pub cloud_drive_connected: bool,
}
