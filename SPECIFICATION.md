# Spesifikasi Arsitektur & Desain Clean-Room: **Santak**

> **Dokumen:** Hasil Audit Fase 1 (Static Reverse Engineering berbasis REA & Android SDK)  
> **Target Analisis:** `UC Browser.apk` (`com.UCMobile.intl`, versi `15.4.2.1418`, `versionCode: 50545`, `minSdk: 26`, `targetSdk: 36`)  
> **SHA-256 Target:** `78d2604343b04c4ea7a4cb30d2acafc18a89c726dc12994e6779e1fb5de067d4` (`148,265,549` bytes)  
> **Target Reimplementasi Rust:** **Santak** (`santak`) — Multi-platform (`x86_64-unknown-linux-gnu`, portabel Windows/macOS, serta core crate kompatibel `aarch64-linux-android`)

---

## 1\. Jejak Bukti REA (Evidence Ledger) & Batasan Cakupan

Seluruh fakta teknis dalam spesifikasi ini diambil langsung dari artefak APK menggunakan **REA (**`**rea@7.0.0**`**)** dan **Android Build-Tools 36.0.0 (**`**aapt**`**,** `**aapt2**`**,** `**dexdump**`**)**:

| Operasi / Alat | Evidence ID / Referensi | Ringkasan Cakupan |
| --- | --- | --- |
| `rea inspect-apk-signature` | `ev_de8670d10187e1bdcf24506acbf886bd1f499fb71c0cad9ddcd20eaf0272b617` (`ev_cd17ed...`) | Skema APK v2 & v3 (1 signer, cert SHA-256 `bbe2ff26...`), Source Stamp (`3257d599...`) |
| `rea inspect-artifact` | `ev_c9fe6445b7016148f08a92f4ccdacfead7852ac156ae03048298ec29fbf54559` | `7,853` node, `8,407` occurrence, `8,406` edge; `11` file DEX utama (`classes.dex`–`classes11.dex`), `resources.arsc` (`6,020,176` B), `5,021` entri `res/`, `3,101` entri `assets/`, **0** library native `.so` |
| `rea identify-flutter-build` | `ev_ddc8910bf2c1ab7e4fa84377b1ca07911c3d9bb446e6057aeaeb33699d8659a1` | `flutter_detected: false` (tidak ada `lib/*/libapp.so`), namun `assets/flutter_assets/` (`671` entri) digunakan untuk modul aset CloudDrive |
| `rea extract-artifact` | `ev_58eb7dd05e3bf120458405cadd6e57709805516e9dc53ee3505ae5c7b52b3bd2` (`ev_94d757...`) | Ekstraksi penuh terverifikasi: `8,406` berkas (`186,852,325` B), `0` kontradiksi integritas |
| `rea analyze-javascript-application` | `ev_15789f214ce1b6beb1fbedb4916875f250939488db6bff7a762926e2833f0a25` (`ev_3fd417...`) | `8` berkas JS di `assets/js/` (`722,092` B, `112,264` node AST, 0 error sintaks) |
| `aapt2` & `dexdump` | `AndroidManifest.xml` (`3,643` baris tree), `resources.arsc` (`88,095` baris), `assets/theme/*/color.xml` | `190` activity, `27` activity-alias, `67` service, `34` receiver, `30` provider, `102` izin, `1,274` layout XML, `1,792` token warna default, `1,437` night, `535` transparent |

### Limitations & Unknowns (Keterbatasan yang Dicatat Eksplisit)

