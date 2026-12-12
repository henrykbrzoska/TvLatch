package com.tvlatch.guard

import android.content.Intent
import android.content.pm.PackageManager
import android.content.pm.ResolveInfo
import android.graphics.Bitmap
import android.graphics.Canvas
import android.graphics.drawable.Drawable
import android.util.Base64
import org.json.JSONArray
import org.json.JSONObject
import java.io.ByteArrayOutputStream

/** A launcher app. `tv` = visible in the TV launcher (LEANBACK); `iconPng` = PNG or null. */
data class AppEntry(
    val pkg: String,
    val label: String,
    val tv: Boolean,
    val iconPng: ByteArray?,
)

/**
 * Scans launcher apps. LEANBACK_LAUNCHER first (these are the TV apps),
 * then the regular LAUNCHER for packages without a TV entry (tv = false).
 * Result: one entry per package.
 */
object AppScanner {
    private const val ICON_PX = 128

    fun scan(pm: PackageManager): List<AppEntry> {
        val result = LinkedHashMap<String, AppEntry>()
        for (ri in query(pm, Intent.CATEGORY_LEANBACK_LAUNCHER)) {
            val pkg = ri.activityInfo.packageName
            if (!result.containsKey(pkg)) result[pkg] = toEntry(pm, ri, tv = true)
        }
        for (ri in query(pm, Intent.CATEGORY_LAUNCHER)) {
            val pkg = ri.activityInfo.packageName
            if (!result.containsKey(pkg)) result[pkg] = toEntry(pm, ri, tv = false)
        }
        return result.values.toList()
    }

    /** Serializes the list to the JSON `[{package,label,icon_base64?,tv}]` expected by `nativeSetApps`. */
    fun toJson(apps: List<AppEntry>): String {
        val arr = JSONArray()
        for (a in apps) {
            val obj = JSONObject()
            obj.put("package", a.pkg)
            obj.put("label", a.label)
            obj.put("tv", a.tv)
            a.iconPng?.let { obj.put("icon_base64", Base64.encodeToString(it, Base64.NO_WRAP)) }
            arr.put(obj)
        }
        return arr.toString()
    }

    private fun query(pm: PackageManager, category: String): List<ResolveInfo> {
        val intent = Intent(Intent.ACTION_MAIN).addCategory(category)
        return pm.queryIntentActivities(intent, 0)
    }

    private fun toEntry(pm: PackageManager, ri: ResolveInfo, tv: Boolean): AppEntry {
        val info = ri.activityInfo
        val label = ri.loadLabel(pm)?.toString()?.takeIf { it.isNotBlank() } ?: info.packageName
        // The banner (320x180) is meant for TV; fall back to the regular icon.
        val drawable: Drawable? = info.loadBanner(pm) ?: info.loadIcon(pm)
        return AppEntry(info.packageName, label, tv, drawable?.let { toPng(it) })
    }

    /** Draws the drawable into a bitmap scaled to ~ICON_PX on the longer side (aspect kept), returns PNG. */
    private fun toPng(d: Drawable): ByteArray? {
        return try {
            val iw = d.intrinsicWidth.takeIf { it > 0 } ?: ICON_PX
            val ih = d.intrinsicHeight.takeIf { it > 0 } ?: ICON_PX
            val scale = ICON_PX.toFloat() / maxOf(iw, ih)
            val w = maxOf(1, (iw * scale).toInt())
            val h = maxOf(1, (ih * scale).toInt())
            val bmp = Bitmap.createBitmap(w, h, Bitmap.Config.ARGB_8888)
            d.setBounds(0, 0, w, h)
            d.draw(Canvas(bmp))
            val out = ByteArrayOutputStream()
            bmp.compress(Bitmap.CompressFormat.PNG, 100, out)
            bmp.recycle()
            out.toByteArray()
        } catch (e: Exception) {
            null
        }
    }
}
