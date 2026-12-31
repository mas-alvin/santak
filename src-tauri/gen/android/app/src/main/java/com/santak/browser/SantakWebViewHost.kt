package com.santak.browser

import android.annotation.SuppressLint
import android.app.Activity
import android.graphics.Bitmap
import android.net.Uri
import android.view.View
import android.webkit.CookieManager
import android.webkit.DownloadListener
import android.webkit.URLUtil
import android.webkit.WebChromeClient
import android.webkit.WebResourceRequest
import android.webkit.WebResourceResponse
import android.webkit.WebSettings
import android.webkit.WebView
import android.webkit.WebViewClient
import android.widget.FrameLayout
import androidx.webkit.WebViewCompat
import androidx.webkit.WebViewFeature
import org.json.JSONArray
import org.json.JSONObject
import java.io.ByteArrayInputStream
import java.util.Locale

class SantakWebViewHost(
    private val activity: Activity,
    private val shellWebView: WebView,
    private val contentContainer: FrameLayout,
    private val fullscreenContainer: FrameLayout,
) {
    private val tabs = mutableMapOf<String, WebView>()
    private var activeTabId: String? = null
    private var customView: View? = null
    private var customViewCallback: WebChromeClient.CustomViewCallback? = null
    private var lastGoogleSignedIn: Boolean? = null

    fun setVisible(visible: Boolean) {
        contentContainer.visibility = if (visible) View.VISIBLE else View.GONE
    }

    fun isContentVisible(): Boolean = contentContainer.visibility == View.VISIBLE

    fun canGoBack(): Boolean = activeWebView()?.canGoBack() == true

    fun isFullscreenActive(): Boolean = customView != null

    fun exitFullscreen() {
        val cb = customViewCallback
        fullscreenContainer.removeAllViews()
        fullscreenContainer.visibility = View.GONE
        customView = null
        customViewCallback = null
        cb?.onCustomViewHidden()
    }

    fun openOrSwitch(configJson: String) {
        val cfg = JSONObject(configJson)
        val tabId = cfg.getString("tab_id")
        val targetUrl = cfg.getString("url")
        val incognito = cfg.optBoolean("incognito", false)
        val userAgent = cfg.optString("user_agent", "")
        val acceptLang = cfg.optString("accept_language", "id-ID,id;q=0.9")
        val initScript = cfg.optString("init_script", "")
        val blockedHosts = parseHostHints(cfg.optJSONArray("blocked_host_hints"))

        val webView = tabs.getOrPut(tabId) {
            createConfiguredWebView(incognito, userAgent, initScript, blockedHosts)
        }

        val targetHost = Uri.parse(targetUrl).host?.lowercase(Locale.ROOT) ?: ""
        val effectiveUa = if (isStandardWebOnlyHost(targetHost)) STANDARD_ANDROID_UA else userAgent
        if (effectiveUa.isNotEmpty() && webView.settings.userAgentString != effectiveUa) {
            webView.settings.userAgentString = effectiveUa
        }
        webView.tag = TabRuntimeConfig(initScript, blockedHosts, incognito, userAgent)

        if (activeTabId != tabId) {
            contentContainer.removeAllViews()
            contentContainer.addView(
                webView,
                FrameLayout.LayoutParams(
                    FrameLayout.LayoutParams.MATCH_PARENT,
                    FrameLayout.LayoutParams.MATCH_PARENT,
                ),
            )
            activeTabId = tabId
        }

        if (targetUrl.startsWith("http://") || targetUrl.startsWith("https://")) {
            if (webView.url != targetUrl) {
                webView.loadUrl(targetUrl, mapOf("Accept-Language" to acceptLang))
            }
        }
        contentContainer.visibility = View.VISIBLE
    }

    fun goBack() {
        activeWebView()?.let { if (it.canGoBack()) it.goBack() }
    }

    fun goForward() {
        activeWebView()?.let { if (it.canGoForward()) it.goForward() }
    }

    fun reload() {
        activeWebView()?.reload()
    }

    fun closeTab(tabId: String) {
        val removed = tabs.remove(tabId) ?: return
        val cfg = removed.tag as? TabRuntimeConfig
        if (cfg?.incognito == true) {
            removed.clearHistory()
            removed.clearCache(true)
            removed.clearFormData()
        }
        if (activeTabId == tabId) {
            contentContainer.removeAllViews()
            activeTabId = null
        }
        removed.destroy()
    }

    fun hasGoogleSessionCookies(): Boolean {
        val cm = CookieManager.getInstance()
        val combined = listOfNotNull(
            cm.getCookie("https://accounts.google.com"),
            cm.getCookie("https://www.google.com"),
            cm.getCookie("https://myaccount.google.com"),
        ).joinToString("; ")
        return combined.contains("SID=")
            || combined.contains("SAPISID=")
            || combined.contains("__Secure-1PSID=")
            || combined.contains("__Secure-3PSID=")
    }

    fun clearGoogleSession() {
        val cm = CookieManager.getInstance()
        cm.removeAllCookies {
            cm.flush()
            lastGoogleSignedIn = false
            notifyShell("window.__santakOnAccountState && window.__santakOnAccountState(false);")
        }
    }

    private fun activeWebView(): WebView? = activeTabId?.let { tabs[it] }

    @SuppressLint("SetJavaScriptEnabled", "RequiresFeature")
    private fun createConfiguredWebView(
        incognito: Boolean,
        userAgent: String,
        initScript: String,
        blockedHosts: List<String>,
    ): WebView {
        val wv = WebView(activity)
        val cookies = CookieManager.getInstance()
        cookies.setAcceptCookie(!incognito)
        cookies.setAcceptThirdPartyCookies(wv, !incognito)

        wv.settings.apply {
            javaScriptEnabled = true
            domStorageEnabled = !incognito
            databaseEnabled = !incognito
            mediaPlaybackRequiresUserGesture = false
            allowFileAccess = false
            mixedContentMode = WebSettings.MIXED_CONTENT_COMPATIBILITY_MODE
            useWideViewPort = true
            loadWithOverviewMode = true
            builtInZoomControls = true
            displayZoomControls = false
            if (userAgent.isNotEmpty()) {
                userAgentString = userAgent
            }
        }

        if (WebViewFeature.isFeatureSupported(WebViewFeature.DOCUMENT_START_SCRIPT)) {
            try {
                WebViewCompat.addDocumentStartJavaScript(wv, UC_SHARE_COMPAT_JS, setOf("*"))
            } catch (_: Throwable) {
            }
        }

        wv.tag = TabRuntimeConfig(initScript, blockedHosts, incognito, userAgent)

        wv.webViewClient = object : WebViewClient() {
            override fun shouldInterceptRequest(view: WebView, request: WebResourceRequest): WebResourceResponse? {
                val cfg = view.tag as? TabRuntimeConfig ?: return null
                val host = request.url.host?.lowercase(Locale.ROOT) ?: return null
                val blocked = cfg.blockedHosts.any { hint -> host == hint || host.endsWith(".$hint") }
                if (blocked) {
                    notifyShell("window.__santakOnAdBlocked && window.__santakOnAdBlocked();")
                    return WebResourceResponse("text/plain", "utf-8", ByteArrayInputStream(ByteArray(0)))
                }
                return null
            }

            override fun shouldOverrideUrlLoading(view: WebView, request: WebResourceRequest): Boolean {
                val rawUrl = request.url.toString()
                val lower = rawUrl.lowercase(Locale.ROOT)
                val host = request.url.host?.lowercase(Locale.ROOT) ?: ""

                if (lower.startsWith("ucweb://")
                    || lower.startsWith("ucdownload://")
                    || (isUcShareHost(host) && (request.url.path?.contains("/s/") == true))
                ) {
                    val quoted = JSONObject.quote(rawUrl)
                    notifyShell("window.__santakOnIntentUrl && window.__santakOnIntentUrl($quoted);")
                    return true
                }
                if (lower.startsWith("uclink://") || lower.startsWith("market://") || lower.startsWith("intent://")) {
                    return true
                }
                if ((host == "play.google.com" && rawUrl.contains("com.UCMobile", ignoreCase = true))
                    || host == "app.adjust.com"
                ) {
                    return true
                }

                val cfg = view.tag as? TabRuntimeConfig
                applyHostUserAgent(view, host, cfg?.defaultUserAgent)
                return false
            }

            override fun onPageStarted(view: WebView, url: String, favicon: Bitmap?) {
                val host = Uri.parse(url).host?.lowercase(Locale.ROOT) ?: ""
                val cfg = view.tag as? TabRuntimeConfig
                applyHostUserAgent(view, host, cfg?.defaultUserAgent)
                if (isUcShareHost(host)) {
                    view.evaluateJavascript(UC_SHARE_COMPAT_JS, null)
                }
                pushPageState(url, view.title ?: url, true, 0.2)
            }

            override fun onPageFinished(view: WebView, url: String) {
                pushPageState(url, view.title ?: url, false, 1.0)
                val host = Uri.parse(url).host?.lowercase(Locale.ROOT) ?: ""
                val cfg = view.tag as? TabRuntimeConfig
                if (!cfg?.initScript.isNullOrEmpty()) {
                    view.evaluateJavascript(cfg!!.initScript, null)
                }
                if (isUcShareHost(host)) {
                    view.evaluateJavascript(UC_SHARE_COMPAT_JS, null)
                }
                view.evaluateJavascript(VIDEO_PROBE_JS, null)
                if (host.endsWith("google.com") || host.endsWith("youtube.com") || isUcShareHost(host)) {
                    CookieManager.getInstance().flush()
                    val signedIn = hasGoogleSessionCookies()
                    if (lastGoogleSignedIn != signedIn) {
                        lastGoogleSignedIn = signedIn
                        notifyShell("window.__santakOnAccountState && window.__santakOnAccountState($signedIn);")
                    }
                }
            }
        }

        wv.webChromeClient = object : WebChromeClient() {
            override fun onProgressChanged(view: WebView, newProgress: Int) {
                pushPageState(view.url ?: "", view.title ?: "", newProgress < 100, newProgress / 100.0)
            }

            override fun onShowCustomView(view: View, callback: CustomViewCallback) {
                if (customView != null) {
                    callback.onCustomViewHidden()
                    return
                }
                customView = view
                customViewCallback = callback
                fullscreenContainer.addView(view)
                fullscreenContainer.visibility = View.VISIBLE
            }

            override fun onHideCustomView() {
                fullscreenContainer.removeAllViews()
                fullscreenContainer.visibility = View.GONE
                customView = null
                customViewCallback?.onCustomViewHidden()
                customViewCallback = null
            }
        }

        wv.setDownloadListener(
            DownloadListener { url, _, contentDisposition, mimeType, _ ->
                val fileName = URLUtil.guessFileName(url, contentDisposition, mimeType)
                val payload = JSONObject().apply {
                    put("url", url)
                    put("file_name", fileName)
                }
                notifyShell("window.__santakOnDownloadRequest && window.__santakOnDownloadRequest($payload);")
            },
        )

        return wv
    }

    private fun pushPageState(url: String, title: String, loading: Boolean, progress: Double) {
        val payload = JSONObject().apply {
            put("url", url)
            put("title", title)
            put("is_loading", loading)
            put("load_progress", progress)
        }
        notifyShell("window.__santakOnPageState && window.__santakOnPageState($payload);")
    }

    private fun notifyShell(js: String) {
        shellWebView.post {
            shellWebView.evaluateJavascript(js, null)
        }
    }

    private fun parseHostHints(arr: JSONArray?): List<String> {
        if (arr == null) return emptyList()
        val list = ArrayList<String>(arr.length())
        for (i in 0 until arr.length()) {
            list.add(arr.optString(i))
        }
        return list
    }

    private fun applyHostUserAgent(view: WebView, host: String, defaultUa: String?) {
        val targetUa = if (isStandardWebOnlyHost(host)) {
            STANDARD_ANDROID_UA
        } else {
            defaultUa ?: ""
        }
        if (targetUa.isNotEmpty() && view.settings.userAgentString != targetUa) {
            view.settings.userAgentString = targetUa
        }
    }

    private fun isUcShareHost(host: String): Boolean {
        return host == "uc-share.com"
            || host.endsWith(".uc-share.com")
            || host == "ucshare.app"
            || host.endsWith(".ucshare.app")
            || host.startsWith("ucshare.")
    }

    private fun isStandardWebOnlyHost(host: String): Boolean {
        return isUcShareHost(host)
            || host == "accounts.google.com"
            || host.endsWith(".accounts.google.com")
            || host == "accounts.youtube.com"
    }

    private data class TabRuntimeConfig(
        val initScript: String,
        val blockedHosts: List<String>,
        val incognito: Boolean,
        val defaultUserAgent: String,
    )

    companion object {
        private const val STANDARD_ANDROID_UA =
            "Mozilla/5.0 (Linux; Android 13; K) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/126.0.6478.122 Mobile Safari/537.36"

        private const val UC_SHARE_COMPAT_JS =
            "(function(){try{var h=(location.hostname||'').toLowerCase();if(!/(?:^|\\.)uc-share\\.com$|(?:^|\\.)ucshare\\./i.test(h))return;var m=location.pathname.match(/\\/s\\/([a-zA-Z0-9]+)/);var pid=(window.__INITIAL_PROPS__&&window.__INITIAL_PROPS__.urlShareInfo&&window.__INITIAL_PROPS__.urlShareInfo.pwd_id)||(m&&m[1])||'';if(pid){try{localStorage.setItem('__open_app_preview_once__'+pid,'1');}catch(_){}}try{localStorage.setItem('__open_app_preview_once__undefined','1');}catch(_){}if(window.__santakUcSharePatched)return;window.__santakUcSharePatched=true;var blk=function(u){return typeof u==='string'&&/^(?:uclink|ucweb|ucdownload|market|intent):|play\\.google\\.com\\/store\\/apps|app\\.adjust\\.com/i.test(u);};var orig=window.open;window.open=function(u){if(blk(u))return null;return orig?orig.apply(window,arguments):null;};document.addEventListener('click',function(ev){var t=ev.target;if(!t||!t.closest)return;var a=t.closest('a[href]');if(a&&blk(a.getAttribute('href')||'')){ev.preventDefault();ev.stopPropagation();return;}if(t.closest('.detail-header-bar,.bw-top_open_browser,.btn-item-view')){ev.preventDefault();ev.stopPropagation();}},true);var fn=function(){if(pid){try{localStorage.setItem('__open_app_preview_once__'+pid,'1');}catch(_){}}var vs=document.querySelectorAll('video');for(var i=0;i<vs.length;i++){vs[i].playsInline=true;vs[i].setAttribute('playsinline','');vs[i].setAttribute('webkit-playsinline','');}var b=document.querySelector('.videoViewer--IYuvk .previewBtn--Fi2lW');if(b&&!b.dataset.santakAutoClicked){var v=document.querySelector('.videoViewer--IYuvk video');if(v&&(v.currentSrc||v.src||v.querySelector('source[src]'))){b.dataset.santakAutoClicked='1';b.click();}}};if(document.readyState==='loading'){document.addEventListener('DOMContentLoaded',fn,{once:true});}else{fn();}if(document.documentElement){new MutationObserver(fn).observe(document.documentElement,{childList:true,subtree:true,attributes:true,attributeFilter:['src']});}}catch(_){}})();"

        private const val VIDEO_PROBE_JS =
            "(function(){var v=document.querySelector('video');if(!v)return;var send=function(){try{var d=isFinite(v.duration)?Math.round(v.duration*1000):0;var p=Math.round((v.currentTime||0)*1000);document.title=document.title;}catch(e){}};v.addEventListener('loadedmetadata',send);})();"
    }
}
