//! Tauri v2 mobile (`#[tauri::mobile_entry_point]`) and desktop shell bridge for Santak.

use std::sync::Mutex;

use santak_core::models::settings::AppSettings;
use santak_core::services::deep_link::parse_deep_link;
use santak_core::state::actions::{ActiveView, BrowserAction};
use santak_core::state::browser::AppState;
use santak_core::ui::view_models::MobileShellSnapshot;

/// Thread-safe application state container shared across Tauri commands.
pub struct SharedBrowserState {
    pub inner: Mutex<AppState>,
}

impl Default for SharedBrowserState {
    fn default() -> Self {
        Self {
            inner: Mutex::new(AppState::new_ephemeral(AppSettings::default())),
        }
    }
}

impl SharedBrowserState {
    /// Returns a UI snapshot projected from the current [`AppState`].
    pub fn snapshot(&self) -> Result<MobileShellSnapshot, String> {
        let guard = self
            .inner
            .lock()
            .map_err(|_| String::from("browser state lock poisoned"))?;
        Ok(MobileShellSnapshot::from_state(&guard))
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

    /// Switches the active mobile view (`home`, `web`, `tabs`, `menu`).
    pub fn set_view_name(&self, view: &str) -> Result<MobileShellSnapshot, String> {
        let target = match view {
            "home" => ActiveView::Home,
            "web" => ActiveView::WebViewport,
            "tabs" => ActiveView::TabSwitcher,
            "menu" => ActiveView::MenuDrawer,
            _ => ActiveView::Home,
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
}

#[cfg(feature = "webview")]
mod tauri_commands {
    use super::SharedBrowserState;
    use santak_core::ui::view_models::MobileShellSnapshot;
    use tauri::State;

    #[tauri::command]
    pub fn get_shell_snapshot(state: State<'_, SharedBrowserState>) -> Result<MobileShellSnapshot, String> {
        state.snapshot()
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
        tauri::Builder::default()
            .manage(SharedBrowserState::default())
            .invoke_handler(tauri::generate_handler![
                tauri_commands::get_shell_snapshot,
                tauri_commands::submit_omnibox,
                tauri_commands::handle_deep_link,
                tauri_commands::switch_mobile_view,
            ])
            .run(tauri::generate_context!())?;
    }

    #[cfg(not(feature = "webview"))]
    {
        let state = SharedBrowserState::default();
        let _snapshot = state.snapshot()?;
    }

    Ok(())
}
