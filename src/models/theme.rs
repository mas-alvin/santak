//! Theme modes, webpage CSS injection modes, and exact HEX color tokens.

use serde::{Deserialize, Serialize};

/// Application chrome visual theme derived from target `assets/theme/{default,night,transparent}`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ThemeMode {
    /// Classic light theme (`#2696FF` primary, `#FF9C38` accent, `#FFFFFF` surface).
    #[default]
    Default,
    /// Night dark theme (`#2287E6` primary, `#181818` surface, `#14181E` dialog).
    Night,
    /// Translucent overlay theme (`#00FFFFFF` base, `#1E000000` cards, `#FFFFFF` text).
    Transparent,
}

/// Injected page stylesheet modes mapped from target `assets/js/Theme.js`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WebpageTheme {
    #[default]
    Classic,
    NightMode,
    EyeProtect,
    Pink,
    SkyBlue,
    Gray,
}

/// Complete color palette for a theme mode (including Incognito override tokens).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ThemePalette {
    pub mode: ThemeMode,
    pub brand_primary: &'static str,
    pub accent: &'static str,
    pub accent_pressed: &'static str,
    pub surface_bg: &'static str,
    pub surface_secondary: &'static str,
    pub dialog_bg: &'static str,
    pub text_primary: &'static str,
    pub text_secondary: &'static str,
    pub text_muted: &'static str,
    pub divider: &'static str,
    pub toolbar_item_text: &'static str,
    pub toolbar_item_disabled: &'static str,
    pub download_progress_low: &'static str,
    pub download_progress_high: &'static str,
    pub download_progress_bg: &'static str,
    pub adblock_active_badge: &'static str,
    pub error_accent: &'static str,
    pub incognito_accent: &'static str,
    pub incognito_panel_bg: &'static str,
    pub incognito_tip_bg: &'static str,
    pub incognito_scrim: &'static str,
}

/// Exact dp/sp/px dimensional metrics observed in `resources.arsc`.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct UiMetrics {
    pub mobile_baseline_width_dp: f32,
    pub address_bar_height_dp: f32,
    pub address_pill_height_dp: f32,
    pub address_text_size_dp: f32,
    pub bottom_toolbar_height_dp: f32,
    pub toolbar_icon_size_dp: f32,
    pub toolbar_tab_badge_size_dp: f32,
    pub toolbar_tab_badge_text_dp: f32,
    pub toolbar_label_text_dp: f32,
    pub menu_bottom_bar_height_dp: f32,
    pub menu_grid_item_height_dp: f32,
    pub menu_grid_icon_size_dp: f32,
    pub suggestion_row_height_dp: f32,
    pub video_toolbar_height_dp: f32,
    pub card_corner_radius_dp: f32,
    pub dialog_corner_radius_dp: f32,
}

impl Default for UiMetrics {
    fn default() -> Self {
        Self {
            mobile_baseline_width_dp: 390.0,
            address_bar_height_dp: 50.0,
            address_pill_height_dp: 38.0,
            address_text_size_dp: 14.0,
            bottom_toolbar_height_dp: 48.0,
            toolbar_icon_size_dp: 24.0,
            toolbar_tab_badge_size_dp: 20.3,
            toolbar_tab_badge_text_dp: 10.0,
            toolbar_label_text_dp: 11.0,
            menu_bottom_bar_height_dp: 44.0,
            menu_grid_item_height_dp: 72.0,
            menu_grid_icon_size_dp: 36.0,
            suggestion_row_height_dp: 60.0,
            video_toolbar_height_dp: 40.0,
            card_corner_radius_dp: 8.0,
            dialog_corner_radius_dp: 12.0,
        }
    }
}
