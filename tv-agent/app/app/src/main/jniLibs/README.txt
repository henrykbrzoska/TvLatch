TvLatch Guard — native .so placement (drugi agent buduje .so rownolegle).

Skopiuj zbudowane biblioteki do:
  tv-agent/app/src/main/jniLibs/<ABI>/libtvlatch_agent.so

Mapowanie triplet Rust -> ABI Android:
  armv7-linux-androideabi      -> armeabi-v7a   (fizyczny TV, Android 9)
  aarch64-linux-android        -> arm64-v8a
  x86_64-linux-android         -> x86_64        (emulator Television_1080p)

Zrodlo .so:
  tv-agent/rust/target/<triplet>/debug/libtvlatch_agent.so

Przyklad (armv7 na fizyczny TV):
  copy tv-agent\rust\target\armv7-linux-androideabi\debug\libtvlatch_agent.so ^
       tv-agent\app\src\main\jniLibs\armeabi-v7a\libtvlatch_agent.so

Gradle pakuje zawartosc jniLibs/<ABI>/ do APK automatycznie
(sourceSets main.jniLibs.srcDirs w app/build.gradle.kts).
Bez .so aplikacja zbuduje sie, ale NativeBridge rzuci
UnsatisfiedLinkError przy System.loadLibrary("tvlatch_agent").
