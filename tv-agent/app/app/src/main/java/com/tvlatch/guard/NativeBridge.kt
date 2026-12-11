package com.tvlatch.guard

/**
 * JNI bridge do Rusta (.so buduje drugi agent).
 * Sygnatury JNI: Java_com_tvlatch_guard_NativeBridge_*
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
    external fun nativePairConsume(code: String): String
    external fun nativeRules(): String
    external fun nativeUpsertRule(ruleJson: String): String
    external fun nativeDeleteRule(pkg: String): String
}
