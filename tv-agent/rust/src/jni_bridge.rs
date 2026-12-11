//! Warstwa JNI dla klasy `com.tvlatch.guard.NativeBridge` (etap 3).
//!
//! Metody są statyczne, więc drugi argument to `jclass`. Każda funkcja:
//! - konwertuje argumenty z JVM,
//! - łapie panic (`catch_unwind`), żeby nie położyć JVM,
//! - zwraca `String` (JSON albo prosty tekst `ok` / `error:...`).
//!
//! Kompiluje się też na PC (cargo test), bo to zwykły moduł crate'u.

use std::net::TcpListener;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::OnceLock;

use chrono::{DateTime, Duration, NaiveDate, TimeZone, Utc};
use jni::objects::{JClass, JString};
use jni::sys::{jint, jstring};
use jni::JNIEnv;
use rusqlite::Connection;
use serde_json::{json, Value};
use tvlatch_core::eval::is_package_allowed;
use tvlatch_core::model::{AppMode, AppPolicy, GlobalLock};

use crate::db::LOCK_KEY;
use crate::{auth, db, router, AppState};

/// Czas życia kodu parowania (jak w api.rs).
const PAIRING_TTL_MINUTES: i64 = 5;
/// Klucze w `globals`: aplikacja na pierwszym planie i jej początek (RFC3339, UTC).
const FG_PKG_KEY: &str = "fg_pkg";
const FG_SINCE_KEY: &str = "fg_since";
/// Maksymalny pojedynczy przedział pierwszego planu (ochrona przed restartem / uśpieniem TV).
const MAX_FG_SPAN_HOURS: i64 = 12;

static DB_PATH: OnceLock<String> = OnceLock::new();
static SERVER_STARTED: AtomicBool = AtomicBool::new(false);

// ---------- helpery ----------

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

/// Odczyt `JString` z JVM. Null lub błąd konwersji => `Err`.
fn jstr(env: &mut JNIEnv, s: &JString) -> Result<String, String> {
    let java = env.get_string(s).map_err(|e| format!("bad-arg: {e}"))?;
    Ok(java.into())
}

/// Uruchamia logikę z łapaniem panic i zwraca `jstring` (null, gdy nie da się zaalokować).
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

/// Wariant dla funkcji zwracających JSON: błąd => `{"error":"..."}`.
fn run_json<F>(env: &mut JNIEnv, f: F) -> jstring
where
    F: FnOnce(&mut JNIEnv) -> String,
{
    run(env, json_err, f)
}

/// Wariant dla funkcji zwracających `ok` / `error:...`.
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

/// Odczyt końca blokady z `globals`; brak wpisu => `None`.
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

// ---------- init / serwer ----------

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

    // Bind synchronicznie, żeby błąd (zajęty port) wrócił do Javy jako String.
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
                    // Na TV bez katalogu statyków: `/` zwraca 404, API działa.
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

/// Północ UTC danego dnia.
fn utc_midnight(day: NaiveDate) -> DateTime<Utc> {
    Utc.from_utc_datetime(&day.and_hms_opt(0, 0, 0).expect("00:00:00 is valid"))
}

/// Najwcześniejszy moment liczony dla przedziału pierwszego planu (cap `MAX_FG_SPAN_HOURS`).
fn clamp_span_start(since: DateTime<Utc>, now: DateTime<Utc>) -> DateTime<Utc> {
    since.max(now - Duration::hours(MAX_FG_SPAN_HOURS))
}

/// Decyzja dla pakietu. Zapisuje do dziennika tylko odmowy (`allowed = false`).
/// Błąd zapisu do dziennika nie zmienia decyzji (egzekucja ma pierwszeństwo).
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

