# Release runbook

How to ship a new TvLatch version: bump 4 files, tag, and the workflow builds the
artifacts and creates a **draft** release. Publish manually after testing the artifacts.

## 1. Version bump (4 files, all must match)

Assume version `X.Y.Z` (e.g. `0.2.0`):

| # | File | Field |
|---|------|-------|
| 1 | `pc/ui/package.json` | `"version": "X.Y.Z"` |
| 2 | `pc/ui/src-tauri/tauri.conf.json` | `"version": "X.Y.Z"` |
| 3 | `pc/ui/src-tauri/Cargo.toml` | `version = "X.Y.Z"` under `[package]` |
| 4 | `tv-agent/app/app/build.gradle.kts` | `versionName = "X.Y.Z"` |

Bump `versionCode` in `build.gradle.kts` by +1 on every release (independent of
the version name — Android requires it to increase).

## 2. Tag + push

```sh
git add pc/ui/package.json pc/ui/src-tauri/tauri.conf.json pc/ui/src-tauri/Cargo.toml tv-agent/app/app/build.gradle.kts
git commit -m "chore: bump version to X.Y.Z"
git tag vX.Y.Z
git push origin main vX.Y.Z
```

Workflow trigger: pushing a `v*.*.*` or `*.*.*` tag (e.g. `v0.2.0` or `0.2.0`).
Version = tag **without** the `v` prefix. If any of the 4 files has a different
version, the `preflight` job fails with `exit 1` — fix it, push, move the tag:

```sh
git tag -d vX.Y.Z && git tag vX.Y.Z && git push origin :vX.Y.Z vX.Y.Z --force
```

## 3. Manual run (workflow_dispatch)

Actions → `release` → Run workflow:

- `draft` (default `true`) — whether to create the release as a draft.
- `tag` (optional) — e.g. `v0.2.0`; empty = current ref.
- If the given tag **already exists** on origin (`git ls-remote`), the job sets
  `skip=true` and the builds do not run.

## 4. What the workflow builds

- `preflight` (ubuntu) — checks the 5 versions against the tag; outputs
  `sha/tag/version/draft/skip`.
- `build-pc` (windows-latest) — `npm ci` in `pc/ui` (Striga is vendored in
  `vendor/striga/`, so the `file:` dependencies resolve inside the repo), then
  `npm run tauri build` (Tauri 2 CLI) with `bundle.active: true` and targets
  `msi` + `nsis`. The `pc-windows` artifact contains:
  - `pc/ui/src-tauri/target/release/*.exe` — bare `pc.exe` (needs WebView2,
    present on Windows 10/11),
  - `pc/ui/src-tauri/target/release/bundle/msi/*.msi` — MSI installer (WiX),
  - `pc/ui/src-tauri/target/release/bundle/nsis/*-setup.exe` — NSIS installer
    (`installMode: currentUser`, no admin rights).

  The Tauri CLI downloads WiX/NSIS on the first build, so the runner needs no
  extra install steps.
- `build-apk` (ubuntu-latest) — Java 17 + Android SDK,
  `./gradlew assembleRelease` in `tv-agent/app` (**unsigned**). Artifacts
  `tv-apk` (`.apk`, required) + `tv-aab` (`.aab`, `if-no-files-found: warn`).
  `assembleRelease` does **not** produce an `.aab`, so an empty `tv-aab` is
  expected. An `.aab` appears only after adding a `./gradlew bundleRelease` step.
  Minification is off (`isMinifyEnabled = false`); `proguard-rules.pro` exists
  (empty) for when it gets enabled.
- `build-phone` (ubuntu-latest) — Flutter stable, `flutter build apk --release`
  in `mobile/`. Artifact `phone-apk` is `app-release.apk` (**unsigned**).
- `release` — downloads the artifacts into `dist/` and creates the release
  (`softprops/action-gh-release@v2`, `draft=<input>`, name `v<version>`).

No GPG and no Tauri updater signatures (`.sig` / `latest.json`) — plain binaries only.

## 5. Test the artifacts → publish

1. Open the draft release on GitHub, download `.exe`, `.msi`, `-setup.exe` and `.apk`.
2. Windows: install `*-setup.exe` (NSIS) or `*.msi` on a clean Windows, check
   startup and SmartScreen (unsigned = warning, normal without a certificate).
   The bare `pc.exe` runs without installing, but only as a preview.
3. `.apk`: `adb install app-release-unsigned.apk` on a TV/emulator, check startup.
4. If OK: **Publish release** (button on the draft page).

## 6. Signing (optional, later)

Builds are **unsigned** until you add secrets. The signing steps are in
`.github/workflows/release.yml` as **commented-out** blocks: `Detect Windows
signing secret` + `Sign Windows binaries (optional)` and `Detect Android
signing secret` + `Sign APK (optional)`. Uncomment **both** blocks for a
platform and add the secrets under Settings → Secrets and variables → Actions.
Without a secret, detect sets `has=false` and the signing step is skipped (no-op).

