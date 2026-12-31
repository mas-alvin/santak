//! Tauri v2 mobile (`#[tauri::mobile_entry_point]`) and desktop shell bridge for Santak.

use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::sync::{Arc, Mutex};

use santak_core::models::download::DownloadStatus;
use santak_core::models::settings::{
    AppSettings, SearchEngine, UserAccountProfile, UserAgentProfile,
};
use santak_core::models::tab::TabId;
use santak_core::models::theme::{ThemeMode, WebpageTheme};
use santak_core::services::adblock::AdBlockService;
use santak_core::services::deep_link::parse_deep_link;
use santak_core::services::downloader::DownloadService;
use santak_core::services::ua::{accept_language_header, effective_user_agent, user_agent_for};
use santak_core::services::uc_share::{UcShareListing, UcSharePlayable, UcShareService};
use santak_core::state::actions::{ActiveView, BrowserAction, PanelKind};
use santak_core::state::browser::AppState;
use santak_core::ui::mock_data::seed_mock_state;
use santak_core::ui::view_models::MobileShellSnapshot;
use serde::{Deserialize, Serialize};
use tokio::sync::mpsc;
use url::Url;

/// WebView navigation configuration computed in Rust for Android/Desktop WebView hosts.
#[derive(Debug, Clone, Serialize)]
pub struct ContentWebViewConfig {
    pub tab_id: String,
    pub url: String,
    pub incognito: bool,
    pub user_agent: String,
    pub accept_language: String,
    pub init_script: String,
    pub blocked_host_hints: Vec<String>,
}

/// Typed UI interaction payload sent from the mobile shell into [`AppState`].
#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum UiDispatchPayload {
    NewTab { incognito: bool },
    SwitchTab { tab_id: String },
    CloseTab { tab_id: String },
    GoBack,
    GoForward,
    GoHome,
    SetOmniboxDraft { text: String },
    SetThemeMode { mode: ThemeMode },
    SetWebpageTheme { theme: WebpageTheme },
    SetAdBlockEnabled { enabled: bool },
    SetSearchEngine { engine: SearchEngine },
    SetUserAgentProfile { profile: UserAgentProfile },
    ToggleDesktopMode,
    AddBookmark { title: String, url: String },
    RemoveBookmark { id: i64 },
    ClearHistory,
    StartDownload { url: String, suggested_name: Option<String> },
    SetDownloadStatus { id: String, status: DownloadStatus },
    ToggleVideoPlay,
    SetVideoSpeed { speed: f32 },
    SeekVideo { position_ms: u64 },
    UpdateVideoMeta {
        media_url: String,
        title: String,
        position_ms: u64,
        duration_ms: u64,
        is_playing: bool,
        playback_speed: f32,
    },
    UpdatePageState {
        url: String,
        title: String,
        is_loading: bool,
        load_progress: f32,
    },
    RecordAdBlocked,
    SetAccountSession { profile: Option<UserAccountProfile> },
    ToggleMockGoogleLogin,
    OpenPanel { panel: String },
}

/// Thread-safe application state container shared across Tauri commands and Android JNI bridge.
pub struct SharedBrowserState {
    pub inner: Mutex<AppState>,
    pub adblock: Mutex<AdBlockService>,
    pub data_dir: Option<PathBuf>,
}

impl Default for SharedBrowserState {
    fn default() -> Self {
        Self::new_ephemeral()
    }
}

impl SharedBrowserState {
    /// Creates an ephemeral production-clean [`SharedBrowserState`] without mock seeding.
    #[must_use]
    pub fn new_ephemeral() -> Self {
        let settings = AppSettings::default();
        let adblock = AdBlockService::with_default_rules(settings.adblock_enabled);
        Self {
            inner: Mutex::new(AppState::new_ephemeral(settings)),
            adblock: Mutex::new(adblock),
            data_dir: None,
        }
    }

