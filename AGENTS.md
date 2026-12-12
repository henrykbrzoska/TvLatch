# AGENTS.md — TvLatch

Instructions for agents (and humans) working in this repo. Source of truth: the code + this file.

## 1. What TvLatch is

Parental control for Android TV. **The TV agent is the source of truth** —
rules, the event log and the lock live there. Everything else is a client of its HTTP API.

```
Phone (Flutter: mobile/) ──HTTP, LAN──▶ Android TV (agent: Rust .so + Kotlin)
PC (Tauri+Angular: pc/) ──same API──▶     SQLite, rules, lock
```

- `core/` — models (`AppPolicy`, `Schedule`, `GlobalLock`, `Command`, `Event`)
  + the "is package X allowed right now" function. Linked into the TV `.so`.
- `tv-agent/rust` — HTTP API (axum, port **4317**), SQLite, rule evaluation,
  tokens, screenshot buffer. Built as a `cdylib` (.so) loaded by the APK.
- `tv-agent/app` — Kotlin/Leanback APK (`applicationId com.tvlatch.guard`):
  `MainActivity` (pairing code + QR, status), `GuardAccessibilityService`,
  `LockOverlayActivity` (blocked screen; pairing code unlocks the TV or one app
  for 60 minutes via `nativeUnlock`), `GuardService` (foreground service,
  mDNS `_tvlatch._tcp`) + `BootReceiver`, `CaptureService` (live preview).
- `web/` — Angular 22 + Material 3 panel (PWA): **the functional reference**
  for clients (pairing, apps, schedules, log, live).
- `pc/` — Striga app (Tauri + Angular): a client of the same TV API.
  Locally it stores only the list of paired TVs (address + token + name).
- `mobile/` — Flutter app (Android + iOS, package `com.tvlatch.remote`).
- `scripts/`, `vendor/`, `android-ndk-r30/` — helper docs, vendored Striga, NDK.

## 2. TV agent API contract (`http://<TV_IP>:4317`)

- `GET /health` → `{status, service:'tvlatch', api:1, ver}` (public)
- `POST /api/pair/code` → `{code, expires_at}` (public; code for the TV screen)
- `POST /api/pair {code}` → `{token}`; errors: `404` unknown, `410` used/expired
- `GET /api/status` (Bearer) → `{locked, lock_until, foreground:{package,since}|null, heartbeat}`
- `GET /api/live` (Bearer) → status + `{guard_uptime, a11y, capture:'active'|'warming-up'|'no-consent'|absent}`
- `GET /api/screenshot` (Bearer) → JPEG; `503 {reason:'no-consent'|'warming-up'}`
- `GET /api/packages` (Bearer) → `string[]`
- `GET /api/apps` (Bearer) → `[{package,label,tv,icon:'/api/apps/<pkg>/icon'|null}]`; icon → PNG
- `GET+POST /api/rules` (Bearer) ↔ `AppPolicy`; `GET+PUT+DELETE /api/rules/:package`
- `POST /api/rules/:package/grant {minutes:1..1440}` → `{package,day,granted_minutes}`
- `POST /api/lock {minutes:1..10080}` → `{locked,lock_until}`; `DELETE /api/lock` → 204
- `GET /api/events?limit=` (Bearer, default 50, max 500) → `[{ts,package,verdict,reason}]`, newest first
- `401` on a bad/missing token; unknown `/api/*` → `404`. Client timeouts: ~8 s.
- TV QR code: `{"v":1,"url":"http://IP:4317","code":"123456"}`.
- A pairing code is single-use and valid for 5 minutes.

Type details: `web/src/api-types.ts` (TS) and `core/src/model.rs` (Rust).
Do not change endpoint semantics without updating **all** clients
(web + pc + mobile) and `core`.

## 3. Local environment (Windows, this host)

- Repo: `E:\TvLatch`. The `bash` tool = `cmd /C` — **cmd/PowerShell syntax**,
  no `tail/head/grep/|`. Use the native file tools (`read_file`, `grep`, `glob`),
  not `cat`.
- Flutter SDK: `E:\flutter-sdk\flutter` (3.50.x). PATH in PowerShell:
  `$env:Path='E:\flutter-sdk\flutter\bin;'+$env:Path`.
- Android SDK: `%LOCALAPPDATA%\Android\Sdk` (platforms 34, 37.0; build-tools
  34.0.0, 36.0.0). ADB: `%LOCALAPPDATA%\Android\Sdk\platform-tools\adb.exe`.
- Java: `C:\tools\jdk-25.0.5.1+2`. Android SDK licenses accepted.
- Git: use the short path `C:\PROGRA~1\Git\mingw64\bin\git.exe` (the long path breaks in `cmd`).
- iOS: no macOS/Xcode — only keep `Info.plist` valid, no builds.

## 4. Mobile (Flutter) — hard-won lessons

- **Import `package:material_ui/material_ui.dart`, NEVER `package:flutter/material.dart`.**
  In Flutter 3.50 the old import is a deprecated shim **without localizations** —
  every `TextField` ends in a red "No MaterialLocalizations found" screen.
  `dart analyze` reports it as `deprecated_member_use` — treat it as an error.