*   **Dekompilasi Dalvik Penuh:** Karena `REA_JADX_MCP_JAR` (`jadx-headless-mcp`) dan `REA_APKTOOL_COMMAND` (`apktool`) tidak terkonfigurasi di lingkungan host, badan kode metode Java/Kotlin di `classes*.dex` tidak didekompilasi menjadi pseudo-source JADX. Struktur komponen, konstanta URL/User-Agent, skema SQLite, dan hierarki kelas diambil dari `AndroidManifest.xml`, `resources.arsc`, `assets/`, dan indeks simbol/string DEX.
*   **Native Libraries (**`**.so**`**):** APK ini adalah paket dasar tanpa direktori `lib/*/*.so` (merujuk pada pesan resource `arch_missing_split_download_gp`), sehingga binary engine rendering U4/Apollo native berada pada split APK eksternal dan tidak termasuk dalam arsip ini.
*   **Batas Clean-Room & Privasi/Keamanan:** SDK iklan & telemetri pihak ketiga (Audience Network, TaurusX, Bigo, InMobi, MBridge, Firebase Analytics, DataWings) diidentifikasi dalam manifest/DEX sebagai inventaris statis, **tidak akan diimplementasikan** di Santak. Protokol autentikasi internal proprietary UC Mobile (`apiuccenter.ucweb.com` / `browser.cloud.ucweb.com/sync`) yang memerlukan kunci penandatanganan APK resmi tidak akan di-bypass; integrasi akun Google menggunakan alur web OAuth / sesi `WebContext` standar pada portal web terkait.

---

## 2\. Inventaris Fitur, Alur Input-Output & Shortcut

### 2.1 Fitur Inti Browser (Observed Target Capabilities)

