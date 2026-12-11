//! HTTP API agenta: parowanie, reguły, status, dziennik, blokada, granty, pakiety, live, statyki.
//!
//! Decyzje etapu 4 (krótko):
//! - Dziennik: tabela `events`, zapis w `jni_bridge::eval` przy odmowie (`allowed = false`).
//!   `GET /api/events?limit=` (domyślnie 50, max 500), najnowsze pierwsze.
//! - Global lock: klucz `lock_until` w `globals` (RFC3339 UTC). `POST /api/lock {minutes}` ustawia,
//!   `DELETE /api/lock` kasuje. Egzekucja w `eval_in` (reason `global-lock`); launcher nie jest
//!   objęty przez `eval` (to decyzja strony Kotlin/agenta, nie tego API).
//! - Grant: osobna tabela `grants(package, day, minutes)`, nie ujemny offset w `usage` (`usage`
//!   trzyma wartości >= 0 i jest sumą czasu). Grant podnosi dzienny limit `daily_minutes` na dziś
//!   (UTC) i działa tylko dla pakietów z trybem `limit`.
//! - Pakiety: `GET /api/packages` zwraca pakiety znane agentowi (reguły ∪ usage ∪ granty ∪
//!   pierwszy plan). Pełna lista z JNI PackageManager odłożona: wymaga wywołań JNI z wątku
//!   agenta i uprawnienia widoczności pakietów, a na tym etapie wystarcza lista operacyjna.
//! - Live: wybrano `GET /api/live` (polling) zamiast WS: bez nowej zależności i bez długiego
//!   połączenia trzymanego przez wątek agenta. Odpowiedź ma `Cache-Control: no-store`.
//!   Pole `a11y` jest `null`, bo źródło stanu usługi dostępności nie jest jeszcze podłączone.
//! - Statyki: gdy `AppState::web_dir` jest ustawione, katalog serwowany jest jako `/`, a nieznane
//!   ścieżki poza `/api/*` dostają `index.html` (SPA). Nieznane `/api/*` => 404.
//!
//! - `/health` i `/api/pair*` są publiczne.
//! - Pozostałe `/api/*` wymagają `Authorization: Bearer <token>` z tabeli `tokens`.
//! - Połączenie SQLite otwierane per request przez `db::init_db`.

use std::path::PathBuf;
use std::sync::OnceLock;
use std::time::Instant;

use axum::{
    extract::{Path, Query, Request, State},
    http::{header, StatusCode},
    middleware::{self, Next},
    response::{IntoResponse, Json, Response},
    routing::{any, get, post},
    Router,
};
use chrono::{DateTime, Duration, Utc};
use rusqlite::Connection;
use serde::Deserialize;
use serde_json::{json, Value};
use tower_http::{
    cors::CorsLayer,
    services::{ServeDir, ServeFile},
};
use tvlatch_core::model::AppPolicy;

use crate::db::LOCK_KEY;
use crate::jni_bridge::{read_foreground, read_lock};
use crate::{auth, db};

/// Czas życia kodu parowania.
const PAIRING_TTL_MINUTES: i64 = 5;
const DEFAULT_EVENTS: u32 = 50;
const MAX_EVENTS: u32 = 500;
/// Maksymalna blokada globalna: tydzień.
const MAX_LOCK_MINUTES: u32 = 7 * 24 * 60;
/// Maksymalny grant jednorazowy: doba.
const MAX_GRANT_MINUTES: u32 = 24 * 60;

/// Start procesu/biblioteki (do `guard_uptime`); ustawiany przy pierwszym `router()`.
static START: OnceLock<Instant> = OnceLock::new();

#[derive(Clone, Debug)]
pub struct AppState {
    pub db_path: String,
    /// Katalog ze statykami (np. `web/dist`). `None` = bez statyków (np. TV).
    pub web_dir: Option<PathBuf>,
}

pub fn router(state: AppState) -> Router {
    START.get_or_init(Instant::now);
    let mut app = Router::new()
        .route("/health", get(health))
        .route("/api/pair/code", post(pair_code))
        .route("/api/pair", post(pair))
        .route("/api/status", get(status))
        .route("/api/live", get(live))
        .route("/api/events", get(list_events))
        .route("/api/lock", post(set_lock).delete(clear_lock))
        .route("/api/packages", get(list_packages))
        .route("/api/rules", get(list_rules).post(create_rule))
        .route(
            "/api/rules/:package",
            get(get_rule).put(put_rule).delete(delete_rule),
        )
        .route("/api/rules/:package/grant", post(grant_rule))
        // Nieznane `/api/*` nie trafia w fallback statyków (SPA).
        .route("/api/*rest", any(api_not_found));
    if let Some(dir) = state.web_dir.clone() {
        let index = dir.join("index.html");
        app = app.fallback_service(ServeDir::new(dir).fallback(ServeFile::new(index)));
    }
    app.with_state(state.clone())
        .layer(middleware::from_fn_with_state(state, require_token))
        .layer(CorsLayer::permissive())
}

