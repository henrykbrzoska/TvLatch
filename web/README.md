# TvLatch – panel web (`tvlatch-web`)

Szkielet panelu Angular wg `../PLAN.md`. Etap 2: status + **parowanie
kodem + CRUD reguł**; ekrany urządzenie / harmonogramy / dziennik
i PWA w kolejnych etapach.
Na razie panel pokazuje status połączenia z testowym API, paruje
urządzenie kodem i zarządza regułami (lista / dodawanie / usuwanie).

To jest **ręczny, lekki szkielet** (bez `ng new` i bez globalnego Angular
CLI): `package.json` + `angular.json` + `tsconfig*.json` + `src/`.
CLI jest zależnością lokalną (`@angular/cli` w `devDependencies`),
instalowaną przez `npm install` razem z resztą.

## Uruchomienie

Wymaga Node.js (szkielet tworzono przy Node v24.16.0 / npm 11.13.0).

```bat
cd web
npm install
npm run dev
```

Panel: http://127.0.0.1:4200 (`ng serve`, skrypt `dev` w `package.json`).

Build produkcyjny: `npm run build` (wynik w `dist/tvlatch-web/`).

> Uwaga: przy pierwszym uruchomieniu `npm install` pobierze zależności
> Angulara (to celowo nie było robione przy zakładaniu szkieletu).

## Z czym się łączy

Testowe API agenta TV na PC: **http://127.0.0.1:4317**

- `GET /health` – czy API żyje (bez tokenu),
- `GET /api/status` – status urządzenia/agenta (z tokenem, gdy jest),
- `POST /api/pair/code` – generuje 6-cyfrowy kod (ekran TV),
- `POST /api/pair { code }` – wymiana kodu na token,
- `GET /api/rules` – lista reguł (token),
- `GET /api/rules/:pkg` – jedna reguła (token),
- `POST /api/rules` – utworzenie reguły (token),
- `PUT /api/rules/:pkg` – aktualizacja reguły (token),
- `DELETE /api/rules/:pkg` – usunięcie reguły (token).

## Etap 2 – przepływ

1. **Generuj kod:** przycisk „Generuj kod (ekran TV)” woła
   `POST /api/pair/code`; kod wpisuje się też w pole (docelowo kod
   odczytuje dziecko z ekranu TV).
2. **Paruj:** przycisk „Paruj” woła `POST /api/pair { code }`; zwrócony
   token zapisywany jest w `localStorage` pod `tvlatch.token`
   (przycisk „Rozparuj” go czyści).
3. **CRUD z tokenem:** każde wywołanie reguł i `/api/status` wysyła
   `Authorization: Bearer <token>` (funkcja `authHeaders()` w `src/api.ts`).
   Sekcja „Reguły”: „Odśwież” (`GET /api/rules`), formularz dodawania
   (pakiet + tryb `allow|block|limit` + minuty dziennie, `schedule: []`,
   `POST /api/rules`), „Usuń” przy każdej regule (`DELETE /api/rules/:pkg`).
4. **Błędy:** nieudane wywołania (np. `401` bez tokenu, `404` brak reguły)
   pokazywane są w UI pod daną sekcją, nie w konsoli.

Typ reguły: `AppPolicy { package, mode: 'allow'|'block'|'limit',
daily_minutes: number, schedule: [] }` (jak `AppPolicy` w `core`,
`schedule` puste do etapu 4).

Adres jest stałą `API_BASE` w `src/api.ts`; można go nadpisać w
`localStorage` pod kluczem `tvlatch.apiBase` (np. adres prawdziwego TV
w LAN w późniejszych etapach) bez zmiany kodu.

Wymóg po stronie API: CORS dla `http://127.0.0.1:4200` (inaczej przeglądarka
zablokuje `fetch`). Jeśli API nie działa, panel pokaże komunikat błędu
zamiast wyników.

## Struktura

```
web/
  package.json        name: tvlatch-web; skrypty dev/build/start
  angular.json        konfiguracja build/serve (port 4200)
  tsconfig.json
  tsconfig.app.json
  src/
    index.html        <app-root>
    main.ts           bootstrapApplication(App)
    app.ts            komponent główny (status + parowanie + CRUD reguł)
    api.ts            klient API: health/getStatus/pairCode/pair/listRules/
                      getRule/saveRule/updateRule/deleteRule + token w localStorage
    styles.css
```

Kod API: `src/api.ts` – `health()` woła `GET {API_BASE}/health`,
`getStatus()` woła `GET {API_BASE}/api/status` z tokenem,
`pairCode()` / `pair(code)` obsługują parowanie (token w
`localStorage` pod `tvlatch.token`), `listRules()` / `getRule()` /
`saveRule()` / `updateRule()` / `deleteRule()` to CRUD reguł
z nagłówkiem `Authorization: Bearer` (`authHeaders()`).

## Test ręczny (bez npm install w tym zadaniu)

```bat
cd web
npm install
npm run dev
```

Panel: http://127.0.0.1:4200. Obok uruchom testowy bin API
(http://127.0.0.1:4317, etap 2: parowanie + CRUD) i kliknij:
„Generuj kod (ekran TV)” → „Paruj” → „Odśwież” w Regułach →
dodaj regułę (`com.netflix.ninja`, `block`) → „Usuń”.
Brak tokenu / zły kod / brak reguły ma pokazać błąd w UI.
