//! Clean-room mobile shell token CSS generator hydrated directly from [`ThemePalette`].

use crate::models::theme::{ThemePalette, UiMetrics};

/// Generates CSS custom properties enforcing pixel/color parity from `SPECIFICATION.md`.
#[must_use]
pub fn build_theme_css_vars(palette: &ThemePalette, metrics: &UiMetrics, incognito: bool) -> String {
    let accent = if incognito {
        palette.incognito_accent
    } else {
        palette.accent
    };
    let surface = if incognito {
        palette.incognito_panel_bg
    } else {
        palette.surface_bg
    };
    format!(
        ":root {{\n\
         --santak-primary: {primary};\n\
         --santak-accent: {accent};\n\
         --santak-surface: {surface};\n\
         --santak-surface-2: {surface2};\n\
         --santak-dialog: {dialog};\n\
         --santak-text: {text1};\n\
         --santak-text-2: {text2};\n\
         --santak-text-muted: {muted};\n\
         --santak-divider: {divider};\n\
         --santak-adblock: {adblock};\n\
         --santak-incognito: {incognito_accent};\n\
         --santak-omnibox-h: {omnibox_h}px;\n\
         --santak-pill-h: {pill_h}px;\n\
         --santak-toolbar-h: {toolbar_h}px;\n\
         --santak-menu-bar-h: {menu_bar_h}px;\n\
         --santak-video-bar-h: {video_h}px;\n\
         --santak-card-radius: {card_r}px;\n\
         --santak-dialog-radius: {dlg_r}px;\n\
         }}",
        primary = palette.brand_primary,
        accent = accent,
        surface = surface,
        surface2 = palette.surface_secondary,
        dialog = palette.dialog_bg,
        text1 = palette.text_primary,
        text2 = palette.text_secondary,
        muted = palette.text_muted,
        divider = palette.divider,
        adblock = palette.adblock_active_badge,
        incognito_accent = palette.incognito_accent,
        omnibox_h = metrics.address_bar_height_dp,
        pill_h = metrics.address_pill_height_dp,
        toolbar_h = metrics.bottom_toolbar_height_dp,
        menu_bar_h = metrics.menu_bottom_bar_height_dp,
        video_h = metrics.video_toolbar_height_dp,
        card_r = metrics.card_corner_radius_dp,
        dlg_r = metrics.dialog_corner_radius_dp,
    )
}
