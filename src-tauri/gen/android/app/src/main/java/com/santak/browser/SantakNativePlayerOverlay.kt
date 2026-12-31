package com.santak.browser

import android.content.Context
import android.graphics.Color
import android.graphics.Typeface
import android.graphics.drawable.GradientDrawable
import android.media.MediaPlayer
import android.media.PlaybackParams
import android.net.Uri
import android.os.Handler
import android.os.Looper
import android.text.TextUtils
import android.util.TypedValue
import android.view.Gravity
import android.view.View
import android.widget.Button
import android.widget.FrameLayout
import android.widget.LinearLayout
import android.widget.ProgressBar
import android.widget.SeekBar
import android.widget.TextView
import android.widget.VideoView
import java.util.Locale

class SantakNativePlayerOverlay(
    context: Context,
    private val onFullscreenChanged: (Boolean) -> Unit,
    private val onDownloadRequested: (streamUrl: String, title: String) -> Unit,
    private val onClosed: () -> Unit,
) : FrameLayout(context) {

    private val videoView: VideoView
    private val loadingSpinner: ProgressBar
    private val errorBanner: TextView
    private val controlsContainer: FrameLayout
    private val titleView: TextView
    private val timeView: TextView
    private val seekBar: SeekBar
    private val playPauseBtn: TextView
    private val speedBtn: Button
    private val downloadBtn: Button
    private val fullscreenBtn: TextView

    private val handler = Handler(Looper.getMainLooper())
    private var mediaPlayer: MediaPlayer? = null
    private var isPrepared = false
    private var isDraggingSeek = false
    private var controlsVisible = true
    private var isFullscreen = false
    private var currentSpeedIndex = 0
    private var currentStreamUrl = ""
    private var currentTitle = ""
    private var currentDownloadUrl = ""
    private val speeds = floatArrayOf(1.0f, 1.25f, 1.5f, 2.0f)

    private val progressUpdater = object : Runnable {
        override fun run() {
            if (isVisible() && isPrepared && !isDraggingSeek) {
                try {
                    val duration = videoView.duration.coerceAtLeast(0)
                    val pos = videoView.currentPosition.coerceAtLeast(0)
                    if (duration > 0) {
                        seekBar.max = duration
                        seekBar.progress = pos.coerceAtMost(duration)
                    }
                    timeView.text = "${formatMs(pos)} / ${formatMs(duration)}"
                    playPauseBtn.text = if (videoView.isPlaying) "❚❚" else "▶"
                } catch (_: IllegalStateException) {
                }
            }
            if (isVisible()) {
                handler.postDelayed(this, 350L)
            }
        }
    }

    init {
        setBackgroundColor(Color.BLACK)
        visibility = View.GONE
        isClickable = true
        isFocusable = true

        videoView = VideoView(context).apply {
            setOnClickListener { toggleControls() }
        }
        val videoParams = LayoutParams(
            LayoutParams.MATCH_PARENT,
            LayoutParams.MATCH_PARENT,
            Gravity.CENTER,
        )
        addView(videoView, videoParams)

        loadingSpinner = ProgressBar(context).apply {
            visibility = View.GONE
        }
        addView(
            loadingSpinner,
            LayoutParams(LayoutParams.WRAP_CONTENT, LayoutParams.WRAP_CONTENT, Gravity.CENTER),
        )

        errorBanner = TextView(context).apply {
            setTextColor(Color.WHITE)
            setBackgroundColor(Color.argb(204, 180, 35, 35))
            setPadding(dp(16), dp(12), dp(16), dp(12))
            textSize = 13f
            visibility = View.GONE
        }
        addView(
            errorBanner,
            LayoutParams(LayoutParams.MATCH_PARENT, LayoutParams.WRAP_CONTENT, Gravity.CENTER).apply {
                marginStart = dp(20)
                marginEnd = dp(20)
            },
        )

        controlsContainer = FrameLayout(context)
        addView(
            controlsContainer,
            LayoutParams(LayoutParams.MATCH_PARENT, LayoutParams.MATCH_PARENT),
        )

        // Top header bar (Close button + Video title)
        val topBar = LinearLayout(context).apply {
            orientation = LinearLayout.HORIZONTAL
            gravity = Gravity.CENTER_VERTICAL
            setBackgroundColor(Color.argb(176, 12, 16, 22))
            setPadding(dp(12), dp(10), dp(12), dp(10))
        }
        val closeBtn = TextView(context).apply {
            text = "✕"
            setTextColor(Color.WHITE)
            textSize = 18f
            setTypeface(null, Typeface.BOLD)
            setPadding(dp(10), dp(6), dp(14), dp(6))
            setOnClickListener { close() }
        }
        titleView = TextView(context).apply {
            setTextColor(Color.WHITE)
            textSize = 14f
            setTypeface(null, Typeface.BOLD)
            maxLines = 1
            ellipsize = TextUtils.TruncateAt.END
            text = "Santak Video Player"
        }
        topBar.addView(closeBtn)
        topBar.addView(
            titleView,
            LinearLayout.LayoutParams(0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f),
        )
        controlsContainer.addView(
            topBar,
            LayoutParams(LayoutParams.MATCH_PARENT, LayoutParams.WRAP_CONTENT, Gravity.TOP),
        )

        // Bottom control bar (SeekBar + Play/Pause + Time + Speed + Download + Fullscreen)
        val bottomBar = LinearLayout(context).apply {
            orientation = LinearLayout.VERTICAL
            setBackgroundColor(Color.argb(188, 12, 16, 22))
            setPadding(dp(14), dp(10), dp(14), dp(14))
        }

        seekBar = SeekBar(context).apply {
            max = 1000
            setOnSeekBarChangeListener(object : SeekBar.OnSeekBarChangeListener {
                override fun onProgressChanged(sb: SeekBar?, progress: Int, fromUser: Boolean) {
                    if (fromUser && isPrepared) {
                        timeView.text = "${formatMs(progress)} / ${formatMs(sb?.max ?: 0)}"
                    }
                }

                override fun onStartTrackingTouch(sb: SeekBar?) {
                    isDraggingSeek = true
                }

                override fun onStopTrackingTouch(sb: SeekBar?) {
                    isDraggingSeek = false
                    if (isPrepared && sb != null) {
                        try {
                            videoView.seekTo(sb.progress)
                        } catch (_: IllegalStateException) {
                        }
                    }
                }
            })
        }
        bottomBar.addView(
            seekBar,
            LinearLayout.LayoutParams(
                LinearLayout.LayoutParams.MATCH_PARENT,
                LinearLayout.LayoutParams.WRAP_CONTENT,
            ),
        )

        val actionRow = LinearLayout(context).apply {
            orientation = LinearLayout.HORIZONTAL
            gravity = Gravity.CENTER_VERTICAL
            setPadding(0, dp(6), 0, 0)
        }

        playPauseBtn = TextView(context).apply {
            text = "▶"
            setTextColor(Color.WHITE)
            textSize = 18f
            setTypeface(null, Typeface.BOLD)
            gravity = Gravity.CENTER
            background = pillDrawable(Color.parseColor("#2696FF"))
            setPadding(dp(14), dp(6), dp(14), dp(6))
            setOnClickListener { togglePlayPause() }
        }

        timeView = TextView(context).apply {
            setTextColor(Color.WHITE)
            textSize = 12f
            text = "00:00 / 00:00"
            setPadding(dp(10), 0, dp(8), 0)
        }

        speedBtn = Button(context).apply {
            text = "1.0x"
            setTextColor(Color.WHITE)
            textSize = 11f
            isAllCaps = false
            background = pillDrawable(Color.argb(120, 255, 255, 255))
            setPadding(dp(10), dp(4), dp(10), dp(4))
            minHeight = 0
            minimumHeight = 0
            setOnClickListener { cyclePlaybackSpeed() }
        }

        downloadBtn = Button(context).apply {
            text = "⬇ Unduh"
            setTextColor(Color.WHITE)
            textSize = 11f
            isAllCaps = false
            background = pillDrawable(Color.parseColor("#FF9C38"))
            setPadding(dp(10), dp(4), dp(10), dp(4))
            minHeight = 0
            minimumHeight = 0
            setOnClickListener {
                val url = if (currentDownloadUrl.isNotEmpty()) currentDownloadUrl else currentStreamUrl
                if (url.isNotEmpty()) {
                    onDownloadRequested(url, currentTitle)
                }
            }
        }

        fullscreenBtn = TextView(context).apply {
            text = "⛶"
            setTextColor(Color.WHITE)
            textSize = 18f
            setPadding(dp(10), dp(4), dp(6), dp(4))
            setOnClickListener { toggleAspectResize() }
        }

        actionRow.addView(playPauseBtn)
        actionRow.addView(
            timeView,
            LinearLayout.LayoutParams(0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f),
        )
        actionRow.addView(speedBtn)
        actionRow.addView(
            downloadBtn,
            LinearLayout.LayoutParams(
                LinearLayout.LayoutParams.WRAP_CONTENT,
                LinearLayout.LayoutParams.WRAP_CONTENT,
            ).apply { marginStart = dp(6) },
        )
        actionRow.addView(fullscreenBtn)

        bottomBar.addView(actionRow)
        controlsContainer.addView(
            bottomBar,
            LayoutParams(LayoutParams.MATCH_PARENT, LayoutParams.WRAP_CONTENT, Gravity.BOTTOM),
        )

        videoView.setOnPreparedListener { mp ->
            mediaPlayer = mp
            isPrepared = true
            loadingSpinner.visibility = View.GONE
            errorBanner.visibility = View.GONE
            applyPlaybackSpeed(mp, speeds[currentSpeedIndex])
            seekBar.max = mp.duration.coerceAtLeast(0)
            videoView.start()
            playPauseBtn.text = "❚❚"
        }

        videoView.setOnInfoListener { _, what, _ ->
            when (what) {
                MediaPlayer.MEDIA_INFO_BUFFERING_START -> loadingSpinner.visibility = View.VISIBLE
                MediaPlayer.MEDIA_INFO_BUFFERING_END,
                MediaPlayer.MEDIA_INFO_VIDEO_RENDERING_START -> loadingSpinner.visibility = View.GONE
            }
            false
        }

        videoView.setOnCompletionListener {
            playPauseBtn.text = "▶"
        }

        videoView.setOnErrorListener { _, what, extra ->
            isPrepared = false
            loadingSpinner.visibility = View.GONE
            errorBanner.text = "Gagal memutar video (kode $what/$extra). Coba tombol Unduh MP4."
            errorBanner.visibility = View.VISIBLE
            controlsVisible = true
            controlsContainer.visibility = View.VISIBLE
            true
        }
    }

    fun play(streamUrl: String, title: String, downloadUrl: String) {
        currentStreamUrl = streamUrl
        currentTitle = title.ifBlank { "Video UC Share" }
        currentDownloadUrl = downloadUrl
        currentSpeedIndex = 0
        isFullscreen = false
        fullscreenBtn.text = "⛶"
        speedBtn.text = "1.0x"
        isPrepared = false
        mediaPlayer = null
        titleView.text = currentTitle
        timeView.text = "00:00 / 00:00"
        seekBar.progress = 0
        playPauseBtn.text = "▶"
        errorBanner.visibility = View.GONE
        loadingSpinner.visibility = View.VISIBLE
        controlsVisible = true
        controlsContainer.visibility = View.VISIBLE
        visibility = View.VISIBLE
        bringToFront()

        videoView.stopPlayback()
        videoView.setVideoURI(Uri.parse(streamUrl))
        videoView.requestFocus()
        videoView.start()

        handler.removeCallbacks(progressUpdater)
        handler.post(progressUpdater)
    }

    fun close() {
        handler.removeCallbacks(progressUpdater)
        isPrepared = false
        mediaPlayer = null
        if (isFullscreen) {
            isFullscreen = false
            onFullscreenChanged(false)
        }
        try {
            videoView.stopPlayback()
        } catch (_: Throwable) {
        }
        visibility = View.GONE
        onClosed()
    }

    fun pauseIfPlaying() {
        try {
            if (isPrepared && videoView.isPlaying) {
                videoView.pause()
                playPauseBtn.text = "▶"
            }
        } catch (_: IllegalStateException) {
        }
    }

    fun isVisible(): Boolean = visibility == View.VISIBLE

    private fun togglePlayPause() {
        if (!isPrepared) return
        if (videoView.isPlaying) {
            videoView.pause()
            playPauseBtn.text = "▶"
        } else {
            videoView.start()
            playPauseBtn.text = "❚❚"
        }
    }

    private fun toggleControls() {
        controlsVisible = !controlsVisible
        controlsContainer.visibility = if (controlsVisible) View.VISIBLE else View.GONE
    }

    private fun cyclePlaybackSpeed() {
        currentSpeedIndex = (currentSpeedIndex + 1) % speeds.size
        val speed = speeds[currentSpeedIndex]
        speedBtn.text = String.format(Locale.US, "%.2gx", speed)
        mediaPlayer?.let { applyPlaybackSpeed(it, speed) }
    }

    private fun toggleAspectResize() {
        isFullscreen = !isFullscreen
        fullscreenBtn.text = if (isFullscreen) "🗗" else "⛶"
        onFullscreenChanged(isFullscreen)
    }

    private fun applyPlaybackSpeed(mp: MediaPlayer, speed: Float) {
        try {
            val params: PlaybackParams = mp.playbackParams
            params.speed = speed
            mp.playbackParams = params
        } catch (_: Throwable) {
        }
    }

    private fun pillDrawable(color: Int): GradientDrawable =
        GradientDrawable().apply {
            setColor(color)
            cornerRadius = dp(16).toFloat()
        }

    private fun formatMs(ms: Int): String {
        val totalSecs = (ms / 1000).coerceAtLeast(0)
        val mins = totalSecs / 60
        val secs = totalSecs % 60
        return String.format(Locale.US, "%02d:%02d", mins, secs)
    }

    private fun dp(value: Int): Int =
        TypedValue.applyDimension(
            TypedValue.COMPLEX_UNIT_DIP,
            value.toFloat(),
            resources.displayMetrics,
        ).toInt()
}
