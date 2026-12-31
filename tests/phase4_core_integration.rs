use std::error::Error;
use std::fs;
use std::sync::Arc;
use std::sync::atomic::AtomicBool;

use santak_core::models::download::DownloadStatus;
use santak_core::models::theme::{ThemeMode, WebpageTheme};
use santak_core::services::adblock::AdBlockService;
use santak_core::services::downloader::{DownloadService, sanitize_filename};
use santak_core::services::ipc::{run_ipc_listener, try_forward_deep_link};
use santak_core::state::actions::BrowserAction;
use santak_core::state::browser::AppState;
use tokio::io::AsyncWriteExt;
use tokio::net::TcpListener;
use tokio::sync::mpsc;
use uuid::Uuid;

#[test]
fn persistent_sqlite_and_json_config_survive_restart() -> Result<(), Box<dyn Error>> {
    let temp_dir = std::env::temp_dir().join(format!("santak-test-{}", Uuid::new_v4()));
    fs::create_dir_all(&temp_dir)?;

    {
        let mut state = AppState::open_persistent(&temp_dir)?;
        state.apply(BrowserAction::SetThemeMode(ThemeMode::Night))?;
        state.apply(BrowserAction::SetWebpageTheme(WebpageTheme::EyeProtect))?;
        state.apply(BrowserAction::AddBookmark {
            title: String::from("UC Share Clip"),
            url: String::from("https://uc-share.com/s/c19d075651be4?la=id"),
        })?;
        state.apply(BrowserAction::SubmitOmnibox {
            input: String::from("https://uc-share.com/s/c19d075651be4?la=id"),
        })?;
        state.apply(BrowserAction::UpdateVideoPlayback {
            media_url: String::from("https://uc-share.com/s/c19d075651be4?la=id"),
            title: String::from("UC Share Video"),
            position_ms: 42_000,
            duration_ms: 180_000,
            is_playing: true,
            playback_speed: 1.25,
        })?;

        // Incognito tab must not leak into saved sessions or history
        state.apply(BrowserAction::NewTab { incognito: true })?;
        state.apply(BrowserAction::SubmitOmnibox {
            input: String::from("https://private.example.invalid/secret"),
        })?;
    }

    let reopened = AppState::open_persistent(&temp_dir)?;
    assert_eq!(reopened.settings.theme_mode, ThemeMode::Night);
    assert_eq!(reopened.settings.webpage_theme, WebpageTheme::EyeProtect);
    assert_eq!(reopened.bookmarks.len(), 1);
    assert_eq!(reopened.history.len(), 1);
    assert!(!reopened.history.iter().any(|h| h.url.contains("private.example")));
    assert_eq!(reopened.tabs.len(), 1);
    assert_eq!(reopened.tabs[0].url, "https://uc-share.com/s/c19d075651be4?la=id");
    assert_eq!(reopened.video_history.len(), 1);
    assert_eq!(reopened.video_history[0].position_ms, 42_000);

    let _ = fs::remove_dir_all(&temp_dir);
    Ok(())
}

#[tokio::test]
async fn async_downloader_streams_file_and_reports_progress() -> Result<(), Box<dyn Error>> {
    let payload = b"SANTAK_VIDEO_STREAM_PAYLOAD_0123456789ABCDEF".repeat(256);
    let listener = TcpListener::bind("127.0.0.1:0").await?;
    let addr = listener.local_addr()?;

    let payload_clone = payload.clone();
    let server = tokio::spawn(async move {
        if let Ok((mut stream, _)) = listener.accept().await {
            let mut buf = [0u8; 1024];
            let _ = tokio::io::AsyncReadExt::read(&mut stream, &mut buf).await;
            let header = format!(
                "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nETag: \"santak-etag-1\"\r\nConnection: close\r\n\r\n",
                payload_clone.len()
            );
            let _ = stream.write_all(header.as_bytes()).await;
            let _ = stream.write_all(&payload_clone).await;
            let _ = stream.shutdown().await;
        }
    });

    let dl_dir = std::env::temp_dir().join(format!("santak-dl-{}", Uuid::new_v4()));
    let svc = DownloadService::new("Santak/0.1")?;
    let task = svc.prepare_task(
        &format!("http://{addr}/video/clip.mp4"),
        &dl_dir.to_string_lossy(),
        Some("../unsafe/clip?.mp4"),
    )?;
    assert_eq!(task.file_name, "unsafeclip.mp4");

    let (tx, mut rx) = mpsc::unbounded_channel();
    let cancel = Arc::new(AtomicBool::new(false));
    let completed = svc.execute_download(task, cancel, Some(tx)).await?;

    assert_eq!(completed.status, DownloadStatus::Completed);
    assert_eq!(completed.downloaded_bytes as usize, payload.len());
    assert_eq!(completed.etag.as_deref(), Some("\"santak-etag-1\""));
    assert!(rx.try_recv().is_ok());

    let saved = fs::read(dl_dir.join("unsafeclip.mp4"))?;
    assert_eq!(saved, payload);
    assert_eq!(sanitize_filename("../foo\\bar:baz.bin"), "foobarbaz.bin");

    let _ = server.await;
    let _ = fs::remove_dir_all(&dl_dir);
    Ok(())
}

#[test]
fn bundled_adblock_and_webpage_theme_scripts_work() {
    let blocker = AdBlockService::with_default_rules(true);
    assert!(blocker.should_block_url(
        "https://doubleclick.net/pixel.js",
        "https://uc-share.com/",
        "script",
    ));
    assert!(!blocker.blocked_host_hints().is_empty());

    let script = blocker.build_page_init_script(WebpageTheme::NightMode);
    assert!(script.contains("santak-adblock-cosmetic"));
    assert!(script.contains("santak-webpage-theme"));
    assert!(script.contains("#14181e"));
}

#[cfg(unix)]
#[tokio::test]
async fn single_instance_ipc_routes_uc_share_link() -> Result<(), Box<dyn Error>> {
    let sock_path = std::env::temp_dir().join(format!("santak-ipc-{}.sock", Uuid::new_v4()));
    let (tx, mut rx) = mpsc::unbounded_channel();

    let sock_clone = sock_path.clone();
    let listener_task = tokio::spawn(async move {
        let _ = run_ipc_listener(&sock_clone, move |url| {
            let _ = tx.send(url);
        })
        .await;
    });

    // Wait briefly for socket creation
    for _ in 0..20 {
        if sock_path.exists() {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(15)).await;
    }

    let forwarded = try_forward_deep_link(
        &sock_path,
        "https://uc-share.com/s/c19d075651be4?la=id",
    )
    .await?;
    assert!(forwarded);

    let received = tokio::time::timeout(std::time::Duration::from_secs(2), rx.recv())
        .await?
        .ok_or("no IPC message received")?;
    assert_eq!(received, "https://uc-share.com/s/c19d075651be4?la=id");

    listener_task.abort();
    let _ = fs::remove_file(&sock_path);
    Ok(())
}