| Modul Fitur | Bukti Path / Symbol Target | Perilaku & Alur Input-Output di **Santak** |
| --- | --- | --- |
| **1\. Navigasi Web & Omnibox** | `res/layout/address_input_view.xml`, `SmartUrlHistorySuggestionGroupView`, `address_bar_input_*` (`"Enter URL"` / `"Masukkan URL"`) | Input URL atau kata kunci pencarian → normalisasi skema (`http://`/`https://`/`ucweb://`) atau redirect ke mesin pencari; tombol cepat Hapus (`clear`), Segarkan/Berhenti (`refresh`/`stop_loading`), Tambah Bookmark (`add_bookmarks`/`added_bookmarks`), indikator status SSL/Incognito, dan daftar saran riwayat/pencarian (`60dp` per baris). |
| **2\. Multi-Tab & Tab Switcher** | `com.uc.browser.core.multiwindow.MultiWindowLayer`, `multiwindowlist_*`, `ac_multiwin_*` | Daftar kartu tab aktif dengan judul, URL, dan thumbnail/preview; penanda tab aktif (`2.5dp` bar `#FF9C38` atau ungu `#8968EB` pada Incognito); badge jumlah tab di toolbar; tombol buat tab baru (`+`), tutup tab, dan _Clear All_. |
| **3\. Mode Incognito (Penyamaran)** | `com.uc.browser.business.incognito.IncognitoPlugin`, `assets/lottieData/incognito/data.json`, `toolbar_winnum_text_default_color_for_incognito` | Toggle Normal ↔ Incognito di Tab Switcher; memicu `WebContext` terisolasi di memori (tanpa menulis riwayat, cookie, atau cache ke disk setelah tab/sesi ditutup); tampilan palet ungu khas (`#8968EB` / `#272139` / `#6D53BB`). |
| **4\. Home / Speed Dial & Top Sites** | `com.uc.browser.core.homepage.HomepageView`, `assets/top_sites.html`, `homepage_top_sites_web_layout.xml` | Halaman awal menampilkan bilah pencarian (`homepage_search_widget_height = 88dp`), grid ikon situs cepat (`hot-site`: 5 kolom ikon `2.9rem`), kartu kategori (_topcard_ 2–3 kolom dengan border radius `8px` & tag badge), dan panel cepat CloudDrive/Downloads/Bookmarks/History. |
| **5\. Deep-Link & AppLink (**`**uc-share.com**` **&** `**ucweb://**`**)** | `AndroidManifest.xml` (`AppLink1`–`AppLink20`, `uc-share.com`, `drive.uc-share.com`, `drive.ucweb.com`, `ucshare.*`, `tz.ucweb.com`, `ucweb://`, `ucdownload://`, `uclink://`) | **Alur:** URL eksternal dari OS/CLI (`santak <url>`) atau klik tautan dalam halaman diteruskan via _Single-Instance IPC_ (Unix socket / named pipe) ke **Deep-Link Router**; domain `uc-share.com` / `ucshare.*` / `drive.ucweb.com` dibuka langsung di tab aktif dengan `User-Agent` UC Browser & cookie persisten; `ucweb://` & `ucdownload://` dipetakan ke rute internal (`home`, `downloads`, `open_url`, `video`). |
| **6\. Pemutar Video & Media Streaming** | `com.uc.browser.media.player.VideoPlayerWindow`, `com.uc.apollo.*`, `com.uc.browser.core.media.MediaPlayerService`, `res/layout/player_view.xml`, `assets/my_video.html` | Pemutaran video dari tautan share (`https://uc-share.com/s/...`) maupun halaman web HTML5/MP4/HLS; mendukung kontrol Play/Pause, Seekbar (`00:00`), Playback Speed (`1.00x`, `1.25x`, `1.50x`, `2.00x`), Fullscreen, pemilihan track audio/subtitle (sesuai schema `video`), riwayat posisi tonton (_resume position_), serta tombol langsung _Download / Cache Offline_ ke Download Manager. |
| **7\. Login Akun Google & UC Drive / CloudDrive** | `SignInHubActivity`, `AccountLoginWindow`, `AccountTPView`, `assets/flutter_assets/packages/clouddrive/`, `https://idrive.ucweb.com`, `https://m-intldrive.ucweb.com`, `https://api.ucshare.app` | Panel akun & akses portal **UC Drive / CloudDrive** di dalam aplikasi menggunakan `WebContext` persisten (`wry`), memungkinkan login interaktif menggunakan **Akun Google** (`accounts.google.com/o/oauth2/auth`) pada layanan web UC Drive / `uc-share.com` sehingga berkas dan video tersimpan di akun tersebut dapat diakses, diputar, dan diunduh langsung di **Santak**. |
| **8\. Download Manager** | `com.uc.browser.download.downloader.UcDownloader`, `DownloadTabWindow`, `res/layout/download_layout_new.xml`, `RemoteDownloadService` | Manajemen unduhan paralel berbasis `tokio` + `reqwest`: daftar tugas aktif & selesai, progress bar gradasi biru (`#2696FF` → `#78BDFF`), status kecepatan unduh (`B/s`, `KB/s`, `MB/s`), estimasi waktu, Pause/Resume (`#828282`), Retry, Cancel, dan pencatatan `ETag`/lokasi penyimpanan lokal. |
| **9\. Bookmarks & History** | `BookmarkHistoryTabWindow`, `AddBookmarkEditWindow`, `ChooseBookmarkPathWindow`, `res/layout/bookmark_local_empty_guide.xml`, `history_empty_view.xml` | Tab ganda **Bookmarks** (mendukung hierarki folder `parent_id`, path, urutan `order_index`, edit/hapus) dan **History** (dikelompokkan berdasarkan tanggal, pencarian cepat, hapus per item atau _Clear History_). |
| **10\. AdBlock & Scriptlet Engine** | `assets/adblock_app_rule_fmt_easy_list.txt` (`75,889` baris), `assets/js/ADBlock.js`, `assets/js/ADBlock_scriptlet.js`, `assets/UCMobile/cmsdata/*/uc_*adblock_ads.zip`, `AdBlockRuleManagerWindow` | Pemfilteran permintaan jaringan berbasis EasyList + injeksi CSS kosmetik (`<<<<<cssList>>>>>`, mis. `###AdBanner`) dan scriptlet bersih (`ADBlock.js` `insertRule`) per tab, disertai penghitung iklan terblokir pada menu utama (`main_menu_top_bar_adv_count_on_text_color = #e7456b`). |
| **11\. Sistem Multi-Tema & Webpage Night Mode** | `assets/theme/{default,night,transparent}/{color.xml,config.cfg}`, `assets/js/Theme.js`, `assets/js/TransparentMode.js` | Pilihan tema Chrome UI: **Classic (**`**default**`**)**, **Night (**`**night**`**)**, dan **Transparent (**`**transparent**`**)** + mode tema halaman web yang diinjeksikan lewat CSS (`NightMode`, `EyeProtect`, `Pink`, `SkyBlue`, `Gray`) dan kontrol Zoom (`assets/js/Zoom.js`). |
| **12\. Halaman Error & Edge-Case** | `assets/web_err_page` (`#_PAGE_TITLE_#`, base64 error icon) | Penanganan halaman gagal muat (`DNS error`, `Timeout`, `TLS error`, `No Connection`), tombol _Refresh / Retry_, serta status kosong (_empty state_) untuk Bookmarks, History, Downloads, dan CloudDrive. |

