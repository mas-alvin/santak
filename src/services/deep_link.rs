//! Deep-link, AppLink (`uc-share.com`), custom URI scheme, and omnibox URL resolver.

use url::Url;

use crate::models::deep_link::DeepLinkAction;
use crate::models::error::{Result, SantakError};
use crate::models::settings::{SearchEngine, UserAgentProfile};

/// Audited UC Share and UC CloudDrive AppLink hosts from `AndroidManifest.xml`.
const UC_SHARE_HOSTS: &[&str] = &[
    "uc-share.com",
    "drive.uc-share.com",
    "drive.ucweb.com",
    "idrive.ucweb.com",
    "m-intldrive.ucweb.com",
    "ucshare.app",
    "ucshare.co.in",
    "ucshare.in",
    "ucshare.io",
    "ucshare.mobi",
    "ucshare.org",
    "ucshare.org.in",
    "tz.ucweb.com",
];

/// Returns true if the given host belongs to UC Share or UC CloudDrive AppLinks.
#[must_use]
pub fn is_uc_share_host(host: &str) -> bool {
    let lower = host.trim().to_ascii_lowercase();
    UC_SHARE_HOSTS
        .iter()
        .any(|candidate| lower == *candidate || lower.ends_with(&format!(".{candidate}")))
}

/// Parses an external URI, AppLink (`https://uc-share.com/...`), or custom UC scheme.
pub fn parse_deep_link(raw: &str) -> Result<DeepLinkAction> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(SantakError::InvalidUrl(String::from("empty URL")));
    }

    let parsed = Url::parse(trimmed)
        .map_err(|err| SantakError::InvalidUrl(format!("{trimmed}: {err}")))?;

    match parsed.scheme().to_ascii_lowercase().as_str() {
        "http" | "https" => Ok(build_web_action(parsed)),
        "ucweb" => parse_ucweb_scheme(&parsed),
        "ucdownload" => Ok(DeepLinkAction::OpenDownloads),
        "uclink" => parse_uclink_scheme(&parsed),
        other => Err(SantakError::InvalidUrl(format!(
            "unsupported URI scheme: {other}"
        ))),
    }
}

/// Disambiguates omnibox text into either direct navigation or a search query.
pub fn resolve_omnibox_input(input: &str, engine: SearchEngine) -> Result<DeepLinkAction> {
    let trimmed = input.trim();
    if trimmed.is_empty() {
        return Err(SantakError::InvalidUrl(String::from("empty omnibox input")));
    }

    if has_explicit_scheme(trimmed) {
        return parse_deep_link(trimmed);
    }

    if looks_like_domain_or_ip(trimmed) {
        let candidate = format!("https://{trimmed}");
        let parsed = Url::parse(&candidate)
            .map_err(|err| SantakError::InvalidUrl(format!("{candidate}: {err}")))?;
        return Ok(build_web_action(parsed));
    }

    let mut search_base = Url::parse(&engine.build_query_url(""))
        .map_err(|err| SantakError::InvalidUrl(err.to_string()))?;
    search_base.query_pairs_mut().clear().append_pair("q", trimmed);

    Ok(DeepLinkAction::OpenUrl {
        url: search_base.to_string(),
        is_uc_share: false,
        prefer_lang: None,
        user_agent_profile: UserAgentProfile::UcMobile,
    })
}

fn build_web_action(parsed: Url) -> DeepLinkAction {
    let host = parsed.host_str().unwrap_or_default();
    let is_uc_share = is_uc_share_host(host);
    let prefer_lang = parsed
        .query_pairs()
        .find(|(k, _)| k == "la" || k == "lang")
        .map(|(_, v)| v.into_owned());

    DeepLinkAction::OpenUrl {
        url: parsed.to_string(),
        is_uc_share,
        prefer_lang,
        user_agent_profile: UserAgentProfile::UcMobile,
    }
}

fn parse_ucweb_scheme(parsed: &Url) -> Result<DeepLinkAction> {
    let target = parsed.host_str().unwrap_or_default().to_ascii_lowercase();
    match target.as_str() {
        "home" | "" => Ok(DeepLinkAction::OpenHome),
        "downloads" | "download" => Ok(DeepLinkAction::OpenDownloads),
        "clouddrive" | "drive" | "udrive" => Ok(DeepLinkAction::OpenCloudDrive),
        "video" => {
            let media_url = extract_query_param(parsed, "url")
                .ok_or_else(|| SantakError::InvalidUrl(String::from("missing video url")))?;
            Ok(DeepLinkAction::OpenVideoPlayer { url: media_url })
        }
        "open" => {
            let inner = extract_query_param(parsed, "url")
                .ok_or_else(|| SantakError::InvalidUrl(String::from("missing target url")))?;
            parse_deep_link(&inner)
        }
        _ => Ok(DeepLinkAction::OpenHome),
    }
}

fn parse_uclink_scheme(parsed: &Url) -> Result<DeepLinkAction> {
    let action = extract_query_param(parsed, "action").unwrap_or_default();
    if action == "open_url"
        && let Some(target) = extract_query_param(parsed, "url")
        && (target.starts_with("http://") || target.starts_with("https://"))
    {
        return parse_deep_link(&target);
    }
    Ok(DeepLinkAction::OpenCloudDrive)
}

fn extract_query_param(parsed: &Url, key: &str) -> Option<String> {
    parsed
        .query_pairs()
        .find(|(k, _)| k == key)
        .map(|(_, v)| v.into_owned())
}

fn has_explicit_scheme(input: &str) -> bool {
    let lower = input.to_ascii_lowercase();
    ["http://", "https://", "ucweb://", "ucdownload://", "uclink://"]
        .iter()
        .any(|prefix| lower.starts_with(prefix))
}

fn looks_like_domain_or_ip(input: &str) -> bool {
    if input.contains(' ') {
        return false;
    }
    let host_part = input.split('/').next().unwrap_or(input);
    let host_only = host_part.split(':').next().unwrap_or(host_part);
    host_only.eq_ignore_ascii_case("localhost")
        || (host_only.contains('.')
            && !host_only.starts_with('.')
            && !host_only.ends_with('.'))
}
