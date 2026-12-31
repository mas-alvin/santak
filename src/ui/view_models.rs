//! Serialized view-model projections derived deterministically from [`AppState`].

use serde::Serialize;

use crate::models::bookmark::BookmarkItem;
use crate::models::download::DownloadTask;
use crate::models::history::{HistoryEntry, VideoHistoryEntry};
use crate::models::settings::{AppSettings, UserAccountProfile};
use crate::models::speed_dial::{SpeedDialTile, TopCardItem};
use crate::models::tab::VideoPlaybackState;
use crate::models::theme::{ThemePalette, UiMetrics};
use crate::services::theme_loader::palette_for;
use crate::state::actions::{ActiveView, PanelKind};
use crate::state::browser::AppState;
use crate::ui::mobile_shell::build_omnibox_suggestions;

/// Omnibox projection rendered inside the top 50dp chrome bar.
#[derive(Debug, Clone, Serialize)]
pub struct OmniboxVm {
    pub url_text: String,
    pub is_home: bool,
    pub is_loading: bool,
    pub load_progress: f32,
    pub is_secure_https: bool,
    pub incognito: bool,
    pub is_bookmarked: bool,
    pub blocked_ads_on_page: u64,
    pub last_error: Option<String>,
}

/// Smart suggestion item projected for the `60dp` omnibox dropdown list.
#[derive(Debug, Clone, Serialize)]
pub struct OmniboxSuggestionVm {
    pub kind: String,
    pub title: String,
    pub url: String,
}

/// Tab switcher card projection.
#[derive(Debug, Clone, Serialize)]
pub struct TabCardVm {
    pub id: String,
    pub title: String,
    pub url: String,
    pub incognito: bool,
    pub is_active: bool,
}

/// Bottom 48dp navigation toolbar state.
#[derive(Debug, Clone, Serialize)]
pub struct BottomToolbarVm {
    pub can_go_back: bool,
    pub can_go_forward: bool,
    pub tab_count: usize,
    pub incognito_active: bool,
}

/// Complete mobile shell state sent over Tauri IPC or rendered by `mobile_shell`.
#[derive(Debug, Clone, Serialize)]
pub struct MobileShellSnapshot {
    pub active_screen: String,
    pub active_panel: Option<String>,
    pub palette: ThemePalette,
    pub metrics: UiMetrics,
    pub omnibox: OmniboxVm,
    pub suggestions: Vec<OmniboxSuggestionVm>,
    pub bottom_toolbar: BottomToolbarVm,
    pub tabs: Vec<TabCardVm>,
    pub speed_dial: Vec<SpeedDialTile>,
    pub top_cards: Vec<TopCardItem>,
    pub bookmarks: Vec<BookmarkItem>,
    pub history: Vec<HistoryEntry>,
    pub video_history: Vec<VideoHistoryEntry>,
    pub downloads: Vec<DownloadTask>,
    pub video_state: Option<VideoPlaybackState>,
    pub account_session: Option<UserAccountProfile>,
    pub settings: AppSettings,
    pub total_blocked_ads: u64,
}

impl MobileShellSnapshot {
    /// Projects an immutable UI snapshot from [`AppState`].
    #[must_use]
    pub fn from_state(state: &AppState) -> Self {
        let active_tab = state.tabs.iter().find(|t| t.id == state.active_tab_id);
        let (
            is_home,
            is_loading,
            load_progress,
            is_secure_https,
            incognito,
            can_go_back,
            can_go_forward,
            blocked_ads_on_page,
            video_state,
            last_error,
            active_url,
        ) = match active_tab {
            Some(tab) => (
                tab.is_home,
                tab.is_loading,
                tab.load_progress,
                tab.is_secure_https,
                tab.incognito,
                tab.can_go_back(),
                tab.can_go_forward(),
                tab.blocked_ads_on_page,
                tab.video_state.clone(),
                tab.last_error.clone(),
                tab.url.clone(),
            ),
            None => (
                true,
                false,
                0.0,
                false,
                false,
                false,
                false,
                0,
                None,
                None,
                String::new(),
            ),
        };

        let is_bookmarked = !active_url.is_empty()
            && state.bookmarks.iter().any(|b| b.url == active_url);

        let (active_screen, active_panel) = match state.active_view {
            ActiveView::Home => (String::from("home"), None),
            ActiveView::WebViewport => (String::from("web"), None),
            ActiveView::TabSwitcher => (String::from("tabs"), None),
            ActiveView::MenuDrawer => (String::from("menu"), None),
            ActiveView::Panel(kind) => (String::from("panel"), Some(panel_name(kind).to_owned())),
        };

        let tabs = state
            .tabs
            .iter()
            .map(|t| TabCardVm {
                id: t.id.to_string(),
                title: t.title.clone(),
                url: t.url.clone(),
                incognito: t.incognito,
                is_active: t.id == state.active_tab_id,
            })
            .collect();

        let suggestions =
            build_omnibox_suggestions(&state.omnibox_draft, &state.bookmarks, &state.history);

        Self {
            active_screen,
            active_panel,
            palette: palette_for(state.settings.theme_mode),
            metrics: UiMetrics::default(),
            omnibox: OmniboxVm {
                url_text: state.omnibox_draft.clone(),
                is_home,
                is_loading,
                load_progress,
                is_secure_https,
                incognito,
                is_bookmarked,
                blocked_ads_on_page,
                last_error,
            },
            suggestions,
            bottom_toolbar: BottomToolbarVm {
                can_go_back,
                can_go_forward,
                tab_count: state.tabs.len(),
                incognito_active: incognito,
            },
            tabs,
            speed_dial: state.speed_dial.clone(),
            top_cards: state.top_cards.clone(),
            bookmarks: state.bookmarks.clone(),
            history: state.history.clone(),
            video_history: state.video_history.clone(),
            downloads: state.downloads.clone(),
            video_state,
            account_session: state.account_session.clone(),
            settings: state.settings.clone(),
            total_blocked_ads: state.total_blocked_ads,
        }
    }
}

const fn panel_name(kind: PanelKind) -> &'static str {
    match kind {
        PanelKind::Bookmarks => "bookmarks",
        PanelKind::History => "history",
        PanelKind::Downloads => "downloads",
        PanelKind::AdBlock => "adblock",
        PanelKind::CloudDriveAccount => "account",
        PanelKind::Settings => "settings",
        PanelKind::UcShare => "uc_share",
    }
}
