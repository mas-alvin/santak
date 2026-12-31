package com.santak.browser

import android.content.Intent
import android.os.Bundle
import android.util.TypedValue
import android.view.View
import android.view.ViewGroup
import android.webkit.JavascriptInterface
import android.webkit.WebView
import android.widget.FrameLayout
import androidx.activity.OnBackPressedCallback
import androidx.core.view.ViewCompat
import androidx.core.view.WindowInsetsCompat
import org.json.JSONObject

class MainActivity : TauriActivity() {
    private var shellWebView: WebView? = null
    private lateinit var rootContainer: FrameLayout
    private lateinit var contentContainer: FrameLayout
    private lateinit var fullscreenContainer: FrameLayout
    private lateinit var webHost: SantakWebViewHost
    private var pendingDeepLink: String? = null
    private var attachingShellHost = false

    override val handleBackNavigation: Boolean = false

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        rootContainer = FrameLayout(this)
        ViewCompat.setOnApplyWindowInsetsListener(rootContainer) { view, windowInsets ->
            val bars = windowInsets.getInsets(
                WindowInsetsCompat.Type.systemBars() or WindowInsetsCompat.Type.displayCutout(),
            )
            view.setPadding(bars.left, bars.top, bars.right, bars.bottom)
            windowInsets
        }
        contentContainer = FrameLayout(this).apply {
            visibility = View.GONE
        }
        fullscreenContainer = FrameLayout(this).apply {
            visibility = View.GONE
        }

        onBackPressedDispatcher.addCallback(
            this,
            object : OnBackPressedCallback(true) {
                override fun handleOnBackPressed() {
                    if (::webHost.isInitialized) {
                        if (webHost.isFullscreenActive()) {
                            webHost.exitFullscreen()
                            return
                        }
                        if (webHost.isContentVisible()) {
                            if (webHost.canGoBack()) {
                                webHost.goBack()
                            } else {
                                shellWebView?.evaluateJavascript(
                                    "window.__santakOnAndroidBack && window.__santakOnAndroidBack();",
                                    null,
                                )
                            }
                            return
                        }
                    }
                    val currentShell = shellWebView
                    if (currentShell != null && currentShell.canGoBack()) {
                        currentShell.goBack()
                        return
                    }
                    isEnabled = false
                    onBackPressedDispatcher.onBackPressed()
                    isEnabled = true
                }
            },
        )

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

    override fun setContentView(view: View?) {
        val currentShell = shellWebView
        if (!attachingShellHost && view != null && view === currentShell) {
            attachShellHostView(currentShell)
        } else {
            super.setContentView(view)
        }
    }

    override fun onWebViewCreate(webView: WebView) {
        super.onWebViewCreate(webView)
        shellWebView = webView
        webHost = SantakWebViewHost(
            activity = this,
            shellWebView = webView,
            contentContainer = contentContainer,
            fullscreenContainer = fullscreenContainer,
        )
        webView.addJavascriptInterface(SantakNativeBridge(), "SantakNativeBridge")
        attachShellHostView(webView)
    }

    private fun attachShellHostView(webView: WebView) {
        if (!::rootContainer.isInitialized) return
        attachingShellHost = true
        try {
            (webView.parent as? ViewGroup)?.removeView(webView)
            (contentContainer.parent as? ViewGroup)?.removeView(contentContainer)
            (fullscreenContainer.parent as? ViewGroup)?.removeView(fullscreenContainer)

            rootContainer.removeAllViews()
            rootContainer.addView(
                webView,
                FrameLayout.LayoutParams(
                    FrameLayout.LayoutParams.MATCH_PARENT,
                    FrameLayout.LayoutParams.MATCH_PARENT,
                ),
            )
            val contentParams = FrameLayout.LayoutParams(
                FrameLayout.LayoutParams.MATCH_PARENT,
                FrameLayout.LayoutParams.MATCH_PARENT,
            ).apply {
                topMargin = dpToPx(50f)
                bottomMargin = dpToPx(48f)
            }
            rootContainer.addView(contentContainer, contentParams)
            rootContainer.addView(
                fullscreenContainer,
                FrameLayout.LayoutParams(
                    FrameLayout.LayoutParams.MATCH_PARENT,
                    FrameLayout.LayoutParams.MATCH_PARENT,
                ),
            )
            super.setContentView(rootContainer)
            ViewCompat.requestApplyInsets(rootContainer)
        } finally {
            attachingShellHost = false
        }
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

        @JavascriptInterface
        fun hasGoogleSession(): Boolean = webHost.hasGoogleSessionCookies()

        @JavascriptInterface
        fun clearGoogleSession() {
            runOnUiThread { webHost.clearGoogleSession() }
        }
    }
}
