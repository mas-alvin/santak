//! Central application state machine with strict Incognito non-persistence guarantees.

use std::path::PathBuf;

use chrono::Utc;

use crate::models::bookmark::BookmarkItem;
use crate::models::deep_link::DeepLinkAction;
use crate::models::download::DownloadTask;
use crate::models::error::{Result, SantakError};
use crate::models::history::{HistoryEntry, VideoHistoryEntry};
use crate::models::settings::{AppSettings, UserAccountProfile};
use crate::models::speed_dial::{SpeedDialTile, TopCardItem};
use crate::models::tab::{BrowserTab, NavigationEntry, TabId, VideoPlaybackState};
use crate::services::deep_link::resolve_omnibox_input;
use crate::services::storage::{StorageService, load_settings, save_settings};
use crate::services::uc_share::UcShareService;

use super::actions::{ActiveView, BrowserAction, PanelKind};

/// Holds the full runtime state of Santak and optional SQLite storage backend.
pub struct AppState {
    pub tabs: Vec<BrowserTab>,
    pub active_tab_id: TabId,
    pub active_view: ActiveView,
    pub omnibox_draft: String,
    pub settings: AppSettings,
    pub bookmarks: Vec<BookmarkItem>,
    pub history: Vec<HistoryEntry>,
    pub video_history: Vec<VideoHistoryEntry>,
    pub downloads: Vec<DownloadTask>,
    pub speed_dial: Vec<SpeedDialTile>,
    pub top_cards: Vec<TopCardItem>,
    pub account_session: Option<UserAccountProfile>,
    pub total_blocked_ads: u64,
    storage: Option<StorageService>,
    config_path: Option<PathBuf>,
}

impl AppState {
    /// Creates a new in-memory [`AppState`] seeded with default mobile Speed Dial tiles.
    #[must_use]
    pub fn new_ephemeral(settings: AppSettings) -> Self {
        let initial_tab = BrowserTab::new_home(false);
        let active_tab_id = initial_tab.id;
        let account_session = settings.active_account.clone();
        Self {
            tabs: vec![initial_tab],
            active_tab_id,
            active_view: ActiveView::Home,
            omnibox_draft: String::new(),
            settings,
            bookmarks: Vec::new(),
            history: Vec::new(),
            video_history: Vec::new(),
            downloads: Vec::new(),
            speed_dial: default_speed_dial_tiles(),
            top_cards: default_top_cards(),
            account_session,
            total_blocked_ads: 0,
            storage: None,
            config_path: None,
        }
    }

    /// Opens persistent SQLite storage and JSON settings from `data_dir`.
    pub fn open_persistent(data_dir: &std::path::Path) -> Result<Self> {
        let config_path = data_dir.join("config.json");
        let db_path = data_dir.join("santak.db");
        let settings = load_settings(&config_path)?;
        let storage = StorageService::open(&db_path)?;
        let mut state = Self::with_storage(settings, storage)?;
        state.config_path = Some(config_path);
        Ok(state)
    }

    /// Creates an [`AppState`] backed by persistent SQLite storage and optional JSON config path.
    pub fn with_storage(settings: AppSettings, storage: StorageService) -> Result<Self> {
        let bookmarks = storage.list_bookmarks()?;
        let history = storage.list_history(200)?;
        let video_history = storage.list_video_history(100)?;
        let downloads = storage.list_downloads()?;
        let restored_tabs = if settings.restore_tabs_on_startup {
            storage.load_tab_session()?
        } else {
            Vec::new()
        };

        let mut state = Self::new_ephemeral(settings);
        if !restored_tabs.is_empty() {
            state.active_tab_id = restored_tabs[0].id;
            state.active_view = view_for_tab(restored_tabs[0].is_home, &restored_tabs[0].url);
            state.omnibox_draft = if restored_tabs[0].is_home {
                String::new()
            } else {
                restored_tabs[0].url.clone()
            };
            state.tabs = restored_tabs;
        }
        state.bookmarks = bookmarks;
        state.history = history;
        state.video_history = video_history;
        state.downloads = downloads;
        state.storage = Some(storage);
        Ok(state)
    }

