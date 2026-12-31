//! Deep-link, AppLink, and custom URI scheme models (`uc-share.com`, `ucweb://`, `uclink://`).

use serde::{Deserialize, Serialize};

use super::settings::UserAgentProfile;

/// Normalized intent extracted from an OS deep link, CLI argument, or in-page navigation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum DeepLinkAction {
    /// Navigate directly to an external or UC Share / CloudDrive URL.
    OpenUrl {
        url: String,
        is_uc_share: bool,
        prefer_lang: Option<String>,
        user_agent_profile: UserAgentProfile,
    },
    /// Open the Home / Speed Dial screen.
    OpenHome,
    /// Open the Download Manager panel.
    OpenDownloads,
    /// Open the UC CloudDrive / UC Drive portal (`https://idrive.ucweb.com`).
    OpenCloudDrive,
    /// Open an explicit media playback URL in the video view.
    OpenVideoPlayer { url: String },
}
