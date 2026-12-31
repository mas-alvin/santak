package com.santak.browser

import android.accounts.AccountManager
import android.app.Activity
import android.content.Intent
import android.content.pm.ActivityInfo
import android.os.Bundle
import android.util.TypedValue
import android.view.View
import android.view.ViewGroup
import android.webkit.JavascriptInterface
import android.webkit.WebView
import android.widget.FrameLayout
import androidx.activity.OnBackPressedCallback
import androidx.activity.result.ActivityResultLauncher
import androidx.activity.result.contract.ActivityResultContracts
import androidx.core.view.ViewCompat
import androidx.core.view.WindowCompat
import androidx.core.view.WindowInsetsCompat
import androidx.core.view.WindowInsetsControllerCompat
import org.json.JSONObject

class MainActivity : TauriActivity() {
    private var shellWebView: WebView? = null
    private lateinit var rootContainer: FrameLayout
    private lateinit var contentContainer: FrameLayout
    private lateinit var fullscreenContainer: FrameLayout
    private lateinit var nativePlayerOverlay: SantakNativePlayerOverlay
    private lateinit var webHost: SantakWebViewHost
    private lateinit var accountPickerLauncher: ActivityResultLauncher<Intent>
    private var pendingDeepLink: String? = null
    private var attachingShellHost = false

    override val handleBackNavigation: Boolean = false

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        accountPickerLauncher = registerForActivityResult(
            ActivityResultContracts.StartActivityForResult(),
        ) { result ->
            val accountName = if (result.resultCode == Activity.RESULT_OK) {
                result.data?.getStringExtra(AccountManager.KEY_ACCOUNT_NAME)?.trim().orEmpty()
            } else {
                ""
            }
            if (accountName.isNotEmpty()) {
                val quoted = JSONObject.quote(accountName)
                shellWebView?.post {
                    shellWebView?.evaluateJavascript(
                        "window.__santakOnNativeAccountPicked && window.__santakOnNativeAccountPicked($quoted);",
                        null,
                    )
                }
            } else {
                shellWebView?.post {
                    shellWebView?.evaluateJavascript(
                        "window.__santakOnNativeAccountCancelled && window.__santakOnNativeAccountCancelled();",
                        null,
                    )
                }
            }
        }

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
        nativePlayerOverlay = SantakNativePlayerOverlay(
            context = this,
            onFullscreenChanged = { full ->
                requestedOrientation = if (full) {
                    ActivityInfo.SCREEN_ORIENTATION_SENSOR_LANDSCAPE
                } else {
                    ActivityInfo.SCREEN_ORIENTATION_UNSPECIFIED
                }
                val controller = WindowCompat.getInsetsController(window, rootContainer)
                if (full) {
                    controller.systemBarsBehavior =
                        WindowInsetsControllerCompat.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE
                    controller.hide(WindowInsetsCompat.Type.systemBars())
                } else {
                    controller.show(WindowInsetsCompat.Type.systemBars())
                }
            },
            onDownloadRequested = { url, title ->
                val payload = JSONObject().apply {
                    put("url", url)
                    put(
                        "file_name",
                        if (title.lowercase().endsWith(".mp4")) title else "$title.mp4",
                    )
                }
                nativePlayerOverlay.close()
                shellWebView?.post {
                    shellWebView?.evaluateJavascript(
                        "window.__santakOnDownloadRequest && window.__santakOnDownloadRequest($payload);",
                        null,
                    )
                }
            },
            onClosed = {
                requestedOrientation = ActivityInfo.SCREEN_ORIENTATION_UNSPECIFIED
                WindowCompat.getInsetsController(window, rootContainer)
                    .show(WindowInsetsCompat.Type.systemBars())
            },
        )

        onBackPressedDispatcher.addCallback(
            this,
            object : OnBackPressedCallback(true) {
                override fun handleOnBackPressed() {
                    if (::nativePlayerOverlay.isInitialized && nativePlayerOverlay.isVisible()) {
                        nativePlayerOverlay.close()
                        return
                    }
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

    override fun onPause() {
        super.onPause()
        if (::nativePlayerOverlay.isInitialized && nativePlayerOverlay.isVisible()) {
            nativePlayerOverlay.pauseIfPlaying()
        }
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
            (nativePlayerOverlay.parent as? ViewGroup)?.removeView(nativePlayerOverlay)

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
            rootContainer.addView(
                nativePlayerOverlay,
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

        @JavascriptInterface
        fun pickGoogleAccount() {
            runOnUiThread {
                try {
                    val intent = AccountManager.newChooseAccountIntent(
                        null,
                        null,
                        arrayOf("com.google"),
                        null,
                        null,
                        null,
                        null,
                    )
                    accountPickerLauncher.launch(intent)
                } catch (err: Throwable) {
                    val quoted = JSONObject.quote(err.message ?: "Account picker tidak tersedia")
                    shellWebView?.evaluateJavascript(
                        "window.__santakOnNativeAccountError && window.__santakOnNativeAccountError($quoted);",
                        null,
                    )
                }
            }
        }

        @JavascriptInterface
        fun playNativeVideo(streamUrl: String, title: String, downloadUrl: String) {
            runOnUiThread {
                if (::webHost.isInitialized) {
                    webHost.setVisible(false)
                }
                nativePlayerOverlay.play(streamUrl, title, downloadUrl)
            }
        }

        @JavascriptInterface
        fun closeNativeVideo() {
            runOnUiThread {
                if (::nativePlayerOverlay.isInitialized && nativePlayerOverlay.isVisible()) {
                    nativePlayerOverlay.close()
                }
            }
        }
    }
}
