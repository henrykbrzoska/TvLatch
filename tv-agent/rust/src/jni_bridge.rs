//! JNI layer for the `com.tvlatch.guard.NativeBridge` class.
//!
//! The methods are static, so the second argument is `jclass`. Every function:
//! - converts its arguments from the JVM,
//! - catches panics (`catch_unwind`) so it never brings down the JVM,
//! - returns a `String` (JSON or plain `ok` / `error:...`).
//!
//! It also compiles on the PC (cargo test), since it is a regular crate module.

use std::net::TcpListener;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::atomic::{AtomicBool, AtomicI64, Ordering};
use std::sync::{Mutex, OnceLock};

use base64::engine::general_purpose::STANDARD as BASE64;
use base64::Engine;
use chrono::{DateTime, Duration, NaiveDate, TimeZone, Utc};
use jni::objects::{JByteArray, JClass, JString};
use jni::sys::{jint, jstring};
use jni::JNIEnv;
use rusqlite::Connection;
use serde::Deserialize;
use serde_json::{json, Value};
use tvlatch_core::eval::is_package_allowed;
use tvlatch_core::model::{AppMode, GlobalLock};

use crate::db::LOCK_KEY;
use crate::{auth, db, router, AppState};

/// Pairing code lifetime (same as in api.rs).
const PAIRING_TTL_MINUTES: i64 = 5;
/// How long "Unlock this app" keeps one package allowed.
const APP_UNLOCK_MINUTES: i64 = 60;
/// `globals` key prefix for a per-app bypass (`bypass:<package>` = RFC3339 until).
const BYPASS_PREFIX: &str = "bypass:";
/// `globals` keys: the foreground app and when it started (RFC3339, UTC).
const FG_PKG_KEY: &str = "fg_pkg";
const FG_SINCE_KEY: &str = "fg_since";
/// Maximum single foreground span (guards against TV restarts / sleep).
const MAX_FG_SPAN_HOURS: i64 = 12;

/// Size limit for a single JPEG frame from Kotlin (protects TV memory).
const MAX_FRAME_BYTES: usize = 2 * 1024 * 1024;
/// Preview demand window: every GET /api/screenshot renews it.
/// Outside the window CaptureService does not encode frames (it only drains the ImageReader).
const PREVIEW_WINDOW_SECS: i64 = 10;

static DB_PATH: OnceLock<String> = OnceLock::new();
static SERVER_STARTED: AtomicBool = AtomicBool::new(false);
/// The latest preview frame: (capture time UTC, JPEG).
static FRAME: Mutex<Option<(DateTime<Utc>, Vec<u8>)>> = Mutex::new(None);
/// Unix second of the last GET /api/screenshot (0 = never).
static PREVIEW_REQ: AtomicI64 = AtomicI64::new(0);

// ---------- helpers ----------

fn json_err(msg: impl Into<String>) -> String {
    json!({ "error": msg.into() }).to_string()
}

fn panic_message(p: Box<dyn std::any::Any + Send>) -> String {
    if let Some(s) = p.downcast_ref::<&str>() {
        (*s).to_string()
    } else if let Some(s) = p.downcast_ref::<String>() {
        s.clone()
    } else {
        "unknown panic".to_string()
    }
}

/// Reads a `JString` from the JVM. Null or a conversion error => `Err`.
fn jstr(env: &mut JNIEnv, s: &JString) -> Result<String, String> {
    let java = env.get_string(s).map_err(|e| format!("bad-arg: {e}"))?;
    Ok(java.into())
}

/// Runs the logic catching panics and returns a `jstring` (null if allocation fails).
fn run<F>(env: &mut JNIEnv, on_error: fn(String) -> String, f: F) -> jstring
where
    F: FnOnce(&mut JNIEnv) -> String,
{
    let out = match catch_unwind(AssertUnwindSafe(|| f(env))) {
        Ok(s) => s,
        Err(p) => on_error(format!("panic: {}", panic_message(p))),
    };
    match env.new_string(out) {
        Ok(js) => js.into_raw(),
        Err(_) => std::ptr::null_mut(),
    }
}

/// Variant for functions returning JSON: error => `{"error":"..."}`.
fn run_json<F>(env: &mut JNIEnv, f: F) -> jstring
where
    F: FnOnce(&mut JNIEnv) -> String,
{
    run(env, json_err, f)
}

