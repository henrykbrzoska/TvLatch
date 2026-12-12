package com.tvlatch.guard

import android.app.Activity
import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.app.Service
import android.content.Intent
import android.content.pm.ServiceInfo
import android.graphics.Bitmap
import android.graphics.PixelFormat
import android.hardware.display.DisplayManager
import android.hardware.display.VirtualDisplay
import android.media.Image
import android.media.ImageReader
import android.media.projection.MediaProjection
import android.media.projection.MediaProjectionManager
import android.os.Build
import android.os.Handler
import android.os.HandlerThread
import android.os.IBinder
import android.os.Looper
import android.util.Log
import org.json.JSONObject
import java.io.ByteArrayOutputStream

/**
 * Screen preview: MediaProjection -> VirtualDisplay -> ImageReader (640x360 RGBA_8888)
 * -> JPEG q60 -> NativeBridge.nativePutFrame (the latest frame is kept in Rust).
 *
 * Encodes frames only while Rust reports demand (nativePreviewWanted, a 10 s window
 * renewed by GET /api/screenshot). Outside the window it only drains the ImageReader
 * so the image producer does not stall.
 *
 * Started only after user consent (ProjectionConsentActivity).
 * GuardService never starts this service on its own.
 */
class CaptureService : Service() {

    companion object {
        private const val TAG = "TvLatchCapture"
        const val ACTION_START = "com.tvlatch.guard.capture.START"
        const val ACTION_STOP = "com.tvlatch.guard.capture.STOP"
        const val EXTRA_RESULT_CODE = "result_code"
        const val EXTRA_DATA = "data"
        private const val CHANNEL_ID = "tvlatch_capture"
        // A different id than the GuardService notification so they don't overwrite each other.
        private const val NOTIF_ID = 2001
        private const val WIDTH = 640
        private const val HEIGHT = 360
        private const val JPEG_QUALITY = 60
        private const val TICK_MS = 1000L
    }

    private var projection: MediaProjection? = null
    private var virtualDisplay: VirtualDisplay? = null
    private var imageReader: ImageReader? = null
    private var worker: HandlerThread? = null
    private var handler: Handler? = null

    /** Every second: if Rust wants a preview, encode the latest frame; otherwise just drop it. */
    private val tick = object : Runnable {
        override fun run() {
            try {
                captureOnce()
            } catch (e: UnsatisfiedLinkError) {
                Log.w(TAG, ".so not loaded yet: ${e.message}")
            } catch (e: Exception) {
                Log.w(TAG, "capture tick failed: ${e.message}")
            }
            handler?.postDelayed(this, TICK_MS)
        }
    }

