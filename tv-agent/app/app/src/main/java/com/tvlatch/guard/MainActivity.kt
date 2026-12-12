package com.tvlatch.guard

import android.app.Activity
import android.content.Intent
import android.os.Build
import android.os.Bundle
import android.view.Gravity
import android.widget.Button
import android.widget.LinearLayout
import android.widget.ScrollView
import android.widget.ImageView
import android.widget.TextView
import android.os.Handler
import android.os.Looper
import android.view.View
import org.json.JSONObject
import java.net.Inet4Address
import java.net.NetworkInterface
import java.util.Collections

class MainActivity : Activity() {

    private lateinit var statusView: TextView
    private lateinit var rulesView: TextView
    private lateinit var qrView: ImageView

    private val handler = Handler(Looper.getMainLooper())
    private val refreshPairing = Runnable { showPairCode() }

    private companion object {
        const val QR_SIZE_PX = 512
        const val PAIR_TTL_MS = 5 * 60 * 1000L // same TTL as the pairing code
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)

        statusView = TextView(this).apply { textSize = 20f; gravity = Gravity.CENTER }
        rulesView = TextView(this).apply { textSize = 16f }
        qrView = ImageView(this).apply {
            visibility = View.GONE
            contentDescription = getString(R.string.main_pairing_qr_desc)
            layoutParams = LinearLayout.LayoutParams(QR_SIZE_PX, QR_SIZE_PX).apply { topMargin = 24 }
        }

        val toggle = Button(this).apply {
            text = getString(R.string.main_start_guard)
            setOnClickListener { toggleService() }
        }
        val pair = Button(this).apply {
            text = getString(R.string.main_show_pairing_code)
            setOnClickListener { showPairCode() }
        }
        val refresh = Button(this).apply {
            text = getString(R.string.main_refresh_status_rules)
            setOnClickListener { refreshAll() }
        }
        val preview = Button(this).apply {
            text = getString(R.string.main_enable_preview)
            setOnClickListener {
                startActivity(Intent(this@MainActivity, ProjectionConsentActivity::class.java))
            }
        }

        val layout = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(48, 48, 48, 48)
            gravity = Gravity.CENTER_HORIZONTAL
            addView(statusView)
            addView(toggle)
            addView(pair)
            addView(qrView)
            addView(refresh)
            addView(preview)
            addView(rulesView)
        }
        setContentView(ScrollView(this).apply { addView(layout) })
        refreshAll()
    }

    private fun toggleService() {
        val svc = Intent(this, GuardService::class.java)
        try {
            stopService(svc)
        } catch (_: Exception) {
        }
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
            startForegroundService(svc)
        } else {
            startService(svc)
        }
        statusView.text = getString(R.string.main_guard_starting)
    }

    /** Generates a pairing code (TTL 5 min) and draws a QR with the payload {"v":1,"url":...,"code":...}. */
    private fun showPairCode() {
        handler.removeCallbacks(refreshPairing)
        try {
            val json = JSONObject(NativeBridge.nativePairCode())
            if (json.has("error")) {
                statusView.text = getString(R.string.main_error, json.optString("error"))
                qrView.visibility = View.GONE
                return
            }
            val code = json.getString("code")
            val ip = findLanIpv4()
            if (ip == null) {
                statusView.text = getString(R.string.main_pairing_code_no_lan, code)
                qrView.visibility = View.GONE
            } else {
                statusView.text = getString(R.string.main_pairing_code, code)
                val payload = """{"v":1,"url":"http://$ip:${GuardService.PORT}","code":"$code"}"""
                qrView.setImageBitmap(QrEncoder.toBitmap(QrEncoder.encode(payload), QR_SIZE_PX))
                qrView.visibility = View.VISIBLE
            }
            // The QR refreshes together with the code: a new code once the TTL expires.
            handler.postDelayed(refreshPairing, PAIR_TTL_MS)
        } catch (e: UnsatisfiedLinkError) {
            statusView.text = getString(R.string.main_native_missing)
            qrView.visibility = View.GONE
        } catch (e: Exception) {
            statusView.text = getString(R.string.main_error, e.message)
            qrView.visibility = View.GONE
        }
    }

    /** The TV's IPv4 LAN address; prefers 192.168.x.x. */
    private fun findLanIpv4(): String? {
        val ifaces = try {
            Collections.list(NetworkInterface.getNetworkInterfaces())
        } catch (e: Exception) {
            return null
        }
        val ips = ifaces
            .filter { it.isUp && !it.isLoopback }
            .flatMap { Collections.list(it.inetAddresses) }
            .filterIsInstance<Inet4Address>()
            .filter { !it.isLoopbackAddress && !it.isLinkLocalAddress }
            .map { it.hostAddress }
        return ips.firstOrNull { it.startsWith("192.168.") }
            ?: ips.firstOrNull { it.startsWith("10.") }
            ?: ips.firstOrNull { it.startsWith("172.") }
            ?: ips.firstOrNull()
    }

    override fun onDestroy() {
        handler.removeCallbacks(refreshPairing)
        super.onDestroy()
    }

    private fun refreshAll() {
        val status = try {
            NativeBridge.nativeStatus()
        } catch (e: UnsatisfiedLinkError) {
            """{"service":"kotlin-only","note":"no .so"}"""
        } catch (e: Exception) {
            """{"error":"${e.message}"}"""
        }
        val rules = try {
            NativeBridge.nativeRules()
        } catch (_: Exception) {
            "[]"
        }
        statusView.text = getString(R.string.main_status, status)
        rulesView.text = getString(R.string.main_rules, rules)
    }
}
