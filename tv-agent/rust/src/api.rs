//! Agent HTTP API: pairing, rules, status, event log, lock, grants, packages, live, static files.
//!
//! Design notes:
//! - Event log: `events` table, written in `jni_bridge::eval` on a denial (`allowed = false`).
//!   `GET /api/events?limit=` (default 50, max 500), newest first.
//! - Global lock: `lock_until` key in `globals` (RFC3339 UTC). `POST /api/lock {minutes}` sets it,
//!   `DELETE /api/lock` clears it. Enforced in `eval_in` (reason `global-lock`); the launcher is
//!   not covered by `eval` (that is decided on the Kotlin side, not by this API).
//! - Grant: separate `grants(package, day, minutes)` table rather than a negative offset in `usage`
//!   (`usage` holds values >= 0 and is a sum of time). A grant raises `daily_minutes` for today
//!   (UTC) and only applies to packages in `limit` mode.
//! - Packages: `GET /api/packages` returns packages known to the agent (rules ∪ usage ∪ grants ∪
//!   foreground). The launcher app list comes from `GET /api/apps` (pushed by `AppScanner`).
//! - Live: `GET /api/live` (polling) instead of WebSocket: no extra dependency and no long-lived
//!   connection held by the agent thread. The response has `Cache-Control: no-store`.
//!   `a11y` is `null` because the accessibility service state is not wired up yet.
//! - Static files: when `AppState::web_dir` is set, the directory is served at `/` and unknown
//!   paths outside `/api/*` get `index.html` (SPA). Unknown `/api/*` => 404.
//!
//! - `/health` and `/api/pair*` are public.
//! - All other `/api/*` require `Authorization: Bearer <token>` from the `tokens` table.
//! - A SQLite connection is opened per request via `db::init_db`.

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
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use tower_http::{
    cors::CorsLayer,
    services::{ServeDir, ServeFile},
};
use tvlatch_core::model::AppPolicy;

use crate::db::LOCK_KEY;
use crate::jni_bridge::{
    frame_captured_at, frame_snapshot, mark_preview_request, read_foreground, read_lock,
};
use crate::{auth, db};

/// Pairing code lifetime.
const PAIRING_TTL_MINUTES: i64 = 5;
const DEFAULT_EVENTS: u32 = 50;
const MAX_EVENTS: u32 = 500;
/// Maximum global lock: one week.
const MAX_LOCK_MINUTES: u32 = 7 * 24 * 60;
/// Panel API version (matches web/package.json). Used to identify the TV
/// during a subnet scan (to tell it apart from printers etc.).
const API_VERSION: &str = "0.5.0";
const API_REVISION: u32 = 1;
/// Maximum single grant: one day.
const MAX_GRANT_MINUTES: u32 = 24 * 60;

/// Process/library start (for `guard_uptime`); set on the first `router()` call.
static START: OnceLock<Instant> = OnceLock::new();

#[derive(Clone, Debug)]
pub struct AppState {
    pub db_path: String,
    /// Static files directory (e.g. `web/dist`). `None` = no static files (e.g. on the TV).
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
        .route("/api/screenshot", get(screenshot))
        .route("/api/events", get(list_events))
        .route("/api/lock", post(set_lock).delete(clear_lock))
        .route("/api/packages", get(list_packages))
        .route("/api/apps", get(list_apps))
        .route("/api/apps/:package/icon", get(app_icon))
        .route("/api/rules", get(list_rules).post(create_rule))
        .route(
            "/api/rules/:package",
            get(get_rule).put(put_rule).delete(delete_rule),
        )
        .route("/api/rules/:package/grant", post(grant_rule))
        // Unknown `/api/*` must not fall through to the static (SPA) fallback.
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

/// Middleware: checks the Bearer token for `/api/*` except `/api/pair*`.
/// CORS preflight (OPTIONS) always passes — it carries no token.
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
    Json(json!({ "status": "ok", "service": "tvlatch", "api": API_REVISION, "ver": API_VERSION }))
}

async fn api_not_found() -> StatusCode {
    StatusCode::NOT_FOUND
}

// ---------- pairing ----------

/// Simulates the TV screen: generates a code valid for 5 minutes.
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

/// Consumes a code and issues a token. 404 = unknown code, 410 = used or expired.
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

/// Shared state: global lock, foreground app, time.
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

/// A frame older than this many seconds is considered stale (CaptureService encodes ~1 fps).
const CAPTURE_FRESH_SECS: i64 = 5;