    override fun onCreate() {
        super.onCreate()
        createChannel()
        val notif = buildNotification(getString(R.string.capture_notif_waiting))
        if (Build.VERSION.SDK_INT >= 34) {
            // Android 14+: the mediaProjection type must be declared in the manifest and passed explicitly.
            startForeground(NOTIF_ID, notif, ServiceInfo.FOREGROUND_SERVICE_TYPE_MEDIA_PROJECTION)
        } else {
            // Android 10-13: the manifest type (foregroundServiceType="mediaProjection") is enough.
            startForeground(NOTIF_ID, notif)
        }
    }

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        when (intent?.action) {
            ACTION_STOP -> stopSelf()
            ACTION_START -> {
                val code = intent.getIntExtra(EXTRA_RESULT_CODE, Activity.RESULT_CANCELED)
                val data = readData(intent)
                if (code != Activity.RESULT_OK || data == null) {
                    Log.w(TAG, "no consent (code=$code, data=${data != null})")
                    stopSelf()
                } else {
                    startWith(code, data)
                }
            }
        }
        return START_NOT_STICKY
    }

    override fun onBind(intent: Intent?): IBinder? = null

    override fun onDestroy() {
        stopCapture()
        super.onDestroy()
    }

    /** Starts capturing after consent. Called from onStartCommand (ACTION_START). */
    fun startWith(resultCode: Int, data: Intent) {
        stopCapture()
        try {
            val mpm = getSystemService(MediaProjectionManager::class.java) ?: return
            val mp = mpm.getMediaProjection(resultCode, data)
            // Android 14: the callback must be registered BEFORE createVirtualDisplay.
            // Check that this is still the current projection - otherwise stopping the old one would end the new session.
            mp.registerCallback(object : MediaProjection.Callback() {
                override fun onStop() {
                    Log.i(TAG, "projection stopped by the system")
                    if (projection === mp) stopSelf()
                }
            }, Handler(Looper.getMainLooper()))

            val reader = ImageReader.newInstance(WIDTH, HEIGHT, PixelFormat.RGBA_8888, 2)
            val dpi = resources.displayMetrics.densityDpi
            val vd = mp.createVirtualDisplay(
                "tvlatch-preview", WIDTH, HEIGHT, dpi,
                DisplayManager.VIRTUAL_DISPLAY_FLAG_AUTO_MIRROR,
                reader.surface, null, null
            )
            projection = mp
            imageReader = reader
            virtualDisplay = vd

            val th = HandlerThread("tvlatch-capture").apply { start() }
            worker = th
            val h = Handler(th.looper)
            handler = h
            h.post(tick)

            getSystemService(NotificationManager::class.java)
                ?.notify(NOTIF_ID, buildNotification(getString(R.string.capture_notif_active)))
            Log.i(TAG, "preview started ${WIDTH}x$HEIGHT")
        } catch (e: Exception) {
            Log.e(TAG, "startWith failed: ${e.message}", e)
            stopCapture()
            stopSelf()
        }
    }

    /** Stops the loop, VirtualDisplay, ImageReader and MediaProjection. Safe to call repeatedly. */
    private fun stopCapture() {
        handler?.removeCallbacksAndMessages(null)
        handler = null
        worker?.quitSafely()
        worker = null
        virtualDisplay?.release()
        virtualDisplay = null
        imageReader?.close()
        imageReader = null
        val mp = projection
        projection = null
        mp?.stop()
    }

    /** Grabs the latest frame. Always closes it, even when not encoding. */
    private fun captureOnce() {
        val reader = imageReader ?: return
        val image = reader.acquireLatestImage() ?: return
        try {
            val wanted = JSONObject(NativeBridge.nativePreviewWanted()).optBoolean("wanted", false)
            if (!wanted) return
            NativeBridge.nativePutFrame(encodeJpeg(image))
        } finally {
            image.close()
        }
    }

    /** RGBA from the ImageReader -> Bitmap (accounting for row padding) -> JPEG. */
    private fun encodeJpeg(image: Image): ByteArray {
        val plane = image.planes[0]
        val rowPadding = plane.rowStride - plane.pixelStride * image.width
        val padded = Bitmap.createBitmap(
            image.width + rowPadding / plane.pixelStride, image.height, Bitmap.Config.ARGB_8888
        )
        padded.copyPixelsFromBuffer(plane.buffer)
        val cropped = Bitmap.createBitmap(padded, 0, 0, image.width, image.height)
        val out = ByteArrayOutputStream()
        cropped.compress(Bitmap.CompressFormat.JPEG, JPEG_QUALITY, out)
        cropped.recycle()
        padded.recycle()
        return out.toByteArray()
    }

    @Suppress("DEPRECATION")
    private fun readData(intent: Intent): Intent? =
        if (Build.VERSION.SDK_INT >= 33) {
            intent.getParcelableExtra(EXTRA_DATA, Intent::class.java)
        } else {
            intent.getParcelableExtra(EXTRA_DATA)
        }

    private fun createChannel() {
        val nm = getSystemService(NotificationManager::class.java) ?: return
        nm.createNotificationChannel(
            NotificationChannel(CHANNEL_ID, getString(R.string.capture_channel_name), NotificationManager.IMPORTANCE_LOW)
        )
    }

    private fun buildNotification(text: String): Notification =
        Notification.Builder(this, CHANNEL_ID)
            .setContentTitle(getString(R.string.capture_notif_title))
            .setContentText(text)
            .setSmallIcon(android.R.drawable.ic_menu_camera)
            .setOngoing(true)
            .build()
}
