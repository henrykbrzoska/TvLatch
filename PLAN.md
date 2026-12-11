# TvLatch – parental control na Android TV (Striga + Angular)

## Context

Aplikacja do blokad rodzicielskich na Android TV, sterowana z telefonu i z PC. Telefon ma działać, gdy komputer jest wyłączony. Jeśli da się to zrobić stabilnie, także wybrane funkcje wewnątrz aplikacji (np. Netflix) — heurystycznie, jako etap późniejszy.

Decyzje:

- **Źródło prawdy jest na TV.** Reguły, dziennik i blokada żyją w agencie. PC może być wyłączony.
- Agent na TV **wystawia API w LAN** (HTTP + WebSocket) z procesu pierwszoplanowego. Telefon i aplikacja Striga na PC są klientami.
- **Striga** (`E:\striga`) to framework: Rust + Tauri 2.12 + Angular 22.3. Panel na PC to aplikacja Striga, klient API telewizora (nie hub i nie jedyna baza). Scaffolding w etapie 6 przez `striga new pc` (szablon `solo` — jedyny działający; `pipeline`/`team` są odmawiane, bo wymagają nieistniejącego `striga-server`, a nam i tak nie są potrzebne: serwerem jest TV).
- **Wersje frontu z matrycy Strigi** (`docs/00-stack.md` w `E:\striga`): Angular 22.3, TypeScript `~6.0` (nie 7), Tauri 2.12. Szkielet `web/` z etapu 1 (Angular 20.3 / TS 5.9) wyrównać do matrycy najpóźniej w etapie 5, żeby ekrany PWA były przenoszalne 1:1 do aplikacji Striga.
- Telefon: ten sam Angular jako PWA, otwierany na adres TV w LAN (albo serwowany przez agenta jako pliki statyczne).
- Egzekucja: logika w Rust (NDK, `.so`) plus cienki Kotlin (Accessibility, overlay, Device Admin, foreground service). Czysto-rustowy `AccessibilityService` nie istnieje.
- Poza domem (etap późniejszy): Tailscale albo inny VPN na telefonie i TV. Portu API nie wystawiamy na internet.
- Zakres: blokada całego TV + timer, blokada wybranych aplikacji, limity czasu i harmonogramy. Funkcje wewnątrz apek — etap późniejszy.

## Dlaczego API na TV

Wcześniejszy układ (hub na PC, agent tylko wychodzący) wymaga włączonego komputera do każdej zmiany reguły. To odpada.

API na TV działa, bo:

- Jedna baza (SQLite w apce) i egzekucja są w tym samym procesie. Brak rozjazdu PC/TV.
- Telefon w domowym Wi-Fi woła TV bezpośrednio.
- Foreground service i tak jest potrzebny do blokady i do życia po uśpieniu; ten sam proces nasłuchuje.
- Po restarcie TV `BootReceiver` wstaje serwis, reguły są już lokalnie, blokada działa zanim ktokolwiek się połączy.

Zabezpieczenie API:

- Parowanie kodem 6-cyfrowym na ekranie TV → token trzymany na telefonie i w Stridze.
- Każde wywołanie z tokenem. Odblokowanie i zmiana reguł dodatkowo za PINem rodzica (PIN nie leci w każdym GET; sesja po PIN na tokenie rodzica).
- Nasłuch tylko w LAN. Bez przekierowania portu na routerze.
- mDNS `_tvlatch._tcp` żeby telefon znalazł TV bez wpisywania IP. Zapasowo ręczny adres.

Kilka telewizorów: każdy ma własne reguły. Panel trzyma listę sparowanych urządzeń (adres + token) i przełącza między nimi. Nie ma jednego huba.

## Poza domem

„Z telefonu w domu” nie wymaga PC. „Z telefonu poza domem” nie idzie przez otwarty port:

- Etap późniejszy: Tailscale (albo analogiczny VPN) na telefonie i na TV. API zostaje na prywatnym adresie tailnetu, ten sam token.
- Do tego etapu sterowanie działa w LAN.

## Ograniczenia platformy

