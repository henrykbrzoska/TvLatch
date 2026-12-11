# STRIGA.md — jak tworzyć aplikacje na Stridze (domyślny stack)

Ten plik obowiązuje dla każdego nowego projektu w tym workspace, o ile jego
własny PLAN.md nie stanowi inaczej. Szczegóły frameworka: `E:\striga\docs\`
(plan wiążący Strigi), matryca wersji: `E:\striga\docs\00-stack.md`.

## 1. Czym jest Striga

Framework Rust + Tauri 2.12 + Angular 22.3 do budowy aplikacji desktopowych
i webowych. Jedna deklaracja w Rusta jest źródłem prawdy, reszta jest
z niej liczona (migracje, backend, typy TS, klient IPC, store'y, komponenty,
trasy, MCP, OpenAPI, walidacja).

```rust
#[striga::resource(table = "notes")]
pub struct Note {
    #[striga(id)]    pub id: Id<Self>,
    #[striga(index)] pub title: String,
    #[striga(text)]  pub body: String,
    pub done: bool,
}
```

Binarny CLI: `E:\striga\target\debug\striga.exe` (budowany ze źródeł
w `E:\striga`; położenie wykrywane też przez `STRIGA_HOME`).

## 2. Kiedy Striga, a kiedy nie

Striga jest domyślnym wyborem dla:

- paneli / aplikacji desktopowych (Tauri) z danymi lokalnymi (SQLite),
- CRUD + polityki + audyt + formularze + lista/szczegóły bez pisania boilerplate'u,
- projektów, w których agent AI ma działać w konwencji projektu (MCP, `ai:fill`).

Striga NIE jest serwerem dla obcych urządzeń ani runtime'em na Androida:

- `pipeline` / `team` (szablony z serwerem) są odmawiane przez `striga new` —
  wymagają nieistniejącego `striga-server` (faza 3 frameworka). Nie obchodzić.
- Logika na urządzeniu obcym (Android TV, telefon) to zwykły Rust + HTTP,
  a aplikacja Striga jest wtedy tylko klientem tego API (przykład: TvLatch).

## 3. Nowy projekt (standard)

Z katalogu workspace (tam, gdzie ma powstać `nazwa/`):

```
E:\striga\target\debug\striga.exe new nazwa --store none
```

Domyślnie: szablon `solo` (in-process, Tauri IPC, bez serwera), `striga.toml`,
`src/resources/`, `AGENTS.md`, frontend w `ui/`. Inne store'y (`sqlite`, …)
i osie (`--cache`, `--session`, `--transport`) — tylko gdy projekt ich
naprawdę potrzebuje; flaga `-i` pyta o każdą oś.

Dalej, w katalogu projektu:

```
striga make:resource Rzecz pole:typ inne:typ@strategia   # np. Device name:string# enabled:bool
striga gen                                                # przeliczenie wszystkich warstw
striga lint:contract                                      # brak dryfu kontrakt ↔ pliki (też w CI)
striga dev                                                # silnik + ng serve + watcher kontraktu
striga build                                              # wydanie
```

Jeden `make:resource` daje: kontrakt, migrację (raz), komendy CRUD, polityki,
eventy, handlery IPC/HTTP/CLI/MCP, DTO + klienta TS, store + widoki Angular
(lista/szczegóły/formularz) + trasę, schemat formularza, klucze i18n, test
kontraktu, sekcję w AGENTS.md, wpis OpenAPI, wpis w CHANGELOG.

Składnia pól: `name:string`, `count:u32`, `at:datetime`, `enabled:bool`,
`body:text`, `tags:string[]`, `ref:belongs_to(Project)`, `kind:enum(a,b,c)`,
strategie sync `@lww/@max/@union/@crdt`, `secret:string!` (redagowane w logach),
`name:string?` (opcjonalne), `name:string#` (indeks).

## 4. Co wolno modelować w kontrakcie, a czego nie

- W kontrakcie Strigi modeluj **tylko dane lokalne aplikacji** (np. listę
  sparowanych urządzeń: adres + token + nazwa).
- **Nie modeluj danych, których źródłem prawdy jest obcy serwer** (np. reguł
  żyjących na TV). UI woła wtedy to API bezpośrednio przez HTTP (fetch),
  a komendy kontraktu służą tylko do CRUD lokalnej listy.
- Nie edytuj plików `@generated` ani `src/resources/` ręcznie poza adnotacjami
  `#[striga(...)]` — dryf wykrywa `lint:contract`.

## 5. Wersje (matryca należy do frameworka)

Nie pinuj wersji w aplikacji — dziedziczy je z szablonu. Przy konflikcie
rozstrzyga `E:\striga\docs\00-stack.md` (stan na 2026-11-21):

- Rust 1.98.1, edycja 2024, resolver 3; Node 24 LTS (tylko build frontu).
- Angular **22.3.0**, TypeScript **~6.0** (nie 7 — wymaga tego compiler-cli),
  rxjs 7.8.2, Tauri 2.12.7, sqlx 0.9.1, tokio 1, clap 4.6, rmcp 3.11.
- Frontend: `provideZonelessChangeDetection()` jawnie, Signal Forms jako jedyne
  formularze (bez `FormGroup`), `resource()/httpResource()` zamiast flag
  `isLoading`, `@Service()` zamiast `@Injectable`, brak `Eager`.

## 6. Jakość (gate przed każdym commitem)

```
cargo fmt --all
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
```

Plus `striga lint:contract` i — po zmianach we froncie — `ng build`.
Snapshots `insta`: akceptowane świadomie (`cargo insta review`), po przeczytaniu
diffa. Commity: Conventional Commits, małe, z zielonym gate'em. Agent nie taguje.

## 7. Pułapki (sprawdzone na cudzych błędach)

- Na Windows uruchamiaj `npm` jako `npm.cmd`; nie używaj rur POSIX (`head`,
  `grep`, `|`) w shellu — używaj natywnych narzędzi.
- Ścieżki względne między projektem a checkoutem Strigi (klonowanie/przenoszenie);
  absolutne tylko między dyskami.
- `#[striga(...)]` na polu + wpis w round-trip loadera, gdy atrybut niesie
  informację nieczytelną z typu Rust.
- Migracje kontraktowe tworzy tylko generator (pasma `NNNN`); ręczne migracje
  przez `make:migration` (stempel czasowy).
- `gen` musi działać bez bazy; `db:prepare` wymaga zmigrowanego schematu.
- L3 (`--ai`) nigdy na branch roboczy — diff w worktree `gen/<slug>` po gate'cie.