Signing scope: `pc.exe` + `bundle/msi/*.msi` + `bundle/nsis/*-setup.exe`
(Windows) and `app-release.apk` (Android). The `.aab` is not signed by the
workflow (the Play Store signs it; `bundleRelease` is not configured — see 4).

### 6a. Windows Authenticode

Secrets: `WINDOWS_CERT_PFX_BASE64` (PFX in base64) and `WINDOWS_CERT_PASSWORD`.

**Self-signed certificate (testing only).** Easiest via PowerShell (Windows 10/11):

```powershell
# (a) code signing certificate, 3 years, in the user store
$cert = New-SelfSignedCertificate -Type CodeSigningCert -Subject "CN=TvLatch (self-signed)" `
  -CertStoreLocation Cert:\CurrentUser\My -KeyAlgorithm RSA -KeyLength 2048 `
  -HashAlgorithm SHA256 -NotAfter (Get-Date).AddYears(3)
# (b) export to PFX (prompts for a password)
$pwd = Read-Host "PFX password" -AsSecureString
Export-PfxCertificate -Cert $cert -FilePath .\cert.pfx -Password $pwd
```

Alternative via OpenSSL (if installed):

```sh
openssl req -x509 -newkey rsa:2048 -nodes -keyout key.pem -out cert.pem -days 1095 \
  -subj "/CN=TvLatch (self-signed)" -addext "keyUsage=digitalSignature" \
  -addext "extendedKeyUsage=codeSigning"
openssl pkcs12 -export -out cert.pfx -inkey key.pem -in cert.pem   # set a password
```

Delete `key.pem` after exporting. **Never commit** `cert.pfx`.

**Base64-encode for the secret:**

```powershell
[Convert]::ToBase64String([IO.File]::ReadAllBytes("cert.pfx")) | Set-Clipboard
```

```sh
base64 -w0 cert.pfx                    # Linux
base64 -i cert.pfx | tr -d '\n'        # macOS
```

Paste the result as `WINDOWS_CERT_PFX_BASE64` and the password as `WINDOWS_CERT_PASSWORD`.

**Verify the signature after the build** (on the downloaded artifacts):

```powershell
Get-AuthenticodeSignature .\pc.exe | Format-List Path, Status, SignerCertificate
Get-AuthenticodeSignature .\TvLatch_0.2.0_x64-setup.exe   # actual bundle name may differ
Get-AuthenticodeSignature .\*.msi
```

`Valid` = signature OK. `NotSigned` = no signature (empty secret or skipped
step). `NotTrusted` / `UnknownError` with self-signed = signed, but the chain
is not trusted — expected. `HashMismatch` = file changed after signing.
Also: `signtool verify /pa /v <file>`.

Note: `pc.exe` is copied into the MSI/NSIS during `tauri build`. Before enabling
signing in production, check on a real run whether the `pc.exe` inside the
installer is signed (see the KNOWN LIMITATION comment in the yml).

### 6b. Android APK

Secrets: `ANDROID_KEYSTORE_BASE64`, `ANDROID_KEYSTORE_PASSWORD`,
`ANDROID_KEY_ALIAS`, `ANDROID_KEY_PASSWORD`.

**Generate a keystore** (JDK 17, `keytool` prompts for passwords and details):

```sh
keytool -genkeypair -v -keystore tvlatch-release.jks -alias tvlatch \
  -keyalg RSA -keysize 2048 -validity 10000
```

Use the alias as `ANDROID_KEY_ALIAS`. **Keep the keystore and passwords** —
without them you cannot ship an update that replaces the installed app.

**Base64:** as in 6a (`base64 -w0 tvlatch-release.jks` or
`[Convert]::ToBase64String([IO.File]::ReadAllBytes("tvlatch-release.jks"))`).

**Verify the signature** (`apksigner` on the runner:
`$ANDROID_HOME/build-tools/34.0.0/apksigner`; locally on Windows:
`%ANDROID_HOME%\build-tools\34.0.0\apksigner.bat`):

```sh
apksigner verify --print-certs app-release.apk
```

Expected: `Verified using v2 scheme (APK Signature Scheme v2): true` and the
certificate DN from the keystore. Also `adb install app-release.apk` on the TV.

### 6c. Reminder: SmartScreen

Unsigned (and self-signed) Windows builds trigger the SmartScreen warning
"Windows protected your PC". **This is normal** until you have a certificate
from a trusted CA (OV/EV). Self-signed does not remove the warning for other
users. EV gets reputation immediately; OV builds it over time.

### 6d. Secret hygiene

Never put passwords or base64 values in files, logs, commits or issues.
Keep `*.pfx`, `*.jks`, `key.pem` outside the repo.
