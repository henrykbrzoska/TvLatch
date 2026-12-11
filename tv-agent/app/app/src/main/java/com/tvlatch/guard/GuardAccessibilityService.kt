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
 * Egzekucja blokad na pierwszym planie.
 *
 * Wyjatki od egzekucji (wszystkie, jakie istnieja):
 *  - wlasny pakiet `com.tvlatch.guard` (LockOverlayActivity + MainActivity z ustawieniami/parowaniem);
 *    bez tego overlay blokowalby samego siebie.
 *
 * Launcher (`com.gathin.tvhome`, LEANBACK_LAUNCHER) NIE jest wyjatkiem: przy aktywnym global-lock
 * Rust (`core/src/eval.rs`, `is_package_allowed`) zwraca `allowed=false` dla kazdego pakietu,
 * wiec launcher dostaje overlay tak samo jak inne apki. Overlay nad launcherem jest dopuszczalny,
 * bo przycisk "Wroc do launchera" i tak wraca na launcher, a ten znow trafia w overlay.
 */
class GuardAccessibilityService : AccessibilityService() {

    companion object {
        const val TAG = "TvLatchA11y"
        private const val BLOCK_DEBOUNCE_MS = 2000L

        /**
         * Diagnostyka wyscigu: true = przed overlayem cofamy apke GLOBAL_ACTION_HOME (wg briefu);
         * false = sam start overlaya, bez HOME (do porownania czasow).
         *
         * Zostawione na FALSE - swiadomie. Pomiar (Netflix, Android 9 / API 28, TV):
         *  - z HOME: mediana ~575 ms, 4/6 pomiarow < 1 s (cold start ~2 s);
         *  - bez HOME: 0/3 pomiarow < 1 s.
         * Czas pokazania overlaya to twarde ~0.5-2.5 s (start Activity z tla na Android 9),
         * wiec cel < 1 s nie jest gwarantowany ani tak, ani tak. HOME nie poprawia wyniku,
         * a dodaje mruganie launchera. Nie zmieniac bez nowego pomiaru.
         */
        private const val PRE_HOME = false

        /** Co tyle ms ponawiamy start overlaya, dopoki overlay nie zostanie wznowiony. */
        private const val OVERLAY_RETRY_MS = 120L

        /** Limit czasu na pokazanie overlaya po decyzji blocked. */
        private const val OVERLAY_DEADLINE_MS = 2000L

        /**
         * Okres ponownego sprawdzenia pierwszego planu. Lock moze zostac ustawiony, gdy apka
         * juz stoi na ekranie - wtedy nie ma TYPE_WINDOW_STATE_CHANGED, wiec sami pytamy.
         */
        private const val FOREGROUND_RECHECK_MS = 1000L
    }

    /** pakiet -> uptimeMillis ostatniej decyzji blocked dla tego pakietu */
    private val lastBlockedAt = HashMap<String, Long>()

    /** Pakiet na pierwszym planie wg ostatniego TYPE_WINDOW_STATE_CHANGED. */
    private var foregroundPkg: String? = null

    /** Trwajacy start overlaya (retry az do onResume overlaya). */
    private var pendingOverlay: PendingOverlay? = null

    private class PendingOverlay(val pkg: String, val startedAt: Long, val resumesBefore: Int)

    /** Wszystko na main thread, wiec bez synchronizacji. */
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
        // Zliczanie czasu foreground - dla KAZDEGO pakietu, takze wlasnego.
        try {
            NativeBridge.nativeNoteForeground(pkg, Instant.now().toString())
        } catch (e: UnsatisfiedLinkError) {
            Log.e(TAG, "nativeNoteForeground unavailable", e)
        } catch (e: Exception) {
            Log.e(TAG, "nativeNoteForeground failed for $pkg", e)
        }
        if (pkg == packageName) return // wlasny UI przepuszczamy (patrz KDoc klasy)
        enforce(pkg, "event")
    }

    /**
     * Decyzja Rusta dla pakietu; przy blocked: cofniecie apki (HOME) i overlay.
     * Debounce sprawdzany PRZED eval, zeby nie zapisywac kolejnych odmow do dziennika
     * przy powtarzajacych sie eventach lub recheckach tej samej apki.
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
            return // .so jeszcze nie wgrane
        } catch (e: Exception) {
            Log.e(TAG, "nativeEval failed for $pkg", e)
            return
        }
        // Kontrakt JSON z Rusta: {"allowed":bool,"reason":String}
        if (!verdict.contains("\"allowed\":false")) return
        lastBlockedAt[pkg] = now
        Log.i(TAG, "blocked $pkg ($source): $verdict")
        Toast.makeText(this, "Zablokowane przez TvLatch: $pkg", Toast.LENGTH_LONG).show()
        showOverlay(pkg)
    }

    /** Najpierw cofamy apke na tlo (HOME, jesli PRE_HOME), potem pokazujemy overlay i ponawiamy start do onResume. */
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
