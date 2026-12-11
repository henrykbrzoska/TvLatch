package com.tvlatch.guard

import android.app.Activity
import android.content.Intent
import android.os.Bundle
import android.util.Log
import android.view.Gravity
import android.widget.Button
import android.widget.LinearLayout
import android.widget.TextView

class LockOverlayActivity : Activity() {

    companion object {
        const val EXTRA_PKG = "pkg"

        /**
         * Licznik wznowien (onResume) overlaya. GuardAccessibilityService ponawia start,
         * dopoki licznik nie wzrosnie: onResume znaczy, ze overlay jest faktycznie na ekranie
         * (sam onCreate nie gwarantuje tego, gdy inna apka przejmuje fokus).
         */
        @Volatile
        var resumeCount = 0
    }

    private lateinit var subView: TextView

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val pkg = intent.getStringExtra(EXTRA_PKG) ?: "?"

        val title = TextView(this).apply {
            text = "Zablokowane przez TvLatch"
            textSize = 32f
            gravity = Gravity.CENTER
        }
        subView = TextView(this).apply {
            text = "Pakiet: $pkg"
            textSize = 18f
            gravity = Gravity.CENTER
        }
        val back = Button(this).apply {
            text = "Wroc do launchera"
            setOnClickListener {
                val home = Intent(Intent.ACTION_MAIN)
                    .addCategory(Intent.CATEGORY_HOME)
                    .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
                startActivity(home)
                finish()
            }
        }
        val layout = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            gravity = Gravity.CENTER
            setPadding(48, 48, 48, 48)
            addView(title)
            addView(subView)
            addView(back)
        }
        setContentView(layout)
    }

    /** singleTask: kolejna blokada podmienia pakiet w juz istniejacym overlayu. */
    override fun onNewIntent(intent: Intent?) {
        super.onNewIntent(intent)
        setIntent(intent)
        subView.text = "Pakiet: ${intent?.getStringExtra(EXTRA_PKG) ?: "?"}"
    }

    override fun onResume() {
        super.onResume()
        resumeCount++
        Log.i(GuardAccessibilityService.TAG, "overlay onResume #$resumeCount")
    }

    @Deprecated("back disabled on lock screen")
    override fun onBackPressed() {
        // Celowo: blokada nie znika przyciskiem Back.
    }
}