/// Variant for functions returning `ok` / `error:...`.
fn run_text<F>(env: &mut JNIEnv, f: F) -> jstring
where
    F: FnOnce(&mut JNIEnv) -> String,
{
    run(env, |m| format!("error:{m}"), f)
}

fn finish(r: Result<Value, String>) -> String {
    match r {
        Ok(v) => v.to_string(),
        Err(e) => json_err(e),
    }
}

fn db_conn() -> Result<Connection, String> {
    let path = DB_PATH.get().ok_or("not-initialized")?;
    db::init_db(path).map_err(|e| e.to_string())
}

/// Reads the lock end from `globals`; no entry => `None`.
pub(crate) fn read_lock(conn: &Connection) -> Result<GlobalLock, String> {
    let until = match db::get_global(conn, LOCK_KEY).map_err(|e| e.to_string())? {
        None => None,
        Some(s) => Some(
            DateTime::parse_from_rfc3339(&s)
                .map_err(|e| format!("bad-lock: {e}"))?
                .with_timezone(&Utc),
        ),
    };
    Ok(GlobalLock { until })
}

// ---------- init / server ----------

fn init(path: &str) -> String {
    let stored = DB_PATH.get_or_init(|| path.to_string());
    if stored != path {
        return format!("error:already-initialized with {stored}");
    }
    match db::init_db(path) {
        Ok(_) => "ok".to_string(),
        Err(e) => format!("error:{e}"),
    }
}

fn start_server(port: i32) -> String {
    let path = match DB_PATH.get() {
        Some(p) => p.clone(),
        None => return "error:not-initialized".to_string(),
    };
    let port = match u16::try_from(port) {
        Ok(p) if p > 0 => p,
        _ => return format!("error:bad-port {port}"),
    };
    if SERVER_STARTED
        .compare_exchange(false, true, Ordering::SeqCst, Ordering::SeqCst)
        .is_err()
    {
        return "already-running".to_string();
    }

    // Bind synchronously so an error (port in use) gets back to Java as a String.
    let std_listener = match TcpListener::bind(("0.0.0.0", port)) {
        Ok(l) => l,
        Err(e) => {
            SERVER_STARTED.store(false, Ordering::SeqCst);
            return format!("error:bind {e}");
        }
    };
    if let Err(e) = std_listener.set_nonblocking(true) {
        SERVER_STARTED.store(false, Ordering::SeqCst);
        return format!("error:nonblocking {e}");
    }

    let spawned = std::thread::Builder::new()
        .name("tvlatch-agent".into())
        .spawn(move || {
            let result = catch_unwind(AssertUnwindSafe(|| -> Result<(), String> {
                let rt = tokio::runtime::Runtime::new().map_err(|e| e.to_string())?;
                rt.block_on(async {
                    let listener = tokio::net::TcpListener::from_std(std_listener)
                        .map_err(|e| e.to_string())?;
                    // On the TV there is no static directory: `/` returns 404, the API works.
                    let state = AppState {
                        db_path: path,
                        web_dir: None,
                    };
                    axum::serve(listener, router(state))
                        .await
                        .map_err(|e| e.to_string())
                })
            }));
            match result {
                Ok(Ok(())) => {}
                Ok(Err(e)) => eprintln!("tvlatch-agent: server stopped: {e}"),
                Err(p) => eprintln!("tvlatch-agent: server panic: {}", panic_message(p)),
            }
            SERVER_STARTED.store(false, Ordering::SeqCst);
        });

    match spawned {
        Ok(_) => "ok".to_string(),
        Err(e) => {
            SERVER_STARTED.store(false, Ordering::SeqCst);
            format!("error:thread {e}")
        }
    }
}

// ---------- status / eval ----------

fn status() -> Value {
    json!({
        "locked": false,
        "foreground": null,
        "heartbeat": db::rfc3339(Utc::now()),
    })
}

fn parse_utc(s: &str) -> Result<DateTime<Utc>, String> {
    DateTime::parse_from_rfc3339(s)
        .map(|t| t.with_timezone(&Utc))
        .map_err(|e| format!("bad-time: {e}"))
}

