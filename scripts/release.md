# Release runbook

Jak wypuścić nową wersję TvLatch: podbijasz 4 pliki, tagujesz, workflow
buduje artefakty i zakłada **draft** release. Publikujesz ręcznie po
przetestowaniu artefaktów.

## 1. Bump wersji (4 pliki, wszystkie muszą być równe)

Załóżmy wersja `X.Y.Z` (np. `0.2.0`):

| # | Plik | Pole |
|---|------|------|
| 1 | `pc/ui/package.json` | `"version": "X.Y.Z"` |
| 2 | `pc/ui/src-tauri/tauri.conf.json` | `"version": "X.Y.Z"` |
| 3 | `pc/ui/src-tauri/Cargo.toml` | `version = "X.Y.Z"` pod `[package]` |
| 4 | `tv-agent/app/app/build.gradle.kts` | `versionName = "X.Y.Z"` |

`versionCode` w `build.gradle.kts` podbij o +1 przy każdym releasie
(niezależnie od nazwy wersji — Play Store / instalator wymaga rosnącego).

## 2. Tag + push

```sh
git add pc/ui/package.json pc/ui/src-tauri/tauri.conf.json pc/ui/src-tauri/Cargo.toml tv-agent/app/app/build.gradle.kts
git commit -m "chore: bump version to X.Y.Z"
git tag vX.Y.Z
git push origin main vX.Y.Z
```

Trigger workflow: push tagu `v*.*.*` lub `*.*.*` (np. `v0.2.0` albo `0.2.0`).
Wersja = tag **bez** prefixu `v`. Jeśli któryś z 4 plików ma inną wersję,
job `preflight` failuje z `exit 1` — popraw, dopushuj, przesuń tag:

```sh
git tag -d vX.Y.Z && git tag vX.Y.Z && git push origin :vX.Y.Z vX.Y.Z --force
```

## 3. Ręczne odpalenie (workflow_dispatch)

Actions → `release` → Run workflow:

- `draft` (default `true`) — czy release ma powstać jako draft.
- `tag` (opcjonalny) — np. `v0.2.0`; pusty = aktualny ref.
- Jeśli podany tag **już istnieje** na origin (`git ls-remote`), job ustawia
  `skip=true` i buildy się nie odpalają.

## 4. Co buduje workflow

- `preflight` (ubuntu) — spójność 4 wersji z tagiem; outputs
  `sha/tag/version/draft/skip`.
- `build-pc` (windows-latest) — `npm ci` w `pc/ui`, potem `npm run tauri build`
  (Tauri 2 CLI). Artefakt `pc-windows`: `target/release/*.exe` +
  `target/release/bundle/**/*` (msi/nsis, wildcards).
  **Uwaga:** w `pc/ui/src-tauri/tauri.conf.json` jest obecnie
  `"bundle": { "active": false }`, więc **DOPÓKI `active:false` artefaktem
  jest samo `.exe`** — wildcard `bundle/**/*` nic nie znajdzie. Instalatory
  msi/nsis powstaną dopiero po ustawieniu `"active": true` + dodaniu
  `targets` (np. `"msi"`, `"nsis"`) + kompletu ikon + WiX Toolset / NSIS
  na runnerze (akcje `tauri-apps/tauri-action` instalują je automatycznie
  albo trzeba dodać krok instalacyjny).
- `build-apk` (ubuntu-latest) — Java 17 + Android SDK,
  `./gradlew assembleRelease` w `tv-agent/app` (**unsigned**). Artefakt
  `tv-apk` (`.apk`, required) + `tv-aab` (`.aab`, `if-no-files-found: warn`).
  **Uwaga:** `assembleRelease` **NIE tworzy `.aab`** — upload `tv-aab` ma
  `if-no-files-found: warn`, więc pusty artefakt to stan oczekiwany, nie błąd.
  Plik `.aab` powstanie dopiero po dodaniu kroku `./gradlew bundleRelease`
  (osobny task obok `assembleRelease`).
- `release` — ściąga artefakty do `dist/`, zakłada release
  (`softprops/action-gh-release@v2`, `draft=<input>`, nazwa `v<version>`).

Bez GPG i bez podpisów updatera Tauri (`.sig` / `latest.json`) — same binarki.

## 4a. Brakujący proguard-rules.pro

`tv-agent/app/app/build.gradle.kts` (blok `release`) referencjonuje plik
`proguard-rules.pro`, ale plik `tv-agent/app/app/proguard-rules.pro`
**nie istnieje** w repo (stan na 2026-12-11). Przy `isMinifyEnabled = false`
Gradle go obecnie ignoruje, ale po włączeniu minifikacji (`true`) build
padnie. Przed pierwszym `assembleRelease` z minifikacją: **albo** utwórz
pusty `tv-agent/app/app/proguard-rules.pro`, **albo** usuń referencję
`proguardFiles(...)` z `build.gradle.kts`.

## 5. Test artefaktów → publish

1. Otwórz draft release na GitHubie, pobierz `.exe` i `.apk`.
2. `.exe`: zainstaluj/uruchom na czystym Windows, sprawdź SmartScreen
   (unsigned = ostrzeżenie, to normalne bez certyfikatu).
3. `.apk`: `adb install app-release.apk` na TV/emulatorze, sprawdź start.
4. Jeśli OK: **Publish release** (przycisk na stronie draftu).

## 6. Signing (opcjonalny, później)

Buildy są **unsigned**, dopóki nie dodasz sekretów. Kod w workflow jest już
przygotowany (zakomentowane kroki) — wystarczy odkomentować i dodać sekrety
w Settings → Secrets and variables → Actions:

**Windows Authenticode:**

| Sekret | Zawartość |
|--------|-----------|
| `WINDOWS_CERT_PFX_BASE64` | certyfikat `.pfx` zakodowany base64 |
| `WINDOWS_CERT_PASSWORD` | hasło do PFX |

```sh
base64 -w0 cert.pfx   # Linux; na Windows: [Convert]::ToBase64String([IO.File]::ReadAllBytes("cert.pfx"))
```

Krok dekoduje PFX do `$RUNNER_TEMP` i podpisuje `.exe` + `.msi` przez
`signtool` (timestamp DigiCert). Bez sekretu krok się pomija.

**Android APK:**

| Sekret | Zawartość |
|--------|-----------|
| `ANDROID_KEYSTORE_BASE64` | keystore `.jks` zakodowany base64 |
| `ANDROID_KEYSTORE_PASSWORD` | hasło keystore |
| `ANDROID_KEY_ALIAS` | alias klucza |
| `ANDROID_KEY_PASSWORD` | hasło klucza |

Krok dekoduje keystore i podpisuje APK przez `apksigner`. Bez sekretu krok
się pomija (APK unsigned — instalacja tylko przez `adb install`, nie przez
Play Store).