### 2.2 Edge-Case & Penanganan Khusus

*   **Incognito Isolation:** Tidak ada baris baru yang ditulis ke tabel `browsing_history`, `bookmarks` (kecuali simpan manual eksplisit oleh user), atau cookie persisten saat tab berstatus `incognito = true`.
*   **URL vs Search Query Disambiguation:** Input di Omnibox tanpa skema dicek apakah berformat host/IP valid (mis. `localhost:8080`, `uc-share.com/s/...`, mengandung `.` tanpa spasi); jika tidak, dibungkus menjadi kueri mesin pencari terpilih (Google / DuckDuckGo / Bing).
*   **Single-Instance Redirect (**`**https://uc-share.com/...**`**):** Jika Santak sudah terbuka dan pengguna memicu URL baru lewat OS/CLI, proses baru mengirim URL lewat local IPC socket lalu keluar (`exit 0`), sementara jendela Santak yang aktif langsung membuka tab baru dan memfokuskan URL tersebut.
*   **Video Share Intercept:** Tautan `uc-share.com/s/*` dipastikan membawa `Accept-Language` yang sesuai parameter `?la=` (mis. `id` untuk `?la=id`) dan `User-Agent` kompatibel agar halaman pemutar video UC Drive merender stream video alih-alih halaman blokir atau app-redirect buntu.

### 2.3 Shortcut Keyboard (Adaptasi Desktop Multi-Platform untuk Santak)

> _Catatan Desain:_ Target asli adalah APK Android berbasis sentuhan; Santak memetakan aksi menu/navigasi target ke shortcut keyboard standar browser desktop:

| Shortcut | Aksi di Santak | Padanan Fitur Target |
| --- | --- | --- |
| `Ctrl+T` | Buka tab normal baru (Speed Dial) | `MultiWindowLayer` Add Tab |
| `Ctrl+Shift+N` | Buka tab Incognito baru | `IncognitoPlugin` Toggle/New |
| `Ctrl+W` | Tutup tab aktif | `MultiWindowLayer` Close Tab |
| `Ctrl+Tab` / `Ctrl+Shift+Tab` | Pindah ke tab berikutnya / sebelumnya | Switch Window |
| `Ctrl+L` / `F6` | Fokus Omnibox & pilih seluruh URL | `address_input_view` Focus |
| `Ctrl+R` / `F5` | Muat ulang halaman (atau Stop saat loading) | `address_and_search_bar_refresh` |
| `Alt+Left` / `Alt+Right` | Kembali / Maju riwayat tab | Toolbar Back / Forward |
| `Alt+Home` | Kembali ke Homepage / Speed Dial | Toolbar Home |
| `Ctrl+D` | Tambah / edit bookmark halaman aktif | `AddBookmarkEditWindow` |
| `Ctrl+H` / `Ctrl+Shift+O` | Buka panel History / Bookmarks | `BookmarkHistoryTabWindow` |
| `Ctrl+J` | Buka panel Downloads | `DownloadTabWindow` |
| `Ctrl+F` | Cari teks di halaman (_Find in Page_) | Browser Menu Find in Page |
| `Space` / `F` | Play-Pause / Fullscreen saat fokus pemutar video | `VideoPlayerWindow` |

---

## 3\. Model Data, State Management & Penyimpanan Lokal

### 3.1 Skema Penyimpanan SQLite Target (Observasi dari `classes*.dex`)

Dalam `classes*.dex` ditemukan definisi DDL asli berikut:

1.  `**bookmark**`**:**  
    `luid INTEGER PRIMARY KEY, guid TEXT, parent_id INTEGER, title TEXT, url TEXT, path TEXT, order_index INTEGER, property INTEGER, folder INTEGER, last_modify_time INTEGER, create_time INTEGER, device_type TEXT, platform TEXT, opt_state INTEGER, sync_state INTEGER, modify_flag INTEGER, fingerprint TEXT, ext_int1 INTEGER, ext_int2 INTEGER, ext_string1 TEXT`