- Android wymaga Javy/Kotlina dla `AccessibilityService`, `Activity` i `DeviceAdminReceiver`. Rdzeń (API, SQLite, ewaluacja, klient nie jest potrzebny) kompilujemy przez `cargo-ndk` do `.so` i wołamy z Kotlina przez JNI.
- Blokowanie funkcji wewnątrz Netflixa nie ma oficjalnego API. Da się tylko heurystycznie: Accessibility czyta drzewo widoków, wykrywa ekran lub tekst i robi `BACK` albo overlay. Zależy od wersji apki. Etap późniejszy, best effort.
- Bez Device Ownera dziecko może odinstalować apke albo wyłączyć Accessibility. Mitigacja: PIN przez Device Admin. Telefon tego nie zobaczy na żywo, gdy TV nie ma sieci — po połączeniu panel pokazuje, że usługa nie działa (brak heartbeat / brak odpowiedzi API).

## Architektura

```
Telefon (Angular PWA) --HTTP/WS, LAN-->  Android TV (agent: Rust .so + Kotlin)
                                              |  SQLite, reguły, blokada
PC (Striga: Tauri + Angular) --ten sam API--> |
```

PC jest wygodnym panelem przy biurku. Nie jest wymagany.

### Komponenty

1. **`core/`** — modele (`AppPolicy`, `Schedule`, `GlobalLock`, `Command`, `Event`) i funkcja „czy pakiet X jest teraz dozwolony”. Linkowane w `.so` na TV. Testy `cargo test -p core`.
2. **`tv-agent/`** — Android.
   - **Rust (`.so`):** HTTP + WebSocket (np. axum na tokio, bo to proces na urządzeniu, nie aplikacja Tauri), SQLite, ewaluacja, mDNS, tokeny.
   - **Kotlin:**
     - `MainActivity` (leanback, kod parowania, status API),
     - `GuardAccessibilityService`,
     - overlay „Zablokowano” z PINem,
     - `ForegroundService` + `BootReceiver` (trzyma proces i gniazdo),
     - `DeviceAdminReceiver`.
   - Uprawnienia: `QUERY_ALL_PACKAGES`, `SYSTEM_ALERT_WINDOW`, `RECEIVE_BOOT_COMPLETED`, `FOREGROUND_SERVICE`, `INTERNET`, `ACCESS_NETWORK_STATE`, `ACCESS_WIFI_STATE` (mDNS).
3. **Panel Angular** — serwowany przez agenta (pliki statyczne) i instalowany jako PWA. Ekrany: parowanie, urządzenie, apki z blokadą i limitem, harmonogramy, „Zablokuj teraz” i „+15 min”, dziennik.
4. **Aplikacja Striga na PC (`pc/`)** — klient tego samego API TV, scaffoldowana w etapie 6 przez `striga new pc` (szablon `solo`, store `none`, transport `local` — patrz „Etap 6” poniżej). Lokalna baza Strigi trzyma tylko listę sparowanych TV (adres, token, nazwa), nie kopię reguł jako źródło prawdy. Start etapu: może poczekać, aż API i PWA na telefonie działają.

### Etap 6: Striga na PC (jak dokładnie)

- Scaffolding: z katalogu `E:\TvLatch` uruchomić `E:\striga\target\debug\striga.exe new pc --store none` (szablon `solo`; `pipeline`/`team` są odmawiane — wymagają nieistniejącego `striga-server`). Powstaje `pc/` (`striga.toml`, `src/resources/`, `AGENTS.md`, `ui/`).
- Zasób kontraktu: **jeden** resource, np. `striga make:resource PairedTv name:string address:string token:string`, po `striga gen`. Żadnych reguł/blokad w kontrakcie — one żyją na TV i nie są modelowane w Stridze.
- UI w `pc/ui/` woła API telewizora **bezpośrednio przez HTTP** (fetch do `http://<tv>:<port>`), nie przez `striga_invoke` — komendy kontraktu służą tylko do CRUD listy sparowanych TV. Ekrany przenoszone 1:1 z PWA (etap 5, po wyrównaniu wersji do Angular 22.3).
- Weryfikacja: `striga lint:contract`, `cargo test` w `pc/`, `ng build` w `pc/ui/`, potem klikalnie: `striga dev`, przełączenie między TV, zmiana reguły z telefonu widoczna z PC po odświeżeniu (obie strony czytają ten sam TV).

### Model reguł i API