    /// Returns a reference to the currently active tab.
    pub fn active_tab(&self) -> Result<&BrowserTab> {
        self.tabs
            .iter()
            .find(|t| t.id == self.active_tab_id)
            .ok_or_else(|| SantakError::NotFound {
                kind: "tab",
                id: self.active_tab_id.to_string(),
            })
    }

    /// Returns a mutable reference to the currently active tab.
    pub fn active_tab_mut(&mut self) -> Result<&mut BrowserTab> {
        let target_id = self.active_tab_id;
        self.tabs
            .iter_mut()
            .find(|t| t.id == target_id)
            .ok_or_else(|| SantakError::NotFound {
                kind: "tab",
                id: target_id.to_string(),
            })
    }

    /// Applies a [`BrowserAction`] deterministically and updates persistence when non-incognito.
    pub fn apply(&mut self, action: BrowserAction) -> Result<()> {
        match action {
            BrowserAction::NewTab { incognito } => {
                let tab = BrowserTab::new_home(incognito);
                let id = tab.id;
                self.tabs.push(tab);
                self.active_tab_id = id;
                self.active_view = ActiveView::Home;
                self.omnibox_draft.clear();
                self.sync_tab_session()?;
            }
            BrowserAction::SwitchTab { tab_id } => {
                let tab = self
                    .tabs
                    .iter()
                    .find(|t| t.id == tab_id)
                    .ok_or_else(|| SantakError::NotFound {
                        kind: "tab",
                        id: tab_id.to_string(),
                    })?;
                let is_home = tab.is_home;
                let url = tab.url.clone();
                self.active_tab_id = tab_id;
                self.active_view = view_for_tab(is_home, &url);
                self.omnibox_draft = if is_home { String::new() } else { url };
            }
            BrowserAction::CloseTab { tab_id } => {
                let pos = self
                    .tabs
                    .iter()
                    .position(|t| t.id == tab_id)
                    .ok_or_else(|| SantakError::NotFound {
                        kind: "tab",
                        id: tab_id.to_string(),
                    })?;
                self.tabs.remove(pos);
                if self.tabs.is_empty() {
                    let replacement = BrowserTab::new_home(false);
                    self.active_tab_id = replacement.id;
                    self.tabs.push(replacement);
                    self.active_view = ActiveView::Home;
                    self.omnibox_draft.clear();
                } else if self.active_tab_id == tab_id {
                    let next_idx = pos.min(self.tabs.len() - 1);
                    self.active_tab_id = self.tabs[next_idx].id;
                    self.active_view =
                        view_for_tab(self.tabs[next_idx].is_home, &self.tabs[next_idx].url);
                }
                self.sync_tab_session()?;
            }
            BrowserAction::SubmitOmnibox { input } => {
                let resolved = resolve_omnibox_input(&input, self.settings.search_engine)?;
                self.apply(BrowserAction::HandleDeepLink(resolved))?;
            }
            BrowserAction::SetOmniboxDraft { text } => {
                self.omnibox_draft = text;
            }
            BrowserAction::HandleDeepLink(deep_link) => {
                self.handle_deep_link(deep_link)?;
            }
            BrowserAction::GoBack => {
                self.step_tab_history(true)?;
            }
            BrowserAction::GoForward => {
                self.step_tab_history(false)?;
            }
            BrowserAction::GoHome => {
                let tab = self.active_tab_mut()?;
                if !tab.is_home {
                    tab.back_stack.push(NavigationEntry {
                        url: tab.url.clone(),
                        title: tab.title.clone(),
                        visited_at: Utc::now(),
                    });
                    tab.forward_stack.clear();
                }
                tab.url = String::from("ucweb://home");
                tab.title = if tab.incognito {
                    String::from("Incognito")
                } else {
                    String::from("Santak Home")
                };
                tab.is_home = true;
                tab.is_loading = false;
                tab.load_progress = 0.0;
                self.omnibox_draft.clear();
                self.active_view = ActiveView::Home;
            }
            BrowserAction::PageMetaUpdated {
                tab_id,
                url,
                title,
                is_loading,
                load_progress,
            } => {
                let mut should_record = None;
                if let Some(tab) = self.tabs.iter_mut().find(|t| t.id == tab_id) {
                    tab.url = url.clone();
                    tab.title = if title.is_empty() { url.clone() } else { title.clone() };
                    tab.is_home = false;
                    tab.is_loading = is_loading;
                    tab.load_progress = load_progress.clamp(0.0, 1.0);
                    tab.is_secure_https = url.starts_with("https://");
                    tab.last_error = None;
                    tab.updated_at = Utc::now();
                    if !tab.incognito && !is_loading && url.starts_with("http") {
                        should_record = Some((url.clone(), tab.title.clone()));
                    }
                    if tab.id == self.active_tab_id {
                        self.omnibox_draft = url;
                    }
                }
                if let Some((rec_url, rec_title)) = should_record {
                    self.record_non_incognito_visit(&rec_url, &rec_title)?;
                }
            }
            BrowserAction::PageLoadFailed { tab_id, message } => {
                if let Some(tab) = self.tabs.iter_mut().find(|t| t.id == tab_id) {
                    tab.is_loading = false;
                    tab.load_progress = 0.0;
                    tab.last_error = Some(message);
                }
            }
            BrowserAction::SetView(view) => {
                self.active_view = view;
            }
            BrowserAction::SetThemeMode(mode) => {
                self.settings.theme_mode = mode;
                self.persist_settings()?;
            }
            BrowserAction::SetWebpageTheme(theme) => {
                self.settings.webpage_theme = theme;
                self.persist_settings()?;
            }
            BrowserAction::SetAdBlockEnabled(enabled) => {
                self.settings.adblock_enabled = enabled;
                self.persist_settings()?;
            }
            BrowserAction::RecordBlockedAd { tab_id } => {
                self.total_blocked_ads = self.total_blocked_ads.saturating_add(1);
                if let Some(tab) = self.tabs.iter_mut().find(|t| t.id == tab_id) {
                    tab.blocked_ads_on_page = tab.blocked_ads_on_page.saturating_add(1);
                }
            }
            BrowserAction::ToggleDesktopMode => {
                let tab = self.active_tab_mut()?;
                tab.desktop_mode = !tab.desktop_mode;
            }
            BrowserAction::SetUserAgentProfile(profile) => {
                self.settings.user_agent_profile = profile;
                self.persist_settings()?;
            }
            BrowserAction::AddBookmark { title, url } => {
                if let Some(storage) = &self.storage {
                    let item = storage.add_bookmark(None, &title, &url, false)?;
                    self.bookmarks.insert(0, item);
                } else {
                    let now = Utc::now();
                    let next_id = self.bookmarks.iter().map(|b| b.id).max().unwrap_or(0) + 1;
                    self.bookmarks.insert(
                        0,
                        BookmarkItem {
                            id: next_id,
                            parent_id: None,
                            title,
                            url,
                            is_folder: false,
                            order_index: 0,
                            created_at: now,
                            updated_at: now,
                        },
                    );
                }
            }
            BrowserAction::RemoveBookmark { id } => {
                if let Some(storage) = &self.storage {
                    let _ = storage.delete_bookmark(id)?;
                }
                self.bookmarks.retain(|b| b.id != id);
            }
            BrowserAction::ClearHistory => {
                if let Some(storage) = &self.storage {
                    storage.clear_history()?;
                }
                self.history.clear();
            }
            BrowserAction::UpsertDownload(task) => {
                if let Some(storage) = &self.storage {
                    storage.upsert_download(&task)?;
                }
                if let Some(existing) = self.downloads.iter_mut().find(|d| d.id == task.id) {
                    *existing = task;
                } else {
                    self.downloads.insert(0, task);
                }
            }
            BrowserAction::SetDownloadStatus { id, status } => {
                let updated = if let Some(task) = self.downloads.iter_mut().find(|d| d.id == id) {
                    task.status = status;
                    task.updated_at = Utc::now();
                    Some(task.clone())
                } else {
                    None
                };
                if let Some(task) = updated
                    && let Some(storage) = &self.storage
                {
                    storage.upsert_download(&task)?;
                }
            }
            BrowserAction::UpdateVideoPlayback {
                media_url,
                title,
                position_ms,
                duration_ms,
                is_playing,
                playback_speed,
            } => {
                let incognito = {
                    let tab = self.active_tab_mut()?;
                    tab.video_state = Some(VideoPlaybackState {
                        media_url: media_url.clone(),
                        title: title.clone(),
                        is_playing,
                        position_ms,
                        duration_ms,
                        playback_speed,
                        resolution: String::from("Auto"),
                        subtitle_track: None,
                        audio_track: None,
                        is_fullscreen: false,
                    });
                    tab.incognito
                };
                if !incognito
                    && let Some(storage) = &self.storage
                {
                    storage.upsert_video_history(&VideoHistoryEntry {
                        id: 0,
                        url: media_url,
                        title,
                        resolution: String::from("Auto"),
                        duration_ms,
                        position_ms,
                        subtitle_track: None,
                        audio_track: None,
                        visited_at: Utc::now(),
                    })?;
                }
            }
            BrowserAction::SetAccountSession(profile) => {
                self.account_session = profile.clone();
                self.settings.active_account = profile;
                self.persist_settings()?;
            }
        }
        Ok(())
    }