- `mobile/android/gradle.properties` must contain
  `kotlin.incremental=false` + `kotlin.incremental.useClasspathSnapshot=false`
  (project on `E:`, pub-cache on `C:` — otherwise `mobile_scanner:compileDebugKotlin`
  fails with "Could not close incremental caches").
- The `flutter` wrapper can hang in this shell. Reliable analysis:
  `E:\flutter-sdk\flutter\bin\cache\dart-sdk\bin\dart.exe analyze lib`
  (expected: `No issues found!`).
- Build: `flutter build apk --debug` (foreground, or background with a log in
  `%TEMP%`; the first build takes several minutes — NDK/Gradle).
- Installing on a connected phone:
  `adb devices -l` → state `unauthorized` = "Allow USB debugging?" prompt on
  the phone → `adb install -r <apk>` → `adb shell am start -n com.tvlatch.remote/.MainActivity`.
- Phone screenshot (NOT via `exec-out` + `>` in PowerShell — corrupts the binary):
  `adb shell screencap -p /sdcard/screen.png` + `adb pull ...`.
- `MobileScanner.onDetect` fires many times per second — guard any `Navigator.pop`
  so it runs once (otherwise the navigator empties and the screen goes black).
- Android permissions: CAMERA, INTERNET, ACCESS_NETWORK_STATE,
  ACCESS_WIFI_STATE, CHANGE_WIFI_MULTICAST_STATE, `usesCleartextTraffic=true`
  (the agent is plain `http://` on the LAN). iOS: `NSCameraUsageDescription` +
  `NSLocalNetworkUsageDescription` + `NSAllowsLocalNetworking`.
- State: Riverpod (`sessionProvider` / `apiClientProvider` / `unauthorizedProvider`).
  Token in `flutter_secure_storage` (key `tvlatch.token`), address + history
  in `shared_preferences` (`tvlatch.apiBase`, `tvlatch.history`).
- UI in English, Material 3 dark (primary azure `#8AB4F8`), 5 tabs:
  Status / Apps / Schedules / Log / Settings; Pairing is the start screen when
  `!paired`. Every `401` → `unauthorizedProvider=true` → "Session expired"
  dialog + redirect to Pairing.

## 5. Other components

- Rust (`core/`, `tv-agent/rust`): `cargo fmt --all --check`, `cargo clippy
  --workspace --all-targets -- -D warnings`, `cargo build --workspace`,
  `cargo test --workspace` (root workspace = core + tv-agent/rust;
  `pc/ui/src-tauri` is excluded).
- TV `.so`: after changing `tv-agent/rust`, rebuild for arm64-v8a, armeabi-v7a
  and x86_64 into `tv-agent/app/app/src/main/jniLibs/`.
- Web: `npm ci` + `npm run build` in `web/` (Node 22). PWA, Angular 22 + M3.
- TV APK: `./gradlew assembleDebug` in `tv-agent/app`. The APK is **unsigned** —
  install only via `adb install`, not from a store.
- CI (`.github/workflows/ci.yml`): rust (fmt+clippy+build+test, linux+windows),
  web, pc-ui, apk-debug. `contract` is a placeholder (real gate:
  `striga lint:contract` locally in `pc/`).

## 6. Working rules

- Don't touch directories outside the task. `core/`, `pc/`, `tv-agent/`, `web/` are
  read-only unless the task explicitly concerns them.
- Don't change the API contract one-sidedly (see §2).
- Don't commit, tag or touch the release workflow without an explicit request.
- Verify after every change: analyzer + build of the affected component
  (Flutter: `dart analyze` + `flutter build apk --debug`; Rust: fmt+clippy+test;
  web/pc-ui: `npm run build`). "The code looks fine" is not enough.
- The project language is English: docs, comments, logs. UI text is
  localized (see §7 i18n) with English as source + fallback.
  Network/API errors must be readable for a parent (empty state + "Retry"),
  never raw exceptions.
- `mobile/build/`, `phone_screen*.png` screenshots and `%TEMP%` logs never go into the repo.

## 7. i18n (12 locales: en pl es de fr pt it uk zh ja ko hi)

- English is the source language and the fallback for every missing key.
  Picker labels are never translated: English, Polski, Español, Deutsch,
  Français, Português (pt-BR wording), Italiano, Українська, 中文, 日本語,
  한국어, हिन्दी.
- Dictionaries: `mobile/lib/l10n/app_<code>.arb` (gen-l10n, `l10n.yaml`,
  `generate: true` in pubspec) · `web/src/i18n/<code>.json` (signal-based
  `I18nService` + `t` pipe, `Intl.PluralRules`) · `pc/ui` same pattern as web
  · `tv-agent/app/src/main/res/values[-<code>]/strings.xml` (TV follows the
  system language, no picker).
- Choice is saved as `tvlatch.locale` (`shared_preferences` on mobile,
  `localStorage` on web/pc) and applies instantly, no restart/reload.
- Adding a key: add it to the English file first, then to all 11 others.
- Parity: `dart tool/check_arb_parity.dart` (run in `mobile/`, 139 keys),
  `node check-i18n.js` (run in `web/`, 154 keys). Every locale must have
  exactly the same keys as English — no missing, extra or empty values.
- Never translated: package names, `TvLatch`, URLs, `http://IP:4317`, code
  identifiers, API machine values (map `verdict`/`reason`/`capture`/HTTP codes
  to translated text in the client; show unknown values as-is).
