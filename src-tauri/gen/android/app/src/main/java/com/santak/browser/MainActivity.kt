package com.santak.browser

import android.content.Intent
import android.os.Bundle
import android.util.TypedValue
import android.view.View
import android.view.ViewGroup
import android.webkit.JavascriptInterface
import android.webkit.WebView
import android.widget.FrameLayout
import org.json.JSONObject

class MainActivity : WryActivity() {
    private var shellWebView: WebView? = null
    private lateinit var contentContainer: FrameLayout
    private lateinit var fullscreenContainer: FrameLayout
    private lateinit var webHost: SantakWebViewHost
    private var pendingDeepLink: String? = null

    override val handleBackNavigation: Boolean = true

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        captureIntentUrl(intent)
    }

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        setIntent(intent)
        captureIntentUrl(intent)
        pendingDeepLink?.let { url ->
            shellWebView?.post {
                val quoted = JSONObject.quote(url)
                shellWebView?.evaluateJavascript(
                    "window.__santakOnIntentUrl && window.__santakOnIntentUrl($quoted);",
                    null,
                )
            }
        }
    }

    override fun onWebViewCreate(webView: WebView) {
        shellWebView = webView

        val root = FrameLayout(this)
        val existingParent = webView.parent as? ViewGroup
        existingParent?.removeView(webView)

        root.addView(
            webView,
            FrameLayout.LayoutParams(
                FrameLayout.LayoutParams.MATCH_PARENT,
                FrameLayout.LayoutParams.MATCH_PARENT,
            ),
        )

        contentContainer = FrameLayout(this).apply {
            visibility = View.GONE
        }
        val contentParams = FrameLayout.LayoutParams(
            FrameLayout.LayoutParams.MATCH_PARENT,
            FrameLayout.LayoutParams.MATCH_PARENT,
        ).apply {
            topMargin = dpToPx(50f)
            bottomMargin = dpToPx(48f)
        }
        root.addView(contentContainer, contentParams)

        fullscreenContainer = FrameLayout(this).apply {
            visibility = View.GONE
        }
        root.addView(
            fullscreenContainer,
            FrameLayout.LayoutParams(
                FrameLayout.LayoutParams.MATCH_PARENT,
                FrameLayout.LayoutParams.MATCH_PARENT,
            ),
        )

        setContentView(root)

        webHost = SantakWebViewHost(
            activity = this,
            shellWebView = webView,
            contentContainer = contentContainer,
            fullscreenContainer = fullscreenContainer,
        )
        webView.addJavascriptInterface(SantakNativeBridge(), "SantakNativeBridge")
    }

    private fun captureIntentUrl(incoming: Intent?) {
        val uri = incoming?.dataString?.trim()
        if (!uri.isNullOrEmpty() && (uri.startsWith("http") || uri.startsWith("ucweb:") || uri.startsWith("ucdownload:") || uri.startsWith("uclink:"))) {
            pendingDeepLink = uri
        }
    }

    private fun dpToPx(dp: Float): Int =
        TypedValue.applyDimension(TypedValue.COMPLEX_UNIT_DIP, dp, resources.displayMetrics).toInt()

    inner class SantakNativeBridge {
        @JavascriptInterface
        fun consumePendingDeepLink(): String {
            val current = pendingDeepLink ?: ""
            pendingDeepLink = null
            return current
        }

        @JavascriptInterface
        fun openOrSwitchContent(configJson: String) {
            runOnUiThread {
                webHost.openOrSwitch(configJson)
            }
        }

        @JavascriptInterface
        fun setContentVisible(visible: Boolean) {
            runOnUiThread {
                webHost.setVisible(visible)
            }
        }

        @JavascriptInterface
        fun goBackContent() {
            runOnUiThread { webHost.goBack() }
        }

        @JavascriptInterface
        fun goForwardContent() {
            runOnUiThread { webHost.goForward() }
        }

        @JavascriptInterface
        fun reloadContent() {
            runOnUiThread { webHost.reload() }
        }

        @JavascriptInterface
        fun closeTabContent(tabId: String) {
            runOnUiThread { webHost.closeTab(tabId) }
        }
    }
}