/// UTC midnight of the given day.
fn utc_midnight(day: NaiveDate) -> DateTime<Utc> {
    Utc.from_utc_datetime(&day.and_hms_opt(0, 0, 0).expect("00:00:00 is valid"))
}

/// Earliest moment counted for a foreground span (capped at `MAX_FG_SPAN_HOURS`).
fn clamp_span_start(since: DateTime<Utc>, now: DateTime<Utc>) -> DateTime<Utc> {
    since.max(now - Duration::hours(MAX_FG_SPAN_HOURS))
}

/// Decision for a package. Only denials (`allowed = false`) are written to the log.
/// A failed log write does not change the decision (enforcement comes first).
fn eval(package: &str, now_s: &str) -> Result<Value, String> {
    let now = parse_utc(now_s)?;
    let conn = db_conn()?;
    let result = eval_in(&conn, package, now)?;
    if result["allowed"] == false {
        let reason = result["reason"].as_str().unwrap_or("unknown");
        if let Err(e) = db::insert_event(&conn, &db::rfc3339(now), package, "blocked", reason) {
            eprintln!("tvlatch-agent: event log failed: {e}");
        }
    }
    Ok(result)
}

/// Pure read (no writes): today's (UTC) usage from `usage` plus the current
/// span if the package is in the foreground right now.
/// Grants from the `grants` table (minutes for today) raise `daily_minutes`.
fn eval_in(conn: &Connection, package: &str, now: DateTime<Utc>) -> Result<Value, String> {
    let policy = db::get_rule(conn, package).map_err(|e| e.to_string())?;
    let lock = read_lock(conn)?;
    let locked = lock.until.is_some_and(|u| u > now);

    let today = now.format("%Y-%m-%d").to_string();
    let policy = match policy {
        Some(mut p) => {
            let granted =
                db::get_grant_minutes(conn, package, &today).map_err(|e| e.to_string())?;
            p.daily_minutes = p.daily_minutes.saturating_add(granted);
            Some(p)
        }
        None => None,
    };
    let mut used_secs = db::get_usage_seconds(conn, package, &today).map_err(|e| e.to_string())?;
    if let Some(fg) = read_foreground(conn)? {
        if fg.package == package {
            let start = clamp_span_start(fg.since, now).max(utc_midnight(now.date_naive()));
            if now > start {
                used_secs += (now - start).num_seconds() as u64;
            }
        }
    }
    let used_minutes = u32::try_from(used_secs / 60).unwrap_or(u32::MAX);

    // A per-app bypass beats the package rule. It does not beat a whole-TV lock.
    let bypassed = !locked && bypass_active(conn, package, now)?;
    let allowed = if locked {
        false
    } else if bypassed {
        true
    } else {
        is_package_allowed(policy.as_ref(), &lock, now, used_minutes)
    };

    let reason = match policy.as_ref() {
        _ if locked => "global-lock",
        _ if bypassed => "bypass",
        None => "no-policy",
        Some(_) if allowed => "ok",
        Some(p) => match p.mode {
            AppMode::Block => "blocked",
            AppMode::Limit if used_minutes >= p.daily_minutes => "daily-limit",
            AppMode::Limit | AppMode::Allow => "outside-schedule",
        },
    };
    Ok(json!({ "allowed": allowed, "reason": reason }))
}

// ---------- foreground / usage ----------

pub(crate) struct Foreground {
    pub(crate) package: String,
    pub(crate) since: DateTime<Utc>,
}

/// The current foreground app; `None` when there is no entry.
pub(crate) fn read_foreground(conn: &Connection) -> Result<Option<Foreground>, String> {
    let package = db::get_global(conn, FG_PKG_KEY).map_err(|e| e.to_string())?;
    let since = db::get_global(conn, FG_SINCE_KEY).map_err(|e| e.to_string())?;
    match (package, since) {
        (Some(package), Some(since)) => Ok(Some(Foreground {
            package,
            since: parse_utc(&since)?,
        })),
        _ => Ok(None),
    }
}

