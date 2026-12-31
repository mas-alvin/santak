(() => {
  const tauriInvoke =
    window.__TAURI__ && window.__TAURI__.core && typeof window.__TAURI__.core.invoke === "function"
      ? window.__TAURI__.core.invoke
      : null;

  const THEME_PALETTES = {
    default: {
      mode: "default",
      brand_primary: "#2696FF",
      accent: "#FF9C38",
      surface_bg: "#FFFFFF",
      surface_secondary: "#F9F9F9",
      dialog_bg: "#FFFFFF",
      text_primary: "#1C2125",
      text_secondary: "#525E66",
      text_muted: "#859199",
      divider: "#D4DADE",
      toolbar_item_text: "#52585C",
      download_progress_low: "#2696FF",
      download_progress_high: "#78BDFF",
      download_progress_bg: "#DDDDDD",
      adblock_active_badge: "#E7456B",
      error_accent: "#DE3232",
      incognito_accent: "#8968EB",
      incognito_panel_bg: "#272139",
      incognito_tip_bg: "#6D53BB",
    },
    night: {
      mode: "night",
      brand_primary: "#2287E6",
      accent: "#7F4E1C",
      surface_bg: "#181818",
      surface_secondary: "#15191E",
      dialog_bg: "#14181E",
      text_primary: "#F2F2F2",
      text_secondary: "#D9D9D9",
      text_muted: "#555A5E",
      divider: "#20292E",
      toolbar_item_text: "#4C525C",
      download_progress_low: "#2696FF",
      download_progress_high: "#78BDFF",
      download_progress_bg: "#474C57",
      adblock_active_badge: "#732235",
      error_accent: "#6F1919",
      incognito_accent: "#413567",
      incognito_panel_bg: "#13101C",
      incognito_tip_bg: "#272139",
    },
    transparent: {
      mode: "transparent",
      brand_primary: "#2696FF",
      accent: "#FF9C38",
      surface_bg: "#14181E",
      surface_secondary: "#1E000000",
      dialog_bg: "#1E000000",
      text_primary: "#FFFFFF",
      text_secondary: "#E6FFFFFF",
      text_muted: "#99FFFFFF",
      divider: "#33FFFFFF",
      toolbar_item_text: "#FFFFFF",
      download_progress_low: "#2696FF",
      download_progress_high: "#78BDFF",
      download_progress_bg: "#474C57",
      adblock_active_badge: "#E7456B",
      error_accent: "#DE3232",
      incognito_accent: "#8968EB",
      incognito_panel_bg: "#272139",
      incognito_tip_bg: "#6D53BB",
    },
  };

  function createFallbackMockState() {
    return {
      active_screen: "home",
      active_panel: null,
      palette: THEME_PALETTES.default,
      omnibox: {
        url_text: "",
        is_home: true,
        is_loading: false,
        load_progress: 0,
        is_secure_https: false,
        incognito: false,
        is_bookmarked: false,
        blocked_ads_on_page: 0,
        last_error: null,
      },
      suggestions: [],
      bottom_toolbar: {
        can_go_back: false,
        can_go_forward: false,
        tab_count: 3,
        incognito_active: false,
      },
      tabs: [
        { id: "tab-home", title: "Santak Home", url: "ucweb://home", incognito: false, is_active: true },
        {
          id: "tab-ucshare",
          title: "UC Share Video • c19d075651be4",
          url: "https://uc-share.com/s/c19d075651be4?la=id",
          incognito: false,
          is_active: false,
        },
        { id: "tab-incog", title: "Mode Penyamaran", url: "ucweb://home", incognito: true, is_active: false },
      ],
      speed_dial: [
        { id: "google", title: "Google", url: "https://www.google.com", badge_text: null, accent_hex: "#2696FF" },
        { id: "uc_drive", title: "UC Drive", url: "https://idrive.ucweb.com", badge_text: "20GB", accent_hex: "#FF9C38" },
        { id: "uc_share", title: "UC Share", url: "https://uc-share.com", badge_text: "VIDEO", accent_hex: "#47B3A8" },
        { id: "youtube", title: "YouTube", url: "https://m.youtube.com", badge_text: null, accent_hex: "#F44E79" },
        { id: "wikipedia", title: "Wikipedia", url: "https://id.wikipedia.org", badge_text: null, accent_hex: "#82A0C0" },
      ],
      top_cards: [
        { id: "card_clouddrive", title: "UC CloudDrive & Share Video", url: "https://drive.uc-share.com", tag: "CLOUD" },
        { id: "card_google_login", title: "Google Account Sign-In", url: "https://accounts.google.com", tag: "ACCOUNT" },
      ],
      bookmarks: [
        { id: 1, title: "UC Share — Video Koleksi", url: "https://uc-share.com/s/c19d075651be4?la=id", is_folder: false },
        { id: 2, title: "UC Drive (20GB Cloud)", url: "https://idrive.ucweb.com", is_folder: false },
      ],
      history: [
        { id: 1, title: "Video UC Share • c19d075651be4", url: "https://uc-share.com/s/c19d075651be4?la=id", visit_count: 4 },
        { id: 2, title: "UC CloudDrive Portal", url: "https://drive.uc-share.com", visit_count: 7 },
      ],
      downloads: [
        {
          id: "dl-mock-1",
          file_name: "uc_share_c19d075651be4.mp4",
          total_bytes: 128450560,
          downloaded_bytes: 84934656,
          speed_bps: 3480000,
          status: "downloading",
        },
        {
          id: "dl-mock-2",
          file_name: "Panduan_CloudDrive_ID.pdf",
          total_bytes: 4210000,
          downloaded_bytes: 2105000,
          speed_bps: 0,
          status: "paused",
        },
        {
          id: "dl-mock-3",
          file_name: "clip_720p.mp4",
          total_bytes: 24800000,
          downloaded_bytes: 24800000,
          speed_bps: 0,
          status: "completed",
        },
      ],
      video_state: null,
      account_session: {
        provider: "Google (Mock Fase 3)",
        display_name: "Alvin (Santak Demo)",
        email: "demo.user@gmail.com",
        cloud_drive_connected: true,
      },
      settings: {
        theme_mode: "default",
        webpage_theme: "classic",
        search_engine: "google",
        user_agent_profile: "uc_mobile",
        adblock_enabled: true,
        preferred_language: "id",
      },
      total_blocked_ads: 142,
    };
  }

  let snapshot = createFallbackMockState();
  let showSuggestions = false;
  let simulateErrorPage = false;

  async function callBackend(cmd, args = {}) {
    if (tauriInvoke) {
      snapshot = await tauriInvoke(cmd, args);
      render();
      return;
    }
    applyLocalMock(cmd, args);
    render();
  }

  function applyLocalMock(cmd, args) {
    if (cmd === "switch_mobile_view") {
      const v = args.view || "home";
      if (v.startsWith("panel:")) {
        snapshot.active_screen = "panel";
        snapshot.active_panel = v.slice(6);
      } else {
        snapshot.active_screen = v;
        snapshot.active_panel = null;
      }
      return;
    }

    if (cmd === "submit_omnibox" || cmd === "handle_deep_link") {
      const raw = (args.input || args.uri || "").trim();
      const targetUrl = raw.includes(".") ? (raw.startsWith("http") ? raw : `https://${raw}`) : `https://www.google.com/search?q=${encodeURIComponent(raw)}`;
      const active = snapshot.tabs.find((t) => t.is_active) || snapshot.tabs[0];
      active.url = targetUrl;
      active.title = targetUrl.includes("uc-share.com") ? "UC Share Video • c19d075651be4" : targetUrl;
      snapshot.omnibox.url_text = targetUrl;
      snapshot.omnibox.is_home = false;
      snapshot.omnibox.is_secure_https = targetUrl.startsWith("https://");
      snapshot.omnibox.blocked_ads_on_page = snapshot.settings.adblock_enabled ? 6 : 0;
      snapshot.bottom_toolbar.can_go_back = true;
      snapshot.active_screen = "web";
      snapshot.active_panel = null;
      snapshot.video_state = targetUrl.includes("uc-share.com") || targetUrl.includes("video")
        ? {
            media_url: targetUrl,
            title: "UC Share Video • c19d075651be4",
            is_playing: false,
            position_ms: 94000,
            duration_ms: 342000,
            playback_speed: 1.0,
            resolution: "1080p",
          }
        : null;
      showSuggestions = false;
      return;
    }

    if (cmd === "dispatch_ui_action") {
      const p = args.payload || {};
      switch (p.type) {
        case "go_home":
          snapshot.active_screen = "home";
          snapshot.active_panel = null;
          snapshot.omnibox.is_home = true;
          snapshot.omnibox.url_text = "";
          break;
        case "go_back":
          snapshot.active_screen = "home";
          snapshot.omnibox.is_home = true;
          snapshot.omnibox.url_text = "";
          snapshot.bottom_toolbar.can_go_back = false;
          snapshot.bottom_toolbar.can_go_forward = true;
          break;
        case "go_forward":
          snapshot.active_screen = "web";
          snapshot.omnibox.is_home = false;
          snapshot.bottom_toolbar.can_go_forward = false;
          snapshot.bottom_toolbar.can_go_back = true;
          break;
        case "set_theme_mode":
          snapshot.settings.theme_mode = p.mode;
          snapshot.palette = THEME_PALETTES[p.mode] || THEME_PALETTES.default;
          break;
        case "set_adblock_enabled":
          snapshot.settings.adblock_enabled = p.enabled;
          snapshot.omnibox.blocked_ads_on_page = p.enabled ? 6 : 0;
          break;
        case "new_tab": {
          snapshot.tabs.forEach((t) => (t.is_active = false));
          const nt = {
            id: `tab-${Date.now()}`,
            title: p.incognito ? "Mode Penyamaran" : "Santak Home",
            url: "ucweb://home",
            incognito: Boolean(p.incognito),
            is_active: true,
          };
          snapshot.tabs.push(nt);
          snapshot.bottom_toolbar.tab_count = snapshot.tabs.length;
          snapshot.bottom_toolbar.incognito_active = nt.incognito;
          snapshot.omnibox.incognito = nt.incognito;
          snapshot.active_screen = "home";
          break;
        }
        case "switch_tab": {
          snapshot.tabs.forEach((t) => (t.is_active = t.id === p.tab_id));
          const cur = snapshot.tabs.find((t) => t.is_active);
          if (cur) {
            snapshot.omnibox.incognito = cur.incognito;
            snapshot.bottom_toolbar.incognito_active = cur.incognito;
            snapshot.omnibox.url_text = cur.url === "ucweb://home" ? "" : cur.url;
            snapshot.omnibox.is_home = cur.url === "ucweb://home";
            snapshot.active_screen = snapshot.omnibox.is_home ? "home" : "web";
            snapshot.video_state = cur.url.includes("uc-share.com")
              ? {
                  media_url: cur.url,
                  title: cur.title,
                  is_playing: false,
                  position_ms: 94000,
                  duration_ms: 342000,
                  playback_speed: 1.0,
                  resolution: "1080p",
                }
              : null;
          }
          break;
        }
        case "close_tab": {
          snapshot.tabs = snapshot.tabs.filter((t) => t.id !== p.tab_id);
          if (!snapshot.tabs.length) {
            snapshot.tabs.push({ id: "tab-0", title: "Santak Home", url: "ucweb://home", incognito: false, is_active: true });
          }
          if (!snapshot.tabs.some((t) => t.is_active)) {
            snapshot.tabs[0].is_active = true;
          }
          const act = snapshot.tabs.find((t) => t.is_active);
          snapshot.bottom_toolbar.tab_count = snapshot.tabs.length;
          snapshot.omnibox.incognito = Boolean(act && act.incognito);
          snapshot.bottom_toolbar.incognito_active = snapshot.omnibox.incognito;
          break;
        }
        case "toggle_video_play":
          if (snapshot.video_state) snapshot.video_state.is_playing = !snapshot.video_state.is_playing;
          break;
        case "set_video_speed":
          if (snapshot.video_state) snapshot.video_state.playback_speed = p.speed;
          break;
        case "seek_video":
          if (snapshot.video_state) snapshot.video_state.position_ms = Number(p.position_ms);
          break;
        case "toggle_mock_google_login":
          snapshot.account_session = snapshot.account_session
            ? null
            : {
                provider: "Google (Mock Fase 3)",
                display_name: "Alvin (Santak Demo)",
                email: "demo.user@gmail.com",
                cloud_drive_connected: true,
              };
          break;
        case "set_download_status": {
          const dl = snapshot.downloads.find((d) => d.id === p.id);
          if (dl) dl.status = p.status;
          break;
        }
        case "clear_history":
          snapshot.history = [];
          break;
        case "add_bookmark":
          snapshot.bookmarks.unshift({ id: Date.now(), title: p.title, url: p.url, is_folder: false });
          snapshot.omnibox.is_bookmarked = true;
          break;
        case "set_user_agent_profile":
          snapshot.settings.user_agent_profile = p.profile;
          break;
        case "set_webpage_theme":
          snapshot.settings.webpage_theme = p.theme;
          break;
        case "open_panel":
          snapshot.active_screen = "panel";
          snapshot.active_panel = p.panel;
          break;
        default:
          break;
      }
    }
  }

  function applyPaletteVars() {
    const shell = document.getElementById("santak-shell");
    const pal = snapshot.palette;
    shell.classList.remove("theme-default", "theme-night", "theme-transparent", "is-incognito");
    shell.classList.add(`theme-${snapshot.settings.theme_mode}`);
    if (snapshot.omnibox.incognito) shell.classList.add("is-incognito");

    const map = {
      "--santak-primary": pal.brand_primary,
      "--santak-accent": pal.accent,
      "--santak-surface": pal.surface_bg,
      "--santak-surface-2": pal.surface_secondary,
      "--santak-dialog": pal.dialog_bg,
      "--santak-text": pal.text_primary,
      "--santak-text-2": pal.text_secondary,
      "--santak-text-muted": pal.text_muted,
      "--santak-divider": pal.divider,
      "--santak-toolbar-text": pal.toolbar_item_text,
      "--santak-dl-low": pal.download_progress_low,
      "--santak-dl-high": pal.download_progress_high,
      "--santak-dl-bg": pal.download_progress_bg,
      "--santak-adblock": pal.adblock_active_badge,
      "--santak-error": pal.error_accent,
      "--santak-incognito": pal.incognito_accent,
      "--santak-incognito-bg": pal.incognito_panel_bg,
      "--santak-incognito-tip": pal.incognito_tip_bg,
    };
    for (const [k, v] of Object.entries(map)) {
      shell.style.setProperty(k, v);
    }
  }

  function fmtMs(ms) {
    const s = Math.floor((ms || 0) / 1000);
    const m = Math.floor(s / 60);
    const rem = s % 60;
    return `${String(m).padStart(2, "0")}:${String(rem).padStart(2, "0")}`;
  }

  function fmtBytes(n) {
    if (!n) return "0 MB";
    return `${(n / (1024 * 1024)).toFixed(1)} MB`;
  }

  function esc(raw) {
    return String(raw || "")
      .replaceAll("&", "&amp;")
      .replaceAll("<", "&lt;")
      .replaceAll(">", "&gt;")
      .replaceAll('"', "&quot;");
  }

  function renderOmnibox() {
    const input = document.getElementById("omnibox-input");
    if (document.activeElement !== input) {
      input.value = snapshot.omnibox.url_text || "";
    }
    document.getElementById("shield-icon").textContent = snapshot.omnibox.incognito ? "🕵" : snapshot.omnibox.is_secure_https ? "🔒" : "🛡";
    document.getElementById("shield-count").textContent = snapshot.settings.adblock_enabled
      ? String(snapshot.omnibox.blocked_ads_on_page || snapshot.total_blocked_ads)
      : "OFF";
    document.getElementById("bookmark-btn").textContent = snapshot.omnibox.is_bookmarked ? "★" : "☆";
    document.getElementById("progress-fill").style.width = snapshot.omnibox.is_loading
      ? `${Math.round(snapshot.omnibox.load_progress * 100)}%`
      : "0%";

    const sugEl = document.getElementById("suggestions-sheet");
    if (showSuggestions && snapshot.history.length) {
      const q = (input.value || "").toLowerCase();
      const items = snapshot.history
        .filter((h) => !q || h.title.toLowerCase().includes(q) || h.url.toLowerCase().includes(q))
        .slice(0, 5);
      sugEl.hidden = items.length === 0;
      sugEl.innerHTML = items
        .map(
          (item) => `
          <div class="suggestion-row" data-suggest-url="${esc(item.url)}">
            <div class="suggestion-badge">↗</div>
            <div class="suggestion-meta">
              <div class="suggestion-title">${esc(item.title)}</div>
              <div class="suggestion-url">${esc(item.url)}</div>
            </div>
          </div>`
        )
        .join("");
      sugEl.querySelectorAll("[data-suggest-url]").forEach((el) => {
        el.addEventListener("click", () => {
          callBackend("submit_omnibox", { input: el.getAttribute("data-suggest-url") });
        });
      });
    } else {
      sugEl.hidden = true;
    }
  }

  function renderHomeScreen() {
    const tiles = snapshot.speed_dial
      .map(
        (t) => `
        <button class="dial-tile" data-open-url="${esc(t.url)}">
          ${t.badge_text ? `<span class="dial-badge">${esc(t.badge_text)}</span>` : ""}
          <span class="dial-icon" style="background:${esc(t.accent_hex)}">${esc(t.title.slice(0, 2).toUpperCase())}</span>
          <span class="dial-title">${esc(t.title)}</span>
        </button>`
      )
      .join("");

    const cards = snapshot.top_cards
      .map(
        (c) => `
        <button class="topcard" data-open-url="${esc(c.url)}">
          ${c.tag ? `<span class="topcard-tag">${esc(c.tag)}</span>` : ""}
          <span class="topcard-title">${esc(c.title)}</span>
        </button>`
      )
      .join("");

    return `
      <section class="home-screen">
        <div class="brand-hero">
          <div class="brand-id">
            <img class="brand-logo" src="assets/santak-logo.jpg" alt="Santak Logo" />
            <div>
              <div class="brand-title">Santak</div>
              <div class="brand-sub">Mobile Rust Browser • UC Parity</div>
            </div>
          </div>
          <button id="quick-theme-btn" class="theme-chip">Tema: ${esc(snapshot.settings.theme_mode.toUpperCase())}</button>
        </div>

        <div class="hero-search-box">
          <div id="hero-search-trigger" class="hero-search-pill">
            <span>🔍</span>
            <span>Masukkan URL atau cari di Web...</span>
          </div>
        </div>

        <div class="speed-dial-grid">${tiles}</div>

        <div class="ucshare-demo-banner">
          <div>
            <div style="font-size:12px;font-weight:700">Uji Deep-Link & Video UC Share</div>
            <div style="font-size:11px;color:var(--santak-text-muted)">uc-share.com/s/c19d075651be4?la=id</div>
          </div>
          <button class="cta-btn accent" data-open-url="https://uc-share.com/s/c19d075651be4?la=id">Putar Video</button>
        </div>

        <div class="section-header">
          <span>Akses Cepat & Akun</span>
          <span style="color:var(--santak-primary);cursor:pointer" data-panel="account">${snapshot.account_session ? "Google Terhubung" : "Masuk Google"}</span>
        </div>
        <div class="topcards-row">${cards}</div>
      </section>
    `;
  }

  function renderWebScreen() {
    if (simulateErrorPage) {
      return `
        <section class="mock-page-body" style="align-items:center;text-align:center;padding-top:64px">
          <div style="font-size:38px">⚠</div>
          <div style="font-size:18px;font-weight:700;color:var(--santak-error)">Halaman Tidak Dapat Dijangkau</div>
          <div style="font-size:12px;color:var(--santak-text-muted)">${esc(snapshot.omnibox.url_text)}</div>
          <button id="retry-err-btn" class="cta-btn">Muat Ulang Halaman</button>
        </section>`;
    }

    const v = snapshot.video_state;
    const videoBlock = v
      ? `
        <div class="video-player-card">
          <div class="video-stage">
            <button id="video-play-btn" class="video-play-circle">${v.is_playing ? "❚❚" : "▶"}</button>
            <div style="font-size:14px;font-weight:700">${esc(v.title)}</div>
            <div style="font-size:11px;color:rgba(255,255,255,0.68)">
              ${esc(v.resolution)} • ${v.is_playing ? "Sedang Memutar" : "Dijeda"} • Bahasa ID
            </div>
          </div>
          <div class="video-toolbar">
            <span class="video-time">${fmtMs(v.position_ms)} / ${fmtMs(v.duration_ms)}</span>
            <input id="video-seek" class="video-seek" type="range" min="0" max="${v.duration_ms}" value="${v.position_ms}" />
            <button id="video-speed-btn" class="video-chip">${v.playback_speed.toFixed(2)}x</button>
            <button class="video-chip" data-panel="downloads">Unduh</button>
          </div>
        </div>`
      : "";

    return `
      <section class="web-viewport">
        ${videoBlock}
        <div class="mock-page-body">
          <div class="mock-card">
            <div style="font-size:13px;font-weight:700;margin-bottom:4px">Preview Halaman WebView (Fase 3 Mock)</div>
            <div style="font-size:12px;color:var(--santak-text-muted);word-break:break-all">${esc(snapshot.omnibox.url_text)}</div>
            <div style="display:flex;gap:8px;margin-top:10px;flex-wrap:wrap">
              <button class="theme-chip" data-panel="account">Login Google / UC Drive</button>
              <button id="toggle-err-btn" class="theme-chip">Simulasi Error Page</button>
            </div>
          </div>
          <div class="mock-card">
            <div style="font-size:12px;font-weight:700">Proteksi AdBlock & Identitas UC</div>
            <div style="font-size:11px;color:var(--santak-text-muted);margin-top:4px">
              Iklan diblokir pada tab ini: <b>${snapshot.omnibox.blocked_ads_on_page}</b> • UA: <b>${esc(snapshot.settings.user_agent_profile)}</b>
            </div>
          </div>
        </div>
      </section>`;
  }

  function renderTabsScreen() {
    const cards = snapshot.tabs
      .map(
        (t) => `
        <div class="tab-card ${t.is_active ? "active" : ""} ${t.incognito ? "incognito" : ""}" data-switch-tab="${esc(t.id)}">
          <div class="tab-card-top">
            <div class="tab-card-title">${t.incognito ? "🕵 " : ""}${esc(t.title)}</div>
            <button class="icon-btn" data-close-tab="${esc(t.id)}" title="Tutup">✕</button>
          </div>
          <div class="tab-card-url">${esc(t.url)}</div>
        </div>`
      )
      .join("");

    return `
      <section class="tabs-screen">
        <div class="panel-header">
          <span class="panel-title">Manajer Tab (${snapshot.tabs.length})</span>
          <div style="display:flex;gap:8px">
            <button id="new-incog-tab" class="theme-chip">+ Incognito</button>
            <button id="new-normal-tab" class="cta-btn">+ Tab Baru</button>
          </div>
        </div>
        <div class="incognito-banner">
          <span>🕵 Mode Penyamaran menjaga riwayat & cookie tetap terisolasi.</span>
        </div>
        <div class="tab-cards-grid">${cards}</div>
      </section>`;
  }

  function renderPanelScreen(kind) {
    if (kind === "bookmarks" || kind === "history") {
      const isBm = kind === "bookmarks";
      const rows = isBm
        ? snapshot.bookmarks
            .map(
              (b) => `
              <div class="list-item" data-open-url="${esc(b.url)}">
                <div style="min-width:0">
                  <div style="font-size:13px;font-weight:700">${b.is_folder ? "📁 " : "★ "}${esc(b.title)}</div>
                  <div style="font-size:11px;color:var(--santak-text-muted);overflow:hidden;text-overflow:ellipsis">${esc(b.url || "Folder")}</div>
                </div>
              </div>`
            )
            .join("")
        : snapshot.history
            .map(
              (h) => `
              <div class="list-item" data-open-url="${esc(h.url)}">
                <div style="min-width:0">
                  <div style="font-size:13px;font-weight:700">${esc(h.title)}</div>
                  <div style="font-size:11px;color:var(--santak-text-muted);overflow:hidden;text-overflow:ellipsis">${esc(h.url)}</div>
                </div>
                <span style="font-size:11px;color:var(--santak-text-muted)">${h.visit_count}×</span>
              </div>`
            )
            .join("");

      return `
        <section class="panel-screen">
          <div class="panel-header">
            <div style="display:flex;gap:8px">
              <button class="cta-btn ${isBm ? "" : "accent"}" data-panel="bookmarks">Bookmarks</button>
              <button class="theme-chip" data-panel="history">History</button>
            </div>
            ${!isBm ? `<button id="clear-history-btn" class="theme-chip">Hapus Semua</button>` : ""}
          </div>
          ${rows || `<div class="mock-card" style="text-align:center;color:var(--santak-text-muted)">Belum ada data.</div>`}
        </section>`;
    }

    if (kind === "downloads") {
      const items = snapshot.downloads
        .map((d) => {
          const pct = d.total_bytes ? Math.round((d.downloaded_bytes / d.total_bytes) * 100) : 0;
          const paused = d.status === "paused";
          const nextStatus = paused ? "downloading" : "paused";
          return `
            <div class="list-item" style="flex-direction:column;align-items:stretch">
              <div style="display:flex;justify-content:space-between;align-items:center;gap:8px">
                <div style="font-size:13px;font-weight:700;overflow:hidden;text-overflow:ellipsis">${esc(d.file_name)}</div>
                ${d.status !== "completed" ? `<button class="theme-chip" data-dl-id="${esc(d.id)}" data-dl-next="${nextStatus}">${paused ? "Lanjut" : "Jeda"}</button>` : `<span style="font-size:11px;color:var(--santak-primary);font-weight:700">Selesai</span>`}
              </div>
              <div style="font-size:11px;color:var(--santak-text-muted)">
                ${fmtBytes(d.downloaded_bytes)} / ${fmtBytes(d.total_bytes)} • ${pct}% ${d.speed_bps ? `• ${(d.speed_bps / 1048576).toFixed(1)} MB/s` : ""}
              </div>
              <div class="dl-bar-track"><div class="dl-bar-fill ${paused ? "paused" : ""}" style="width:${pct}%"></div></div>
            </div>`;
        })
        .join("");

      return `
        <section class="panel-screen">
          <div class="panel-header"><span class="panel-title">Manajer Unduhan</span></div>
          ${items}
        </section>`;
    }

    if (kind === "account") {
      const acc = snapshot.account_session;
      return `
        <section class="panel-screen">
          <div class="panel-header"><span class="panel-title">Akun Google & UC Drive</span></div>
          <div class="mock-card" style="text-align:center;padding:18px 14px">
            <img class="brand-logo" src="assets/santak-logo.jpg" alt="Santak" style="width:56px;height:56px;margin-bottom:8px" />
            <div style="font-size:16px;font-weight:700">${acc ? esc(acc.display_name) : "Belum Masuk Akun"}</div>
            <div style="font-size:12px;color:var(--santak-text-muted);margin:4px 0 14px">
              ${acc ? `${esc(acc.email)} • UC Drive 20GB Siap` : "Masuk dengan Akun Google untuk mengakses file & video UC Drive"}
            </div>
            <button id="toggle-google-btn" class="google-btn">
              ${acc ? "Keluar Akun (Mock)" : "G  Masuk dengan Google"}
            </button>
          </div>
          <div class="speed-dial-grid" style="grid-template-columns:repeat(4,1fr)">
            <button class="dial-tile" data-open-url="https://drive.ucweb.com"><span class="dial-icon" style="background:#2696FF">▶</span><span class="dial-title">Video</span></button>
            <button class="dial-tile" data-open-url="https://drive.ucweb.com"><span class="dial-icon" style="background:#FF9C38">🖼</span><span class="dial-title">Foto</span></button>
            <button class="dial-tile" data-open-url="https://drive.ucweb.com"><span class="dial-icon" style="background:#47B3A8">♫</span><span class="dial-title">Musik</span></button>
            <button class="dial-tile" data-open-url="https://drive.ucweb.com"><span class="dial-icon" style="background:#8968EB">📦</span><span class="dial-title">Berkas</span></button>
          </div>
        </section>`;
    }

    if (kind === "adblock") {
      return `
        <section class="panel-screen">
          <div class="panel-header">
            <span class="panel-title">AdBlock Engine</span>
            <button id="toggle-adblock-btn" class="cta-btn ${snapshot.settings.adblock_enabled ? "" : "accent"}">
              ${snapshot.settings.adblock_enabled ? "Aktif" : "Nonaktif"}
            </button>
          </div>
          <div class="mock-card">
            <div style="font-size:28px;font-weight:800;color:var(--santak-adblock)">${snapshot.total_blocked_ads}</div>
            <div style="font-size:12px;color:var(--santak-text-muted)">Total iklan & pelacak diblokir (EasyList + Scriptlets)</div>
          </div>
        </section>`;
    }

    // Settings panel
    return `
      <section class="panel-screen">
        <div class="panel-header"><span class="panel-title">Pengaturan Santak</span></div>
        <div class="list-item">
          <div><div style="font-size:13px;font-weight:700">User-Agent Browser</div><div style="font-size:11px;color:var(--santak-text-muted)">${esc(snapshot.settings.user_agent_profile)}</div></div>
          <button id="cycle-ua-btn" class="theme-chip">Ubah UA</button>
        </div>
        <div class="list-item">
          <div><div style="font-size:13px;font-weight:700">Tema Halaman Web</div><div style="font-size:11px;color:var(--santak-text-muted)">${esc(snapshot.settings.webpage_theme)}</div></div>
          <button id="cycle-webtheme-btn" class="theme-chip">Ganti CSS</button>
        </div>
        <div class="list-item">
          <div><div style="font-size:13px;font-weight:700">Handler uc-share.com & ucweb://</div><div style="font-size:11px;color:var(--santak-text-muted)">Aktifkan AppLink di Fase 4 Android</div></div>
          <span style="font-size:11px;color:var(--santak-primary);font-weight:700">Siap</span>
        </div>
      </section>`;
  }

  function renderMenuDrawer() {
    const backdrop = document.getElementById("menu-backdrop");
    if (snapshot.active_screen !== "menu") {
      backdrop.hidden = true;
      backdrop.innerHTML = "";
      return;
    }

    backdrop.hidden = false;
    backdrop.innerHTML = `
      <div class="menu-sheet">
        <div class="menu-grid">
          <button class="menu-item" data-panel="bookmarks"><span class="menu-icon-circle">★</span><span class="menu-item-label">Bookmarks</span></button>
          <button class="menu-item" data-panel="history"><span class="menu-icon-circle">🕒</span><span class="menu-item-label">History</span></button>
          <button class="menu-item" data-panel="downloads"><span class="menu-icon-circle">⬇</span><span class="menu-item-label">Downloads</span></button>
          <button class="menu-item" data-panel="adblock"><span class="menu-icon-circle" style="color:var(--santak-adblock)">🛡</span><span class="menu-item-label">AdBlock (${snapshot.total_blocked_ads})</span></button>
          <button class="menu-item" id="menu-night-toggle"><span class="menu-icon-circle">🌙</span><span class="menu-item-label">Night Mode</span></button>
          <button class="menu-item" id="menu-incog-btn"><span class="menu-icon-circle" style="color:var(--santak-incognito)">🕵</span><span class="menu-item-label">Incognito</span></button>
          <button class="menu-item" data-panel="account"><span class="menu-icon-circle">☁</span><span class="menu-item-label">UC Drive</span></button>
          <button class="menu-item" data-panel="settings"><span class="menu-icon-circle">⚙</span><span class="menu-item-label">Settings</span></button>
        </div>
        <div class="menu-theme-strip">
          <button class="menu-theme-pill ${snapshot.settings.theme_mode === "default" ? "active" : ""}" data-theme="default">Classic</button>
          <button class="menu-theme-pill ${snapshot.settings.theme_mode === "night" ? "active" : ""}" data-theme="night">Night</button>
          <button class="menu-theme-pill ${snapshot.settings.theme_mode === "transparent" ? "active" : ""}" data-theme="transparent">Transparent</button>
        </div>
        <div class="menu-bottom-bar">
          <span style="font-size:12px;font-weight:700">${snapshot.account_session ? esc(snapshot.account_session.display_name) : "Tamu Santak"}</span>
          <button id="menu-close-btn" class="icon-btn" title="Tutup Menu">▼</button>
        </div>
      </div>`;

    backdrop.addEventListener("click", (e) => {
      if (e.target === backdrop) callBackend("switch_mobile_view", { view: snapshot.omnibox.is_home ? "home" : "web" });
    });
    backdrop.querySelectorAll("[data-panel]").forEach((el) => {
      el.addEventListener("click", () => callBackend("switch_mobile_view", { view: `panel:${el.getAttribute("data-panel")}` }));
    });
    backdrop.querySelectorAll("[data-theme]").forEach((el) => {
      el.addEventListener("click", () => callBackend("dispatch_ui_action", { payload: { type: "set_theme_mode", mode: el.getAttribute("data-theme") } }));
    });
    document.getElementById("menu-night-toggle")?.addEventListener("click", () => {
      const next = snapshot.settings.theme_mode === "night" ? "default" : "night";
      callBackend("dispatch_ui_action", { payload: { type: "set_theme_mode", mode: next } });
    });
    document.getElementById("menu-incog-btn")?.addEventListener("click", () => {
      callBackend("dispatch_ui_action", { payload: { type: "new_tab", incognito: true } });
    });
    document.getElementById("menu-close-btn")?.addEventListener("click", () => {
      callBackend("switch_mobile_view", { view: snapshot.omnibox.is_home ? "home" : "web" });
    });
  }

  function render() {
    applyPaletteVars();
    renderOmnibox();

    const viewport = document.getElementById("main-viewport");
    if (snapshot.active_screen === "tabs") {
      viewport.innerHTML = renderTabsScreen();
    } else if (snapshot.active_screen === "panel") {
      viewport.innerHTML = renderPanelScreen(snapshot.active_panel || "bookmarks");
    } else if (snapshot.active_screen === "web") {
      viewport.innerHTML = renderWebScreen();
    } else {
      viewport.innerHTML = renderHomeScreen();
    }

    renderMenuDrawer();

    // Wire dynamic listeners
    viewport.querySelectorAll("[data-open-url]").forEach((el) => {
      el.addEventListener("click", () => {
        simulateErrorPage = false;
        callBackend("submit_omnibox", { input: el.getAttribute("data-open-url") });
      });
    });
    viewport.querySelectorAll("[data-panel]").forEach((el) => {
      el.addEventListener("click", () => {
        callBackend("switch_mobile_view", { view: `panel:${el.getAttribute("data-panel")}` });
      });
    });
    viewport.querySelectorAll("[data-switch-tab]").forEach((el) => {
      el.addEventListener("click", (e) => {
        if (e.target.closest("[data-close-tab]")) return;
        callBackend("dispatch_ui_action", { payload: { type: "switch_tab", tab_id: el.getAttribute("data-switch-tab") } });
      });
    });
    viewport.querySelectorAll("[data-close-tab]").forEach((el) => {
      el.addEventListener("click", (e) => {
        e.stopPropagation();
        callBackend("dispatch_ui_action", { payload: { type: "close_tab", tab_id: el.getAttribute("data-close-tab") } });
      });
    });
    viewport.querySelectorAll("[data-dl-id]").forEach((el) => {
      el.addEventListener("click", () => {
        callBackend("dispatch_ui_action", {
          payload: { type: "set_download_status", id: el.getAttribute("data-dl-id"), status: el.getAttribute("data-dl-next") },
        });
      });
    });

    document.getElementById("hero-search-trigger")?.addEventListener("click", () => {
      document.getElementById("omnibox-input").focus();
      showSuggestions = true;
      renderOmnibox();
    });
    document.getElementById("quick-theme-btn")?.addEventListener("click", () => {
      const order = ["default", "night", "transparent"];
      const next = order[(order.indexOf(snapshot.settings.theme_mode) + 1) % order.length];
      callBackend("dispatch_ui_action", { payload: { type: "set_theme_mode", mode: next } });
    });
    document.getElementById("new-normal-tab")?.addEventListener("click", () => {
      callBackend("dispatch_ui_action", { payload: { type: "new_tab", incognito: false } });
    });
    document.getElementById("new-incog-tab")?.addEventListener("click", () => {
      callBackend("dispatch_ui_action", { payload: { type: "new_tab", incognito: true } });
    });
    document.getElementById("video-play-btn")?.addEventListener("click", () => {
      callBackend("dispatch_ui_action", { payload: { type: "toggle_video_play" } });
    });
    document.getElementById("video-speed-btn")?.addEventListener("click", () => {
      const speeds = [1.0, 1.25, 1.5, 2.0];
      const cur = snapshot.video_state ? snapshot.video_state.playback_speed : 1.0;
      const next = speeds[(speeds.indexOf(cur) + 1) % speeds.length];
      callBackend("dispatch_ui_action", { payload: { type: "set_video_speed", speed: next } });
    });
    document.getElementById("video-seek")?.addEventListener("input", (e) => {
      callBackend("dispatch_ui_action", { payload: { type: "seek_video", position_ms: Number(e.target.value) } });
    });
    document.getElementById("toggle-google-btn")?.addEventListener("click", () => {
      callBackend("dispatch_ui_action", { payload: { type: "toggle_mock_google_login" } });
    });
    document.getElementById("toggle-adblock-btn")?.addEventListener("click", () => {
      callBackend("dispatch_ui_action", { payload: { type: "set_adblock_enabled", enabled: !snapshot.settings.adblock_enabled } });
    });
    document.getElementById("clear-history-btn")?.addEventListener("click", () => {
      callBackend("dispatch_ui_action", { payload: { type: "clear_history" } });
    });
    document.getElementById("toggle-err-btn")?.addEventListener("click", () => {
      simulateErrorPage = true;
      render();
    });
    document.getElementById("retry-err-btn")?.addEventListener("click", () => {
      simulateErrorPage = false;
      render();
    });
    document.getElementById("cycle-ua-btn")?.addEventListener("click", () => {
      const order = ["uc_mobile", "uc_desktop", "standard_web"];
      const next = order[(order.indexOf(snapshot.settings.user_agent_profile) + 1) % order.length];
      callBackend("dispatch_ui_action", { payload: { type: "set_user_agent_profile", profile: next } });
    });
    document.getElementById("cycle-webtheme-btn")?.addEventListener("click", () => {
      const order = ["classic", "night_mode", "eye_protect", "sky_blue"];
      const next = order[(order.indexOf(snapshot.settings.webpage_theme) + 1) % order.length];
      callBackend("dispatch_ui_action", { payload: { type: "set_webpage_theme", theme: next } });
    });

    // Bottom toolbar state
    document.getElementById("nav-back").disabled = !snapshot.bottom_toolbar.can_go_back;
    document.getElementById("nav-forward").disabled = !snapshot.bottom_toolbar.can_go_forward;
    const tabBadge = document.getElementById("tab-count-badge");
    tabBadge.textContent = String(snapshot.bottom_toolbar.tab_count);
    tabBadge.classList.toggle("incognito", snapshot.bottom_toolbar.incognito_active);
  }

  // Static top & bottom listeners
  document.getElementById("omnibox-form").addEventListener("submit", (e) => {
    e.preventDefault();
    const val = document.getElementById("omnibox-input").value;
    if (val.trim()) {
      simulateErrorPage = false;
      callBackend("submit_omnibox", { input: val });
    }
  });
  document.getElementById("omnibox-input").addEventListener("focus", () => {
    showSuggestions = true;
    renderOmnibox();
  });
  document.getElementById("omnibox-input").addEventListener("input", () => {
    showSuggestions = true;
    renderOmnibox();
  });
  document.getElementById("bookmark-btn").addEventListener("click", () => {
    if (!snapshot.omnibox.is_home && snapshot.omnibox.url_text) {
      callBackend("dispatch_ui_action", {
        payload: { type: "add_bookmark", title: snapshot.omnibox.url_text, url: snapshot.omnibox.url_text },
      });
    }
  });
  document.getElementById("reload-btn").addEventListener("click", () => {
    if (!snapshot.omnibox.is_home && snapshot.omnibox.url_text) {
      callBackend("submit_omnibox", { input: snapshot.omnibox.url_text });
    }
  });
  document.getElementById("shield-btn").addEventListener("click", () => {
    callBackend("switch_mobile_view", { view: "panel:adblock" });
  });
  document.getElementById("nav-back").addEventListener("click", () => {
    callBackend("dispatch_ui_action", { payload: { type: "go_back" } });
  });
  document.getElementById("nav-forward").addEventListener("click", () => {
    callBackend("dispatch_ui_action", { payload: { type: "go_forward" } });
  });
  document.getElementById("nav-home").addEventListener("click", () => {
    showSuggestions = false;
    callBackend("dispatch_ui_action", { payload: { type: "go_home" } });
  });
  document.getElementById("nav-tabs").addEventListener("click", () => {
    showSuggestions = false;
    callBackend("switch_mobile_view", { view: "tabs" });
  });
  document.getElementById("nav-menu").addEventListener("click", () => {
    showSuggestions = false;
    callBackend("switch_mobile_view", { view: snapshot.active_screen === "menu" ? "home" : "menu" });
  });

  if (tauriInvoke) {
    callBackend("get_shell_snapshot");
  } else {
    render();
  }
})();