- `AppPolicy { package, mode: allow|block|limit, daily_minutes, schedule[] }`
- `GlobalLock { until }` blokuje cały TV poza launcherem.
- `ProfileRule` (później): `{ package, detector: text_contains|view_id, action: back|overlay }`
- REST: urządzenia/status, CRUD reguł, lock/unlock, grant minut, dziennik, lista pakietów.
- WS: live status (foreground app, heartbeat, service enabled).
- Parowanie: `POST /pair` z kodem z ekranu TV → token.

## Etapy

1. **Szkielet:** workspace Cargo (`core`, `tv-agent` rust lib), endpoint `/health` w `.so` odpalany z testowego bina na PC (ten sam kod, bez Androida) żeby Angular mógł się łączyć zanim jest emulator.
2. **Reguły i parowanie na API:** SQLite, kod parowania, CRUD, testy `core`.
3. **Agent TV MVP:** Kotlin + JNI, nasłuch w LAN, Accessibility, overlay, globalna blokada z timerem. Emulator Android TV.
4. **Blokada apek, limity, harmonogramy.**
5. **PWA na telefonie** serwowana przez agenta, dziennik, live status. Scenariusz: PC wyłączony, telefon w Wi-Fi zmienia regułę, TV egzekwuje.
6. **Striga na PC** jako drugi klient: `striga new pc --store none` (szablon `solo`), jeden resource `PairedTv` (adres + token + nazwa), UI woła API TV przez HTTP. Szczegóły w „Etap 6: Striga na PC” powyżej.
7. **Funkcje wewnątrz apek (Netflix):** best effort.
8. **Hardening + poza domem:** Device Admin, token, potem Tailscale. Bez otwartego portu na routerze.

## Pliki

- `PLAN.md`
- `core/src/{model,eval}.rs`
- `tv-agent/rust/src/lib.rs` (JNI + API)
- `tv-agent/app/src/main/java/.../GuardAccessibilityService.kt`
- `web/` Angular (PWA), serwowany przez agenta — wyrównać do matrycy Strigi (Angular 22.3, TS ~6.0) najpóźniej w etapie 5, żeby ekrany przeszły 1:1 do `pc/ui/`
- aplikacja Striga na PC (`pc/`) — etap 6, tylko klient (scaffolding + `PairedTv` + HTTP do TV, szczegóły w „Etap 6: Striga na PC”)

## Weryfikacja

- `cargo test -p core`.
- Bin testowy API na PC + `ng serve`: parowanie, CRUD, lock.
- Emulator Android TV: z telefonu (albo z przeglądarki na hoście, bez uruchomionej Strigi) zablokuj apke → overlay w < 1 s. „Zablokuj teraz” obejmuje launcher. Restart TV → serwis i API wstają same.
- Później prawdziwy TV (`adb install`).

## Otwarte