/// Adds the time `[start, end)` to the package's usage, split at UTC day boundaries.
fn add_span(
    conn: &Connection,
    package: &str,
    start: DateTime<Utc>,
    end: DateTime<Utc>,
) -> Result<(), String> {
    let mut cur = start;
    while cur < end {
        let next_day = utc_midnight(cur.date_naive().succ_opt().ok_or("bad-date")?);
        let chunk_end = next_day.min(end);
        let secs = (chunk_end - cur).num_seconds();
        if secs > 0 {
            let day = cur.format("%Y-%m-%d").to_string();
            db::add_usage(conn, package, &day, secs as u64).map_err(|e| e.to_string())?;
        }
        cur = chunk_end;
    }
    Ok(())
}

/// Reports that `package` is in the foreground at `now`.
/// When the package changes, closes the previous span and records its usage.
/// Reporting the same package again changes nothing (fg_since stays).
fn note_foreground_in(conn: &Connection, package: &str, now: DateTime<Utc>) -> Result<(), String> {
    if package.trim().is_empty() {
        return Err("empty-package".to_string());
    }
    if let Some(prev) = read_foreground(conn)? {
        if prev.package == package {
            return Ok(());
        }
        add_span(conn, &prev.package, clamp_span_start(prev.since, now), now)?;
    }
    db::set_global(conn, FG_PKG_KEY, package).map_err(|e| e.to_string())?;
    db::set_global(conn, FG_SINCE_KEY, &db::rfc3339(now)).map_err(|e| e.to_string())?;
    Ok(())
}

fn note_foreground(package: &str, now: DateTime<Utc>) -> Result<(), String> {
    let conn = db_conn()?;
    note_foreground_in(&conn, package, now)
}

// ---------- pairing ----------

fn pair_code() -> Result<Value, String> {
    let conn = db_conn()?;
    let code = auth::gen_code();
    let token = auth::gen_token();
    let expires = Utc::now() + Duration::minutes(PAIRING_TTL_MINUTES);
    db::create_pairing(&conn, &code, &token, expires).map_err(|e| e.to_string())?;
    Ok(json!({ "code": code, "expires_at": db::rfc3339(expires) }))
}

fn bypass_key(package: &str) -> String {
    format!("{BYPASS_PREFIX}{package}")
}

/// True when this package has an unexpired bypass from "Unlock this app".
fn bypass_active(conn: &Connection, package: &str, now: DateTime<Utc>) -> Result<bool, String> {
    match db::get_global(conn, &bypass_key(package)).map_err(|e| e.to_string())? {
        Some(until) => match parse_utc(&until) {
            Ok(t) => Ok(t > now),
            Err(_) => Ok(false),
        },
        None => Ok(false),
    }
}

/// Spends a live pairing code to clear the whole-TV lock (`scope = tv`)
/// or to allow one package for [`APP_UNLOCK_MINUTES`] (`scope = app`).
/// The code is consumed and is not turned into a client token.
fn unlock_with_code(
    conn: &Connection,
    code: &str,
    package: &str,
    scope: &str,
) -> Result<Value, String> {
    let code = code.trim();
    if code.len() != 6 || !code.chars().all(|c| c.is_ascii_digit()) {
        return Err("bad-code".into());
    }
    if scope != "tv" && scope != "app" {
        return Err("bad-scope".into());
    }
    if scope == "app" && package.trim().is_empty() {
        return Err("no-package".into());
    }
    match db::consume_pairing(conn, code).map_err(|e| e.to_string())? {
        Some(_) => {}
        None => {
            return match db::pairing_status(conn, code).map_err(|e| e.to_string())? {
                None => Err("unknown-code".into()),
                Some(_) => Err("used-or-expired".into()),
            };
        }
    }
    if scope == "tv" {
        db::delete_global(conn, LOCK_KEY).map_err(|e| e.to_string())?;
        return Ok(json!({ "ok": true, "scope": "tv" }));
    }
    let until = Utc::now() + Duration::minutes(APP_UNLOCK_MINUTES);
    db::set_global(conn, &bypass_key(package), &db::rfc3339(until)).map_err(|e| e.to_string())?;
    Ok(json!({
        "ok": true,
        "scope": "app",
        "package": package,
        "until": db::rfc3339(until),
    }))
}

// ---------- rules ----------

fn rules_list() -> Result<Value, String> {
    let conn = db_conn()?;
    let rules = db::list_rules(&conn).map_err(|e| e.to_string())?;
    serde_json::to_value(rules).map_err(|e| e.to_string())
}

// ---------- launcher apps ----------