/// Screen capture state:
/// - `no-consent`  – no frame has ever arrived (no consent or the service is not running),
/// - `active`      – the last frame is fresher than `CAPTURE_FRESH_SECS`,
/// - `warming-up`  – a frame exists but is old (starting up / encoding paused).
fn capture_state(now: DateTime<Utc>) -> &'static str {
    match frame_captured_at() {
        None => "no-consent",
        Some(ts) if now - ts < Duration::seconds(CAPTURE_FRESH_SECS) => "active",
        Some(_) => "warming-up",
    }
}

/// Live state (polling). `no-store` so browsers and proxies do not keep a stale response.
async fn live(State(state): State<AppState>) -> Result<impl IntoResponse, StatusCode> {
    let conn = open(&state)?;
    let now = Utc::now();
    let mut v = snapshot(&conn, now)?;
    v["guard_uptime"] = json!(START.get().map_or(0, |s| s.elapsed().as_secs()));
    v["a11y"] = Value::Null;
    v["capture"] = json!(capture_state(now));
    Ok(([(header::CACHE_CONTROL, "no-store")], Json(v)))
}

/// The latest preview frame as JPEG. Every call renews the preview demand
/// (CaptureService only encodes frames within that window). No frame => 503 with `reason`.
async fn screenshot() -> Response {
    let now = Utc::now();
    mark_preview_request(now);
    let unavailable = |reason: &str| {
        (
            StatusCode::SERVICE_UNAVAILABLE,
            [(header::CACHE_CONTROL, "no-store")],
            Json(json!({ "reason": reason })),
        )
            .into_response()
    };
    match frame_snapshot() {
        None => unavailable("no-consent"),
        Some((ts, _)) if now - ts >= Duration::seconds(CAPTURE_FRESH_SECS) => {
            unavailable("warming-up")
        }
        Some((ts, bytes)) => (
            [
                (header::CACHE_CONTROL, "no-store".to_string()),
                (
                    axum::http::HeaderName::from_static("x-captured-at"),
                    db::rfc3339(ts),
                ),
                (header::CONTENT_TYPE, "image/jpeg".to_string()),
            ],
            bytes,
        )
            .into_response(),
    }
}

// ---------- event log ----------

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

// ---------- global lock ----------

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

/// Idempotent: no lock is still 204.
async fn clear_lock(State(state): State<AppState>) -> Result<StatusCode, StatusCode> {
    let conn = open(&state)?;
    db::delete_global(&conn, LOCK_KEY).map_err(internal)?;
    Ok(StatusCode::NO_CONTENT)
}

// ---------- packages ----------

/// Packages known to the agent (see the note at the top of this file).
async fn list_packages(State(state): State<AppState>) -> Result<Json<Vec<String>>, StatusCode> {
    let conn = open(&state)?;
    let fg = read_foreground(&conn).map_err(internal)?;
    let pkgs =
        db::known_packages(&conn, fg.as_ref().map(|f| f.package.as_str())).map_err(internal)?;
    Ok(Json(pkgs))
}

// ---------- launcher apps ----------

#[derive(Serialize)]
struct AppListItem {
    package: String,
    label: String,
    tv: bool,
    /// Icon URL, or `null` when the app has no icon.
    icon: Option<String>,
}

/// Launcher app list (icons as URLs only, no BLOBs in the response).
async fn list_apps(State(state): State<AppState>) -> Result<Json<Vec<AppListItem>>, StatusCode> {
    let conn = open(&state)?;
    let rows = db::list_apps(&conn).map_err(internal)?;
    let items = rows
        .into_iter()
        .map(|r| AppListItem {
            icon: r.has_icon.then(|| format!("/api/apps/{}/icon", r.package)),
            package: r.package,
            label: r.label,
            tv: r.is_tv,
        })
        .collect();
    Ok(Json(items))
}

/// App icon as PNG; 404 when the package or icon is missing.
async fn app_icon(
    State(state): State<AppState>,
    Path(package): Path<String>,
) -> Result<Response, StatusCode> {
    let conn = open(&state)?;
    let Some(png) = db::get_app_icon(&conn, &package).map_err(internal)? else {
        return Err(StatusCode::NOT_FOUND);
    };
    Ok((
        [
            (header::CONTENT_TYPE, "image/png"),
            (header::CACHE_CONTROL, "public,max-age=86400"),
        ],
        png,
    )
        .into_response())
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

/// Upsert at `:package`. `package` in the body must match the path.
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

// ---------- grants ----------

#[derive(Deserialize)]
struct GrantRequest {
    minutes: u32,
}

/// Adds minutes to the package's daily limit for today (UTC). Requires an existing rule.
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