    /// Opens persistent SQLite storage + `config.json` inside `data_dir`.
    pub fn open_persistent(data_dir: PathBuf) -> Result<Self, String> {
        let state = AppState::open_persistent(&data_dir).map_err(|e| e.to_string())?;
        let adblock = AdBlockService::with_default_rules(state.settings.adblock_enabled);
        Ok(Self {
            inner: Mutex::new(state),
            adblock: Mutex::new(adblock),
            data_dir: Some(data_dir),
        })
    }

    /// Creates a state instance seeded with Fase 3 mock data for explicit UI preview/testing.
    #[must_use]
    pub fn new_with_mock_data() -> Self {
        let mut state = AppState::new_ephemeral(AppSettings::default());
        seed_mock_state(&mut state);
        let adblock = AdBlockService::with_default_rules(state.settings.adblock_enabled);
        Self {
            inner: Mutex::new(state),
            adblock: Mutex::new(adblock),
            data_dir: None,
        }
    }

    /// Returns a UI snapshot projected from the current [`AppState`].
    pub fn snapshot(&self) -> Result<MobileShellSnapshot, String> {
        let guard = self
            .inner
            .lock()
            .map_err(|_| String::from("browser state lock poisoned"))?;
        Ok(MobileShellSnapshot::from_state(&guard))
    }

    /// Computes WebView headers, UA (`effective_user_agent`), and init script for the active tab.
    pub fn active_content_config(&self) -> Result<ContentWebViewConfig, String> {
        let (tab_id, url, incognito, desktop_mode, settings) = {
            let guard = self
                .inner
                .lock()
                .map_err(|_| String::from("browser state lock poisoned"))?;
            let tab = guard.active_tab().map_err(|e| e.to_string())?;
            (
                tab.id.to_string(),
                tab.url.clone(),
                tab.incognito,
                tab.desktop_mode,
                guard.settings.clone(),
            )
        };

        let profile = if desktop_mode {
            UserAgentProfile::UcDesktop
        } else {
            settings.user_agent_profile
        };

        let user_agent = match Url::parse(&url) {
            Ok(parsed) => effective_user_agent(profile, &parsed, &settings.preferred_language),
            Err(_) => user_agent_for(profile, &settings.preferred_language),
        };
        let accept_language = accept_language_header(&settings.preferred_language);

        let (init_script, blocked_host_hints) = {
            let ab = self
                .adblock
                .lock()
                .map_err(|_| String::from("adblock lock poisoned"))?;
            (
                ab.build_page_init_script_for_url(&url, settings.webpage_theme),
                ab.blocked_host_hints(),
            )
        };

        Ok(ContentWebViewConfig {
            tab_id,
            url,
            incognito,
            user_agent,
            accept_language,
            init_script,
            blocked_host_hints,
        })
    }

    /// Dispatches an omnibox submission or external deep link (`https://uc-share.com/...`).
    pub fn submit_url_or_query(&self, input: &str) -> Result<MobileShellSnapshot, String> {
        let mut guard = self
            .inner
            .lock()
            .map_err(|_| String::from("browser state lock poisoned"))?;
        guard
            .apply(BrowserAction::SubmitOmnibox {
                input: input.to_owned(),
            })
            .map_err(|err| err.to_string())?;
        Ok(MobileShellSnapshot::from_state(&guard))
    }

    /// Dispatches an explicit external AppLink / custom URI (`ucweb://`, `https://uc-share.com/...`).
    pub fn open_deep_link(&self, raw_uri: &str) -> Result<MobileShellSnapshot, String> {
        let action = parse_deep_link(raw_uri).map_err(|err| err.to_string())?;
        let mut guard = self
            .inner
            .lock()
            .map_err(|_| String::from("browser state lock poisoned"))?;
        guard
            .apply(BrowserAction::HandleDeepLink(action))
            .map_err(|err| err.to_string())?;
        Ok(MobileShellSnapshot::from_state(&guard))
    }

    /// Routes a startup CLI argument (for example from `santak.desktop`) if it is a valid link.
    pub fn apply_cli_arg(&self, raw_arg: Option<&str>) -> bool {
        let Some(trimmed) = raw_arg
            .map(str::trim)
            .filter(|s| !s.is_empty() && !s.starts_with('-'))
        else {
            return false;
        };
        self.open_deep_link(trimmed).is_ok()
    }

