//! AdBlock network filtering and cosmetic CSS selector engine.

use adblock::Engine;
use adblock::lists::{FilterSet, ParseOptions};
use adblock::request::Request;

/// Clean-room AdBlock engine wrapping `adblock` plus CSS selector hiding rules.
pub struct AdBlockService {
    engine: Engine,
    cosmetic_selectors: Vec<String>,
    enabled: bool,
}

impl AdBlockService {
    /// Builds an [`AdBlockService`] from EasyList network rules and optional CSS selectors.
    #[must_use]
    pub fn from_rules(network_rules: &[String], cosmetic_selectors: Vec<String>, enabled: bool) -> Self {
        let mut filter_set = FilterSet::new(false);
        filter_set.add_filter_list(network_rules.join("\n"), ParseOptions::default());
        let engine = Engine::new_with_filter_set(filter_set);
        Self {
            engine,
            cosmetic_selectors,
            enabled,
        }
    }

    /// Initializes the engine with sensible default clean-room privacy/ad rules.
    #[must_use]
    pub fn with_default_rules(enabled: bool) -> Self {
        let default_rules = vec![
            String::from("||doubleclick.net^"),
            String::from("||googlesyndication.com^"),
            String::from("||adservice.google.com^"),
            String::from("||ads.yahoo.com^"),
            String::from("||adtrack-intl.ucweb.com^"),
        ];
        let default_cosmetic = vec![
            String::from(".ad-banner"),
            String::from(".ads-container"),
            String::from("[id^='google_ads_iframe']"),
        ];
        Self::from_rules(&default_rules, default_cosmetic, enabled)
    }

    /// Enables or disables filtering dynamically.
    pub fn set_enabled(&mut self, enabled: bool) {
        self.enabled = enabled;
    }

    /// Returns whether ad blocking is currently enabled.
    #[must_use]
    pub const fn is_enabled(&self) -> bool {
        self.enabled
    }

    /// Evaluates whether a network request should be blocked.
    #[must_use]
    pub fn should_block_url(&self, url: &str, source_url: &str, resource_type: &str) -> bool {
        if !self.enabled {
            return false;
        }
        match Request::new(url, source_url, resource_type, "GET") {
            Ok(req) => self.engine.check_network_request(&req).should_block(),
            Err(_) => false,
        }
    }

    /// Returns CSS cosmetic selectors ready to inject when filtering is active.
    #[must_use]
    pub fn cosmetic_selectors(&self) -> &[String] {
        if self.enabled {
            &self.cosmetic_selectors
        } else {
            &[]
        }
    }

    /// Parses UC's `adblock_app_rule_fmt_easy_list.txt` format separating `<<<<<cssList>>>>>` selectors.
    #[must_use]
    pub fn parse_uc_rule_bundle(raw: &str) -> (Vec<String>, Vec<String>) {
        let mut css_selectors = Vec::new();
        let mut network_rules = Vec::new();
        let mut in_css_section = false;

        for line in raw.lines().map(str::trim) {
            if line.is_empty() || line.starts_with('!') {
                continue;
            }
            if line.starts_with("<<<<<cssList>>>>>") {
                in_css_section = true;
                continue;
            }
            if line.starts_with("<<<<<") {
                in_css_section = false;
                continue;
            }
            if in_css_section || line.starts_with("###") {
                let selector = line.strip_prefix("###").map_or_else(
                    || line.to_owned(),
                    |id| format!("#{id}"),
                );
                css_selectors.push(selector);
            } else {
                network_rules.push(line.to_owned());
            }
        }
        (network_rules, css_selectors)
    }
}
