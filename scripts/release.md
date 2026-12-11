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
- `build-pc` (windows-latest) — `npm ci` w `pc/ui` (Striga jest vendorowana
  w `vendor/striga/`, więc `file:` zależności rozwiązują się w repo), potem
  `npm run tauri build` (Tauri 2 CLI). `bundle.active: true` z targets
  `msi` + `nsis`. Artefakt `pc-windows` zawiera:
  - `pc/ui/src-tauri/target/release/*.exe` — goły `pc.exe` (wymaga WebView2,
    obecnego w Windows 10/11),
  - `pc/ui/src-tauri/target/release/bundle/msi/*.msi` — instalator MSI (WiX),
  - `pc/ui/src-tauri/target/release/bundle/nsis/*-setup.exe` — instalator NSIS
    (`installMode: currentUser`, bez uprawnień admina).

  Tauri CLI sam dociąga narzędzia WiX/NSIS przy pierwszym buildzie, więc
  runner nie wymaga dodatkowych kroków instalacyjnych.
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

1. Otwórz draft release na GitHubie, pobierz `.exe`, `.msi`, `-setup.exe` i `.apk`.
2. Windows: zainstaluj `*-setup.exe` (NSIS) lub `*.msi` na czystym Windows,
   sprawdź start i SmartScreen (unsigned = ostrzeżenie, to normalne bez certyfikatu).
   Goły `pc.exe` można uruchomić bez instalacji, ale to tylko podgląd.
3. `.apk`: `adb install app-release-unsigned.apk` na TV/emulatorze, sprawdź start.
4. Jeśli OK: **Publish release** (przycisk na stronie draftu).

## 6. Signing (opcjonalny, później)

Buildy są **unsigned**, dopóki nie dodasz sekretów. Kroki podpisywania są w
`.github/workflows/release.yml` jako **zakomentowane** bloki: `Detect Windows
signing secret` + `Sign Windows binaries (optional)` oraz `Detect Android
signing secret` + `Sign APK (optional)`. Odkomentuj **obie** pary bloków dla
danej platformy, dodaj sekrety w Settings → Secrets and variables → Actions.
Bez sekretu detect ustawia `has=false` i krok podpisu jest pomijany (no-op).

Zakres podpisu: `pc.exe` + `bundle/msi/*.msi` + `bundle/nsis/*-setup.exe`
(Windows) oraz `app-release.apk` (Android). `.aab` nie jest podpisywany
w workflow (Play Store podpisuje sam; osobny task `bundleRelease` nadal nie
istnieje — patrz 4).

### 6a. Windows Authenticode

Sekrety: `WINDOWS_CERT_PFX_BASE64` (PFX w base64) i `WINDOWS_CERT_PASSWORD`.

**Certyfikat self-signed (tylko testy).** Najprościej przez PowerShell
(Windows 10/11):

```powershell
# (a) certyfikat code signing, 3 lata, w magazynie użytkownika
$cert = New-SelfSignedCertificate -Type CodeSigningCert -Subject "CN=TvLatch (self-signed)" `
  -CertStoreLocation Cert:\CurrentUser\My -KeyAlgorithm RSA -KeyLength 2048 `
  -HashAlgorithm SHA256 -NotAfter (Get-Date).AddYears(3)
# (b) eksport do PFX (pyta o hasło)
$pwd = Read-Host "Haslo PFX" -AsSecureString
Export-PfxCertificate -Cert $cert -FilePath .\cert.pfx -Password $pwd
```

Alternatywa przez OpenSSL (jeśli zainstalowany):

```sh
openssl req -x509 -newkey rsa:2048 -nodes -keyout key.pem -out cert.pem -days 1095 \
  -subj "/CN=TvLatch (self-signed)" -addext "keyUsage=digitalSignature" \
  -addext "extendedKeyUsage=codeSigning"
openssl pkcs12 -export -out cert.pfx -inkey key.pem -in cert.pem   # ustaw hasło
```

Usuń `key.pem` po eksporcie. Pliku `cert.pfx` **nie commituj** do repo.

**Kodowanie base64 do sekretu:**

```powershell
[Convert]::ToBase64String([IO.File]::ReadAllBytes("cert.pfx")) | Set-Clipboard
```

```sh
base64 -w0 cert.pfx                    # Linux
base64 -i cert.pfx | tr -d '\n'        # macOS
```

Wklej wynik jako sekret `WINDOWS_CERT_PFX_BASE64`, hasło jako `WINDOWS_CERT_PASSWORD`.

**Weryfikacja podpisu po buildzie** (na pobranych artefaktach):

```powershell
Get-AuthenticodeSignature .\pc.exe | Format-List Path, Status, SignerCertificate
Get-AuthenticodeSignature .\TvLatch_0.2.0_x64-setup.exe   # nazwa wg faktycznego bundla
Get-AuthenticodeSignature .\*.msi
```

Status `Valid` = podpis OK. `NotSigned` = brak podpisu (sekret pusty albo
krok pominięty). `NotTrusted` / `UnknownError` przy self-signed = podpis jest,
ale łańcuch nie jest zaufany — spodziewane. `HashMismatch` = plik zmieniony po
podpisaniu. Dodatkowo: `signtool verify /pa /v <plik>`.

Uwaga: `pc.exe` wbudowany w MSI/NSIS jest kopiowany podczas `tauri build`.
Zanim włączysz podpis w produkcji, sprawdź na realnym runie, czy wewnątrz
instalatora jest podpisany `pc.exe` (patrz komentarz KNOWN LIMITATION w yml).

### 6b. Android APK

Sekrety: `ANDROID_KEYSTORE_BASE64`, `ANDROID_KEYSTORE_PASSWORD`,
`ANDROID_KEY_ALIAS`, `ANDROID_KEY_PASSWORD`.

**Generowanie keystore** (JDK 17, `keytool` pyta o hasła i dane):

```sh
keytool -genkeypair -v -keystore tvlatch-release.jks -alias tvlatch \
  -keyalg RSA -keysize 2048 -validity 10000
```

Alias wpisz jako `ANDROID_KEY_ALIAS`. **Zachowaj keystore i hasła** — bez nich
nie wypuścisz aktualizacji, która nadpisze instalację.

**Kodowanie base64:** jak w 6a (`base64 -w0 tvlatch-release.jks` albo
`[Convert]::ToBase64String([IO.File]::ReadAllBytes("tvlatch-release.jks"))`).

**Weryfikacja podpisu** (ścieżka `apksigner` na runnerze:
`$ANDROID_HOME/build-tools/34.0.0/apksigner`; lokalnie na Windows:
`%ANDROID_HOME%\build-tools\34.0.0\apksigner.bat`):

```sh
apksigner verify --print-certs app-release.apk
```

Oczekiwane: `Verified using v2 scheme (APK Signature Scheme v2): true` oraz
DN certyfikatu z keystore. Dodatkowo `adb install app-release.apk` na TV.

### 6c. Przypomnienie: SmartScreen

Unsigned (i self-signed) build na Windows daje ostrzeżenie SmartScreen
„Windows chronił ten komputer”. **To normalne** do czasu certyfikatu z
zaufanego CA (OV/EV). Self-signed nie usuwa ostrzeżenia u innych użytkowników.
EV daje reputację od razu; OV buduje ją z czasem.

### 6d. Higiena sekretów

Nie wpisuj haseł ani wartości base64 do plików, logów, commitów ani issue.
Pliki `*.pfx`, `*.jks`, `key.pem` trzymaj poza repo.