    /// Switches the active mobile view (`home`, `web`, `tabs`, `menu`, or `panel:*`).
    pub fn set_view_name(&self, view: &str) -> Result<MobileShellSnapshot, String> {
        let target = match view {
            "home" => ActiveView::Home,
            "web" => ActiveView::WebViewport,
            "tabs" => ActiveView::TabSwitcher,
            "menu" => ActiveView::MenuDrawer,
            other => {
                if let Some(panel) = parse_panel_kind(other) {
                    ActiveView::Panel(panel)
                } else {
                    ActiveView::Home
                }
            }
        };
        let mut guard = self
            .inner
            .lock()
            .map_err(|_| String::from("browser state lock poisoned"))?;
        guard
            .apply(BrowserAction::SetView(target))
            .map_err(|err| err.to_string())?;
        Ok(MobileShellSnapshot::from_state(&guard))
    }

    /// Applies any structured UI action from the mobile frontend into [`AppState`].
    pub fn dispatch_payload(&self, payload: UiDispatchPayload) -> Result<MobileShellSnapshot, String> {
        if let UiDispatchPayload::SetAdBlockEnabled { enabled } = payload
            && let Ok(mut ab) = self.adblock.lock()
        {
            ab.set_enabled(enabled);
        }

        let mut download_job = None;
        let snapshot = {
            let mut guard = self
                .inner
                .lock()
                .map_err(|_| String::from("browser state lock poisoned"))?;

            match payload {
                UiDispatchPayload::NewTab { incognito } => {
                    guard
                        .apply(BrowserAction::NewTab { incognito })
                        .map_err(|e| e.to_string())?;
                }
                UiDispatchPayload::SwitchTab { tab_id } => {
                    let id = TabId::parse_str(&tab_id).map_err(|e| e.to_string())?;
                    guard
                        .apply(BrowserAction::SwitchTab { tab_id: id })
                        .map_err(|e| e.to_string())?;
                }
                UiDispatchPayload::CloseTab { tab_id } => {
                    let id = TabId::parse_str(&tab_id).map_err(|e| e.to_string())?;
                    guard
                        .apply(BrowserAction::CloseTab { tab_id: id })
                        .map_err(|e| e.to_string())?;
                }
                UiDispatchPayload::GoBack => {
                    guard.apply(BrowserAction::GoBack).map_err(|e| e.to_string())?;
                }
                UiDispatchPayload::GoForward => {
                    guard
                        .apply(BrowserAction::GoForward)
                        .map_err(|e| e.to_string())?;
                }
                UiDispatchPayload::GoHome => {
                    guard.apply(BrowserAction::GoHome).map_err(|e| e.to_string())?;
                }
                UiDispatchPayload::SetOmniboxDraft { text } => {
                    guard
                        .apply(BrowserAction::SetOmniboxDraft { text })
                        .map_err(|e| e.to_string())?;
                }
                UiDispatchPayload::SetThemeMode { mode } => {
                    guard
                        .apply(BrowserAction::SetThemeMode(mode))
                        .map_err(|e| e.to_string())?;
                }
                UiDispatchPayload::SetWebpageTheme { theme } => {
                    guard
                        .apply(BrowserAction::SetWebpageTheme(theme))
                        .map_err(|e| e.to_string())?;
                }
                UiDispatchPayload::SetAdBlockEnabled { enabled } => {
                    guard
                        .apply(BrowserAction::SetAdBlockEnabled(enabled))
                        .map_err(|e| e.to_string())?;
                }
                UiDispatchPayload::SetSearchEngine { engine } => {
                    guard.settings.search_engine = engine;
                    guard.persist_settings().map_err(|e| e.to_string())?;
                }
                UiDispatchPayload::SetUserAgentProfile { profile } => {
                    guard
                        .apply(BrowserAction::SetUserAgentProfile(profile))
                        .map_err(|e| e.to_string())?;
                }
                UiDispatchPayload::ToggleDesktopMode => {
                    guard
                        .apply(BrowserAction::ToggleDesktopMode)
                        .map_err(|e| e.to_string())?;
                }
                UiDispatchPayload::AddBookmark { title, url } => {
                    guard
                        .apply(BrowserAction::AddBookmark { title, url })
                        .map_err(|e| e.to_string())?;
                }
                UiDispatchPayload::RemoveBookmark { id } => {
                    guard
                        .apply(BrowserAction::RemoveBookmark { id })
                        .map_err(|e| e.to_string())?;
                }
                UiDispatchPayload::ClearHistory => {
                    guard
                        .apply(BrowserAction::ClearHistory)
                        .map_err(|e| e.to_string())?;
                }
                UiDispatchPayload::StartDownload {
                    url,
                    suggested_name,
                } => {
                    let dl_dir = self
                        .data_dir
                        .as_ref()
                        .map(|d| d.join("downloads").to_string_lossy().into_owned())
                        .unwrap_or_else(|| guard.settings.download_directory.clone());
                    let ua = user_agent_for(
                        guard.settings.user_agent_profile,
                        &guard.settings.preferred_language,
                    );
                    let svc = DownloadService::new(&ua).map_err(|e| e.to_string())?;
                    let task = svc
                        .prepare_task(&url, &dl_dir, suggested_name.as_deref())
                        .map_err(|e| e.to_string())?;
                    guard
                        .apply(BrowserAction::UpsertDownload(task.clone()))
                        .map_err(|e| e.to_string())?;
                    download_job = Some((svc, task));
                }
                UiDispatchPayload::SetDownloadStatus { id, status } => {
                    guard
                        .apply(BrowserAction::SetDownloadStatus { id, status })
                        .map_err(|e| e.to_string())?;
                }
                UiDispatchPayload::ToggleVideoPlay => {
                    update_active_video(&mut guard, |v| v.is_playing = !v.is_playing)?;
                }
                UiDispatchPayload::SetVideoSpeed { speed } => {
                    update_active_video(&mut guard, |v| v.playback_speed = speed)?;
                }
                UiDispatchPayload::SeekVideo { position_ms } => {
                    update_active_video(&mut guard, |v| v.position_ms = position_ms)?;
                }
                UiDispatchPayload::UpdateVideoMeta {
                    media_url,
                    title,
                    position_ms,
                    duration_ms,
                    is_playing,
                    playback_speed,
                } => {
                    guard
                        .apply(BrowserAction::UpdateVideoPlayback {
                            media_url,
                            title,
                            position_ms,
                            duration_ms,
                            is_playing,
                            playback_speed,
                        })
                        .map_err(|e| e.to_string())?;
                }
                UiDispatchPayload::UpdatePageState {
                    url,
                    title,
                    is_loading,
                    load_progress,
                } => {
                    let tab_id = guard.active_tab_id;
                    guard
                        .apply(BrowserAction::PageMetaUpdated {
                            tab_id,
                            url,
                            title,
                            is_loading,
                            load_progress,
                        })
                        .map_err(|e| e.to_string())?;
                }
                UiDispatchPayload::RecordAdBlocked => {
                    let tab_id = guard.active_tab_id;
                    guard
                        .apply(BrowserAction::RecordBlockedAd { tab_id })
                        .map_err(|e| e.to_string())?;
                }
                UiDispatchPayload::SetAccountSession { profile } => {
                    guard
                        .apply(BrowserAction::SetAccountSession(profile))
                        .map_err(|e| e.to_string())?;
                }
                UiDispatchPayload::ToggleMockGoogleLogin => {
                    let next = if guard.account_session.is_some() {
                        None
                    } else {
                        Some(UserAccountProfile {
                            provider: String::from("Google"),
                            display_name: String::from("Akun Google Terhubung"),
                            email: None,
                            cloud_drive_connected: true,
                        })
                    };
                    guard
                        .apply(BrowserAction::SetAccountSession(next))
                        .map_err(|e| e.to_string())?;
                }
                UiDispatchPayload::OpenPanel { panel } => {
                    if let Some(kind) = parse_panel_kind(&panel) {
                        guard
                            .apply(BrowserAction::SetView(ActiveView::Panel(kind)))
                            .map_err(|e| e.to_string())?;
                    }
                }
            }
            MobileShellSnapshot::from_state(&guard)
        };

        if let Some((svc, task)) = download_job {
            let data_dir = self.data_dir.clone();
            let cancel = Arc::new(AtomicBool::new(false));
            let (tx, mut rx) = mpsc::unbounded_channel();
            if let Ok(handle) = tokio::runtime::Handle::try_current() {
                handle.spawn(async move {
                    let _ = svc.execute_download(task, cancel, Some(tx)).await;
                });
                handle.spawn(async move {
                    if let Some(dir) = data_dir
                        && let Ok(storage) = santak_core::services::storage::StorageService::open(&dir.join("santak.db"))
                    {
                        while let Some(prog) = rx.recv().await {
                            let _ = storage.upsert_download(&prog);
                        }
                    }
                });
            }
        }

        Ok(snapshot)
    }
}