fn open(state: &AppState) -> Result<Connection, StatusCode> {
    db::init_db(&state.db_path).map_err(internal)
}

fn internal<E: std::fmt::Display>(e: E) -> StatusCode {
    eprintln!("tvlatch-agent: db error: {e}");
    StatusCode::INTERNAL_SERVER_ERROR
}

/// Middleware: sprawdza Bearer token dla `/api/*` poza `/api/pair*`.
/// Preflight CORS (OPTIONS) zawsze przepuszczany — nie niesie tokenu.
async fn require_token(State(state): State<AppState>, req: Request, next: Next) -> Response {
    let path = req.uri().path().to_string();
    let public =
        !path.starts_with("/api/") || path == "/api/pair" || path.starts_with("/api/pair/");
    if public || req.method() == axum::http::Method::OPTIONS {
        return next.run(req).await;
    }

    let token = req
        .headers()
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer "))
        .map(|t| t.trim().to_string());
    let Some(token) = token else {
        return StatusCode::UNAUTHORIZED.into_response();
    };

    let valid = open(&state).and_then(|conn| db::check_token(&conn, &token).map_err(internal));
    match valid {
        Ok(true) => next.run(req).await,
        Ok(false) => StatusCode::UNAUTHORIZED.into_response(),
        Err(code) => code.into_response(),
    }
}

async fn health() -> Json<Value> {
    Json(json!({ "status": "ok" }))
}

async fn api_not_found() -> StatusCode {
    StatusCode::NOT_FOUND
}

// ---------- parowanie ----------

/// Symuluje ekran TV: generuje kod ważny 5 min.
async fn pair_code(State(state): State<AppState>) -> Result<Json<Value>, StatusCode> {
    let conn = open(&state)?;
    let code = auth::gen_code();
    let token = auth::gen_token();
    let expires = Utc::now() + Duration::minutes(PAIRING_TTL_MINUTES);
    db::create_pairing(&conn, &code, &token, expires).map_err(internal)?;
    Ok(Json(json!({
        "code": code,
        "expires_at": db::rfc3339(expires),
    })))
}

#[derive(Deserialize)]
struct PairRequest {
    code: String,
}

/// Konsumuje kod i wydaje token. 404 = nieznany kod, 410 = zużyty lub wygasły.
async fn pair(
    State(state): State<AppState>,
    Json(body): Json<PairRequest>,
) -> Result<Json<Value>, StatusCode> {
    let conn = open(&state)?;
    match db::consume_pairing(&conn, &body.code).map_err(internal)? {
        Some(token) => {
            db::save_token(&conn, &token).map_err(internal)?;
            Ok(Json(json!({ "token": token })))
        }
        None => {
            let known = db::pairing_status(&conn, &body.code).map_err(internal)?;
            Err(if known.is_some() {
                StatusCode::GONE
            } else {
                StatusCode::NOT_FOUND
            })
        }
    }
}

// ---------- status / live ----------

/// Wspólny stan: blokada globalna, pierwszy plan, czas.
fn snapshot(conn: &Connection, now: DateTime<Utc>) -> Result<Value, StatusCode> {
    let lock = read_lock(conn).map_err(internal)?;
    let locked = lock.until.is_some_and(|u| u > now);
    let foreground = match read_foreground(conn).map_err(internal)? {
        Some(fg) => json!({ "package": fg.package, "since": db::rfc3339(fg.since) }),
        None => Value::Null,
    };
    Ok(json!({
        "locked": locked,
        "lock_until": lock.until.map(db::rfc3339),
        "foreground": foreground,
        "heartbeat": db::rfc3339(now),
    }))
}

async fn status(State(state): State<AppState>) -> Result<Json<Value>, StatusCode> {
    let conn = open(&state)?;
    Ok(Json(snapshot(&conn, Utc::now())?))
}

/// Stan na żywo (polling). `no-store`, żeby przeglądarka i proxy nie trzymały starej odpowiedzi.
async fn live(State(state): State<AppState>) -> Result<impl IntoResponse, StatusCode> {
    let conn = open(&state)?;
    let mut v = snapshot(&conn, Utc::now())?;
    v["guard_uptime"] = json!(START.get().map_or(0, |s| s.elapsed().as_secs()));
    v["a11y"] = Value::Null;
    Ok(([(header::CACHE_CONTROL, "no-store")], Json(v)))
}

// ---------- dziennik ----------

#[derive(Deserialize)]
struct EventsQuery {
    limit: Option<u32>,
}