    fn step_tab_history(&mut self, backward: bool) -> Result<()> {
        let transition = {
            let tab = self.active_tab_mut()?;
            let target = if backward {
                tab.back_stack.pop()
            } else {
                tab.forward_stack.pop()
            };
            target.map(|entry| {
                if backward && !tab.is_home {
                    tab.forward_stack.push(NavigationEntry {
                        url: tab.url.clone(),
                        title: tab.title.clone(),
                        visited_at: Utc::now(),
                    });
                } else if !backward {
                    tab.back_stack.push(NavigationEntry {
                        url: tab.url.clone(),
                        title: tab.title.clone(),
                        visited_at: Utc::now(),
                    });
                }
                tab.url = entry.url.clone();
                tab.title = entry.title;
                tab.is_home = tab.url == "ucweb://home";
                tab.is_secure_https = tab.url.starts_with("https://");
                let view = view_for_tab(tab.is_home, &tab.url);
                let draft = if tab.is_home { String::new() } else { entry.url };
                (draft, view)
            })
        };
        if let Some((draft, view)) = transition {
            self.omnibox_draft = draft;
            self.active_view = view;
        }
        Ok(())
    }

    fn handle_deep_link(&mut self, action: DeepLinkAction) -> Result<()> {
        match action {
            DeepLinkAction::OpenUrl {
                url,
                is_uc_share: _,
                prefer_lang,
                user_agent_profile: _,
            } => {
                if let Some(lang) = prefer_lang {
                    self.settings.preferred_language = lang;
                }
                self.navigate_active_tab(url)?;
            }
            DeepLinkAction::OpenHome => {
                self.apply(BrowserAction::GoHome)?;
            }
            DeepLinkAction::OpenDownloads => {
                self.active_view = ActiveView::Panel(PanelKind::Downloads);
            }
            DeepLinkAction::OpenCloudDrive => {
                self.navigate_active_tab(String::from("https://uc-share.com"))?;
            }
            DeepLinkAction::OpenVideoPlayer { url } => {
                self.navigate_active_tab(url.clone())?;
                self.apply(BrowserAction::UpdateVideoPlayback {
                    media_url: url,
                    title: String::from("UC Video Stream"),
                    position_ms: 0,
                    duration_ms: 0,
                    is_playing: true,
                    playback_speed: 1.0,
                })?;
            }
        }
        Ok(())
    }

