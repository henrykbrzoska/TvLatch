package com.tvlatch.guard

import android.app.Activity
import android.content.Intent
import android.os.Build
import android.os.Bundle
import android.view.Gravity
import android.widget.Button
import android.widget.LinearLayout
import android.widget.ScrollView
import android.widget.TextView

class MainActivity : Activity() {

    private lateinit var statusView: TextView
    private lateinit var rulesView: TextView

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)

        statusView = TextView(this).apply { textSize = 20f; gravity = Gravity.CENTER }
        rulesView = TextView(this).apply { textSize = 16f }

        val toggle = Button(this).apply {
            text = "Start GuardService"
            setOnClickListener { toggleService() }
        }
        val pair = Button(this).apply {
            text = "Pokaz kod parowania"
            setOnClickListener { showPairCode() }
        }
        val refresh = Button(this).apply {
            text = "Odswiez status / reguly"
            setOnClickListener { refreshAll() }
        }

        val layout = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(48, 48, 48, 48)
            gravity = Gravity.CENTER_HORIZONTAL
            addView(statusView)
            addView(toggle)
            addView(pair)
            addView(refresh)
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
        statusView.text = "GuardService: start..."
    }

    private fun showPairCode() {
        statusView.text = try {
            "Kod parowania: " + NativeBridge.nativePairCode()
        } catch (e: UnsatisfiedLinkError) {
            "Brak .so (drugi agent buduje)"
        } catch (e: Exception) {
            "Blad: ${e.message}"
        }
    }

    private fun refreshAll() {
        val status = try {
            NativeBridge.nativeStatus()
        } catch (e: UnsatisfiedLinkError) {
            """{"service":"kotlin-only","note":"brak .so"}"""
        } catch (e: Exception) {
            """{"error":"${e.message}"}"""
        }
        val rules = try {
            NativeBridge.nativeRules()
        } catch (_: Exception) {
            "[]"
        }
        statusView.text = "Status: $status"
        rulesView.text = "Reguly:\n$rules"
    }
}