/// JSON element from Kotlin: `{"package":"..","label":"..","icon_base64":"..","tv":true}`.
#[derive(Deserialize)]
struct AppIn {
    package: String,
    #[serde(default)]
    label: String,
    #[serde(default)]
    icon_base64: Option<String>,
    #[serde(default)]
    tv: bool,
}

/// Replaces the app list. A bad icon base64 drops only the icon, not the whole app.
fn apps_set(json_in: &str) -> Result<Value, String> {
    let input: Vec<AppIn> = serde_json::from_str(json_in).map_err(|e| format!("bad-json: {e}"))?;
    let records: Vec<db::AppRecord> = input
        .into_iter()
        .filter(|a| !a.package.trim().is_empty())
        .map(|a| {
            let icon = a
                .icon_base64
                .as_deref()
                .filter(|s| !s.is_empty())
                .and_then(|s| BASE64.decode(s).ok());
            let label = if a.label.trim().is_empty() {
                a.package.clone()
            } else {
                a.label
            };
            db::AppRecord {
                package: a.package,
                label,
                icon,
                is_tv: a.tv,
            }
        })
        .collect();
    let conn = db_conn()?;
    db::replace_apps(&conn, &records).map_err(|e| e.to_string())?;
    Ok(json!({ "count": records.len() }))
}

// ---------- screen preview ----------

/// Stores a JPEG frame with time `now`. A frame that is too large is rejected (the previous one stays).
fn store_frame(now: DateTime<Utc>, bytes: Vec<u8>) -> Result<(), String> {
    if bytes.len() > MAX_FRAME_BYTES {
        return Err(format!(
            "frame-too-large: {} > {MAX_FRAME_BYTES}",
            bytes.len()
        ));
    }
    *FRAME.lock().unwrap_or_else(|e| e.into_inner()) = Some((now, bytes));
    Ok(())
}

/// A copy of the latest frame; `None` if no frame has ever arrived.
pub(crate) fn frame_snapshot() -> Option<(DateTime<Utc>, Vec<u8>)> {
    FRAME.lock().unwrap_or_else(|e| e.into_inner()).clone()
}

/// Capture time of the latest frame without copying the bytes.
pub(crate) fn frame_captured_at() -> Option<DateTime<Utc>> {
    FRAME
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .as_ref()
        .map(|(ts, _)| *ts)
}

/// Renews the preview demand (called by GET /api/screenshot).
pub(crate) fn mark_preview_request(now: DateTime<Utc>) {
    PREVIEW_REQ.store(now.timestamp(), Ordering::SeqCst);
}

/// Whether GET /api/screenshot was called within the last `PREVIEW_WINDOW_SECS` seconds.
fn preview_wanted_at(now: DateTime<Utc>) -> bool {
    let last = PREVIEW_REQ.load(Ordering::SeqCst);
    last > 0 && (0..PREVIEW_WINDOW_SECS).contains(&(now.timestamp() - last))
}

// ---------- JNI exports ----------
// Signatures: `static native` in com.tvlatch.guard.NativeBridge.

#[no_mangle]
pub extern "system" fn Java_com_tvlatch_guard_NativeBridge_nativeInit<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    db_path: JString<'local>,
) -> jstring {
    run_text(&mut env, |env| match jstr(env, &db_path) {
        Ok(p) => init(&p),
        Err(e) => format!("error:{e}"),
    })
}

#[no_mangle]
pub extern "system" fn Java_com_tvlatch_guard_NativeBridge_nativeStartServer<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    port: jint,
) -> jstring {
    run_text(&mut env, |_| start_server(port))
}

#[no_mangle]
pub extern "system" fn Java_com_tvlatch_guard_NativeBridge_nativeEval<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    package_name: JString<'local>,
    now_rfc3339: JString<'local>,
) -> jstring {
    run_json(&mut env, |env| {
        let pkg = match jstr(env, &package_name) {
            Ok(v) => v,
            Err(e) => return json_err(e),
        };
        let now = match jstr(env, &now_rfc3339) {
            Ok(v) => v,
            Err(e) => return json_err(e),
        };
        finish(eval(&pkg, &now))
    })
}

#[no_mangle]
pub extern "system" fn Java_com_tvlatch_guard_NativeBridge_nativeStatus<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
) -> jstring {
    run_json(&mut env, |_| status().to_string())
}

