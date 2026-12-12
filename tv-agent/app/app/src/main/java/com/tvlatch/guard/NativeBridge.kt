package com.tvlatch.guard

/**
 * JNI bridge to the Rust agent (libtvlatch_agent.so).
 * JNI symbols: Java_com_tvlatch_guard_NativeBridge_*
 */
object NativeBridge {
    init {
        System.loadLibrary("tvlatch_agent")
    }

    external fun nativeInit(dbPath: String): String
    external fun nativeStartServer(port: Int): String
    external fun nativeEval(packageName: String, nowRfc3339: String): String
    external fun nativeNoteForeground(packageName: String, nowRfc3339: String): String
    external fun nativeStatus(): String
    external fun nativePairCode(): String
    /**
     * Spends a live pairing code.
     * `scope` is `tv` (clear the whole-TV lock) or `app` (allow `packageName` for 60 minutes).
     * Returns `{"ok":true,...}` or `{"error":"bad-code"|"unknown-code"|"used-or-expired"|...}`.
     */
    external fun nativeUnlock(code: String, packageName: String, scope: String): String
    external fun nativeRules(): String
    /** Replaces the launcher app list. JSON: `[{package,label,icon_base64?,tv}]`. */
    external fun nativeSetApps(json: String): String
    /** Passes a preview frame JPEG to Rust. Returns `{"ok":true}` or `{"error":..}`. */
    external fun nativePutFrame(data: ByteArray): String
    /** `{"wanted":true}` when someone recently requested /api/screenshot (10 s window). */
    external fun nativePreviewWanted(): String
}