    fn navigate_active_tab(&mut self, url: String) -> Result<()> {
        let incognito = {
            let tab = self.active_tab_mut()?;
            if !tab.is_home {
                tab.back_stack.push(NavigationEntry {
                    url: tab.url.clone(),
                    title: tab.title.clone(),
                    visited_at: Utc::now(),
                });
            }
            tab.forward_stack.clear();
            tab.url = url.clone();
            tab.title = url.clone();
            tab.is_home = false;
            tab.is_loading = true;
            tab.load_progress = 0.15;
            tab.is_secure_https = url.starts_with("https://");
            tab.blocked_ads_on_page = 0;
            tab.last_error = None;
            tab.updated_at = Utc::now();
            tab.incognito
        };

        self.omnibox_draft = url.clone();
        self.active_view = view_for_tab(false, &url);

        if !incognito && url.starts_with("http") {
            self.record_non_incognito_visit(&url, &url)?;
        }
        self.sync_tab_session()?;
        Ok(())
    }

    fn record_non_incognito_visit(&mut self, url: &str, title: &str) -> Result<()> {
        if let Some(storage) = &self.storage {
            storage.record_history(url, title)?;
            self.history = storage.list_history(200)?;
        } else {
            let now = Utc::now();
            if let Some(existing) = self.history.iter_mut().find(|h| h.url == url) {
                existing.title = title.to_owned();
                existing.visit_count = existing.visit_count.saturating_add(1);
                existing.last_visited_at = now;
            } else {
                let next_id = self.history.iter().map(|h| h.id).max().unwrap_or(0) + 1;
                self.history.insert(
                    0,
                    HistoryEntry {
                        id: next_id,
                        url: url.to_owned(),
                        title: title.to_owned(),
                        visit_count: 1,
                        last_visited_at: now,
                    },
                );
            }
        }
        Ok(())
    }