async fn list_events(
    State(state): State<AppState>,
    Query(q): Query<EventsQuery>,
) -> Result<Json<Vec<db::EventRow>>, StatusCode> {
    let limit = q.limit.unwrap_or(DEFAULT_EVENTS).clamp(1, MAX_EVENTS);
    let conn = open(&state)?;
    Ok(Json(db::list_events(&conn, limit).map_err(internal)?))
}

// ---------- blokada globalna ----------

#[derive(Deserialize)]
struct LockRequest {
    minutes: u32,
}

async fn set_lock(
    State(state): State<AppState>,
    Json(body): Json<LockRequest>,
) -> Result<Json<Value>, StatusCode> {
    if body.minutes == 0 || body.minutes > MAX_LOCK_MINUTES {
        return Err(StatusCode::BAD_REQUEST);
    }
    let conn = open(&state)?;
    let until = Utc::now() + Duration::minutes(i64::from(body.minutes));
    db::set_global(&conn, LOCK_KEY, &db::rfc3339(until)).map_err(internal)?;
    Ok(Json(
        json!({ "locked": true, "lock_until": db::rfc3339(until) }),
    ))
}

/// Idempotentne: brak blokady to nadal 204.
async fn clear_lock(State(state): State<AppState>) -> Result<StatusCode, StatusCode> {
    let conn = open(&state)?;
    db::delete_global(&conn, LOCK_KEY).map_err(internal)?;
    Ok(StatusCode::NO_CONTENT)
}

// ---------- pakiety ----------

/// Pakiety znane agentowi (bez pełnej listy z PackageManager, patrz komentarz u góry).
async fn list_packages(State(state): State<AppState>) -> Result<Json<Vec<String>>, StatusCode> {
    let conn = open(&state)?;
    let fg = read_foreground(&conn).map_err(internal)?;
    let pkgs =
        db::known_packages(&conn, fg.as_ref().map(|f| f.package.as_str())).map_err(internal)?;
    Ok(Json(pkgs))
}

// ---------- rules CRUD ----------

async fn list_rules(State(state): State<AppState>) -> Result<Json<Vec<AppPolicy>>, StatusCode> {
    let conn = open(&state)?;
    Ok(Json(db::list_rules(&conn).map_err(internal)?))
}

async fn create_rule(
    State(state): State<AppState>,
    Json(policy): Json<AppPolicy>,
) -> Result<(StatusCode, Json<AppPolicy>), StatusCode> {
    if policy.package.trim().is_empty() {
        return Err(StatusCode::BAD_REQUEST);
    }
    let conn = open(&state)?;
    db::upsert_rule(&conn, &policy).map_err(internal)?;
    Ok((StatusCode::CREATED, Json(policy)))
}

async fn get_rule(
    State(state): State<AppState>,
    Path(package): Path<String>,
) -> Result<Json<AppPolicy>, StatusCode> {
    let conn = open(&state)?;
    match db::get_rule(&conn, &package).map_err(internal)? {
        Some(policy) => Ok(Json(policy)),
        None => Err(StatusCode::NOT_FOUND),
    }
}

/// Upsert pod ścieżką `:package`. `package` w body musi się zgadzać ze ścieżką.
async fn put_rule(
    State(state): State<AppState>,
    Path(package): Path<String>,
    Json(policy): Json<AppPolicy>,
) -> Result<Json<AppPolicy>, StatusCode> {
    if policy.package != package {
        return Err(StatusCode::BAD_REQUEST);
    }
    let conn = open(&state)?;
    db::upsert_rule(&conn, &policy).map_err(internal)?;
    Ok(Json(policy))
}

async fn delete_rule(
    State(state): State<AppState>,
    Path(package): Path<String>,
) -> Result<StatusCode, StatusCode> {
    let conn = open(&state)?;
    db::delete_rule(&conn, &package).map_err(internal)?;
    Ok(StatusCode::NO_CONTENT)
}

// ---------- granty ----------

#[derive(Deserialize)]
struct GrantRequest {
    minutes: u32,
}

/// Dodaje minuty do dziennego limitu pakietu na dziś (UTC). Wymaga istniejącej reguły.
async fn grant_rule(
    State(state): State<AppState>,
    Path(package): Path<String>,
    Json(body): Json<GrantRequest>,
) -> Result<Json<Value>, StatusCode> {
    if body.minutes == 0 || body.minutes > MAX_GRANT_MINUTES {
        return Err(StatusCode::BAD_REQUEST);
    }
    let conn = open(&state)?;
    if db::get_rule(&conn, &package).map_err(internal)?.is_none() {
        return Err(StatusCode::NOT_FOUND);
    }
    let today = Utc::now().format("%Y-%m-%d").to_string();
    let total = db::add_grant(&conn, &package, &today, body.minutes).map_err(internal)?;
    Ok(Json(json!({
        "package": package,
        "day": today,
        "granted_minutes": total,
    })))
}