/// Czysty odczyt (bez zapisu): zużycie z `usage` za dziś (UTC) plus bieżący
/// przedział, jeśli badany pakiet jest właśnie na pierwszym planie.
/// Granty z tabeli `grants` (minuty na dziś) podnoszą dzienny limit `daily_minutes`.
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

    let allowed = is_package_allowed(policy.as_ref(), &lock, now, used_minutes);

    let reason = match policy.as_ref() {
        _ if locked => "global-lock",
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

// ---------- pierwszy plan / zużycie ----------

pub(crate) struct Foreground {
    pub(crate) package: String,
    pub(crate) since: DateTime<Utc>,
}

/// Aktualna aplikacja na pierwszym planie; `None`, gdy brak wpisu.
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

/// Dopisuje czas `[start, end)` do zużycia pakietu, dzieląc go na granicach dni UTC.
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

/// Zgłasza, że `package` jest na pierwszym planie w chwili `now`.
/// Przy zmianie pakietu domyka poprzedni przedział i zapisuje zużycie.
/// Ponowne zgłoszenie tego samego pakietu nic nie zmienia (fg_since zostaje).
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

// ---------- parowanie ----------

fn pair_code() -> Result<Value, String> {
    let conn = db_conn()?;
    let code = auth::gen_code();
    let token = auth::gen_token();
    let expires = Utc::now() + Duration::minutes(PAIRING_TTL_MINUTES);
    db::create_pairing(&conn, &code, &token, expires).map_err(|e| e.to_string())?;
    Ok(json!({ "code": code, "expires_at": db::rfc3339(expires) }))
}

fn pair_consume(code: &str) -> Result<Value, String> {
    let conn = db_conn()?;
    match db::consume_pairing(&conn, code).map_err(|e| e.to_string())? {
        Some(token) => {
            db::save_token(&conn, &token).map_err(|e| e.to_string())?;
            Ok(json!({ "token": token }))
        }
        None => {
            // Odpowiednik 404 (nieznany) / 410 (zużyty lub wygasły) z api.rs.
            let known = db::pairing_status(&conn, code).map_err(|e| e.to_string())?;
            Err(if known.is_some() { "gone" } else { "not-found" }.to_string())
        }
    }
}

// ---------- reguły ----------

fn rules_list() -> Result<Value, String> {
    let conn = db_conn()?;
    let rules = db::list_rules(&conn).map_err(|e| e.to_string())?;
    serde_json::to_value(rules).map_err(|e| e.to_string())
}

fn rule_upsert(rule_json: &str) -> Result<Value, String> {
    let policy: AppPolicy =
        serde_json::from_str(rule_json).map_err(|e| format!("bad-json: {e}"))?;
    if policy.package.trim().is_empty() {
        return Err("empty-package".to_string());
    }
    let conn = db_conn()?;
    db::upsert_rule(&conn, &policy).map_err(|e| e.to_string())?;
    serde_json::to_value(&policy).map_err(|e| e.to_string())
}

fn rule_delete(package: &str) -> Result<(), String> {
    let conn = db_conn()?;
    db::delete_rule(&conn, package).map_err(|e| e.to_string())?;
    Ok(())
}

// ---------- eksporty JNI ----------
// Sygnatury: `static native` w com.tvlatch.guard.NativeBridge.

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

#[no_mangle]
pub extern "system" fn Java_com_tvlatch_guard_NativeBridge_nativePairConsume<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    code: JString<'local>,
) -> jstring {
    run_json(&mut env, |env| match jstr(env, &code) {
        Ok(c) => finish(pair_consume(&c)),
        Err(e) => json_err(e),
    })
}

#[no_mangle]
pub extern "system" fn Java_com_tvlatch_guard_NativeBridge_nativeRules<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
) -> jstring {
    run_json(&mut env, |_| finish(rules_list()))
}

#[no_mangle]
pub extern "system" fn Java_com_tvlatch_guard_NativeBridge_nativeUpsertRule<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    rule_json: JString<'local>,
) -> jstring {
    run_json(&mut env, |env| match jstr(env, &rule_json) {
        Ok(r) => finish(rule_upsert(&r)),
        Err(e) => json_err(e),
    })
}

#[no_mangle]
pub extern "system" fn Java_com_tvlatch_guard_NativeBridge_nativeDeleteRule<'local>(
    mut env: JNIEnv<'local>,
    _class: JClass<'local>,
    package_name: JString<'local>,
) -> jstring {
    run_json(&mut env, |env| {
        let pkg = match jstr(env, &package_name) {
            Ok(p) => p,
            Err(e) => return json_err(e),
        };
        match rule_delete(&pkg) {
            Ok(()) => "ok".to_string(),
            Err(e) => json_err(e),
        }
    })
}

/// Zgłoszenie aplikacji na pierwszym planie. `now_rfc3339` = czas UTC (RFC3339).
/// Zwraca `"ok"` albo `{"error":"..."}`.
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

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    fn mem() -> Connection {
        db::init_db(":memory:").expect("in-memory db")
    }

    // 2026-01-05 (UTC) z godziną:minutą.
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
        // com.a: 01-01 23:50 -> 01-02 00:10 => 10 min 1 stycznia + 10 min 2 stycznia.
        note_foreground_in(&conn, "com.a", at_day(1, 23, 50)).unwrap();
        note_foreground_in(&conn, "com.b", at_day(2, 0, 10)).unwrap();
        // com.b: 01-02 00:10 -> 00:40 => 30 min 2 stycznia.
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
        // Zużycie z innego dnia nie liczy się do dzisiejszego limitu.
        db::add_usage(&conn, "com.game", "2026-01-04", 999 * 60).unwrap();
        db::add_usage(&conn, "com.game", "2026-01-05", 29 * 60).unwrap();

        let r = eval_in(&conn, "com.game", at(10, 0)).unwrap();
        assert_eq!(r["allowed"], true);
        assert_eq!(r["reason"], "ok");

        // Dokładnie 30 min zużycia => limit wyczerpany.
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

        // 29 min na pierwszym planie – jeszcze wolno.
        let r = eval_in(&conn, "com.game", at(10, 29)).unwrap();
        assert_eq!(r["allowed"], true);
        // 31 min – limit przekroczony, mimo że nic nie zostało jeszcze zapisane w `usage`.
        let r = eval_in(&conn, "com.game", at(10, 31)).unwrap();
        assert_eq!(r["allowed"], false);
        assert_eq!(r["reason"], "daily-limit");
        // Eval jest tylko odczytem: nic nie zapisano do usage.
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

        // Zmiana pakietu domyka 20 min od 10:00 (nie od ostatniego powiadomienia).
        note_foreground_in(&conn, "com.b", at(10, 20)).unwrap();
        assert_eq!(
            db::get_usage_seconds(&conn, "com.a", "2026-01-05").unwrap(),
            1200
        );

        // Ponowne zgłoszenie com.b nie dubluje zużycia com.a ani nie zalicza com.b.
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
    fn note_foreground_rejects_empty_package() {
        let conn = mem();
        assert!(note_foreground_in(&conn, "  ", at(10, 0)).is_err());
        assert!(read_foreground(&conn).unwrap().is_none());
    }
}
