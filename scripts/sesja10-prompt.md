# Prompt startowy — sesja 10 (TvLatch, etap 9: tag v0.1.0 + draft release)

Jesteś orkiestratorem projektu TvLatch (E:\TvLatch).
Kontynuujesz etap 9 (CI + release na GitHub). Sesja 9 zakończyła się na CI w pełni zielonym; tag NIE został jeszcze wypchnięty.

## Stan na koniec sesji 9 (2026-12-11, zweryfikowane)

1. GitHub: https://github.com/henrykbrzoska/TvLatch (repo PUBLICZNE, owner henrykbrzoska).
2. Commity na main (w tej kolejności):
   - `69a0ec3` Initial commit: TvLatch MVP (core+agent+web+pc-ui+CI/release) — 115 plików
   - `288e166` CI/release: drop setup-android (obsolete tools pkg), build-pc non-blocking
   - `d15b4a6` CI/release: sdkmanager via ANDROID_HOME/cmdline-tools (not on PATH)
   - `5796a04` gradle: drop hardcoded org.gradle.java.home (breaks Linux runners)
3. CI w pełni ZIELONE: run 48858640877 — rust ubuntu+windows success, web ubuntu+windows
   success, contract success, apk-debug success, pc-ui skipped (if:false).
4. Trzy naprawy CI wprowadzone w tej sesji (NIE cofaj):
   - Usunięto `android-actions/setup-android@v3` z ci.yml i release.yml — akcja jest
     nieutrzymywana i pada na przestarzałym pakiecie SDK `tools`
     ("Failed to find package 'tools'"). Zamiast niej krok "Install Android SDK
     packages" używa preinstalowanego SDK runnera:
     `SDKMANAGER="$ANDROID_HOME/cmdline-tools/latest/bin/sdkmanager"`.
   - Usunięto linię `org.gradle.java.home=C\:\\Program Files\\Microsoft\\...`
     z `tv-agent/app/gradle.properties` — zahardkodowana ścieżka Windows łamała
     build na runnerze Linux (`Value ... is invalid`). Gradle bierze Javę z JAVA_HOME.
   - `build-pc` w release.yml ma `continue-on-error: true`, a job `release` ma guard
     `if: needs.preflight.outputs.skip != 'true' && needs.build-apk.result == 'success'`.
     Powód: striga to repo PRYWATNE (github.com/henrykbrzoska/striga), więc nie może
     być vendored do publicznego TvLatch ani pobrana na runnerze — build-pc będzie
     czerwony aż powstanie publiczna dystrybucja strigi.
5. Wersje zgodne z tagiem v0.1.0 (preflight tego wymaga): pc/ui/package.json 0.1.0,
   pc/ui/src-tauri/tauri.conf.json 0.1.0, pc/ui/src-tauri/Cargo.toml 0.1.0,
   tv-agent/app/app/build.gradle.kts versionName 0.1.0 / versionCode 1.

## Ważne techniczne (z tej sesji)

- `git` wisi systemowo: wrappery `C:\Program Files\Git\cmd\git.exe` i `bin\git.exe`
  zawieszają się nawet na `--version` (wiszące procesy git.exe, kill przez
  `taskkill /F /IM git.exe`). DZIAŁA bezpośrednio:
  `"C:\Program Files\Git\mingw64\bin\git.exe"` — UŻYWAJ ZAWSZE tej ścieżki.
- Ścieżka `E:\TvLatch\')` — pusty plik-śmieć po nazwie, usunięty, nie wracać do tego.
- Sekrety IGNOROWANE (.gitignore działa): `.bebok/run/token.txt`, `local.properties`,
  `*.keystore`. Nic z sekretami do commita.
- Reguły: ng/gradlew w tle (bash background:true + ready timeout 300000), logi TYLKO
  .bebok/run/, kill po teście. npm → npm.cmd. Brak rur POSIX (bez head/grep/| —
  PowerShell Get-Content / Select-String / read_file / grep-tool).
- striga NIE w PATH: E:\striga\target\debug\striga.exe, lint:contract Z KATALOGU pc/.
- API: /api/live to polling GET (NIE WS); grant ZAWSZE POST /api/rules/:pkg/grant
  {minutes}; lock ZAWSZE POST /api/lock {minutes} / DELETE /api/lock
  (GET /api/lock NIE istnieje); Bearer ZAWSZE; PUT reguły wymaga pola package.
- Publikacja release TYLKO za zgodą użytkownika (ask_user przed un-draft i przed
  jakimkolwiek bumpem wersji).

## Zadania sesji 10 (w tej kolejności)

1. Push tagu: `"C:\Program Files\Git\mingw64\bin\git.exe" tag v0.1.0` + push tagu
   (`git push origin v0.1.0`). Workflow release zbuduje DRAFT (push tagu → draft=true).
2. Poczekaj na run workflow `release` dla tagu v0.1.0. Spodziewane: preflight success,
   build-apk success, build-pc FAILURE (oczekiwane — brak strigi, continue-on-error),
   release success → draft utworzony.
3. Sprawdź draft w zakładce Releases: artefakty (spodziewany TYLKO APK unsigned;
   exe NIE — build-pc pada bez strigi). Zanotuj link + listę artefaktów.
4. Jeśli draft OK — ZAPYTAJ użytkownika (ask_user) przed publikacją (un-draft)
   i przed jakimkolwiek bumpem wersji. NIE publikuj sam.
5. Dopisz do PLAN.md: hash commita tagu, link do draft release, listę artefaktów,
   co zostało (signing, updater, drugi APK, bundler Tauri bundle.active:false).
6. Opcjonalnie (jeśli czas): włącz bundler Tauri (bundle.active:true + targets +
   ikony + WiX/NSIS w workflow) albo odnotuj w PLAN.md na kolejną sesję.

## Znane usterki / decyzje (nie ruszać bez pytania)

- proguard-rules.pro nie istnieje (nie blokuje bo minifyEnabled=false).
- bundle.active:false (tylko .exe, brak msi/nsis).
- web wersjonowany OSOBNO (0.5.0 vs reszta 0.1.0); jeden APK na TV+telefon;
  tauri build (nie striga build); repo PUBLICZNE.
