TvLatch Guard — native .so placement.

Copy the built libraries to:
  tv-agent/app/app/src/main/jniLibs/<ABI>/libtvlatch_agent.so

Rust triplet -> Android ABI mapping:
  armv7-linux-androideabi      -> armeabi-v7a   (physical TV, Android 9)
  aarch64-linux-android        -> arm64-v8a
  x86_64-linux-android         -> x86_64        (Television_1080p emulator)

.so source:
  tv-agent/rust/target/<triplet>/debug/libtvlatch_agent.so

Example (armv7 for a physical TV):
  copy tv-agent\rust\target\armv7-linux-androideabi\debug\libtvlatch_agent.so ^
       tv-agent\app\app\src\main\jniLibs\armeabi-v7a\libtvlatch_agent.so

Gradle packs the contents of jniLibs/<ABI>/ into the APK automatically
(sourceSets main.jniLibs.srcDirs in app/build.gradle.kts).
Without the .so the app still builds, but NativeBridge throws
UnsatisfiedLinkError on System.loadLibrary("tvlatch_agent").
