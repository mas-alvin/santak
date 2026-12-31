package com.santak.browser

import android.annotation.SuppressLint
import android.app.Activity
import android.graphics.Bitmap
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

        if (userAgent.isNotEmpty() && webView.settings.userAgentString != userAgent) {
            webView.settings.userAgentString = userAgent
        }
        webView.tag = TabRuntimeConfig(initScript, blockedHosts, incognito)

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

    private fun activeWebView(): WebView? = activeTabId?.let { tabs[it] }

    @SuppressLint("SetJavaScriptEnabled")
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

        wv.tag = TabRuntimeConfig(initScript, blockedHosts, incognito)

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
                val url = request.url.toString()
                if (url.startsWith("ucweb://") || url.startsWith("ucdownload://") || url.startsWith("uclink://")) {
                    val quoted = JSONObject.quote(url)
                    notifyShell("window.__santakOnIntentUrl && window.__santakOnIntentUrl($quoted);")
                    return true
                }
                return false
            }

            override fun onPageStarted(view: WebView, url: String, favicon: Bitmap?) {
                pushPageState(url, view.title ?: url, true, 0.2)
            }

            override fun onPageFinished(view: WebView, url: String) {
                pushPageState(url, view.title ?: url, false, 1.0)
                val cfg = view.tag as? TabRuntimeConfig
                if (!cfg?.initScript.isNullOrEmpty()) {
                    view.evaluateJavascript(cfg!!.initScript, null)
                }
                view.evaluateJavascript(VIDEO_PROBE_JS, null)
                if (url.contains("accounts.google.com") || url.contains("idrive.ucweb.com") || url.contains("uc-share.com")) {
                    CookieManager.getInstance().flush()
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

    private data class TabRuntimeConfig(
        val initScript: String,
        val blockedHosts: List<String>,
        val incognito: Boolean,
    )

    companion object {
        private const val VIDEO_PROBE_JS =
            "(function(){var v=document.querySelector('video');if(!v)return;var send=function(){try{var d=isFinite(v.duration)?Math.round(v.duration*1000):0;var p=Math.round((v.currentTime||0)*1000);document.title=document.title;}catch(e){}};v.addEventListener('loadedmetadata',send);})();"
    }
}
