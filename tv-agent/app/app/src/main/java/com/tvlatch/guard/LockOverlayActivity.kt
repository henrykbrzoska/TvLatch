package com.tvlatch.guard

import android.app.Activity
import android.content.Intent
import android.os.Bundle
import android.os.Handler
import android.os.Looper
import android.text.InputFilter
import android.text.InputType
import android.util.Log
import android.view.Gravity
import android.view.inputmethod.EditorInfo
import android.widget.Button
import android.widget.EditText
import android.widget.LinearLayout
import android.widget.TextView
import java.time.Instant
import org.json.JSONObject

class LockOverlayActivity : Activity() {

    companion object {
        const val EXTRA_PKG = "pkg"

        /**
         * Overlay resume (onResume) counter. GuardAccessibilityService retries the start
         * until the counter grows: onResume means the overlay is really on screen
         * (onCreate alone does not guarantee that when another app takes focus).
         */
        @Volatile
        var resumeCount = 0
    }

    private lateinit var subView: TextView
    private lateinit var codeView: EditText
    private lateinit var messageView: TextView
    private val handler = Handler(Looper.getMainLooper())
    private val allowRecheck = object : Runnable {
        override fun run() {
            if (isFinishing) return
            if (blockedPackageNowAllowed()) {
                finish()
            } else {
                handler.postDelayed(this, 1000L)
            }
        }
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val pkg = intent.getStringExtra(EXTRA_PKG) ?: "?"

        val title = TextView(this).apply {
            text = getString(R.string.lock_title)
            textSize = 32f
            gravity = Gravity.CENTER
        }
        subView = TextView(this).apply {
            text = getString(R.string.lock_package, pkg)
            textSize = 18f
            gravity = Gravity.CENTER
        }
        val hintView = TextView(this).apply {
            text = getString(R.string.lock_enter_code_hint)
            textSize = 16f
            gravity = Gravity.CENTER
        }
        codeView = EditText(this).apply {
            hint = getString(R.string.lock_pairing_code_hint)
            textSize = 24f
            gravity = Gravity.CENTER
            inputType = InputType.TYPE_CLASS_NUMBER
            filters = arrayOf(InputFilter.LengthFilter(6))
            imeOptions = EditorInfo.IME_ACTION_DONE
        }
        messageView = TextView(this).apply {
            text = ""
            textSize = 16f
            gravity = Gravity.CENTER
        }
        val unlockTv = Button(this).apply {
            text = getString(R.string.lock_unlock_tv)
            setOnClickListener { submit("tv") }
        }
        val unlockApp = Button(this).apply {
            text = getString(R.string.lock_unlock_app)
            setOnClickListener { submit("app") }
        }
        val back = Button(this).apply {
            text = getString(R.string.lock_back_to_launcher)
            setOnClickListener {
                val home = Intent(Intent.ACTION_MAIN)
                    .addCategory(Intent.CATEGORY_HOME)
                    .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
                startActivity(home)
                finish()
            }
        }
        val buttons = LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            gravity = Gravity.CENTER
            addView(unlockTv)
            addView(unlockApp)
        }
        val layout = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            gravity = Gravity.CENTER
            setPadding(48, 48, 48, 48)
            addView(title)
            addView(subView)
            addView(hintView)
            addView(codeView)
            addView(buttons)
            addView(messageView)
            addView(back)
        }
        setContentView(layout)
    }

    /**
     * `tv` clears the whole-TV lock. `app` allows the blocked package for 60 minutes
     * and does not clear a whole-TV lock.
     */
    private fun submit(scope: String) {
        val code = codeView.text?.toString()?.trim().orEmpty()
        val pkg = intent.getStringExtra(EXTRA_PKG).orEmpty()
        if (scope == "app" && (pkg.isEmpty() || pkg == "?")) {
            messageView.text = getString(R.string.lock_no_app)
            return
        }
        val raw = try {
            NativeBridge.nativeUnlock(code, pkg, scope)
        } catch (e: UnsatisfiedLinkError) {
            messageView.text = getString(R.string.lock_starting)
            return
        } catch (e: Exception) {
            Log.e(GuardAccessibilityService.TAG, "nativeUnlock failed", e)
            messageView.text = getString(R.string.lock_check_failed)
            return
        }
        val error = try {
            JSONObject(raw).optString("error", "")
        } catch (e: Exception) {
            Log.e(GuardAccessibilityService.TAG, "nativeUnlock bad json: $raw", e)
            messageView.text = getString(R.string.lock_check_failed)
            return
        }
        if (error.isNotEmpty()) {
            messageView.text = when (error) {
                "bad-code" -> getString(R.string.lock_bad_code)
                "unknown-code" -> getString(R.string.lock_unknown_code)
                "used-or-expired" -> getString(R.string.lock_used_expired)
                else -> getString(R.string.lock_unlock_failed, error)
            }
            return
        }
        codeView.text?.clear()
        finish()
    }

    /** singleTask: the next block swaps the package in the already visible overlay. */
    override fun onNewIntent(intent: Intent?) {
        super.onNewIntent(intent)
        setIntent(intent)
        subView.text = getString(R.string.lock_package, intent?.getStringExtra(EXTRA_PKG) ?: "?")
        messageView.text = ""
    }

    override fun onResume() {
        super.onResume()
        resumeCount++
        Log.i(GuardAccessibilityService.TAG, "overlay onResume #$resumeCount")
        handler.removeCallbacks(allowRecheck)
        handler.postDelayed(allowRecheck, 1000L)
    }

    override fun onPause() {
        handler.removeCallbacks(allowRecheck)
        super.onPause()
    }

    /**
     * Phone/PC unlock clears the lock in SQLite. This frame stays until we notice
     * the package is allowed again and finish.
     */
    private fun blockedPackageNowAllowed(): Boolean {
        val pkg = intent.getStringExtra(EXTRA_PKG).orEmpty()
        if (pkg.isEmpty() || pkg == "?") return false
        return try {
            val raw = NativeBridge.nativeEval(pkg, Instant.now().toString())
            JSONObject(raw).optBoolean("allowed", false)
        } catch (e: Exception) {
            Log.e(GuardAccessibilityService.TAG, "overlay recheck failed", e)
            false
        }
    }

    @Deprecated("back disabled on lock screen")
    override fun onBackPressed() {
        // Intentional: the lock screen does not go away with Back.
    }
}
