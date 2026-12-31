//! Clean-room mobile shell CSS tokens, omnibox suggestions, and web error page builder.

use crate::models::bookmark::BookmarkItem;
use crate::models::history::HistoryEntry;
use crate::models::theme::{ThemePalette, UiMetrics};
use crate::ui::view_models::OmniboxSuggestionVm;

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

/// Builds Omnibox smart suggestions matching target `60dp` rows from bookmarks and history.
#[must_use]
pub fn build_omnibox_suggestions(
    query: &str,
    bookmarks: &[BookmarkItem],
    history: &[HistoryEntry],
) -> Vec<OmniboxSuggestionVm> {
    let needle = query.trim().to_ascii_lowercase();
    let mut results = Vec::new();

    if !needle.is_empty() {
        for item in bookmarks.iter().filter(|b| !b.is_folder && !b.url.is_empty()) {
            if item.title.to_ascii_lowercase().contains(&needle)
                || item.url.to_ascii_lowercase().contains(&needle)
            {
                results.push(OmniboxSuggestionVm {
                    kind: String::from("bookmark"),
                    title: item.title.clone(),
                    url: item.url.clone(),
                });
            }
        }
        for item in history {
            if (item.title.to_ascii_lowercase().contains(&needle)
                || item.url.to_ascii_lowercase().contains(&needle))
                && !results.iter().any(|r| r.url == item.url)
            {
                results.push(OmniboxSuggestionVm {
                    kind: String::from("history"),
                    title: item.title.clone(),
                    url: item.url.clone(),
                });
            }
        }
        if results.len() < 6 {
            results.push(OmniboxSuggestionVm {
                kind: String::from("search"),
                title: format!("Cari \"{}\" di Web", query.trim()),
                url: query.trim().to_owned(),
            });
        }
    } else {
        for item in history.iter().take(4) {
            results.push(OmniboxSuggestionVm {
                kind: String::from("history"),
                title: item.title.clone(),
                url: item.url.clone(),
            });
        }
    }

    results.truncate(6);
    results
}

/// Generates a clean-room themed error page inspired by target `assets/web_err_page`.
#[must_use]
pub fn build_web_error_html(
    palette: &ThemePalette,
    title: &str,
    failed_url: &str,
    reason: &str,
) -> String {
    let safe_title = escape_html(title);
    let safe_url = escape_html(failed_url);
    let safe_reason = escape_html(reason);
    format!(
        "<!doctype html><html lang=\"id\"><head><meta charset=\"utf-8\">\
         <meta name=\"viewport\" content=\"width=device-width,initial-scale=1\">\
         <title>{safe_title}</title>\
         <style>body{{margin:0;height:100vh;display:flex;align-items:center;justify-content:center;\
         font-family:system-ui,-apple-system,sans-serif;background:{bg};color:{fg};text-align:center;}}\
         .box{{max-width:320px;padding:0 28px;}}h2{{font-size:18px;margin:14px 0 8px;}}\
         p{{font-size:13px;color:{muted};line-height:1.45;word-break:break-word;}}\
         .err{{color:{err};font-weight:600;margin-bottom:8px;}}\
         .btn{{margin-top:16px;display:inline-block;padding:10px 22px;border-radius:20px;\
         background:{primary};color:#fff;font-size:14px;font-weight:600;text-decoration:none;}}</style>\
         </head><body><div class=\"box\">\
         <div class=\"err\">{safe_title}</div>\
         <p>{safe_url}</p><p>{safe_reason}</p>\
         <a class=\"btn\" href=\"{safe_url}\">Muat Ulang</a>\
         </div></body></html>",
        bg = palette.surface_bg,
        fg = palette.text_primary,
        muted = palette.text_secondary,
        err = palette.error_accent,
        primary = palette.brand_primary,
    )
}

fn escape_html(raw: &str) -> String {
    raw.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}
