package com.tvlatch.guard

import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.Service
import android.content.ComponentName
import android.content.Intent
import android.os.Build
import android.os.IBinder
import android.provider.Settings
import android.util.Log

class GuardService : Service() {

    companion object {
        const val TAG = "TvLatchGuard"
        const val CHANNEL_ID = "tvlatch_guard"
        const val NOTIF_ID = 1
        const val PORT = 4317
        const val ACTION_STOP = "com.tvlatch.guard.STOP"
    }

    override fun onBind(intent: Intent?): IBinder? = null

    override fun onCreate() {
        super.onCreate()
        createChannel()
        startForeground(NOTIF_ID, buildNotification("TvLatch Guard aktywny"))
        try {
            val dbPath = filesDir.resolve("tvlatch.db").absolutePath
            Log.i(TAG, "nativeInit: " + NativeBridge.nativeInit(dbPath))
            Log.i(TAG, "nativeStartServer: " + NativeBridge.nativeStartServer(PORT))
        } catch (e: UnsatisfiedLinkError) {
            Log.e(TAG, ".so jeszcze nie wgrane (drugi agent buduje): ${e.message}")
        } catch (e: Exception) {
            Log.e(TAG, "native start failed", e)
        }
    }

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        if (intent?.action == ACTION_STOP) {
            stopForeground(STOP_FOREGROUND_REMOVE)
            stopSelf()
            return START_NOT_STICKY
        }
        ensureAccessibilityEnabled()
        return START_STICKY
    }

    /**
     * Watchdog usługi dostępności. Android potrafi wyłączyć GuardAccessibilityService (restart,
     * aktualizacja, reset ustawień); bez niej nie ma egzekucji blokad. Sprawdzamy wpis
     * ENABLED_ACCESSIBILITY_SERVICES i jeśli go brakuje - przywracamy go.
     * Ręczny odpowiednik: `adb shell settings put secure enabled_accessibility_services com.tvlatch.guard/com.tvlatch.guard.GuardAccessibilityService`
     * Zapis Settings.Secure wymaga uprawnienia WRITE_SECURE_SETTINGS (jednorazowo przez adb:
     * `adb shell pm grant com.tvlatch.guard android.permission.WRITE_SECURE_SETTINGS`).
     * Bez niego zapis rzuca SecurityException - logujemy to i nic więcej nie robimy.
     */
    private fun ensureAccessibilityEnabled() {
        val component = ComponentName(this, GuardAccessibilityService::class.java).flattenToString()
        val cr = contentResolver
        val current = Settings.Secure.getString(cr, Settings.Secure.ENABLED_ACCESSIBILITY_SERVICES).orEmpty()
        val entries = current.split(':').filter { it.isNotBlank() }
        val globalOn = Settings.Secure.getInt(cr, Settings.Secure.ACCESSIBILITY_ENABLED, 0) == 1
        if (component in entries && globalOn) return
        Log.w(TAG, "accessibility service missing (enabled='$current'), re-enabling")
        try {
            val merged = (entries + component).distinct().joinToString(":")
            Settings.Secure.putString(cr, Settings.Secure.ENABLED_ACCESSIBILITY_SERVICES, merged)
            Settings.Secure.putInt(cr, Settings.Secure.ACCESSIBILITY_ENABLED, 1)
            Log.i(TAG, "accessibility re-enabled: $merged")
        } catch (e: SecurityException) {
            Log.e(TAG, "cannot re-enable accessibility (needs WRITE_SECURE_SETTINGS): ${e.message}")
        }
    }

    private fun createChannel() {
        val nm = getSystemService(NotificationManager::class.java) ?: return
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
            nm.createNotificationChannel(
                NotificationChannel(CHANNEL_ID, "TvLatch Guard", NotificationManager.IMPORTANCE_LOW)
            )
        }
    }

    private fun buildNotification(text: String): Notification {
        val b = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
            Notification.Builder(this, CHANNEL_ID)
        } else {
            @Suppress("DEPRECATION")
            Notification.Builder(this)
        }
        return b.setContentTitle("TvLatch Guard")
            .setContentText(text)
            .setSmallIcon(android.R.drawable.ic_lock_lock)
            .setOngoing(true)
            .build()
    }
}