#[no_mangle]
pub extern "system" fn Java_com_tvlatch_guard_NativeBridge_nativePairCode<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
) -> jstring {
    run_json(&mut env, |_| finish(pair_code()))
}

/// `scope` is `tv` (clear the whole-TV lock) or `app` (allow `package` for 60 minutes).
/// Returns `{"ok":true,...}` or `{"error":"bad-code"|"unknown-code"|"used-or-expired"|...}`.
#[no_mangle]
pub extern "system" fn Java_com_tvlatch_guard_NativeBridge_nativeUnlock<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    code: JString<'local>,
    package_name: JString<'local>,
    scope: JString<'local>,
) -> jstring {
    run_json(&mut env, |env| {
        let code = match jstr(env, &code) {
            Ok(v) => v,
            Err(e) => return json_err(e),
        };
        let package = match jstr(env, &package_name) {
            Ok(v) => v,
            Err(e) => return json_err(e),
        };
        let scope = match jstr(env, &scope) {
            Ok(v) => v,
            Err(e) => return json_err(e),
        };
        let conn = match db_conn() {
            Ok(c) => c,
            Err(e) => return json_err(e),
        };
        finish(unlock_with_code(&conn, &code, &package, &scope))
    })
}

#[no_mangle]
pub extern "system" fn Java_com_tvlatch_guard_NativeBridge_nativeRules<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
) -> jstring {
    run_json(&mut env, |_| finish(rules_list()))
}

/// Replaces the launcher app list. Input: JSON array `[{package,label,icon_base64?,tv}]`.
/// Returns `{"count":N}` or `{"error":"..."}`.
#[no_mangle]
pub extern "system" fn Java_com_tvlatch_guard_NativeBridge_nativeSetApps<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    apps_json: JString<'local>,
) -> jstring {
    run_json(&mut env, |env| match jstr(env, &apps_json) {
        Ok(j) => finish(apps_set(&j)),
        Err(e) => json_err(e),
    })
}

/// Reports the foreground app. `now_rfc3339` = UTC time (RFC3339).
/// Returns `"ok"` or `{"error":"..."}`.
#[no_mangle]
pub extern "system" fn Java_com_tvlatch_guard_NativeBridge_nativeNoteForeground<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    package_name: JString<'local>,
    now_rfc3339: JString<'local>,
) -> jstring {
    run_json(&mut env, |env| {
        let pkg = match jstr(env, &package_name) {
            Ok(v) => v,
            Err(e) => return json_err(e),
        };
        let now_s = match jstr(env, &now_rfc3339) {
            Ok(v) => v,
            Err(e) => return json_err(e),
        };
        let now = match parse_utc(&now_s) {
            Ok(t) => t,
            Err(e) => return json_err(e),
        };
        match note_foreground(&pkg, now) {
            Ok(()) => "ok".to_string(),
            Err(e) => json_err(e),
        }
    })
}

/// Kotlin passes a frame JPEG from the ImageReader (CaptureService). Returns `{"ok":true}` or `{"error":"..."}`.
/// The length is checked before copying the array so large buffers are never copied.
#[no_mangle]
pub extern "system" fn Java_com_tvlatch_guard_NativeBridge_nativePutFrame<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    bytes: JByteArray<'local>,
) -> jstring {
    run_json(&mut env, |env| {
        let len = match env.get_array_length(&bytes) {
            Ok(n) => n.max(0) as usize,
            Err(e) => return json_err(format!("bad-arg: {e}")),
        };
        if len > MAX_FRAME_BYTES {
            return json_err(format!("frame-too-large: {len} > {MAX_FRAME_BYTES}"));
        }
        let data = match env.convert_byte_array(&bytes) {
            Ok(d) => d,
            Err(e) => return json_err(format!("bad-arg: {e}")),
        };
        match store_frame(Utc::now(), data) {
            Ok(()) => json!({ "ok": true }).to_string(),
            Err(e) => json_err(e),
        }
    })
}