fn update_active_video<F>(guard: &mut AppState, mutate: F) -> Result<(), String>
where
    F: FnOnce(&mut santak_core::models::tab::VideoPlaybackState),
{
    let current = {
        let tab = guard.active_tab().map_err(|e| e.to_string())?;
        tab.video_state.clone()
    };
    if let Some(mut video) = current {
        mutate(&mut video);
        guard
            .apply(BrowserAction::UpdateVideoPlayback {
                media_url: video.media_url,
                title: video.title,
                position_ms: video.position_ms,
                duration_ms: video.duration_ms,
                is_playing: video.is_playing,
                playback_speed: video.playback_speed,
            })
            .map_err(|e| e.to_string())?;
    }
    Ok(())
}

fn parse_panel_kind(raw: &str) -> Option<PanelKind> {
    let key = raw.strip_prefix("panel:").unwrap_or(raw);
    match key {
        "bookmarks" => Some(PanelKind::Bookmarks),
        "history" => Some(PanelKind::History),
        "downloads" => Some(PanelKind::Downloads),
        "adblock" => Some(PanelKind::AdBlock),
        "account" => Some(PanelKind::CloudDriveAccount),
        "settings" => Some(PanelKind::Settings),
        "uc_share" => Some(PanelKind::UcShare),
        _ => None,
    }
}

