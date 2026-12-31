//! Temporary mock dataset seeder for Fase 3 visual and layout parity verification.

use chrono::{Duration, Utc};

use crate::models::bookmark::BookmarkItem;
use crate::models::download::{DownloadStatus, DownloadTask};
use crate::models::history::{HistoryEntry, VideoHistoryEntry};
use crate::models::settings::UserAccountProfile;
use crate::models::tab::{BrowserTab, VideoPlaybackState};
use crate::state::browser::AppState;

/// Populates [`AppState`] with representative UC Browser-like mock data for Fase 3 UI review.
pub fn seed_mock_state(state: &mut AppState) {
    let now = Utc::now();

    state.bookmarks = vec![
        BookmarkItem {
            id: 1,
            parent_id: None,
            title: String::from("UC Share — Video Koleksi"),
            url: String::from("https://uc-share.com/s/c19d075651be4?la=id"),
            is_folder: false,
            order_index: 0,
            created_at: now - Duration::days(2),
            updated_at: now - Duration::days(1),
        },
        BookmarkItem {
            id: 2,
            parent_id: None,
            title: String::from("UC Drive (20GB Cloud)"),
            url: String::from("https://idrive.ucweb.com"),
            is_folder: false,
            order_index: 1,
            created_at: now - Duration::days(5),
            updated_at: now - Duration::days(2),
        },
        BookmarkItem {
            id: 3,
            parent_id: None,
            title: String::from("Favorit Video & Media"),
            url: String::new(),
            is_folder: true,
            order_index: 2,
            created_at: now - Duration::days(10),
            updated_at: now - Duration::days(3),
        },
    ];

    state.history = vec![
        HistoryEntry {
            id: 1,
            url: String::from("https://uc-share.com/s/c19d075651be4?la=id"),
            title: String::from("Video UC Share • c19d075651be4"),
            visit_count: 4,
            last_visited_at: now - Duration::minutes(12),
        },
        HistoryEntry {
            id: 2,
            url: String::from("https://drive.uc-share.com"),
            title: String::from("UC CloudDrive Portal"),
            visit_count: 7,
            last_visited_at: now - Duration::hours(2),
        },
        HistoryEntry {
            id: 3,
            url: String::from("https://id.wikipedia.org/wiki/Rust_(bahasa_pemrograman)"),
            title: String::from("Rust (bahasa pemrograman) — Wikipedia"),
            visit_count: 2,
            last_visited_at: now - Duration::days(1),
        },
    ];

    state.video_history = vec![VideoHistoryEntry {
        id: 1,
        url: String::from("https://uc-share.com/s/c19d075651be4?la=id"),
        title: String::from("UC Share Video Demo (1080p)"),
        resolution: String::from("1080p"),
        duration_ms: 342_000,
        position_ms: 94_000,
        subtitle_track: Some(String::from("Bahasa Indonesia")),
        audio_track: Some(String::from("Stereo AAC")),
        visited_at: now - Duration::minutes(12),
    }];

    state.downloads = vec![
        DownloadTask {
            id: String::from("dl-mock-1"),
            url: String::from("https://uc-share.com/s/c19d075651be4?la=id"),
            resource_url: String::from("https://play-ap.pds.yolicart.com/sample/video_hd.mp4"),
            etag: Some(String::from("\"uc-etag-910a\"")),
            directory_path: String::from("Downloads/Santak"),
            file_name: String::from("uc_share_c19d075651be4.mp4"),
            total_bytes: Some(128_450_560),
            downloaded_bytes: 84_934_656,
            speed_bps: 3_480_000,
            status: DownloadStatus::Downloading,
            error_message: None,
            created_at: now - Duration::minutes(5),
            updated_at: now,
        },
        DownloadTask {
            id: String::from("dl-mock-2"),
            url: String::from("https://idrive.ucweb.com/assets/guide.pdf"),
            resource_url: String::from("https://idrive.ucweb.com/assets/guide.pdf"),
            etag: None,
            directory_path: String::from("Downloads/Santak"),
            file_name: String::from("Panduan_CloudDrive_ID.pdf"),
            total_bytes: Some(4_210_000),
            downloaded_bytes: 2_105_000,
            speed_bps: 0,
            status: DownloadStatus::Paused,
            error_message: None,
            created_at: now - Duration::hours(1),
            updated_at: now - Duration::minutes(20),
        },
        DownloadTask {
            id: String::from("dl-mock-3"),
            url: String::from("https://uc-share.com/assets/clip_720p.mp4"),
            resource_url: String::from("https://uc-share.com/assets/clip_720p.mp4"),
            etag: None,
            directory_path: String::from("Downloads/Santak"),
            file_name: String::from("clip_720p.mp4"),
            total_bytes: Some(24_800_000),
            downloaded_bytes: 24_800_000,
            speed_bps: 0,
            status: DownloadStatus::Completed,
            error_message: None,
            created_at: now - Duration::days(1),
            updated_at: now - Duration::days(1),
        },
    ];

    let mut video_tab = BrowserTab::new_home(false);
    video_tab.title = String::from("UC Share Video • c19d075651be4");
    video_tab.url = String::from("https://uc-share.com/s/c19d075651be4?la=id");
    video_tab.is_home = false;
    video_tab.is_secure_https = true;
    video_tab.blocked_ads_on_page = 6;
    video_tab.video_state = Some(VideoPlaybackState {
        media_url: String::from("https://uc-share.com/s/c19d075651be4?la=id"),
        title: String::from("UC Share Video • c19d075651be4"),
        is_playing: false,
        position_ms: 94_000,
        duration_ms: 342_000,
        playback_speed: 1.0,
        resolution: String::from("1080p"),
        subtitle_track: Some(String::from("Bahasa Indonesia")),
        audio_track: Some(String::from("Original Stereo")),
        is_fullscreen: false,
    });

    let mut incognito_tab = BrowserTab::new_home(true);
    incognito_tab.title = String::from("Mode Penyamaran");

    state.tabs.push(video_tab);
    state.tabs.push(incognito_tab);
    state.total_blocked_ads = 142;
    state.account_session = Some(UserAccountProfile {
        provider: String::from("Google (Mock Fase 3)"),
        display_name: String::from("Alvin (Santak Demo)"),
        email: Some(String::from("demo.user@gmail.com")),
        cloud_drive_connected: true,
    });
}