    /// Persists [`AppSettings`] if a `config_path` is attached.
    pub fn persist_settings(&self) -> Result<()> {
        if let Some(path) = &self.config_path {
            save_settings(path, &self.settings)?;
        }
        Ok(())
    }

    fn sync_tab_session(&self) -> Result<()> {
        if let Some(storage) = &self.storage {
            storage.save_tab_session(&self.tabs)?;
        }
        Ok(())
    }
}

fn view_for_tab(is_home: bool, url: &str) -> ActiveView {
    if is_home {
        ActiveView::Home
    } else if UcShareService::is_share_media_link(url) {
        ActiveView::Panel(PanelKind::UcShare)
    } else {
        ActiveView::WebViewport
    }
}

fn default_speed_dial_tiles() -> Vec<SpeedDialTile> {
    vec![
        SpeedDialTile {
            id: String::from("google"),
            title: String::from("Google"),
            url: String::from("https://www.google.com"),
            badge_text: None,
            accent_hex: String::from("#2696FF"),
        },
        SpeedDialTile {
            id: String::from("google_drive"),
            title: String::from("Google Drive"),
            url: String::from("https://drive.google.com"),
            badge_text: Some(String::from("CLOUD")),
            accent_hex: String::from("#FF9C38"),
        },
        SpeedDialTile {
            id: String::from("uc_share"),
            title: String::from("UC Share"),
            url: String::from("https://uc-share.com"),
            badge_text: Some(String::from("VIDEO")),
            accent_hex: String::from("#47B3A8"),
        },
        SpeedDialTile {
            id: String::from("youtube"),
            title: String::from("YouTube"),
            url: String::from("https://m.youtube.com"),
            badge_text: None,
            accent_hex: String::from("#F44E79"),
        },
        SpeedDialTile {
            id: String::from("wikipedia"),
            title: String::from("Wikipedia"),
            url: String::from("https://id.wikipedia.org"),
            badge_text: None,
            accent_hex: String::from("#82A0C0"),
        },
    ]
}

fn default_top_cards() -> Vec<TopCardItem> {
    vec![
        TopCardItem {
            id: String::from("card_clouddrive"),
            title: String::from("UC Share Video & Cloud"),
            url: String::from("https://uc-share.com/s/c19d075651be4?la=id"),
            tag: Some(String::from("VIDEO")),
        },
        TopCardItem {
            id: String::from("card_google_login"),
            title: String::from("Google Account Sign-In"),
            url: String::from("https://accounts.google.com"),
            tag: Some(String::from("ACCOUNT")),
        },
    ]
}
