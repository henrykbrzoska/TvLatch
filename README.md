# TvLatch — parental control for Android TV

TvLatch adds parental controls to Android TV, managed from a phone and a PC.
**The TV is the source of truth**: rules, the event log and the lock live in the
agent running on the TV. The phone and PC apps are just clients of its API, so the
PC can be off — a phone on the home Wi-Fi changes a rule and the TV enforces it.

Latest release tag: https://github.com/henrykbrzoska/TvLatch/releases/tag/v0.3.0

## Architecture

```
Phone (Flutter: mobile/) --HTTP, LAN-->  Android TV (agent: Rust .so + Kotlin)
PC (Tauri + Angular: pc/) --same API-->    SQLite, rules, lock
Web panel (Angular PWA: web/) --same API--^
```

- **`core/`** — models (`AppPolicy`, `Schedule`, `GlobalLock`, `Command`, `Event`)
  and the "is package X allowed right now" function. Linked into the TV `.so`.
- **`tv-agent/`** — the TV agent:
  - **Rust** (`.so`): HTTP API (axum, port 4317), SQLite, rule evaluation, tokens;
  - **Kotlin** (`com.tvlatch.guard`): `MainActivity` (pairing code + QR, status),
    `GuardAccessibilityService`, `LockOverlayActivity` ("Blocked" screen),
    `GuardService` (foreground service, mDNS `_tvlatch._tcp`) + `BootReceiver`,
    screen capture for the live preview.
- **`mobile/`** — Flutter app (Android + iOS, `com.tvlatch.remote`): pairing
  (QR / code / LAN scan), status, apps, schedules, log, settings.
- **`web/`** — Angular PWA panel; the functional reference for all clients.
- **`pc/`** — Striga app (Tauri + Angular) for the PC. Stores only the list of
  paired TVs (address + token + name), never a copy of the rules.

API security: pairing with a 6-digit code shown on the TV → token sent as
`Authorization: Bearer`. LAN only (remote access is planned via a VPN such as Tailscale).

## Status (v0.3.0)

Works locally (test API + panels). CI builds Rust, web, the PC UI, the TV debug
APK and the phone debug APK. A release tag builds the Windows installers, the
unsigned TV release APK and the unsigned phone release APK. Install APKs with
`adb install`, not from a store.

On the TV lock screen a parent types the 6-digit pairing code. **Unlock TV**
clears the whole-TV lock. **Unlock this app** allows that package for 60 minutes
and does not clear a whole-TV lock. The same code is single-use and lasts 5
minutes. While a lock is active, the phone and Windows status screens hide
"Lock now" and show the current lock plus **Status check**. Clearing the lock
from a client dismisses the TV overlay once the blocked package is allowed again.

## Quick start (no TV — test API on the PC)

Requires: Rust stable, Node.js 22+, npm.

**1. Test agent API** (same code as on the TV, database `tvlatch-test.db`):

```bat
cd E:\TvLatch
cargo run -p tvlatch-agent --bin tvlatch-agent-test
```

The API listens on http://127.0.0.1:4317 (`GET /health` needs no token).

**2. Web panel (simulated phone in the browser):**

```bat
cd E:\TvLatch\web
npm install
npm run dev
```

Panel: http://127.0.0.1:4200. Enter the API address in the header field
(stored in `localStorage` under `tvlatch.apiBase`), generate a pairing code on the
Pairing page, pair, then manage apps, schedules, the lock and the log. Without a
token the API returns `401` and the panel shows the error.

## PC panel (Striga)

Striga libraries (Rust crates and the npm packages `@striga/client`,
`@striga/signals`) are vendored in `vendor/striga/` and referenced locally
(`file:` / `path =`), so `npm ci` and `cargo build` in `pc/` need no separate
checkout. The `striga` CLI itself (`dev`, `lint:contract`) still runs from `E:\striga`.

```bat
cd E:\TvLatch\pc
E:\striga\target\debug\striga.exe dev
```

`striga dev` starts the engine + `ng serve` (port 4200). Contract gate:
`E:\striga\target\debug\striga.exe lint:contract` from `pc/`.

Installer build (local, slow): `cd pc/ui && npm run tauri build` →
`pc/ui/src-tauri/target/release/` (`pc.exe`, `bundle/msi/*.msi`, `bundle/nsis/*-setup.exe`).

## Installing on the TV

1. Download `app-release-unsigned.apk` from the Releases page.
2. Install it via ADB (unsigned on purpose at this stage):
   `adb install app-release-unsigned.apk`.
3. Open the app on the TV — it shows a 6-digit pairing code and a QR code.
4. In a client (phone, web or PC) scan the QR or enter the TV address and code → token.
5. Set rules / "Lock now". After a TV reboot the service and API start on their own
   (`BootReceiver` + foreground service).

## API (summary)

Full contract: `AGENTS.md` §2, types in `web/src/api-types.ts` and `core/src/model.rs`.

- `GET /health` — liveness (no token)
- `POST /api/pair/code` — generate a code (TV screen), `POST /api/pair { code }` → token
- `GET /api/status`, `GET /api/live` (polling), `GET /api/screenshot`
- `GET /api/packages`, `GET /api/apps` (+ `/api/apps/:pkg/icon`)
- Rules: `GET/POST /api/rules`, `GET/PUT/DELETE /api/rules/:pkg`
  (rule: `{ package, mode: allow|block|limit, daily_minutes, schedule[] }`)
- `POST /api/rules/:pkg/grant { minutes }` — temporary extra time
- `POST /api/lock { minutes }` / `DELETE /api/lock` — lock the whole TV
- `GET /api/events?limit=` — event log, newest first
- Everything except `/health` and pairing requires `Authorization: Bearer <token>`

## Development

```bat
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

Plus `striga lint:contract` from `pc/`, `npm run build` in `web/` / `pc/ui/`, and
`dart analyze lib` + `flutter build apk --debug` in `mobile/` after client changes.
CI (`.github/workflows/ci.yml`): rust (ubuntu + windows), web, pc-ui, contract
(placeholder — the contract gate is local), apk-debug.
Releases: see `scripts/release.md`. Plan and decisions: `PLAN.md`.

## Known gaps

- APK and Windows installers are unsigned until signing secrets are added
  (see `scripts/release.md` §6).
- The `PairedTv` token is stored in plain text (like `localStorage` in the PWA).
- No Device Admin (the app can be uninstalled). The TV lock screen accepts the pairing code, not a separate parent PIN.
- LAN only — no remote control from outside the home yet.
