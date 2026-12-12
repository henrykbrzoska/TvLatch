package com.tvlatch.guard

import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.Service
import android.content.BroadcastReceiver
import android.content.ComponentName
import android.content.Context
import android.content.Intent
import android.content.IntentFilter
import android.net.nsd.NsdManager
import android.net.nsd.NsdServiceInfo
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
        const val MDNS_SERVICE_TYPE = "_tvlatch._tcp"
        const val MDNS_API_VERSION = "1"
        const val MDNS_VER = "1"
    }

    private var nsdManager: NsdManager? = null
    private var nsdListener: NsdManager.RegistrationListener? = null
    private var packageReceiver: BroadcastReceiver? = null

    override fun onBind(intent: Intent?): IBinder? = null

    override fun onDestroy() {
        unregisterPackageReceiver()
        unregisterMdns()
        super.onDestroy()
    }

    /**
     * Scans the launcher in the background and sends the list to Rust (`nativeSetApps`).
     * Called on start and after every package change (install/remove/update).
     */
    private fun refreshApps() {
        Thread({
            try {
                val apps = AppScanner.scan(packageManager)
                Log.i(TAG, "nativeSetApps: " + NativeBridge.nativeSetApps(AppScanner.toJson(apps)) +
                    " (apps=${apps.size})")
            } catch (e: UnsatisfiedLinkError) {
                Log.e(TAG, "nativeSetApps: .so not loaded: ${e.message}")
            } catch (e: Exception) {
                Log.e(TAG, "app scan failed", e)
            }
        }, "tvlatch-app-scan").start()
    }

    private fun registerPackageReceiver() {
        if (packageReceiver != null) return
        val receiver = object : BroadcastReceiver() {
            override fun onReceive(context: Context?, intent: Intent?) {
                refreshApps()
            }
        }
        val filter = IntentFilter().apply {
            addAction(Intent.ACTION_PACKAGE_ADDED)
            addAction(Intent.ACTION_PACKAGE_REMOVED)
            addAction(Intent.ACTION_PACKAGE_REPLACED)
            addDataScheme("package")
        }
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
            // Package broadcasts come from the system, so the receiver must be explicitly "exported".
            registerReceiver(receiver, filter, Context.RECEIVER_EXPORTED)
        } else {
            registerReceiver(receiver, filter)
        }
        packageReceiver = receiver
    }

    private fun unregisterPackageReceiver() {
        val receiver = packageReceiver ?: return
        packageReceiver = null
        try {
            unregisterReceiver(receiver)
        } catch (e: IllegalArgumentException) {
            Log.w(TAG, "package receiver already unregistered: ${e.message}")
        }
    }

    /**
     * Announces the TvLatch HTTP service on the local network (mDNS/DNS-SD, type `_tvlatch._tcp`),
     * similar to `_adb-tls-connect._tcp`. The instance name is `TvLatch-<MODEL>`;
     * NsdManager adds a suffix on collision. Errors are logged and do not stop the service.
     */
    private fun registerMdns() {
        if (nsdListener != null) return
        val nsd = getSystemService(NsdManager::class.java)
        if (nsd == null) {
            Log.w(TAG, "mDNS: NsdManager unavailable")
            return
        }
        val info = NsdServiceInfo().apply {
            serviceName = "TvLatch-" + sanitizeServiceName(Build.MODEL)
            serviceType = MDNS_SERVICE_TYPE
            port = PORT
            setAttribute("api", MDNS_API_VERSION)
            setAttribute("ver", MDNS_VER)
        }
        val listener = object : NsdManager.RegistrationListener {
            override fun onServiceRegistered(si: NsdServiceInfo) {
                // The callback often carries only the final name (may change on collision);
                // port and type come from the info we registered with.
                val name = si.serviceName ?: info.serviceName
                Log.i(TAG, "mDNS registered: $name ${info.serviceType} port=${info.port}")
            }

            override fun onRegistrationFailed(si: NsdServiceInfo, errorCode: Int) {
                Log.e(TAG, "mDNS registration failed: ${si.serviceName} code=$errorCode")
                nsdListener = null
            }

            override fun onServiceUnregistered(si: NsdServiceInfo) {
                Log.i(TAG, "mDNS unregistered: ${si.serviceName}")
            }

            override fun onUnregistrationFailed(si: NsdServiceInfo, errorCode: Int) {
                Log.w(TAG, "mDNS unregistration failed: ${si.serviceName} code=$errorCode")
            }
        }
        try {
            nsd.registerService(info, NsdManager.PROTOCOL_DNS_SD, listener)
            nsdManager = nsd
            nsdListener = listener
        } catch (e: Exception) {
            // No network / multicast, missing permissions etc. - the service keeps running without mDNS.
            Log.e(TAG, "mDNS registerService failed: ${e.message}", e)
        }
    }

    private fun unregisterMdns() {
        val nsd = nsdManager
        val listener = nsdListener
        nsdListener = null
        nsdManager = null
        if (nsd == null || listener == null) return
        try {
            nsd.unregisterService(listener)
        } catch (e: Exception) {
            Log.w(TAG, "mDNS unregisterService failed: ${e.message}")
        }
    }

    /** DNS-SD instance name: letters, digits and hyphens only; max 63 bytes. */
    private fun sanitizeServiceName(raw: String): String {
        val cleaned = raw.replace(Regex("[^A-Za-z0-9-]+"), "-").trim('-')
        return cleaned.take(40).ifEmpty { "TV" }
    }

    override fun onCreate() {
        super.onCreate()
        createChannel()
        startForeground(NOTIF_ID, buildNotification(getString(R.string.guard_notif_active)))
        // Screen preview: CaptureService is NOT started here - it needs user consent
        // (MediaProjection). ProjectionConsentActivity starts it after "Enable preview".
        // We never autostart it without consent.
        try {
            val dbPath = filesDir.resolve("tvlatch.db").absolutePath
            Log.i(TAG, "nativeInit: " + NativeBridge.nativeInit(dbPath))
            Log.i(TAG, "nativeStartServer: " + NativeBridge.nativeStartServer(PORT))
            registerMdns()
            refreshApps()
            registerPackageReceiver()
        } catch (e: UnsatisfiedLinkError) {
            Log.e(TAG, ".so not loaded: ${e.message}")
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
     * Accessibility service watchdog. Android can disable GuardAccessibilityService (reboot,
     * update, settings reset); without it nothing gets blocked. We check the
     * ENABLED_ACCESSIBILITY_SERVICES entry and restore it if it is missing.
     * Manual equivalent: `adb shell settings put secure enabled_accessibility_services com.tvlatch.guard/com.tvlatch.guard.GuardAccessibilityService`
     * Writing Settings.Secure needs WRITE_SECURE_SETTINGS (granted once via adb:
     * `adb shell pm grant com.tvlatch.guard android.permission.WRITE_SECURE_SETTINGS`).
     * Without it the write throws SecurityException - we log it and do nothing else.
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
                NotificationChannel(CHANNEL_ID, getString(R.string.guard_channel_name), NotificationManager.IMPORTANCE_LOW)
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
        return b.setContentTitle(getString(R.string.guard_notif_title))
            .setContentText(text)
            .setSmallIcon(android.R.drawable.ic_lock_lock)
            .setOngoing(true)
            .build()
    }
}
