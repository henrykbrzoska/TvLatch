package com.tvlatch.guard

import android.app.Activity
import android.content.Intent
import android.media.projection.MediaProjectionManager
import android.os.Build
import android.os.Bundle
import android.view.Gravity
import android.widget.Button
import android.widget.LinearLayout
import android.widget.TextView

/**
 * One-time (per session) user consent for screen capture.
 * After consent it passes resultCode + data to CaptureService (ACTION_START).
 */
class ProjectionConsentActivity : Activity() {

    companion object {
        private const val REQ_CAPTURE = 4101
    }

    private lateinit var status: TextView
    private lateinit var button: Button

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        status = TextView(this).apply {
            textSize = 22f
            gravity = Gravity.CENTER
            text = getString(R.string.consent_off)
        }
        button = Button(this).apply {
            text = getString(R.string.consent_enable)
            setOnClickListener { requestConsent() }
        }
        setContentView(
            LinearLayout(this).apply {
                orientation = LinearLayout.VERTICAL
                gravity = Gravity.CENTER
                setPadding(64, 64, 64, 64)
                addView(status)
                addView(button)
            }
        )
    }

    private fun requestConsent() {
        val mpm = getSystemService(MediaProjectionManager::class.java) ?: return
        @Suppress("DEPRECATION")
        startActivityForResult(mpm.createScreenCaptureIntent(), REQ_CAPTURE)
    }

    @Suppress("DEPRECATION", "OVERRIDE_DEPRECATION")
    override fun onActivityResult(requestCode: Int, resultCode: Int, data: Intent?) {
        super.onActivityResult(requestCode, resultCode, data)
        if (requestCode != REQ_CAPTURE) return
        if (resultCode != RESULT_OK || data == null) {
            status.text = getString(R.string.consent_denied)
            return
        }
        val svc = Intent(this, CaptureService::class.java)
            .setAction(CaptureService.ACTION_START)
            .putExtra(CaptureService.EXTRA_RESULT_CODE, resultCode)
            .putExtra(CaptureService.EXTRA_DATA, data)
        // CaptureService calls startForeground in onCreate, so startForegroundService is right on O+.
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
            startForegroundService(svc)
        } else {
            startService(svc)
        }
        status.text = getString(R.string.consent_active)
    }
}