/// Fetches a `uc-share.com/s/<id>` listing natively in Rust for Santak's built-in player.
pub async fn fetch_uc_share_listing_native(
    url: String,
    dir_fid: Option<String>,
) -> Result<UcShareListing, String> {
    let svc = UcShareService::new().map_err(|e| e.to_string())?;
    svc.load_share(&url, dir_fid.as_deref())
        .await
        .map_err(|e| e.to_string())
}

/// Resolves a direct MP4 stream URL for a file inside a `uc-share.com` folder.
pub async fn resolve_uc_share_video_native(
    pwd_id: String,
    stoken: String,
    fid: String,
    fid_token: String,
    title: String,
    total_duration_secs: u64,
) -> Result<UcSharePlayable, String> {
    let svc = UcShareService::new().map_err(|e| e.to_string())?;
    svc.resolve_video_stream(&pwd_id, &stoken, &fid, &fid_token, &title, total_duration_secs)
        .await
        .map_err(|e| e.to_string())
}

#[cfg(feature = "webview")]
mod tauri_commands {
    use super::{
        ContentWebViewConfig, SharedBrowserState, UiDispatchPayload, fetch_uc_share_listing_native,
        resolve_uc_share_video_native,
    };
    use santak_core::services::uc_share::{UcShareListing, UcSharePlayable};
    use santak_core::ui::view_models::MobileShellSnapshot;
    use tauri::State;

    #[tauri::command]
    pub fn get_shell_snapshot(state: State<'_, SharedBrowserState>) -> Result<MobileShellSnapshot, String> {
        state.snapshot()
    }

    #[tauri::command]
    pub fn get_content_config(state: State<'_, SharedBrowserState>) -> Result<ContentWebViewConfig, String> {
        state.active_content_config()
    }

