//! User-Agent and Accept-Language construction based on audited UC templates.

use url::Url;

use crate::models::settings::UserAgentProfile;

const SANTAK_UC_VERSION: &str = "15.4.2.1418";

/// Builds the `User-Agent` string for a given profile and preferred language tag.
#[must_use]
pub fn user_agent_for(profile: UserAgentProfile, lang: &str) -> String {
    let clean_lang = if lang.trim().is_empty() { "id" } else { lang.trim() };
    match profile {
        UserAgentProfile::UcMobile => format!(
            "Mozilla/5.0 (Linux; Android 13; {clean_lang}; Santak) AppleWebKit/537.36 \
             (KHTML, like Gecko) Chrome/126.0.6478.122 UCMobile/{SANTAK_UC_VERSION} Mobile Safari/537.36"
        ),
        UserAgentProfile::UcDesktop => format!(
            "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 \
             (KHTML, like Gecko) Chrome/126.0.6478.122 Safari/537.36 UCBrowser/{SANTAK_UC_VERSION}"
        ),
        UserAgentProfile::StandardWeb => String::from(
            "Mozilla/5.0 (Linux; Android 13; K) AppleWebKit/537.36 \
             (KHTML, like Gecko) Chrome/126.0.6478.122 Mobile Safari/537.36",
        ),
    }
}

/// Resolves the effective `User-Agent` for a target URL.
///
/// Strict OAuth portals such as `accounts.google.com` may reject custom browser
/// tokens in embedded WebViews, and `uc-share.com` disables its in-browser HTML5
/// video player (`Or` -> `Nr`) when `UCMobile`/`UCBrowser` is present without the
/// proprietary native Flutter runtime. Both transparently use [`UserAgentProfile::StandardWeb`].
#[must_use]
pub fn effective_user_agent(profile: UserAgentProfile, url: &Url, lang: &str) -> String {
    let host = url.host_str().unwrap_or_default().to_ascii_lowercase();
    if is_oauth_strict_host(&host) || is_h5_player_standard_host(&host) {
        user_agent_for(UserAgentProfile::StandardWeb, lang)
    } else {
        user_agent_for(profile, lang)
    }
}

/// Builds a standards-compliant `Accept-Language` header matching a language preference.
#[must_use]
pub fn accept_language_header(lang: &str) -> String {
    let normalized = lang.trim().to_ascii_lowercase();
    if normalized.starts_with("id") {
        String::from("id-ID,id;q=0.9,en-US;q=0.8,en;q=0.7")
    } else if normalized.starts_with("en") {
        String::from("en-US,en;q=0.9,id;q=0.7")
    } else {
        format!("{normalized},en-US;q=0.8,en;q=0.7")
    }
}

fn is_oauth_strict_host(host: &str) -> bool {
    host == "accounts.google.com"
        || host.ends_with(".accounts.google.com")
        || host == "accounts.youtube.com"
}

fn is_h5_player_standard_host(host: &str) -> bool {
    matches!(
        host,
        "uc-share.com"
            | "drive.uc-share.com"
            | "ucshare.app"
            | "ucshare.co.in"
            | "ucshare.in"
            | "ucshare.io"
            | "ucshare.mobi"
            | "ucshare.org"
            | "ucshare.org.in"
    ) || host.ends_with(".uc-share.com")
        || host.ends_with(".ucshare.app")
}
