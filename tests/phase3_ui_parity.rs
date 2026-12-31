use std::error::Error;

use santak_core::models::deep_link::DeepLinkAction;
use santak_core::models::settings::{AppSettings, SearchEngine, UserAgentProfile};
use santak_core::models::theme::ThemeMode;
use santak_core::services::adblock::AdBlockService;
use santak_core::services::deep_link::{parse_deep_link, resolve_omnibox_input};
use santak_core::services::storage::StorageService;
use santak_core::services::theme_loader::palette_for;
use santak_core::services::ua::{accept_language_header, effective_user_agent};
use santak_core::state::actions::{ActiveView, BrowserAction, PanelKind};
use santak_core::state::browser::AppState;
use santak_core::ui::mobile_shell::{build_omnibox_suggestions, build_theme_css_vars, build_web_error_html};
use santak_core::ui::mock_data::seed_mock_state;
use santak_core::ui::tokens::MobileUiBlueprint;
use santak_core::ui::view_models::MobileShellSnapshot;
use url::Url;

#[test]
fn theme_hex_palettes_and_metrics_match_specification() {
    let def_bp = MobileUiBlueprint::for_mode(ThemeMode::Default);
    assert_eq!(def_bp.palette.brand_primary, "#2696FF");
    assert_eq!(def_bp.palette.accent, "#FF9C38");
    assert_eq!(def_bp.palette.incognito_accent, "#8968EB");
    assert_eq!(def_bp.metrics.address_bar_height_dp, 50.0);
    assert_eq!(def_bp.metrics.address_pill_height_dp, 38.0);
    assert_eq!(def_bp.metrics.bottom_toolbar_height_dp, 48.0);
    assert_eq!(def_bp.metrics.menu_bottom_bar_height_dp, 44.0);
    assert_eq!(def_bp.metrics.video_toolbar_height_dp, 40.0);

    let night_pal = palette_for(ThemeMode::Night);
    assert_eq!(night_pal.surface_bg, "#181818");
    assert_eq!(night_pal.dialog_bg, "#14181E");

    let css = build_theme_css_vars(&def_bp.palette, &def_bp.metrics, true);
    assert!(css.contains("#272139"));
    assert!(css.contains("#8968EB"));
}

#[test]
fn mock_state_projects_mobile_shell_snapshot() -> Result<(), Box<dyn Error>> {
    let mut state = AppState::new_ephemeral(AppSettings::default());
    seed_mock_state(&mut state);

    assert_eq!(state.tabs.len(), 3);
    let snapshot = MobileShellSnapshot::from_state(&state);
    assert_eq!(snapshot.active_screen, "home");
    assert_eq!(snapshot.bottom_toolbar.tab_count, 3);
    assert_eq!(snapshot.bookmarks.len(), 3);
    assert_eq!(snapshot.downloads.len(), 3);
    assert_eq!(snapshot.total_blocked_ads, 142);

    state.apply(BrowserAction::SetView(ActiveView::Panel(PanelKind::Downloads)))?;
    let panel_snap = MobileShellSnapshot::from_state(&state);
    assert_eq!(panel_snap.active_screen, "panel");
    assert_eq!(panel_snap.active_panel.as_deref(), Some("downloads"));
    Ok(())
}

#[test]
fn uc_share_deep_link_and_oauth_ua_switching_work() -> Result<(), Box<dyn Error>> {
    let parsed = parse_deep_link("https://uc-share.com/s/c19d075651be4?la=id")?;
    match parsed {
        DeepLinkAction::OpenUrl {
            url,
            is_uc_share,
            prefer_lang,
            ..
        } => {
            assert!(is_uc_share);
            assert_eq!(prefer_lang.as_deref(), Some("id"));
            assert!(url.contains("uc-share.com"));
        }
        other => return Err(format!("unexpected deep link variant: {other:?}").into()),
    }

    assert_eq!(parse_deep_link("ucweb://downloads")?, DeepLinkAction::OpenDownloads);

    let uc_url = Url::parse("https://uc-share.com/s/c19d075651be4?la=id")?;
    let uc_ua = effective_user_agent(UserAgentProfile::UcMobile, &uc_url, "id");
    assert!(!uc_ua.contains("UCMobile"));
    assert!(uc_ua.contains("Mobile Safari/537.36"));
    assert_eq!(accept_language_header("id"), "id-ID,id;q=0.9,en-US;q=0.8,en;q=0.7");

    let general_url = Url::parse("https://example.org/")?;
    let general_ua = effective_user_agent(UserAgentProfile::UcMobile, &general_url, "id");
    assert!(general_ua.contains("UCMobile/15.4.2.1418"));

    let google_url = Url::parse("https://accounts.google.com/o/oauth2/auth")?;
    let google_ua = effective_user_agent(UserAgentProfile::UcMobile, &google_url, "id");
    assert!(!google_ua.contains("UCMobile"));
    assert!(google_ua.contains("Mobile Safari/537.36"));

    let search = resolve_omnibox_input("video rust android", SearchEngine::Google)?;
    match search {
        DeepLinkAction::OpenUrl { url, is_uc_share, .. } => {
            assert!(!is_uc_share);
            assert!(url.starts_with("https://www.google.com/search?q="));
        }
        other => return Err(format!("unexpected omnibox action: {other:?}").into()),
    }
    Ok(())
}

#[test]
fn incognito_tab_never_persists_history_to_sqlite() -> Result<(), Box<dyn Error>> {
    let storage = StorageService::open_in_memory()?;
    let mut state = AppState::with_storage(AppSettings::default(), storage)?;

    state.apply(BrowserAction::NewTab { incognito: true })?;
    state.apply(BrowserAction::SubmitOmnibox {
        input: String::from("https://uc-share.com/s/c19d075651be4?la=id"),
    })?;
    assert!(state.history.is_empty());

    state.apply(BrowserAction::NewTab { incognito: false })?;
    state.apply(BrowserAction::SubmitOmnibox {
        input: String::from("https://idrive.ucweb.com"),
    })?;
    assert_eq!(state.history.len(), 1);
    assert_eq!(state.history[0].url, "https://idrive.ucweb.com/");
    Ok(())
}

#[test]
fn adblock_error_html_and_suggestions_render_cleanly() {
    let raw = "!comment\n||ads.example.com^\n<<<<<cssList>>>>>\n###AdBanner\n";
    let (net, css) = AdBlockService::parse_uc_rule_bundle(raw);
    assert_eq!(net, vec!["||ads.example.com^"]);
    assert_eq!(css, vec!["#AdBanner"]);

    let blocker = AdBlockService::from_rules(&net, css, true);
    assert!(blocker.should_block_url("https://ads.example.com/ad.js", "https://example.org/", "script"));
    assert!(!blocker.should_block_url("https://uc-share.com/s/c19d075651be4", "https://uc-share.com/", "document"));

    let mut state = AppState::new_ephemeral(AppSettings::default());
    seed_mock_state(&mut state);
    let suggestions = build_omnibox_suggestions("uc-share", &state.bookmarks, &state.history);
    assert!(!suggestions.is_empty());

    let err_html = build_web_error_html(
        &palette_for(ThemeMode::Night),
        "Koneksi Gagal",
        "https://uc-share.com/s/c19d075651be4?la=id&x=<script>",
        "Timeout",
    );
    assert!(err_html.contains("#181818"));
    assert!(!err_html.contains("<script>"));
}
