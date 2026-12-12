# TvLatch Remote (mobile)

Flutter client (Android + iOS, package `com.tvlatch.remote`) for the TvLatch
TV agent HTTP API. See `../AGENTS.md` §4 for environment notes and pitfalls.

```powershell
$env:Path='E:\flutter-sdk\flutter\bin;'+$env:Path
E:\flutter-sdk\flutter\bin\cache\dart-sdk\bin\dart.exe analyze lib   # expect: No issues found!
flutter build apk --debug
flutter build apk --release   # CI release job; unsigned app-release.apk
adb install -r build\app\outputs\flutter-apk\app-debug.apk
adb shell am start -n com.tvlatch.remote/.MainActivity
```

- Always import `package:material_ui/material_ui.dart`, never `package:flutter/material.dart`.
- Screens live in `lib/src/screens/`, the API client in `lib/src/api_client.dart`,
  session state (Riverpod) in `lib/src/session.dart`, LAN discovery in
  `lib/src/subnet_scan.dart`.
