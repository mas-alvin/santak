(() => {
  const tauriInvoke =
    window.__TAURI__ && window.__TAURI__.core && typeof window.__TAURI__.core.invoke === "function"
      ? window.__TAURI__.core.invoke
      : window.__TAURI_INTERNALS__ && typeof window.__TAURI_INTERNALS__.invoke === "function"
        ? window.__TAURI_INTERNALS__.invoke
        : null;

  const androidBridge =
    typeof window.SantakNativeBridge === "object" && window.SantakNativeBridge !== null
      ? window.SantakNativeBridge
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

  function createPreviewState() {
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
        tab_count: 1,
        incognito_active: false,
      },
      tabs: [{ id: "tab-home", title: "Santak Home", url: "ucweb://home", incognito: false, is_active: true }],
      speed_dial: [
        { id: "google", title: "Google", url: "https://www.google.com", badge_text: null, accent_hex: "#2696FF" },
        { id: "google_drive", title: "Google Drive", url: "https://drive.google.com", badge_text: "CLOUD", accent_hex: "#FF9C38" },
        { id: "uc_share", title: "UC Share", url: "https://uc-share.com", badge_text: "VIDEO", accent_hex: "#47B3A8" },
        { id: "youtube", title: "YouTube", url: "https://m.youtube.com", badge_text: null, accent_hex: "#F44E79" },
        { id: "wikipedia", title: "Wikipedia", url: "https://id.wikipedia.org", badge_text: null, accent_hex: "#82A0C0" },
      ],
      top_cards: [
        { id: "card_clouddrive", title: "UC Share Video & Cloud", url: "https://uc-share.com/s/c19d075651be4?la=id", tag: "VIDEO" },
        { id: "card_google_login", title: "Google Account Sign-In", url: "https://accounts.google.com", tag: "ACCOUNT" },
      ],
      bookmarks: [],
      history: [],
      downloads: [],
      video_state: null,
      account_session: null,
      settings: {
        theme_mode: "default",
        webpage_theme: "classic",
        search_engine: "google",
        user_agent_profile: "uc_mobile",
        adblock_enabled: true,
        preferred_language: "id",
      },
      total_blocked_ads: 0,
    };
  }

  let snapshot = createPreviewState();
  let showSuggestions = false;
  let simulateErrorPage = false;
  let lastSyncedTabUrl = "";

  async function syncNativeContentHost() {
    if (!androidBridge || !tauriInvoke) return;
    if (snapshot.active_screen === "web") {
      try {
        const cfg = await tauriInvoke("get_content_config");
        const syncKey = `${cfg.tab_id}|${cfg.url}|${cfg.user_agent}|${cfg.incognito}`;
        if (syncKey !== lastSyncedTabUrl) {
          lastSyncedTabUrl = syncKey;
          androidBridge.openOrSwitchContent(JSON.stringify(cfg));
        } else {
          androidBridge.setContentVisible(true);
        }
      } catch (err) {
        console.error("Failed to sync Android content WebView:", err);
      }
    } else {
      androidBridge.setContentVisible(false);
    }
  }

  async function callBackend(cmd, args = {}) {
    if (tauriInvoke) {
      snapshot = await tauriInvoke(cmd, args);
      if (
        androidBridge &&
        args &&
        args.payload &&
        args.payload.type === "close_tab" &&
        args.payload.tab_id
      ) {
        androidBridge.closeTabContent(args.payload.tab_id);
        lastSyncedTabUrl = "";
      }
      render();
      await syncNativeContentHost();
      return;
    }
    applyStandaloneFallback(cmd, args);
    render();
  }

  function applyStandaloneFallback(cmd, args) {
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
      const targetUrl = raw.includes(".")
        ? raw.startsWith("http")
          ? raw
          : `https://${raw}`
        : `https://www.google.com/search?q=${encodeURIComponent(raw)}`;
      const active = snapshot.tabs.find((t) => t.is_active) || snapshot.tabs[0];
      active.url = targetUrl;
      active.title = targetUrl;
      snapshot.omnibox.url_text = targetUrl;
      snapshot.omnibox.is_home = false;
      snapshot.omnibox.is_secure_https = targetUrl.startsWith("https://");
      snapshot.bottom_toolbar.can_go_back = true;
      snapshot.active_screen = "web";
      snapshot.active_panel = null;
      showSuggestions = false;
      return;
    }
    if (cmd === "dispatch_ui_action") {
      const p = args.payload || {};
      if (p.type === "go_home") {
        snapshot.active_screen = "home";
        snapshot.active_panel = null;
        snapshot.omnibox.is_home = true;
        snapshot.omnibox.url_text = "";
      } else if (p.type === "set_theme_mode") {
        snapshot.settings.theme_mode = p.mode;
        snapshot.palette = THEME_PALETTES[p.mode] || THEME_PALETTES.default;
      } else if (p.type === "new_tab") {
        snapshot.tabs.forEach((t) => (t.is_active = false));
        snapshot.tabs.push({
          id: `tab-${Date.now()}`,
          title: p.incognito ? "Mode Penyamaran" : "Santak Home",
          url: "ucweb://home",
          incognito: Boolean(p.incognito),
          is_active: true,
        });
        snapshot.bottom_toolbar.tab_count = snapshot.tabs.length;
        snapshot.omnibox.incognito = Boolean(p.incognito);
        snapshot.bottom_toolbar.incognito_active = Boolean(p.incognito);
        snapshot.active_screen = "home";
      } else if (p.type === "switch_tab") {
        snapshot.tabs.forEach((t) => (t.is_active = t.id === p.tab_id));
        const cur = snapshot.tabs.find((t) => t.is_active);
        if (cur) {
          snapshot.omnibox.incognito = cur.incognito;
          snapshot.bottom_toolbar.incognito_active = cur.incognito;
          snapshot.omnibox.is_home = cur.url === "ucweb://home";
          snapshot.omnibox.url_text = snapshot.omnibox.is_home ? "" : cur.url;
          snapshot.active_screen = snapshot.omnibox.is_home ? "home" : "web";
        }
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
    document.getElementById("shield-icon").textContent = snapshot.omnibox.incognito
      ? "🕵"
      : snapshot.omnibox.is_secure_https
        ? "🔒"
        : "🛡";
    document.getElementById("shield-count").textContent = snapshot.settings.adblock_enabled
      ? String(snapshot.omnibox.blocked_ads_on_page || snapshot.total_blocked_ads)
      : "OFF";
    document.getElementById("bookmark-btn").textContent = snapshot.omnibox.is_bookmarked ? "★" : "☆";
    document.getElementById("progress-fill").style.width = snapshot.omnibox.is_loading
      ? `${Math.round(snapshot.omnibox.load_progress * 100)}%`
      : "0%";

    const sugEl = document.getElementById("suggestions-sheet");
    if (showSuggestions) {
      const items = snapshot.suggestions && snapshot.suggestions.length ? snapshot.suggestions : snapshot.history.slice(0, 5);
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
              <div class="brand-sub">Mobile Rust Browser</div>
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
            <div style="font-size:12px;font-weight:700">Buka Video UC Share</div>
            <div style="font-size:11px;color:var(--santak-text-muted)">uc-share.com/s/c19d075651be4?la=id</div>
          </div>
          <button class="cta-btn accent" data-open-url="https://uc-share.com/s/c19d075651be4?la=id">Putar Video</button>
        </div>

        <div class="section-header">
          <span>Akses Cepat & Akun</span>
          <span style="color:var(--santak-primary);cursor:pointer" data-panel="account">Akun Google & UC Drive</span>
        </div>
        <div class="topcards-row">${cards}</div>
      </section>
    `;
  }

  function renderWebScreen() {
    if (androidBridge) {
      // On Android, the docked SantakWebViewHost overlays contentContainer right between 50dp and 48dp.
      return `<section class="web-viewport"></section>`;
    }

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
            <div style="font-size:13px;font-weight:700;margin-bottom:4px">Viewport Web</div>
            <div style="font-size:12px;color:var(--santak-text-muted);word-break:break-all">${esc(snapshot.omnibox.url_text)}</div>
            <div style="display:flex;gap:8px;margin-top:10px;flex-wrap:wrap">
              <button class="theme-chip" data-panel="account">Login Google / UC Drive</button>
              <button id="toggle-err-btn" class="theme-chip">Simulasi Error Page</button>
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
          ${rows || `<div class="mock-card" style="text-align:center;color:var(--santak-text-muted)">Belum ada data tersimpan.</div>`}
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
          ${items || `<div class="mock-card" style="text-align:center;color:var(--santak-text-muted)">Belum ada unduhan.</div>`}
        </section>`;
    }

    if (kind === "account") {
      const signedIn = Boolean(snapshot.account_session);
      return `
        <section class="panel-screen">
          <div class="panel-header"><span class="panel-title">Akun Google & Cloud Drive</span></div>
          <div class="mock-card" style="text-align:center;padding:18px 14px">
            <img class="brand-logo" src="assets/santak-logo.jpg" alt="Santak" style="width:56px;height:56px;margin-bottom:8px" />
            <div style="font-size:16px;font-weight:700">
              ${signedIn ? "✓ Akun Google Terhubung" : "Masuk Akun Google & Cloud"}
            </div>
            <div style="font-size:12px;color:var(--santak-text-muted);margin:4px 0 14px">
              ${
                signedIn
                  ? "Sesi Google aktif di Santak. Anda bisa langsung membuka Google Drive, Akun Google, YouTube, atau memutar tautan video UC Share tanpa login ulang."
                  : "Login dengan Akun Google sekali di Santak untuk memakai Google Drive, Akun Google, dan YouTube dengan sesi WebView persisten."
              }
            </div>
            <div style="display:flex;flex-direction:column;gap:8px">
              ${
                signedIn
                  ? `<button class="cta-btn" data-open-url="https://drive.google.com">Buka Google Drive (Sudah Login)</button>
                     <button class="google-btn" data-open-url="https://myaccount.google.com">Kelola Akun Google</button>
                     <button class="cta-btn accent" data-open-url="https://uc-share.com/s/c19d075651be4?la=id">Putar Video UC Share</button>
                     <button id="logout-google-btn" class="theme-chip">Keluar / Ganti Akun Google</button>`
                  : `<button class="google-btn" data-open-url="https://accounts.google.com">G  Masuk dengan Akun Google</button>
                     <button class="cta-btn" data-open-url="https://drive.google.com">Buka Google Drive</button>
                     <button class="cta-btn accent" data-open-url="https://uc-share.com">Buka Portal UC Share</button>`
              }
            </div>
          </div>
          <div class="mock-card" style="font-size:11px;color:var(--santak-text-muted);line-height:1.45">
            Info: UC Drive pribadi pada aplikasi UC resmi memakai OAuth native yang terikat sertifikat APK <code>com.UCMobile.intl</code> (portal web lamanya <code>idrive.ucweb.com</code> tidak aktif). Tautan video <b>uc-share.com</b> tetap bisa dibuka &amp; diputar langsung di Santak.
          </div>
          <div class="speed-dial-grid" style="grid-template-columns:repeat(4,1fr)">
            <button class="dial-tile" data-open-url="https://uc-share.com/s/c19d075651be4?la=id"><span class="dial-icon" style="background:#2696FF">▶</span><span class="dial-title">UC Share</span></button>
            <button class="dial-tile" data-open-url="https://drive.google.com"><span class="dial-icon" style="background:#FF9C38">☁</span><span class="dial-title">G Drive</span></button>
            <button class="dial-tile" data-open-url="https://myaccount.google.com"><span class="dial-icon" style="background:#47B3A8">👤</span><span class="dial-title">Akun</span></button>
            <button class="dial-tile" data-open-url="https://m.youtube.com"><span class="dial-icon" style="background:#8968EB">▶</span><span class="dial-title">YouTube</span></button>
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
          <div><div style="font-size:13px;font-weight:700">AppLinks uc-share.com & ucweb://</div><div style="font-size:11px;color:var(--santak-text-muted)">Terdaftar pada AndroidManifest.xml</div></div>
          <span style="font-size:11px;color:var(--santak-primary);font-weight:700">Aktif</span>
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
          <button class="menu-item" data-panel="account"><span class="menu-icon-circle">☁</span><span class="menu-item-label">Akun &amp; Drive</span></button>
          <button class="menu-item" data-panel="settings"><span class="menu-icon-circle">⚙</span><span class="menu-item-label">Settings</span></button>
        </div>
        <div class="menu-theme-strip">
          <button class="menu-theme-pill ${snapshot.settings.theme_mode === "default" ? "active" : ""}" data-theme="default">Classic</button>
          <button class="menu-theme-pill ${snapshot.settings.theme_mode === "night" ? "active" : ""}" data-theme="night">Night</button>
          <button class="menu-theme-pill ${snapshot.settings.theme_mode === "transparent" ? "active" : ""}" data-theme="transparent">Transparent</button>
        </div>
        <div class="menu-bottom-bar">
          <span style="font-size:12px;font-weight:700">${snapshot.account_session ? esc(snapshot.account_session.display_name) : "Santak Mobile"}</span>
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
        lastSyncedTabUrl = "";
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
    document.getElementById("logout-google-btn")?.addEventListener("click", () => {
      if (androidBridge && typeof androidBridge.clearGoogleSession === "function") {
        androidBridge.clearGoogleSession();
      }
      callBackend("dispatch_ui_action", { payload: { type: "set_account_session", profile: null } });
    });

    document.getElementById("nav-back").disabled = !snapshot.bottom_toolbar.can_go_back && !(androidBridge && snapshot.active_screen === "web");
    document.getElementById("nav-forward").disabled = !snapshot.bottom_toolbar.can_go_forward && !(androidBridge && snapshot.active_screen === "web");
    const tabBadge = document.getElementById("tab-count-badge");
    tabBadge.textContent = String(snapshot.bottom_toolbar.tab_count);
    tabBadge.classList.toggle("incognito", snapshot.bottom_toolbar.incognito_active);
  }

  document.getElementById("omnibox-form").addEventListener("submit", (e) => {
    e.preventDefault();
    const val = document.getElementById("omnibox-input").value;
    if (val.trim()) {
      simulateErrorPage = false;
      lastSyncedTabUrl = "";
      callBackend("submit_omnibox", { input: val });
    }
  });
  document.getElementById("omnibox-input").addEventListener("focus", () => {
    showSuggestions = true;
    renderOmnibox();
  });
  document.getElementById("omnibox-input").addEventListener("input", (e) => {
    showSuggestions = true;
    if (tauriInvoke) {
      tauriInvoke("dispatch_ui_action", { payload: { type: "set_omnibox_draft", text: e.target.value } })
        .then((s) => {
          snapshot = s;
          renderOmnibox();
        })
        .catch(() => renderOmnibox());
    } else {
      renderOmnibox();
    }
  });
  document.getElementById("bookmark-btn").addEventListener("click", () => {
    if (!snapshot.omnibox.is_home && snapshot.omnibox.url_text) {
      callBackend("dispatch_ui_action", {
        payload: { type: "add_bookmark", title: snapshot.omnibox.url_text, url: snapshot.omnibox.url_text },
      });
    }
  });
  document.getElementById("reload-btn").addEventListener("click", () => {
    if (androidBridge && snapshot.active_screen === "web") {
      androidBridge.reloadContent();
    } else if (!snapshot.omnibox.is_home && snapshot.omnibox.url_text) {
      callBackend("submit_omnibox", { input: snapshot.omnibox.url_text });
    }
  });
  document.getElementById("shield-btn").addEventListener("click", () => {
    callBackend("switch_mobile_view", { view: "panel:adblock" });
  });
  document.getElementById("nav-back").addEventListener("click", () => {
    if (androidBridge && snapshot.active_screen === "web") {
      androidBridge.goBackContent();
    } else {
      callBackend("dispatch_ui_action", { payload: { type: "go_back" } });
    }
  });
  document.getElementById("nav-forward").addEventListener("click", () => {
    if (androidBridge && snapshot.active_screen === "web") {
      androidBridge.goForwardContent();
    } else {
      callBackend("dispatch_ui_action", { payload: { type: "go_forward" } });
    }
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

  // Live hooks invoked by Android MainActivity / SantakWebViewHost
  window.__santakOnIntentUrl = (uri) => {
    if (uri) {
      lastSyncedTabUrl = "";
      callBackend("handle_deep_link", { uri });
    }
  };
  window.__santakOnPageState = (meta) => {
    if (!tauriInvoke || !meta) return;
    tauriInvoke("dispatch_ui_action", { payload: { type: "update_page_state", ...meta } })
      .then((s) => {
        snapshot = s;
        renderOmnibox();
      })
      .catch(() => {});
  };
  window.__santakOnAdBlocked = () => {
    if (!tauriInvoke) return;
    tauriInvoke("dispatch_ui_action", { payload: { type: "record_ad_blocked" } })
      .then((s) => {
        snapshot = s;
        renderOmnibox();
      })
      .catch(() => {});
  };
  window.__santakOnDownloadRequest = (req) => {
    if (!tauriInvoke || !req || !req.url) return;
    callBackend("dispatch_ui_action", {
      payload: { type: "start_download", url: req.url, suggested_name: req.file_name || null },
    }).then(() => callBackend("switch_mobile_view", { view: "panel:downloads" }));
  };
  window.__santakOnAndroidBack = () => {
    if (!tauriInvoke) return;
    showSuggestions = false;
    callBackend("dispatch_ui_action", { payload: { type: "go_home" } });
  };
  window.__santakOnAccountState = (signedIn) => {
    if (!tauriInvoke) return;
    const currentlySigned = Boolean(snapshot.account_session);
    if (currentlySigned === Boolean(signedIn)) return;
    tauriInvoke("dispatch_ui_action", {
      payload: {
        type: "set_account_session",
        profile: signedIn
          ? {
              provider: "Google",
              display_name: "Akun Google Terhubung",
              email: null,
              cloud_drive_connected: true,
            }
          : null,
      },
    })
      .then((s) => {
        snapshot = s;
        render();
      })
      .catch(() => {});
  };

  async function init() {
    if (tauriInvoke) {
      if (
        window.__TAURI__ &&
        window.__TAURI__.event &&
        typeof window.__TAURI__.event.listen === "function"
      ) {
        await window.__TAURI__.event.listen("santak-deep-link", (ev) => {
          if (ev && ev.payload) {
            snapshot = ev.payload;
            lastSyncedTabUrl = "";
            render();
          }
        });
      }
      await callBackend("get_shell_snapshot");
      if (androidBridge) {
        if (typeof androidBridge.hasGoogleSession === "function" && androidBridge.hasGoogleSession()) {
          window.__santakOnAccountState(true);
        }
        const pending = androidBridge.consumePendingDeepLink();
        if (pending) {
          await callBackend("handle_deep_link", { uri: pending });
        }
      }
    } else {
      render();
    }
  }

  init();
})();
