//! AdBlock network filtering, EasyList loader, and clean-room webpage script injection.

use adblock::Engine;
use adblock::lists::{FilterSet, ParseOptions};
use adblock::request::Request;

use crate::models::theme::WebpageTheme;
use crate::services::theme_loader::webpage_theme_css;

const BUNDLED_CLEAN_RULES: &str = include_str!("../../assets/rules/santak-easylist.txt");

/// Clean-room AdBlock engine wrapping `adblock` plus CSS selector hiding rules.
pub struct AdBlockService {
    engine: Engine,
    cosmetic_selectors: Vec<String>,
    network_rules: Vec<String>,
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
            network_rules: network_rules.to_vec(),
            enabled,
        }
    }

    /// Initializes the engine using Santak's clean-room bundled EasyList rules.
    #[must_use]
    pub fn with_default_rules(enabled: bool) -> Self {
        let (network_rules, cosmetic) = Self::parse_uc_rule_bundle(BUNDLED_CLEAN_RULES);
        Self::from_rules(&network_rules, cosmetic, enabled)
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

    /// Exports simple host fragments extracted from `||domain^` rules for fast platform checks.
    #[must_use]
    pub fn blocked_host_hints(&self) -> Vec<String> {
        if !self.enabled {
            return Vec::new();
        }
        self.network_rules
            .iter()
            .filter_map(|rule| {
                rule.strip_prefix("||")
                    .and_then(|rest| rest.strip_suffix('^'))
                    .map(str::to_owned)
            })
            .collect()
    }

    /// Builds a clean-room JavaScript snippet injecting AdBlock cosmetic hiding CSS.
    #[must_use]
    pub fn build_cosmetic_injection_js(&self) -> String {
        if !self.enabled || self.cosmetic_selectors.is_empty() {
            return String::new();
        }
        let joined = self.cosmetic_selectors.join(", ");
        let css = format!("{joined} {{ display: none !important; visibility: hidden !important; }}");
        inject_stylesheet_js("santak-adblock-cosmetic", &css)
    }

    /// Builds combined webpage initialization script (AdBlock CSS + WebpageTheme CSS).
    #[must_use]
    pub fn build_page_init_script(&self, webpage_theme: WebpageTheme) -> String {
        let mut out = String::new();
        out.push_str(&self.build_cosmetic_injection_js());
        let theme_css = webpage_theme_css(webpage_theme);
        if !theme_css.is_empty() {
            out.push('\n');
            out.push_str(&inject_stylesheet_js("santak-webpage-theme", theme_css));
        }
        out
    }

    /// Builds URL-aware initialization script, including clean-room `uc-share.com`
    /// in-page HTML5 video playback compatibility without Play Store redirects.
    #[must_use]
    pub fn build_page_init_script_for_url(
        &self,
        raw_url: &str,
        webpage_theme: WebpageTheme,
    ) -> String {
        let mut out = self.build_page_init_script(webpage_theme);
        if let Ok(parsed) = url::Url::parse(raw_url)
            && let Some(host) = parsed.host_str().map(str::to_ascii_lowercase)
            && (host == "uc-share.com"
                || host.ends_with(".uc-share.com")
                || host == "ucshare.app"
                || host.ends_with(".ucshare.app")
                || host.starts_with("ucshare."))
        {
            if !out.is_empty() {
                out.push('\n');
            }
            out.push_str(UC_SHARE_COMPAT_JS);
        }
        out
    }

    /// Parses EasyList / UC `<<<<<cssList>>>>>` rule bundles into network and cosmetic rules.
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

fn inject_stylesheet_js(style_id: &str, css: &str) -> String {
    let escaped = serde_json::to_string(css).unwrap_or_else(|_| String::from("\"\""));
    format!(
        "(function(){{\
         var id='{style_id}';\
         var css={escaped};\
         function apply(){{\
           if(!document.documentElement)return;\
           var el=document.getElementById(id);\
           if(!el){{el=document.createElement('style');el.id=id;(document.head||document.documentElement).appendChild(el);}}\
           el.textContent=css;\
         }}\
         if(document.readyState==='loading'){{document.addEventListener('DOMContentLoaded',apply,{{once:true}});}}else{{apply();}}\
         }})();"
    )
}

const UC_SHARE_COMPAT_JS: &str = r#"(function(){
  try{
    var host=(location.hostname||'').toLowerCase();
    if(!/(?:^|\.)uc-share\.com$|(?:^|\.)ucshare\./i.test(host))return;
    var m=location.pathname.match(/\/s\/([a-zA-Z0-9]+)/);
    var pid=(window.__INITIAL_PROPS__&&window.__INITIAL_PROPS__.urlShareInfo&&window.__INITIAL_PROPS__.urlShareInfo.pwd_id)||(m&&m[1])||'';
    if(pid){try{localStorage.setItem('__open_app_preview_once__'+pid,'1');}catch(_){}}
    try{localStorage.setItem('__open_app_preview_once__undefined','1');}catch(_){}
    if(window.__santakUcSharePatched)return;
    window.__santakUcSharePatched=true;
    var isBlockedStoreUrl=function(u){
      return typeof u==='string'&&/^(?:uclink|ucweb|ucdownload|market|intent):|play\.google\.com\/store\/apps|app\.adjust\.com/i.test(u);
    };
    var origOpen=window.open;
    window.open=function(u){
      if(isBlockedStoreUrl(u))return null;
      return origOpen?origOpen.apply(window,arguments):null;
    };
    document.addEventListener('click',function(ev){
      var t=ev.target;
      if(!t||!t.closest)return;
      var a=t.closest('a[href]');
      if(a&&isBlockedStoreUrl(a.getAttribute('href')||'')){
        ev.preventDefault();ev.stopPropagation();return;
      }
      if(t.closest('.detail-header-bar,.bw-top_open_browser,.btn-item-view')){
        ev.preventDefault();ev.stopPropagation();
      }
    },true);
    var ensureInlineVideo=function(){
      if(pid){try{localStorage.setItem('__open_app_preview_once__'+pid,'1');}catch(_){}}
      var vids=document.querySelectorAll('video');
      for(var i=0;i<vids.length;i++){
        vids[i].playsInline=true;
        vids[i].setAttribute('playsinline','');
        vids[i].setAttribute('webkit-playsinline','');
      }
      var btn=document.querySelector('.videoViewer--IYuvk .previewBtn--Fi2lW');
      if(btn&&!btn.dataset.santakAutoClicked){
        var v=document.querySelector('.videoViewer--IYuvk video');
        if(v&&(v.currentSrc||v.src||v.querySelector('source[src]'))){
          btn.dataset.santakAutoClicked='1';
          btn.click();
        }
      }
    };
    if(document.readyState==='loading'){
      document.addEventListener('DOMContentLoaded',ensureInlineVideo,{once:true});
    }else{
      ensureInlineVideo();
    }
    var obs=new MutationObserver(ensureInlineVideo);
    if(document.documentElement){
      obs.observe(document.documentElement,{childList:true,subtree:true,attributes:true,attributeFilter:['src']});
    }
  }catch(_){}
})();"#;