2.  `**download_record**`**:**  
    `id INTEGER PRIMARY KEY AUTOINCREMENT, download_id TEXT, download_url TEXT, resource_url TEXT, etag TEXT, director_path TEXT, file_name TEXT, total_bytes INTEGER, downloaded_bytes INTEGER, last_modified_time INTEGER, download_rate INTEGER, usage_counter INTEGER, download_resource_type INTEGER, from_where INTEGER`
3.  `**video**` **&** `**video_res_cache_info**`**:**
    *   `video`: `_id INTEGER PRIMARY KEY AUTOINCREMENT, uid TEXT NOT NULL, record_id LONG NOT NULL, fid TEXT NOT NULL, thumbnail TEXT, title TEXT, resolution TEXT, duration INTEGER, position INTEGER, visit_time INTEGER NOT NULL, meta_info TEXT, subtitle_info TEXT, video_subtitle_track_info TEXT, file_size INTEGER, audio_track_info TEXT`
    *   `video_res_cache_info`: `video_url TEXT, file_path TEXT, ready_rate INTEGER, download_size INTEGER, total_size INTEGER, update_time INTEGER`
4.  `**history**` **(Video/Media History) &** `**domain_managed_state**` **&** `**unified_cache**` **&** `**SettingDB**`**:**
    *   `history`: `uid INTEGER PRIMARY KEY, videoId INTEGER, sourceId INTEGER, episodeIndex INTEGER, pageURL TEXT, title TEXT, currentPosition INTEGER, duration INTEGER, visitedTime INTEGER, firstVisitedTime INTEGER, quality INTEGER, contentLength INTEGER, videoUriList TEXT`
    *   `domain_managed_state`: `domain_hash INTEGER PRIMARY KEY, domain TEXT NOT NULL, managed_state INTEGER NOT NULL, access_time INTEGER NOT NULL`
    *   `unified_cache`: `cache_key TEXT PRIMARY KEY, cache_type TEXT NOT NULL, cache_value TEXT NOT NULL, last_access_time INTEGER NOT NULL`
    *   `SettingDB`: `id INTEGER PRIMARY KEY AUTOINCREMENT, appID TEXT, unitID TEXT, type TEXT, timestamp TEXT, jsonString TEXT`

### 3.2 Desain Model Data Clean-Room di Rust (`src/models/` & `rusqlite`)

```
+-------------------------------------------------------------------+
|                           AppState (MVU)                          |
+-------------------------------------------------------------------+
| - active_view: ActiveView (Home | Web | TabSwitcher | Panel(...)) |
| - tabs: Vec<BrowserTab>                                           |
| - active_tab_id: TabId                                            |
| - theme_mode: ThemeMode (Default | Night | Transparent)           |
| - webpage_theme: WebpageTheme (Classic | Night | EyeProtect | ...) |
| - omnibox_input: String                                           |
| - adblock_enabled: bool / blocked_count: u64                      |
| - account_session: Option<UserAccountProfile>                     |
| - downloads: Vec<DownloadTask>                                    |
| - bookmarks: Vec<BookmarkItem>                                    |
| - history: Vec<HistoryEntry>                                      |
+-------------------------------------------------------------------+
```

Penyimpanan lokal **Santak** disimpan di direktori data aplikasi OS (`dirs::data_dir()/santak/`):

*   `**santak.db**` **(SQLite via** `**rusqlite**`**):**
    *   `bookmarks` (adaptasi bersih dari tabel `bookmark`: `id`, `parent_id`, `title`, `url`, `is_folder`, `order_index`, `created_at`, `updated_at`)
    *   `browsing_history` (`id`, `url`, `title`, `visit_count`, `last_visited_at`)
    *   `video_history` (adaptasi dari `video` & `history`: `id`, `url`, `title`, `resolution`, `duration_ms`, `position_ms`, `subtitle_track`, `audio_track`, `visited_at`)
    *   `downloads` (adaptasi dari `download_record`: `id`, `url`, `final_url`, `etag`, `dir_path`, `file_name`, `total_bytes`, `downloaded_bytes`, `state`, `speed_bps`, `created_at`, `updated_at`)
    *   `tab_sessions` (menyimpan hanya tab non-incognito untuk _session restore_)
