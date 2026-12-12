package com.tvlatch.guard

import android.accessibilityservice.AccessibilityService
import android.content.Intent
import android.os.Handler
import android.os.Looper
import android.os.SystemClock
import android.util.Log
import android.view.accessibility.AccessibilityEvent
import android.widget.Toast
import java.time.Instant

/**
 * Enforces blocks on the foreground app.
 *
 * Exceptions from enforcement (the complete list):
 *  - our own package `com.tvlatch.guard` (LockOverlayActivity + MainActivity with settings/pairing);
 *    without it the overlay would block itself.
 *
 * The launcher (`com.gathin.tvhome`, LEANBACK_LAUNCHER) is NOT an exception: with an active global lock
 * Rust (`core/src/eval.rs`, `is_package_allowed`) returns `allowed=false` for every package,
 * so the launcher gets the overlay like any other app. An overlay over the launcher is acceptable,
 * because "Back to launcher" returns to the launcher anyway, which hits the overlay again.
 */
class GuardAccessibilityService : AccessibilityService() {

    companion object {
        const val TAG = "TvLatchA11y"
        private const val BLOCK_DEBOUNCE_MS = 2000L

        /**
         * Race diagnostics: true = send the app away with GLOBAL_ACTION_HOME before the overlay;
         * false = start the overlay only, without HOME (to compare timings).
         *
         * Left FALSE on purpose. Measurement (Netflix, Android 9 / API 28, TV):
         *  - with HOME: median ~575 ms, 4/6 measurements < 1 s (cold start ~2 s);
         *  - without HOME: 0/3 measurements < 1 s.
         * Overlay display time is a hard ~0.5-2.5 s (starting an Activity from the background on Android 9),
         * so the < 1 s target is not guaranteed either way. HOME does not improve the result
         * and adds launcher flicker. Do not change without a new measurement.
         */
        private const val PRE_HOME = false

        /** Retry interval for starting the overlay until it is resumed. */
        private const val OVERLAY_RETRY_MS = 120L

        /** Time limit for showing the overlay after a blocked decision. */
        private const val OVERLAY_DEADLINE_MS = 2000L

        /**
         * Foreground recheck period. A lock may be set while an app is already on screen -
         * then there is no TYPE_WINDOW_STATE_CHANGED, so we ask ourselves.
         */
        private const val FOREGROUND_RECHECK_MS = 1000L
    }

    /** package -> uptimeMillis of the last blocked decision for that package */
    private val lastBlockedAt = HashMap<String, Long>()

    /** Foreground package according to the last TYPE_WINDOW_STATE_CHANGED. */
    private var foregroundPkg: String? = null

    /** Overlay start in progress (retried until the overlay's onResume). */
    private var pendingOverlay: PendingOverlay? = null

    private class PendingOverlay(val pkg: String, val startedAt: Long, val resumesBefore: Int)

    /** Everything runs on the main thread, so no synchronization. */
    private val handler = Handler(Looper.getMainLooper())

    private val overlayRetry = Runnable { attemptOverlay() }

    private val foregroundRecheck = object : Runnable {
        override fun run() {
            recheckForeground()
            handler.postDelayed(this, FOREGROUND_RECHECK_MS)
        }
    }

    override fun onServiceConnected() {
        Log.i(TAG, "accessibility connected")
        handler.postDelayed(foregroundRecheck, FOREGROUND_RECHECK_MS)
    }

    override fun onAccessibilityEvent(event: AccessibilityEvent?) {
        if (event?.eventType != AccessibilityEvent.TYPE_WINDOW_STATE_CHANGED) return
        val pkg = event.packageName?.toString() ?: return
        foregroundPkg = pkg
        // Foreground time accounting - for EVERY package, including our own.
        try {
            NativeBridge.nativeNoteForeground(pkg, Instant.now().toString())
        } catch (e: UnsatisfiedLinkError) {
            Log.e(TAG, "nativeNoteForeground unavailable", e)
        } catch (e: Exception) {
            Log.e(TAG, "nativeNoteForeground failed for $pkg", e)
        }
        if (pkg == packageName) return // our own UI passes (see the class KDoc)
        enforce(pkg, "event")
    }

    /**
     * Asks Rust for a decision; when blocked: send the app away (HOME) and show the overlay.
     * Debounce is checked BEFORE eval so repeated events or rechecks of the same app
     * do not write more denials to the log.
     */
    private fun enforce(pkg: String, source: String) {
        val now = SystemClock.uptimeMillis()
        val last = lastBlockedAt[pkg]
        if (last != null && now - last < BLOCK_DEBOUNCE_MS) {
            Log.d(TAG, "debounced $pkg ($source, ${now - last}ms since last block)")
            return
        }
        val verdict = try {
            NativeBridge.nativeEval(pkg, Instant.now().toString())
        } catch (e: UnsatisfiedLinkError) {
            return // .so not loaded yet
        } catch (e: Exception) {
            Log.e(TAG, "nativeEval failed for $pkg", e)
            return
        }
        // JSON contract from Rust: {"allowed":bool,"reason":String}
        if (!verdict.contains("\"allowed\":false")) return
        lastBlockedAt[pkg] = now
        Log.i(TAG, "blocked $pkg ($source): $verdict")
        Toast.makeText(this, getString(R.string.a11y_blocked_toast, pkg), Toast.LENGTH_LONG).show()
        showOverlay(pkg)
    }

    /** First send the app to the background (HOME, if PRE_HOME), then show the overlay and retry until onResume. */
    private fun showOverlay(pkg: String) {
        if (PRE_HOME) performGlobalAction(GLOBAL_ACTION_HOME)
        handler.removeCallbacks(overlayRetry)
        pendingOverlay = PendingOverlay(pkg, SystemClock.uptimeMillis(), LockOverlayActivity.resumeCount)
        handler.post(overlayRetry)
    }

    private fun attemptOverlay() {
        val p = pendingOverlay ?: return
        val elapsed = SystemClock.uptimeMillis() - p.startedAt
        if (LockOverlayActivity.resumeCount != p.resumesBefore) {
            Log.i(TAG, "overlay for ${p.pkg} resumed after ${elapsed}ms")
            pendingOverlay = null
            return
        }
        if (elapsed > OVERLAY_DEADLINE_MS) {
            Log.e(TAG, "overlay for ${p.pkg} not resumed within ${OVERLAY_DEADLINE_MS}ms")
            pendingOverlay = null
            return
        }
        try {
            startActivity(
                Intent(this, LockOverlayActivity::class.java)
                    .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
                    .putExtra(LockOverlayActivity.EXTRA_PKG, p.pkg)
            )
        } catch (e: Exception) {
            Log.e(TAG, "overlay start failed", e)
        }
        handler.postDelayed(overlayRetry, OVERLAY_RETRY_MS)
    }

    private fun recheckForeground() {
        val pkg = foregroundPkg ?: return
        if (pkg == packageName || pendingOverlay != null) return
        enforce(pkg, "recheck")
    }

    override fun onInterrupt() {}

    override fun onDestroy() {
        handler.removeCallbacksAndMessages(null)
        super.onDestroy()
    }
}
