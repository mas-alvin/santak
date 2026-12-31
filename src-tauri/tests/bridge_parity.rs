use std::error::Error;

use santak_app_lib::{SharedBrowserState, UiDispatchPayload};

#[test]
fn tauri_bridge_handles_uc_share_video_and_theme_actions() -> Result<(), Box<dyn Error>> {
    let state = SharedBrowserState::new_with_mock_data();
    let initial = state.snapshot()?;
    assert_eq!(initial.active_screen, "home");
    assert_eq!(initial.bottom_toolbar.tab_count, 3);

    let after_link = state.open_deep_link("https://uc-share.com/s/c19d075651be4?la=id")?;
    assert_eq!(after_link.active_screen, "panel");
    assert_eq!(after_link.active_panel.as_deref(), Some("uc_share"));
    assert_eq!(after_link.settings.preferred_language, "id");
    assert!(after_link.omnibox.is_secure_https);

    let after_web = state.submit_url_or_query("https://example.org/")?;
    assert_eq!(after_web.active_screen, "web");
    assert!(after_web.active_panel.is_none());

    let payload: UiDispatchPayload = serde_json::from_str(
        r#"{"type":"set_theme_mode","mode":"night"}"#,
    )?;
    let night_snap = state.dispatch_payload(payload)?;
    assert_eq!(night_snap.palette.surface_bg, "#181818");

    let login_payload: UiDispatchPayload = serde_json::from_str(
        r#"{"type":"toggle_mock_google_login"}"#,
    )?;
    let logged_out = state.dispatch_payload(login_payload)?;
    assert!(logged_out.account_session.is_none());
    Ok(())
}

#[test]
fn tauri_bridge_routes_cli_deep_link_and_builds_content_config() -> Result<(), Box<dyn Error>> {
    let state = SharedBrowserState::new_ephemeral();
    assert!(!state.apply_cli_arg(None));
    assert!(!state.apply_cli_arg(Some("   ")));
    assert!(!state.apply_cli_arg(Some("--inspect")));

    assert!(state.apply_cli_arg(Some("https://uc-share.com/s/c19d075651be4?la=id")));
    let snap = state.snapshot()?;
    assert_eq!(snap.active_screen, "panel");
    assert_eq!(snap.active_panel.as_deref(), Some("uc_share"));
    assert_eq!(snap.settings.preferred_language, "id");
    assert!(snap.omnibox.url_text.starts_with("https://uc-share.com/s/c19d075651be4"));

    let cfg = state.active_content_config()?;
    assert!(!cfg.user_agent.contains("UCMobile"));
    assert!(cfg.user_agent.contains("Mobile Safari/537.36"));
    assert!(cfg.init_script.contains("__open_app_preview_once__"));
    assert!(cfg.accept_language.starts_with("id"));
    assert!(!cfg.blocked_host_hints.is_empty());

    let _ = state.submit_url_or_query("https://example.org/")?;
    let normal_cfg = state.active_content_config()?;
    assert!(normal_cfg.user_agent.contains("UCMobile/15.4.2.1418"));

    let desktop_payload: UiDispatchPayload = serde_json::from_str(r#"{"type":"toggle_desktop_mode"}"#)?;
    let _ = state.dispatch_payload(desktop_payload)?;
    let desktop_cfg = state.active_content_config()?;
    assert!(desktop_cfg.user_agent.contains("UCBrowser/15.4.2.1418"));
    Ok(())
}