- Model TV i wersja Androida (Accessibility bywa ograniczone).
- Czy etap „poza domem” to Tailscale od razu po MVP, czy zostaje sam LAN.
- [Etap 6, 2026-12-11] Token PairedTv jawnym tekstem (jak localStorage w PWA) — do utwardzenia w etapie 8.
- [Etap 6, 2026-12-11] Tauri: czysty fetch (CORS permissive + useHttpsScheme false), bez tauri-plugin-http — odstępstwo od „czystego fetch” celowe (WebView http://tauri.localhost → http://tv:port jest same-scheme).

- [Etap 6, 2026-12-11] TEST TAURI: striga dev wstaje (pc.exe PID, ng serve :4200) po dodaniu exclude pc/ui/src-tauri do root Cargo.toml (konflikt workspace). Klikane pod Chromium na :4200: parowanie OK (token->PairedTv), status live OK (polling /api/live), lock 60min OK (lock_until ustawiony), unlock OK (DELETE /api/lock), dziennik verdict/reason OK, zewnetrzny PUT limit 30 widoczny po Odswiez, 401 po zlym tokenie (serwer), grant +15 bez bledu (tymczasowe zezwolenie, bez zmiany reguly). Transport pod przegladarka = localStorage (brak __TAURI_INTERNALS__); test pod prawdziwym oknem Tauri (WebView) NIE zrobiony - do nastepnej sesji. git status nadal wisi (>40 s) - bez commita.

## Etap 9: CI + release na GitHub (2026-12-11)

Decyzje wersyjne (źródło prawdy jak w Beboku, ale węższe):
- Release pilnuje 3 plików na jednej wersji: `pc/ui/package.json` + `pc/ui/src-tauri/tauri.conf.json` + `pc/ui/src-tauri/Cargo.toml [package]` + `versionName` z `tv-agent/app/app/build.gradle.kts` (preflight w release.yml porównuje wszystkie 4 z wersją z tagu).
- `web/` wersjonowany OSOBNO (dziś 0.5.0, reszta 0.1.0) — PWA nie jest częścią artefaktów release (exe+apk), więc nie blokuje tagu.
- `versionCode` Androida bumpowany ręcznie przy każdym release (preflight sprawdza tylko versionName).

Decyzje CI (`.github/workflows/ci.yml`, wierna kopia filozofii Beboka):
- job `rust`: matrix ubuntu-22.04 + windows-latest, dtolnay/rust-toolchain@stable + rustfmt/clippy, Swatinem/rust-cache@v2 (shared-key `<os>-<target>`, workspaces `. -> target`, save-if tylko main/master), kroki: `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo build --workspace`, `cargo test --workspace`. Uwaga: w tej sesji naprawiono format (`cargo fmt --all`) — pliki core/src/{eval,lib}.rs, tv-agent/rust/src/{api,db,jni_bridge}.rs.
- job `contract`: placeholder `echo skip` — striga to lokalny framework bez publicznego repo, gate kontraktu jest lokalny (`striga lint:contract` z `pc/`, expect agree, 14 plików).
- job `web`: setup-node 22, cache npm (web/package-lock.json), `npm ci` + `npm run build`.
- job `pc-ui`: WYŁĄCZONY (`if: false`) — `pc/ui/package.json` ma `file:../../../striga/...`, nierozwiązywalne na runnerach GH. Odblokować po vendoringu/publikacji strigi. Lokalny gate: `npm run build` w pc/ui.
- job `apk-debug`: ubuntu-latest, setup-java 17 (temurin) + android-actions/setup-android@v3, `gradlew assembleDebug`, upload `tv-agent/app/app/build/outputs/apk/debug/app-debug.apk`.
- Trigger: push main/master + pull_request. Zielony CI = gate PR.

Decyzje release (`.github/workflows/release.yml` + `scripts/release.md`):
- Trigger: tagi `v*.*.*` / `*.*.*` + workflow_dispatch (draft default true). Tagi zawsze draft=true na push (publish ręcznie po teście artefaktów).
- preflight: 4 pliki vs wersja z tagu (bez prefixu `v`), outputs sha/tag/version/draft/skip.
- build-pc (windows-latest): setup-node 22 + Rust stable, `npm ci` w pc/ui, `npm run tauri build`, artefakty `target/release/*.exe` + `bundle/**/*`. UWAGA: `tauri.conf.json` ma `"bundle": {"active": false}` — release da samo .exe dopóki bundling nie zostanie włączony; msi/nsis pojawią się po `active: true`. Signing Authenticode opcjonalny na sekretach (zakomentowany krok).
- build-apk (ubuntu): JDK 17 + SDK, `assembleRelease` unsigned; signing opcjonalny na ANDROID_KEYSTORE_BASE64. Jeden APK na TV i telefon (leanback + touchscreen w jednym manifeście; osobny APK tylko gdyby leanback przeszkadzał — na razie NIE).
- release: softprops/action-gh-release@v2, draft/input, nazwa `v<version>`. Bez GPG/updater-signing (dodać gdy będą sekrety + włączony updater).
- `striga build` vs `tauri build`: release używa `npm run tauri build` (tauri CLI z package.json). `striga build` nie weryfikowane — do sprawdzenia lokalnie przed pierwszym tagiem.

Weryfikacja lokalna (2026-12-11, wszystko zielone):
- cargo fmt --check: OK (po `cargo fmt --all`).
- cargo clippy --workspace --all-targets: OK, 0 warnings.
- cargo build --workspace: OK (uprzedni build testów kompiluje workspace).
- cargo test --workspace: OK (18 agent + 7 core, reszta binarek 0 testów).
- striga lint:contract z pc/: agree (14 plików).
- web `npm run build`: OK (dist/ istnieje, bundle complete).
- pc/ui `npm run build`: OK (dist/pc/browser istnieje).
- gradlew assembleDebug: BUILD SUCCESSFUL, app-debug.apk 22,9 MB (up-to-date, artefakt z poprzedniego buildu).

GH (2026-12-11): NIE UTWORZONO — brak .git w E:\TvLatch, a git.exe wiesza się systemowo (nawet `git --version`, obie ścieżki cmd/bin; 12+2 wiszące procesy zabite przez taskkill). Diagnoza: problem środowiska Windows, nie repo. Następny krok: naprawić/zainstalować gita (albo `gh repo create` + push przez https bez gita — niemożliwe, gh też woła gita), potem `git init`, commit, `gh repo create --public TvLatch`, push main, tag v0.1.0 jako DRAFT. Publikacja (un-draft) tylko za zgodą użytkownika.
- Ustalono z użytkownikiem: repo PUBLICZNE, web wersjonowany osobno.

## Etap 9b: walidacja workflowów flotą (2026-12-11)

Trzy równoległe checki (yaml-check, tauri-bundle-check, proguard-check) + dwa fixy:
- release.yml FAIL -> naprawione: (1) build-pc dostał krok `Check striga availability` (fail z instrukcją vendoringu, bo `file:../../../striga/*` i `path ../../../../striga/crates/*` nie istnieją na runnerze GH); (2) build-apk dostał `chmod +x ./gradlew` jak w ci.yml; (3) komentarz że `bundle/**/*` puste dopóki `bundle.active:false`.
- release.md: dopisano że artefaktem jest samo .exe (msi/nsis dopiero po active:true + targets + ikony + WiX/NSIS na runnerze), że .aab nie powstaje z assembleRelease (dopiero bundleRelease), sekcja o brakującym proguard-rules.pro.
- proguard-rules.pro NIE istnieje, ale NIE blokuje buildów (isMinifyEnabled=false w release i debug). Wymagany dopiero przy włączeniu minifikacji.
- `npm run tauri build` zadziała składniowo (npm dopisuje args do skryptu `tauri`); da .exe, nie da msi/nsis (active:false, tylko icon.ico, brak WiX/NSIS na runnerze).
- `striga build` != `tauri build`: pierwsze to narzędzie release'owe strigi (Usage: striga.exe build [OPTIONS]), drugie kompiluje frontend+Rust. Release używa tauri build.
- 4 wersje zgodne (0.1.0 wszędzie); ci.yml PASS (rust/contract-placeholder/web/pc-ui-wyłączony/apk-debug).
- Git: diagnoza nieustalona (agent bez basha); git.exe 2.44 z 02.2024 vs Windows 10.0.26300 (Insider?) — hipotezy: antywirus/ASR, stary git vs nowy Windows, wiszące procesy. Kroki: tasklist, set GIT/HOME, bezpośredni mingw64 git.exe, test w zwykłym cmd, Get-MpPreference, aktualizacja Gita.

## Etap 9c: tag v0.1.0 + draft release (2026-12-11, sesja 10)

- Git działa przez krótką ścieżkę bez spacji: `C:\PROGRA~1\Git\mingw64\bin\git.exe`
  (długie `C:\Program Files\Git\mingw64\bin\git.exe` pada w `bash` na parsowaniu
  spacji przez cmd — `PROGRA~1` omija problem; wiszące procesy już nie występują).
- Tag: `v0.1.0` na commicie `5796a04` (gradle: drop hardcoded org.gradle.java.home),
  push `git push origin v0.1.0` — OK.
- Workflow `release` dla tagu: run 48859490247
  (https://github.com/henrykbrzoska/TvLatch/actions/runs/48859490247) —
  dokładnie wg przewidywań z sesji 9:
  - preflight success (4 wersje 0.1.0 zgodne),
  - build-apk success (assembleRelease unsigned, 2m07s),
  - build-pc FAILURE na kroku `Check striga availability` (oczekiwane —
    striga prywatna, brak na runnerze; continue-on-error, nie blokuje release),
  - release success → draft utworzony.
- Draft release: `v0.1.0` (Draft, github-actions[bot], 2026-12-11),
  https://github.com/henrykbrzoska/TvLatch/releases (zakładka Releases → Draft v0.1.0).
  Artefakty: TYLKO `app-release-unsigned.apk` (exe NIE — build-pc pada bez strigi,
  zgodnie z przewidywaniami). Notka `.aab`: brak (powstaje dopiero z bundleRelease).
- Publikacja (un-draft) WSTRZYMANA — czeka na zgodę użytkownika (reguła z sesji 9).
- [Sesja 10] OPUBLIKOWANO za zgodą użytkownika: `gh release edit v0.1.0 --draft=false`
  (published 2026-12-11T19:38:27Z) → https://github.com/henrykbrzoska/TvLatch/releases/tag/v0.1.0.
- Zostało na kolejne sesje: signing APK (ANDROID_KEYSTORE_BASE64) i exe
  (Authenticode) po dodaniu sekretów; updater Tauri + signing klucza; ewentualny
  drugi APK gdyby leanback przeszkadzał na telefonie; bundler Tauri
  (`bundle.active:false` → `true` + targets + ikony + WiX/NSIS w workflow, wtedy
  msi/nsis zamiast samego .exe); publiczna dystrybucja strigi (odblokuje build-pc
  i job pc-ui w CI).

## Etap 9d: vendoring Strigi + bundler + porządki CI (2026-12-11, sesja 11)

Stan wyjściowy: Striga była przypięta przez `file:../../../striga/...` i `path = ../../../../striga/...`, czyli poza repo. Przez to `pc-ui` był wyłączony w CI, a build-pc na runnerze nie miał czego zbudować. Bundler był wyłączony (`bundle.active:false`), więc release dawał tylko goły `.exe`.

Zrobione:
- **Vendoring Strigi** do `vendor/striga/` (~436 KB, bez `target/`, `.bebok/`, `.git/`): 6 crate'ów (`striga-macros`, `striga-contract`, `striga-core`, `striga-obs`, `striga-policy`, `striga-transport`) + 2 pakiety npm (`packages/client`, `packages/signals`) + `Cargo.lock`, `Cargo.toml`, `LICENSE`. `vendor/striga` wyłączony z root workspace (`exclude`).
- **`pc/ui/package.json`**: `@striga/client` i `@striga/signals` jako `file:../../vendor/striga/packages/*`.
- **`pc/ui/src-tauri/Cargo.toml`**: zależności `path = "../../../vendor/striga/crates/*"`. Fix: szablon `striga new` generował `striga = { ... }` wskazujące na nieistniejący pakiet `striga`. Poprawne: `striga = { package = "striga-macros", path = "../../../vendor/striga/crates/striga-macros" }` (alias `striga`, faktyczna nazwa pakietu `striga-macros`).
- **`pc/ui/src-tauri/tauri.conf.json`**: `bundle.active: true`, `targets: ["msi", "nsis"]`, ikony (`32x32`, `128x128`, `icon.icns`, `icon.ico`), `publisher`, `wix.upgradeCode`, `nsis.installMode: currentUser`. `identifier` bez zmian: `app.striga.pc`.
- **CI (`.github/workflows/ci.yml`, `release.yml`)**: akcje podbite z Node 20 na Node 24:
  - `actions/checkout` v4 → v5
  - `actions/setup-node` v4 → v5
  - `actions/setup-java` v4 → v5
  - `actions/upload-artifact` v4 → v5
  - `actions/download-artifact` v4 → v5 (release)
  - Bez zmian (aktualne): `dtolnay/rust-toolchain@stable`, `Swatinem/rust-cache@v2`, `softprops/action-gh-release@v2`.
- **`ci.yml` job `pc-ui`**: odblokowany (usunięty `if: ${{ false }}`), komentarz zaktualizowany — Striga jest vendorowana, `npm ci` rozwiązuje się w repo. Job `contract` pozostaje placeholderem.
- **`release.yml` build-pc**: artefakty `pc.exe` + `bundle/msi/*.msi` + `bundle/nsis/*-setup.exe`. Podpisywanie Authenticode (zakomentowane) obejmuje wszystkie trzy typy.
- **Dokumentacja**: `scripts/release.md` i `README.md` — usunięte wzmianki o `bundle.active:false`, braku MSI/NSIS i prywatnej Strigi blokującej build-pc; opisane artefakty `.exe` + `.msi` + `-setup.exe`.

Ograniczenia / do sprawdzenia w CI:
- Tauri CLI sam dociąga WiX/NSIS przy pierwszym buildzie na runnerze (wymaga sieci); pierwszy release z bundlerem trzeba zweryfikować na żywo.
- Podpisy Authenticode nadal opcjonalne (brak sekretów). Instalatory są unsigned.
- `striga` CLI (`dev`, `lint:contract`) nadal leci z `E:\striga` — tylko build nie zależy już od prywatnego checkoutu.

Weryfikacja lokalna: patrz wyniki w raporcie sesji 11 (cargo fmt/clippy/test, npm build w `web/` i `pc/ui/`, cargo check w `pc/ui/src-tauri/`).

## Etap 9e: weryfikacja draftu v0.2.0 + signing prep (2026-12-11, sesja 12)

Stan wejściowy: `gh release view v0.2.0` → `draft=true`, 4 artefakty; `git log` → `4e9994f` (pin tauri 2.12.7) na wierzchu. Zgodne z oczekiwaniami.

Zrobione:
- **Weryfikacja draftu (lokalna, bez publikacji)**: pobrano 4 assety do katalogu tymczasowego poza repo, SHA-256 wszystkich zgodne z digestami z API (`app-release-unsigned.apk` 22 077 468 B, `pc.exe` 11 494 400 B, `-setup.exe` 2 641 474 B, `.msi` 3 932 160 B). Wszystkie unsigned (Authenticode NotSigned, `jarsigner -verify`: "jar is unsigned") — SmartScreen przy instalacji = normalne. Smoke-test `pc.exe`: proces startuje, okno "TvLatch PC", brak crashu. Draft nadal DRAFT — publikacja tylko za zgodą użytkownika.
- **Signing prep (bez sekretów, nic nie aktywowane)**: poprawiono zakomentowane kroki w `release.yml` — Windows: wykrywanie sekretu `WINDOWS_CERT_PFX_BASE64` + krok `Sign Windows binaries` (warunek `has == 'true'`, auto-wykrywanie najnowszego signtool, podpis `target/release/*.exe` + `bundle/msi/*.msi` + `bundle/nsis/*-setup.exe`, weryfikacja `Get-AuthenticodeSignature`); Android: wykrywanie `ANDROID_KEYSTORE_BASE64` + krok `Sign APK` (zipalign, `apksigner sign` z `--ks-pass env:...`, `verify --print-certs`, upload globem `*.apk` łapie podpisany plik). Usunięto błędne warianty komentarzy. `scripts/release.md` sekcja 6 przepisana: generowanie PFX/keystore (keytool, Export-PfxCertificate, OpenSSL), kodowanie base64, weryfikacja podpisu, SmartScreen, higiena sekretów.
- **Porządek**: cofnięto uboczne regeneraty `pc/ui/src-tauri/gen/schemas/*` (artefakt `cargo check`, nie część zadania).

Weryfikacja: składnia YAML tylko inspekcją wcięć (Python niedostępny w środowisku agenta) — zalecany `actionlint` lub `workflow_dispatch` z `draft=true`. Pełna weryfikacja signing dopiero na realnym runie po dodaniu sekretów.

Znane ograniczenie (udokumentowane w yml i runbooku): `pc.exe` jest wbudowywany w MSI/NSIS podczas `tauri build`, więc podpisanie exe po bundlu zostawia niepodpisany exe w instalatorach. Przed produkcją: build `--no-bundle` → podpis → bundle, albo `bundle.windows.signCommand`.

Do kolejnej sesji: (1) test użytkownika na czystym Windows (setup.exe + .msi, SmartScreen, pierwsze uruchomienie) i `adb install` APK na TV/emulatorze, potem — TYLKO za zgodą — `gh release edit v0.2.0 --draft=false`; (2) Updater Tauri (szkielet `plugins:updater` + `TAURI_SIGNING_PRIVATE_KEY`, artefakty `.sig`/`latest.json`) — wymaga sekretu klucza; (3) duże tematy poza zakresem: hardening tokena PairedTv / Device Admin / PIN, Tailscale, heurystyki Netflix, zmiana identifiera.
