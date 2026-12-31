//! Typed state actions driving all user and system interactions in Santak.

use crate::models::deep_link::DeepLinkAction;
use crate::models::download::{DownloadStatus, DownloadTask};
use crate::models::settings::{UserAccountProfile, UserAgentProfile};
use crate::models::tab::TabId;
use crate::models::theme::{ThemeMode, WebpageTheme};

/// Secondary modal or sheet panel displayed over the mobile browser shell.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PanelKind {
    Bookmarks,
    History,
    Downloads,
    AdBlock,
    CloudDriveAccount,
    Settings,
    UcShare,
}

/// Top-level screen rendered inside the Santak mobile shell.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActiveView {
    Home,
    WebViewport,
    TabSwitcher,
    MenuDrawer,
    Panel(PanelKind),
}

/// Unidirectional action dispatched to [`crate::state::browser::AppState`].
#[derive(Debug, Clone, PartialEq)]
pub enum BrowserAction {
    /// Opens a new tab (`incognito` controls session isolation) and switches to it.
    NewTab { incognito: bool },
    /// Switches the active foreground tab.
    SwitchTab { tab_id: TabId },
    /// Closes the specified tab (replaces with a fresh home tab if it was the last tab).
    CloseTab { tab_id: TabId },
    /// Navigates the active tab using omnibox input (URL or search query).
    SubmitOmnibox { input: String },
    /// Updates the editable omnibox draft text.
    SetOmniboxDraft { text: String },
    /// Dispatches an OS deep link, AppLink (`uc-share.com`), or custom `ucweb://` URI.
    HandleDeepLink(DeepLinkAction),
    /// Navigates backward in the active tab.
    GoBack,
    /// Navigates forward in the active tab.
    GoForward,
    /// Navigates the active tab to the Speed Dial Home screen.
    GoHome,
    /// Updates active tab loading progress and metadata emitted by `wry`.
    PageMetaUpdated {
        tab_id: TabId,
        url: String,
        title: String,
        is_loading: bool,
        load_progress: f32,
    },
    /// Records an error page state on the specified tab.
    PageLoadFailed { tab_id: TabId, message: String },
    /// Switches active UI screen/overlay.
    SetView(ActiveView),
    /// Switches the Chrome UI theme (`Default`, `Night`, `Transparent`).
    SetThemeMode(ThemeMode),
    /// Switches webpage CSS injection theme (`Theme.js` clean-room modes).
    SetWebpageTheme(WebpageTheme),
    /// Toggles global AdBlock filtering.
    SetAdBlockEnabled(bool),
    /// Records a blocked ad counter increment for the active tab and global stats.
    RecordBlockedAd { tab_id: TabId },
    /// Toggles Desktop vs Mobile User-Agent on the active tab.
    ToggleDesktopMode,
    /// Overrides the global User-Agent profile.
    SetUserAgentProfile(UserAgentProfile),
    /// Adds the active page to bookmarks (or explicit URL/title).
    AddBookmark { title: String, url: String },
    /// Deletes a bookmark by ID.
    RemoveBookmark { id: i64 },
    /// Clears non-bookmark browsing history.
    ClearHistory,
    /// Queues or updates a download item.
    UpsertDownload(DownloadTask),
    /// Updates download status (`Paused`, `Downloading`, `Cancelled`, etc.).
    SetDownloadStatus { id: String, status: DownloadStatus },
    /// Updates the active video playback position & duration on the active tab.
    UpdateVideoPlayback {
        media_url: String,
        title: String,
        position_ms: u64,
        duration_ms: u64,
        is_playing: bool,
        playback_speed: f32,
    },
    /// Updates connected Google / UC Drive web session indicator.
    SetAccountSession(Option<UserAccountProfile>),
}
