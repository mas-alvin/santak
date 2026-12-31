//! Audited design tokens, HEX color tables, and mobile dp metrics from `SPECIFICATION.md`.

use crate::models::theme::{ThemeMode, ThemePalette, UiMetrics};
use crate::services::theme_loader::palette_for;

/// Mobile-first design specification exported to both Rust views and Tauri WebView chrome.
#[derive(Debug, Clone)]
pub struct MobileUiBlueprint {
    pub palette: ThemePalette,
    pub metrics: UiMetrics,
}

impl MobileUiBlueprint {
    /// Builds the UI blueprint for the selected theme mode.
    #[must_use]
    pub fn for_mode(mode: ThemeMode) -> Self {
        Self {
            palette: palette_for(mode),
            metrics: UiMetrics::default(),
        }
    }
}
