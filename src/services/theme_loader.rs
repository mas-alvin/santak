//! Exact HEX palette tables and webpage CSS stylesheet themes from `SPECIFICATION.md`.

use crate::models::theme::{ThemeMode, ThemePalette, WebpageTheme};

/// Returns the verified HEX palette for the selected Chrome UI [`ThemeMode`].
#[must_use]
pub const fn palette_for(mode: ThemeMode) -> ThemePalette {
    match mode {
        ThemeMode::Default => ThemePalette {
            mode: ThemeMode::Default,
            brand_primary: "#2696FF",
            accent: "#FF9C38",
            accent_pressed: "#E58C32",
            surface_bg: "#FFFFFF",
            surface_secondary: "#F9F9F9",
            dialog_bg: "#FFFFFF",
            text_primary: "#1C2125",
            text_secondary: "#525E66",
            text_muted: "#859199",
            divider: "#D4DADE",
            toolbar_item_text: "#52585C",
            toolbar_item_disabled: "#7A7A7A",
            download_progress_low: "#2696FF",
            download_progress_high: "#78BDFF",
            download_progress_bg: "#DDDDDD",
            adblock_active_badge: "#E7456B",
            error_accent: "#DE3232",
            incognito_accent: "#8968EB",
            incognito_panel_bg: "#272139",
            incognito_tip_bg: "#6D53BB",
            incognito_scrim: "#B3000000",
        },
        ThemeMode::Night => ThemePalette {
            mode: ThemeMode::Night,
            brand_primary: "#2287E6",
            accent: "#7F4E1C",
            accent_pressed: "#724619",
            surface_bg: "#181818",
            surface_secondary: "#15191E",
            dialog_bg: "#14181E",
            text_primary: "#F2F2F2",
            text_secondary: "#D9D9D9",
            text_muted: "#555A5E",
            divider: "#20292E",
            toolbar_item_text: "#4C525C",
            toolbar_item_disabled: "#4C525C",
            download_progress_low: "#2696FF",
            download_progress_high: "#78BDFF",
            download_progress_bg: "#474C57",
            adblock_active_badge: "#732235",
            error_accent: "#6F1919",
            incognito_accent: "#413567",
            incognito_panel_bg: "#13101C",
            incognito_tip_bg: "#272139",
            incognito_scrim: "#B3000000",
        },
        ThemeMode::Transparent => ThemePalette {
            mode: ThemeMode::Transparent,
            brand_primary: "#2696FF",
            accent: "#FF9C38",
            accent_pressed: "#E58C32",
            surface_bg: "#14181E",
            surface_secondary: "#1E000000",
            dialog_bg: "#1E000000",
            text_primary: "#FFFFFF",
            text_secondary: "#E6FFFFFF",
            text_muted: "#99FFFFFF",
            divider: "#33FFFFFF",
            toolbar_item_text: "#FFFFFF",
            toolbar_item_disabled: "#96FFFFFF",
            download_progress_low: "#2696FF",
            download_progress_high: "#78BDFF",
            download_progress_bg: "#474C57",
            adblock_active_badge: "#E7456B",
            error_accent: "#DE3232",
            incognito_accent: "#8968EB",
            incognito_panel_bg: "#272139",
            incognito_tip_bg: "#6D53BB",
            incognito_scrim: "#B3000000",
        },
    }
}

/// Returns clean-room CSS rules injected into webpages for non-classic page reading modes.
#[must_use]
pub const fn webpage_theme_css(theme: WebpageTheme) -> &'static str {
    match theme {
        WebpageTheme::Classic => "",
        WebpageTheme::NightMode => {
            "html, body { background-color: #14181e !important; color: #d9d9d9 !important; } \
             a { color: #5caeff !important; } \
             img, video { opacity: 0.92; }"
        }
        WebpageTheme::EyeProtect => {
            "html, body { background-color: #cce8cf !important; color: #1c2125 !important; }"
        }
        WebpageTheme::Pink => {
            "html, body { background-color: #fce8ef !important; color: #2b1d23 !important; }"
        }
        WebpageTheme::SkyBlue => {
            "html, body { background-color: #e3f2fd !important; color: #132230 !important; }"
        }
        WebpageTheme::Gray => {
            "html, body { background-color: #e8ecef !important; color: #1c2125 !important; }"
        }
    }
}