    #[tauri::command]
    pub fn submit_omnibox(
        input: String,
        state: State<'_, SharedBrowserState>,
    ) -> Result<MobileShellSnapshot, String> {
        state.submit_url_or_query(&input)
    }

    #[tauri::command]
    pub fn handle_deep_link(
        uri: String,
        state: State<'_, SharedBrowserState>,
    ) -> Result<MobileShellSnapshot, String> {
        state.open_deep_link(&uri)
    }

    #[tauri::command]
    pub fn switch_mobile_view(
        view: String,
        state: State<'_, SharedBrowserState>,
    ) -> Result<MobileShellSnapshot, String> {
        state.set_view_name(&view)
    }

    #[tauri::command]
    pub fn dispatch_ui_action(
        payload: UiDispatchPayload,
        state: State<'_, SharedBrowserState>,
    ) -> Result<MobileShellSnapshot, String> {
        state.dispatch_payload(payload)
    }

    #[tauri::command(rename_all = "snake_case")]
    pub async fn fetch_uc_share_listing(
        url: String,
        dir_fid: Option<String>,
    ) -> Result<UcShareListing, String> {
        fetch_uc_share_listing_native(url, dir_fid).await
    }

    #[tauri::command(rename_all = "snake_case")]
    pub async fn resolve_uc_share_video(
        pwd_id: String,
        stoken: String,
        fid: String,
        fid_token: String,
        title: String,
        total_duration_secs: u64,
    ) -> Result<UcSharePlayable, String> {
        resolve_uc_share_video_native(
            pwd_id,
            stoken,
            fid,
            fid_token,
            title,
            total_duration_secs,
        )
        .await
    }
}

/// Entry point invoked on Android mobile targets via `WryActivity`.
#[cfg(feature = "webview")]
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn mobile_entry() {
    if let Err(err) = run() {
        eprintln!("Santak mobile startup error: {err}");
    }
}

/// Entry point shared by Android and Desktop runners.
pub fn run() -> Result<(), Box<dyn std::error::Error>> {
    #[cfg(feature = "webview")]
    {
        use tauri::Manager;

        tauri::Builder::default()
            .setup(|app| {
                let data_dir = app
                    .path()
                    .app_data_dir()
                    .unwrap_or_else(|_| std::env::temp_dir().join("santak-data"));
                let shared = SharedBrowserState::open_persistent(data_dir)
                    .unwrap_or_else(|_| SharedBrowserState::new_ephemeral());
                let cli_arg = std::env::args().nth(1);
                let _ = shared.apply_cli_arg(cli_arg.as_deref());
                app.manage(shared);

                #[cfg(all(unix, not(any(target_os = "android", target_os = "ios"))))]
                {
                    use tauri::Emitter;
                    let app_handle = app.handle().clone();
                    let sock_path = santak_core::services::ipc::default_ipc_socket_path();
                    tauri::async_runtime::spawn(async move {
                        let cb_handle = app_handle.clone();
                        let _ = santak_core::services::ipc::run_ipc_listener(
                            &sock_path,
                            move |incoming_url| {
                                let state = cb_handle.state::<SharedBrowserState>();
                                if let Ok(snapshot) = state.open_deep_link(&incoming_url) {
                                    let _ = cb_handle.emit("santak-deep-link", snapshot);
                                    if let Some(win) = cb_handle.get_webview_window("main") {
                                        let _ = win.set_focus();
                                    }
                                }
                            },
                        )
                        .await;
                    });
                }

                Ok(())
            })
            .invoke_handler(tauri::generate_handler![
                tauri_commands::get_shell_snapshot,
                tauri_commands::get_content_config,
                tauri_commands::submit_omnibox,
                tauri_commands::handle_deep_link,
                tauri_commands::switch_mobile_view,
                tauri_commands::dispatch_ui_action,
                tauri_commands::fetch_uc_share_listing,
                tauri_commands::resolve_uc_share_video,
            ])
            .run(tauri::generate_context!())?;
    }

    #[cfg(not(feature = "webview"))]
    {
        let state = SharedBrowserState::new_ephemeral();
        let _snapshot = state.snapshot()?;
    }

    Ok(())
}