/// `{"wanted":true}` when GET /api/screenshot was called within the last 10 s.
#[no_mangle]
pub extern "system" fn Java_com_tvlatch_guard_NativeBridge_nativePreviewWanted<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
) -> jstring {
    run_json(&mut env, |_| {
        json!({ "wanted": preview_wanted_at(Utc::now()) }).to_string()
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;
    use tvlatch_core::model::AppPolicy;

    fn mem() -> Connection {
        db::init_db(":memory:").expect("in-memory db")
    }

    // 2026-01-05 (UTC) at hour:minute.
    fn at(h: u32, m: u32) -> DateTime<Utc> {
        Utc.with_ymd_and_hms(2026, 1, 5, h, m, 0).unwrap()
    }

    fn at_day(d: u32, h: u32, m: u32) -> DateTime<Utc> {
        Utc.with_ymd_and_hms(2026, 1, d, h, m, 0).unwrap()
    }

    fn limit_rule(conn: &Connection, pkg: &str, daily: u32) {
        db::upsert_rule(
            conn,
            &AppPolicy {
                package: pkg.into(),
                mode: AppMode::Limit,
                daily_minutes: daily,
                schedule: vec![],
            },
        )
        .unwrap();
    }

    #[test]
    fn usage_accumulates_across_utc_midnight() {
        let conn = mem();
        // com.a: 01-01 23:50 -> 01-02 00:10 => 10 min on Jan 1 + 10 min on Jan 2.
        note_foreground_in(&conn, "com.a", at_day(1, 23, 50)).unwrap();
        note_foreground_in(&conn, "com.b", at_day(2, 0, 10)).unwrap();
        // com.b: 01-02 00:10 -> 00:40 => 30 min on Jan 2.
        note_foreground_in(&conn, "com.c", at_day(2, 0, 40)).unwrap();

        assert_eq!(
            db::get_usage_seconds(&conn, "com.a", "2026-01-01").unwrap(),
            600
        );
        assert_eq!(
            db::get_usage_seconds(&conn, "com.a", "2026-01-02").unwrap(),
            600
        );
        assert_eq!(
            db::get_usage_seconds(&conn, "com.b", "2026-01-02").unwrap(),
            1800
        );
        assert_eq!(
            db::get_usage_seconds(&conn, "com.b", "2026-01-01").unwrap(),
            0
        );
    }

    #[test]
    fn eval_reports_daily_limit_after_usage() {
        let conn = mem();
        limit_rule(&conn, "com.game", 30);
        // Usage from another day does not count towards today's limit.
        db::add_usage(&conn, "com.game", "2026-01-04", 999 * 60).unwrap();
        db::add_usage(&conn, "com.game", "2026-01-05", 29 * 60).unwrap();

        let r = eval_in(&conn, "com.game", at(10, 0)).unwrap();
        assert_eq!(r["allowed"], true);
        assert_eq!(r["reason"], "ok");

        // Exactly 30 min of usage => limit exhausted.
        db::add_usage(&conn, "com.game", "2026-01-05", 60).unwrap();
        let r = eval_in(&conn, "com.game", at(10, 0)).unwrap();
        assert_eq!(r["allowed"], false);
        assert_eq!(r["reason"], "daily-limit");
    }

    #[test]
    fn eval_counts_live_foreground_time() {
        let conn = mem();
        limit_rule(&conn, "com.game", 30);
        note_foreground_in(&conn, "com.game", at(10, 0)).unwrap();

        // 29 min in the foreground â€“ still allowed.
        let r = eval_in(&conn, "com.game", at(10, 29)).unwrap();
        assert_eq!(r["allowed"], true);
        // 31 min â€“ limit exceeded, even though nothing has been written to `usage` yet.
        let r = eval_in(&conn, "com.game", at(10, 31)).unwrap();
        assert_eq!(r["allowed"], false);
        assert_eq!(r["reason"], "daily-limit");
        // Eval is read-only: nothing was written to usage.
        assert_eq!(
            db::get_usage_seconds(&conn, "com.game", "2026-01-05").unwrap(),
            0
        );
    }

    #[test]
    fn note_foreground_same_package_is_idempotent() {
        let conn = mem();
        note_foreground_in(&conn, "com.a", at(10, 0)).unwrap();
        note_foreground_in(&conn, "com.a", at(10, 5)).unwrap();
        note_foreground_in(&conn, "com.a", at(10, 5)).unwrap();
        assert_eq!(
            db::get_usage_seconds(&conn, "com.a", "2026-01-05").unwrap(),
            0
        );

        // Switching package closes 20 min from 10:00 (not from the last report).
        note_foreground_in(&conn, "com.b", at(10, 20)).unwrap();
        assert_eq!(
            db::get_usage_seconds(&conn, "com.a", "2026-01-05").unwrap(),
            1200
        );

        // Reporting com.b again neither doubles com.a's usage nor counts com.b.
        note_foreground_in(&conn, "com.b", at(10, 25)).unwrap();
        assert_eq!(
            db::get_usage_seconds(&conn, "com.a", "2026-01-05").unwrap(),
            1200
        );
        assert_eq!(
            db::get_usage_seconds(&conn, "com.b", "2026-01-05").unwrap(),
            0
        );
    }

    #[test]
    fn frame_roundtrip_size_limit_and_preview_window() {
        let t1 = at(10, 0);
        store_frame(t1, vec![1, 2, 3]).unwrap();
        assert_eq!(frame_snapshot(), Some((t1, vec![1, 2, 3])));
        assert_eq!(frame_captured_at(), Some(t1));

        // A frame that is too large is rejected; the previous one stays.
        assert!(store_frame(at(10, 1), vec![0; MAX_FRAME_BYTES + 1]).is_err());
        assert_eq!(frame_snapshot(), Some((t1, vec![1, 2, 3])));

        // Preview demand: within the 10 s window => wanted, after it => not.
        mark_preview_request(t1);
        assert!(preview_wanted_at(t1 + Duration::seconds(3)));
        assert!(!preview_wanted_at(t1 + Duration::seconds(10)));
    }

    #[test]
    fn unlock_code_clears_tv_or_bypasses_one_app() {
        let conn = mem();
        let soon = Utc::now() + Duration::minutes(5);
        db::create_pairing(&conn, "111111", "tok-tv", soon).unwrap();
        db::create_pairing(&conn, "222222", "tok-app", soon).unwrap();
        db::create_pairing(
            &conn,
            "333333",
            "tok-old",
            Utc::now() - Duration::minutes(1),
        )
        .unwrap();
        db::set_global(
            &conn,
            LOCK_KEY,
            &db::rfc3339(Utc::now() + Duration::hours(1)),
        )
        .unwrap();
        db::upsert_rule(
            &conn,
            &AppPolicy {
                package: "com.game".into(),
                mode: AppMode::Block,
                daily_minutes: 0,
                schedule: vec![],
            },
        )
        .unwrap();

        assert!(unlock_with_code(&conn, "999999", "", "tv").is_err());
        assert!(unlock_with_code(&conn, "333333", "", "tv").is_err());
        // A bad code does not clear the lock.
        assert!(db::get_global(&conn, LOCK_KEY).unwrap().is_some());

        let tv = unlock_with_code(&conn, "111111", "", "tv").unwrap();
        assert_eq!(tv["scope"], "tv");
        assert!(db::get_global(&conn, LOCK_KEY).unwrap().is_none());
        // Spent: cannot pair and cannot unlock again.
        assert!(unlock_with_code(&conn, "111111", "", "tv").is_err());

        let now = Utc::now();
        assert_eq!(
            eval_in(&conn, "com.game", now).unwrap()["reason"],
            "blocked"
        );
        let app = unlock_with_code(&conn, "222222", "com.game", "app").unwrap();
        assert_eq!(app["package"], "com.game");
        let allowed = eval_in(&conn, "com.game", Utc::now()).unwrap();
        assert_eq!(allowed["allowed"], true);
        assert_eq!(allowed["reason"], "bypass");
        // A package with no rule stays allowed. A whole-TV lock still wins over a bypass.
        assert_eq!(
            eval_in(&conn, "com.other", Utc::now()).unwrap()["reason"],
            "no-policy"
        );
        db::set_global(
            &conn,
            LOCK_KEY,
            &db::rfc3339(Utc::now() + Duration::hours(1)),
        )
        .unwrap();
        assert_eq!(
            eval_in(&conn, "com.game", Utc::now()).unwrap()["reason"],
            "global-lock"
        );
    }

    #[test]
    fn note_foreground_rejects_empty_package() {
        let conn = mem();
        assert!(note_foreground_in(&conn, "  ", at(10, 0)).is_err());
        assert!(read_foreground(&conn).unwrap().is_none());
    }
}