*   `**config.json**` **(JSON via** `**serde**`**):** Tema aktif (`default` / `night` / `transparent`), `webpage_theme`, `adblock_enabled`, mesin pencari default, mode `User-Agent` (UC Mobile / UC Desktop / Standard), folder unduhan default, dan preferensi bahasa (`id` / `en-us`).
*   `**webview_profile/**` **&** `**webview_incognito/**`**:** Direktori `wry::WebContext` normal persisten (menyimpan cookie sesi login Google & UC Drive) vs konteks Incognito sementara yang dihapus otomatis saat sesi berakhir.

---

## 4\. Integrasi Eksternal, Endpoint, Skema URI & JS Bridge

### 4.1 Endpoint & Host Terobservasi (Bukti dari `AndroidManifest.xml`, `vnet_config.json`, `classes*.dex`)

| Kategori | Endpoint / Host / Pola Observasi | Sumber Bukti | Peran di **Santak** |
| --- | --- | --- | --- |
| **UC Share & CloudDrive** | `https://uc-share.com`, `https://drive.uc-share.com`, `https://drive.ucweb.com`, `https://idrive.ucweb.com`, `https://m-intldrive.ucweb.com`, `https://api.ucshare.app` (`/1/clouddrive/act/info?`), `ucshare.{app,co.in,in,io,mobi,org,org.in}` | `AndroidManifest.xml` (`AppLink1`–`20`), `classes11.dex`, `assets/vnet_config.json` | Rute target utama video share & portal CloudDrive (`uc-share.com/s/...`) |
| **Google OAuth / Sign-In** | `https://accounts.google.com/o/oauth2/auth`, `https://accounts.google.com/o/oauth2/revoke?token=`, `SignInHubActivity` (client ID teramati di DEX: `968037144329-098p3utb2e7ko17puoke4m9aitjsglee.apps.googleusercontent.com`) | `AndroidManifest.xml` (`@1979`, `@2415`), `classes10.dex` | Login interaktif akun Google via sesi `WebView` standar pada portal web terkait |
| **UC Account & Sync (Referensi Statis)** | `https://apiuccenter.ucweb.com/api/v1/{is_need_login,transfer_data,...}`, `http://browser.cloud.ucweb.com/sync`, `https://broccoli-sgp.ucweb.com/apps/ucpan_intl/...` | `classes11.dex`, `assets/vnet_config.json` | Didokumentasikan; portal web (`ucpan_intl`/`idrive`) diakses lewat WebView, sedangkan API biner proprietary tidak di-spoof |
| **Video & Media CDN** | `http://client.video.ucweb.com/android/get_episodes`, `https://play-ap.pds.yolicart.com`, `https://play-me.pds.yolicart.com` | `classes*.dex`, `assets/vnet_config.json` | Referensi domain streaming/CDN media UC |
| **Skema URI Kustom** | `ucweb://`, `ucdownload://data?`, `uclink://www.uc.cn/...?action=open_url&url=...`, `uc://local_img/*` | `AndroidManifest.xml`, `assets/my_video.html`, `classes*.dex` | Diterjemahkan oleh `DeepLinkService` & custom protocol `wry` |

### 4.2 Template `User-Agent` (Observasi dari `classes*.dex`)

*   **UC Mobile UA:**  
    `Mozilla/5.0 (Linux; Android 13; id; Santak) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/126.0.6478.122 UCMobile/15.4.2.1418 Mobile Safari/537.36` (diadaptasi dari template `Mozilla/5.0 (Linux; $os_version$; $lang$; $devicename$) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/$chrome_version$ UCMobile/$version_uc_platform$ Mobile Safari/537.36`)
*   **UC Desktop UA (untuk mode Desktop di Santak):**  
    `Mozilla/5.0 (Windows; U; Windows NT 5.2; en-US) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/123.0.6312.80 Safari/537.36 UCBrowser/15.4.2.1418` (atau UA Linux/Windows modern untuk kompatibilitas login `accounts.google.com`)

### 4.3 JS Bridge & Script Injection (`assets/js/` & `assets/top_sites.html`)

