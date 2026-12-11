# TvLatch — kontrola rodzicielska na Android TV

TvLatch to blokady rodzicielskie na Android TV, sterowane z telefonu i z PC.
**Źródło prawdy jest na TV**: reguły, dziennik i blokada żyją w agencie na telewizorze.
Telefon i aplikacja na PC są tylko klientami jego API. PC może być wyłączony —
telefon w domowym Wi-Fi zmienia regułę, a TV egzekwuje.

Release: https://github.com/henrykbrzoska/TvLatch/releases/tag/v0.1.0

## Jak to działa (architektura)

```
Telefon (Angular PWA) --HTTP, LAN-->  Android TV (agent: Rust .so + Kotlin)
                                          SQLite, reguły, blokada
PC (Tauri + Angular)  --ten sam API-->  |
```

- **`core/`** — modele (`AppPolicy`, `Schedule`, `GlobalLock`, `Command`, `Event`)
  i funkcja „czy pakiet X jest teraz dozwolony". Linkowane do `.so` na TV.
- **`tv-agent/`** — agent na TV:
  - **Rust** (`.so`): HTTP API (axum), SQLite, ewaluacja reguł, tokeny, mDNS;
  - **Kotlin**: `MainActivity` (kod parowania, status), `GuardAccessibilityService`,
    overlay „Zablokowano" z PINem, `ForegroundService` + `BootReceiver`, Device Admin.
- **`web/`** — panel Angular (PWA) na telefon: parowanie, urządzenie, apki z blokadą
  i limitem, harmonogramy, „Zablokuj teraz", dziennik, live status.
- **`pc/`** — aplikacja Striga (Tauri + Angular) na PC: klient tego samego API TV.
  Trzyma lokalnie tylko listę sparowanych TV (adres + token + nazwa) — nie kopię reguł.

Zabezpieczenie API: parowanie kodem 6-cyfrowym z ekranu TV → token w nagłówku
`Authorization: Bearer`. Nasłuch tylko w LAN (poza domem docelowo VPN typu Tailscale).

## Status (2026-12-11, v0.1.0)

Działa lokalnie na PC (testowe API + panele) i buduje się w CI na zielono.
Release v0.1.0 zawiera **tylko `app-release-unsigned.apk`** (wydany przed
vendoringiem Strigi). Kolejne wersje publikują artefakty Windows: goły `.exe`,
instalator `.msi` oraz `*-setup.exe` (NSIS). APK jest **unsigned** — instalacja
tylko przez `adb install`, nie ze sklepu.

## Szybki start (bez telewizora — testowe API na PC)

Wymaga: Rust stable, Node.js 22+, npm.

**1. Testowe API agenta** (ten sam kod co pójdzie na TV, baza `tvlatch-test.db`):

```bat
cd E:\TvLatch
cargo run -p tvlatch-agent --bin tvlatch-agent-test
```

API słucha na http://127.0.0.1:4317 (`GET /health` bez tokenu).

**2. Panel web (telefon symulowany w przeglądarce):**

```bat
cd E:\TvLatch\web
npm install
npm run dev
```

Panel: http://127.0.0.1:4200

**3. Przepływ:** w panelu „Generuj kod (ekran TV)" → „Paruj" (token zapisuje się
w przeglądarce) → „Odśwież" w Regułach → dodaj regułę (np. `com.netflix.ninja`,
`block`) → „Usuń". Bez tokenu API zwraca `401` — panel pokazuje błąd w UI.

Adres API to stała `API_BASE` w `web/src/api.ts`; można go nadpisać bez zmiany kodu
wpisując adres prawdziwego TV w `localStorage` pod kluczem `tvlatch.apiBase`.

## Panel PC (Striga)

Biblioteki Strigi (crate'y Rust i pakiety npm `@striga/client`, `@striga/signals`)
są vendorowane w `vendor/striga/` i podpięte lokalnie (`file:` / `path =`), więc
`npm ci` i `cargo build` w `pc/` nie wymagają osobnego checkoutu.
Sam CLI `striga` (`dev`, `lint:contract`) nadal jest uruchamiany z `E:\striga`.

```bat
cd E:\TvLatch\pc
E:\striga\target\debug\striga.exe dev
```

`striga dev` stawia silnik + `ng serve` (port 4200): parowanie (token → `PairedTv`),
status live (polling `/api/live`), lock/unlock, dziennik, grant +15 minut.
Gate kontraktu: `E:\striga\target\debug\striga.exe lint:contract` z katalogu `pc/`.

Build instalatorów (lokalnie, długi): `cd pc/ui && npm run tauri build` →
`pc/ui/src-tauri/target/release/` (`pc.exe`, `bundle/msi/*.msi`, `bundle/nsis/*-setup.exe`).

## Instalacja na TV (APK z release)

1. Pobierz `app-release-unsigned.apk` z
   https://github.com/henrykbrzoska/TvLatch/releases/tag/v0.1.0.
2. Zainstaluj przez ADB (unsigned — tak ma być na tym etapie):
   `adb install app-release-unsigned.apk`.
3. Na TV otwórz aplikację — ekran pokaże 6-cyfrowy kod parowania.
4. W panelu (telefon/PWA albo PC) wskaż adres TV i sparuj kodem → token.
5. Ustaw reguły / „Zablokuj teraz". Po restarcie TV serwis i API wstają same
   (`BootReceiver` + `ForegroundService`).

## API (skrót)

- `GET /health` — czy API żyje (bez tokenu)
- `POST /api/pair/code` — generuje kod (ekran TV), `POST /api/pair { code }` → token
- `GET /api/status`, `GET /api/live` (polling) — status urządzenia
- CRUD reguł: `GET/POST /api/rules`, `GET/PUT/DELETE /api/rules/:pkg`
  (reguła: `{ package, mode: allow|block|limit, daily_minutes, schedule[] }`,
  `PUT` wymaga pola `package`)
- `POST /api/rules/:pkg/grant { minutes }` — tymczasowe zezwolenie
- `POST /api/lock { minutes }` / `DELETE /api/lock` — blokada całego TV
  (`GET /api/lock` nie istnieje)
- Wszystko poza `/health` i parowaniem: nagłówek `Authorization: Bearer <token>`

## Deweloperka

```bat
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

Plus `striga lint:contract` z `pc/` i `npm run build` w `web/` / `pc/ui/` po zmianach
we froncie. CI (`.github/workflows/ci.yml`): rust ubuntu+windows, web, pc-ui (ubuntu+windows,
`npm ci` + `npm run build`), contract (placeholder — gate kontraktu jest lokalny),
apk-debug. Akcje na Node 24 (checkout/setup-node/setup-java/upload-artifact v5).
Release: patrz `scripts/release.md` (bump 4 plików → tag `vX.Y.Z` → draft → publish
ręcznie). Szczegóły planu i decyzji: `PLAN.md`.

## Co jeszcze nie działa

- APK unsigned (instalacja tylko `adb install`); signing po dodaniu sekretów
  (`ANDROID_KEYSTORE_BASE64`, patrz `scripts/release.md`). Instalatory Windows
  (exe/msi/setup) też są unsigned, dopóki nie dodano sekretów Authenticode.
- Token `PairedTv` jawnym tekstem (jak localStorage w PWA) — do utwardzenia.
- Sterowanie poza domem (Tailscale/VPN) — na razie tylko LAN.