*   Target menggunakan objek `window.UCShellJava` (`sdkInvoke`, `sdkCallback`, `sdkEventFire`), `window.ucweb.startRequest(...)`, dan `window.ucapi` (`invoke`, `on`, `biz.getCMSConfig`, `biz.clientWaStat`).
*   Skrip injeksi bersih pada Santak (`with_initialization_script`):
    1.  **AdBlock Cosmetic & Scriptlet Layer:** Memuat selector CSS dari `adblock_app_rule_fmt_easy_list.txt` (`<<<<<cssList>>>>>`) + `adblock` crate request filtering.
    2.  **Webpage Theme & Zoom (**`**Theme.js**` **/** `**Zoom.js**`**):** Injeksi stylesheet Night/EyeProtect dan kontrol skala viewport bila diaktifkan pengguna.

---

## 5\. Cetak Biru UI/UX (Pixel & Layout Parity Blueprint)

### 5.1 Struktur Tata Letak Global (Grid / Flex Panel)

```
+-------------------------------------------------------------------+
| [ Top Omnibox / Address Bar — 50dp height (inner pill 38dp) ]     |
|  (Shield/Lock) [ https://uc-share.com/s/c19d075651be4?la=id ] [★][↻] |
|  [================== Loading Progress Bar (2dp) =================]|
+-------------------------------------------------------------------+
|                                                                   |
|                 WebView Viewport / Home Speed Dial                |
|        (atau Tab Switcher / Video Overlay / Panel Samping)        |
|                                                                   |
|  - Home Mode: Search Pill (88dp section) + 5-col Speed Dial       |
|               + TopCards (radius 8px) + CloudDrive Shortcut       |
|  - Web Mode:  Full wry WebView container + floating AdBlock/Video |
|  - Video Bar: Seekbar + 00:00 + Speed (1.0x-2.0x) + Download      |
|                                                                   |
+-------------------------------------------------------------------+
| [ Bottom Navigation Toolbar — 48dp height ]                       |
|   [ < Back ]   [ > Forward ]   [ ⌂ Home ]   [ [3] Tabs ]  [ ☰ ]   |
+-------------------------------------------------------------------+
```

### 5.2 Palet Warna Resmi (HEX dari `assets/theme/{default,night,transparent}/color.xml`)

> Format XML target memakai `#AARRGGBB`; dalam tabel berikut konversi HEX standar `#RRGGBB` / `rgba()` dicantumkan persis:

| Token Peran UI | **Classic (**`**default**`**)** | **Night (**`**night**`**)** | **Transparent (**`**transparent**`**)** |
| --- | --- | --- | --- |
| **Brand Theme Primary** (`default_themecolor`) | `#2696FF` | `#2287E6` | `#2696FF` |
| **Accent / Active Highlight** (`toolbar_winnum_text_selected_color`, `bookmark_item_text_focused_color`) | `#FF9C38` / `#E58C32` | `#7F4E1C` / `#724619` | `#FF9C38` |
| **Surface / Background Utama** (`default_white`) | `#FFFFFF` | `#181818` | `#00FFFFFF` (transparan) |
| **Secondary Surface / Panel** (`history_window_background_color`, `multiwindowlist_background_color`) | `#F9F9F9` / `#FFFFFF` | `#15191E` / `#171B21` | `#1E000000` / `#F7E0E0E0` |
| **Dialog Surface** (`dialog_background`) | `#FFFFFF` | `#14181E` | `#FFFFFF` |
| **Primary Text** (`default_darkgray`, `default_gray`) | `#000000` / `#1C2125` | `#F2F2F2` / `#D9D9D9` | `#FFFFFF` |
| **Secondary / Muted Text** (`default_gray75`, `default_gray50`, `url_default_color`) | `#525E66` / `#859199` / `#999999` | `#D9D9D9` (`85%`) / `#555A5E` | `#FFFFFF` (`70%` / `60%`) |
| **Divider / Border** (`default_gray15`, `vertical_dialog_divider_line_color`) | `#D4DADE` / `#E0E0E0` | `#20292E` | `#33FFFFFF` |
| **Toolbar Text & Badge** (`toolbar_item_text_default_color`) | `#52585C` | `#4C525C` | `#FFFFFF` |
| **Download Progress Gradient** (`download_task_progress_low` → `high`) | `#2696FF` → `#78BDFF` | `#2696FF` → `#78BDFF` | `#2696FF` → `#78BDFF` |
| **AdBlock Counter Active / Traffic** | `#E7456B` / `#FF9C38` | `#732235` / `#7F4E1C` | `#E7456B` / `#FF9C38` |
| **Error Accent** (`vertical_dialog_title_error_color`) | `#DE3232` | `#6F1919` | `#DE3232` |
| **Incognito Purple Theme** (`toolbar_winnum_text_default_color_for_incognito`, `multi_window_manager_tool_layer_bg_incognito`, `first_enter_incognito_mode_tips_text_background_color`) | `#8968EB` / `#272139` / `#6D53BB` | `#413567` / `#13101C` / `#272139` | — |

### 5.3 Tipografi, Dimensi, Padding & Corner Radius (dari `resources.arsc`)

*   **Tipografi:** Sans-serif sistem + `NotoSansArabic.ttf` untuk dukungan RTL/Arab (`assets/fonts/`).
    *   Judul panel / card: `18dp`–`20.57dp` (`homepage_card_title_text_size = 18dp`, `ac_multiwin_titlebar_text_size = 20.57dp`).
    *   Input URL / daftar saran / body: `14dp` (`address_bar_text_size_intl = 14dp`, `address_search_suggestion_item_text = 14dp`).
    *   Sub-teks / URL / kecepatan unduh / label bawah toolbar: `11dp`–`12dp` (`toolbar_item_bottom_textsize = 11dp`, `homepage_card_item_desc_size = 12dp`).
    *   Badge angka tab: `10dp` (`toolbar_item_winnum_textsize = 10dp`).
*   **Dimensi & Jarak Komponen:**
    *   **Address Bar:** Tinggi bar `50dp`, tinggi pil input `38dp`, padding kiri/kanan input `10dp`, ikon `18dp`–`20dp`, ikon bookmark/refresh padding `8dp`–`12dp`.
    *   **Bottom Toolbar:** Tinggi `48dp`, padding panel `10dp`, ukuran ikon `24dp`, kotak badge tab `20.3dp × 20.3dp`.
    *   **Main Menu Drawer:** Tinggi baris bawah `44dp`, item grid menu `72dp` tinggi dengan ikon `36dp`, label `10dp`, padding kiri `12dp`, padding atas `20dp`, border stroke `1dp`.
    *   **Address Suggestions Dropdown:** Tinggi baris `60dp` (`55dp` tipe web card), radius kartu `8dp`, divider `0.5dp`, ikon `18dp`–`39dp`.
    *   **Speed Dial & Cards:** Padding horizontal `14dp`, radius kartu `8dp` (`homepage_banner_round_rect_radius = 2dp`, `account_dialog_btn_corner_radius = 12dp`), tombol aksi login tinggi `45dp`.
    *   **Video Player Bar:** Tinggi `40dp` (`player_toolbar_height`), background scrim `#8F000000`, teks waktu `12sp` (`#67FFFFFF`).

### 5.4 Ikonografi & Animasi Transisi

*   **Ikonografi:** Menggunakan set ikon vektor/PNG bersih untuk Santak yang memetakan 1:1 ikon teramati di `assets/theme/default/drawable/`: Back, Forward, Home, Tabs `[N]`, Menu, Bookmark (`outline`/`filled`), Refresh/Stop, Shield AdBlock, Incognito Mask, Night Moon, CloudDrive, Downloads, Video Play/Pause/Fullscreen/Speed, dan **Logo** `**.jpg**` **Santak** orisinal (dibuat pada Fase 2).
*   **Animasi & Transisi (dari** `**res/anim/**` **&** `**assets/lottie***`**):**
    *   _Bottom Sheet / Menu Drawer:_ Slide naik/turun (`dialog_bottom_slide_in` / `popup_menu_enter`, durasi target cepat ~\`180–250ms\` _ease-out_).
    *   _Incognito Transition:_ Panel scrim gelap `incognito_animation_panel_bg_color` (`#B3000000`) & animasi masker Incognito (`lottieData/incognito/data.json`: `360×720`, `25 fps`).
    *   _Media/Loading Feedback:_ Indikator bar progres pada address bar + animasi pemutar (`lottie/player_new.json`: `476×72`, `25 fps`; `bottommediabar/data.json`: `60×60`, `60 fps`).