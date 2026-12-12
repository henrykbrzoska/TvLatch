//! Agent SQLite layer.
//!
//! `init_db` opens the file (or `:memory:`) and creates the schema idempotently.
//! Helpers take `&Connection`, so the API opens a connection per request
//! and tests use `:memory:`.

use chrono::{DateTime, SecondsFormat, Utc};
use rusqlite::types::Type;
use rusqlite::{params, Connection, OptionalExtension, Result, Row};
use tvlatch_core::model::{AppMode, AppPolicy, TimeRange};

const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS rules (
    package TEXT PRIMARY KEY,
    mode TEXT NOT NULL,
    daily_minutes INTEGER NOT NULL,
    schedule_json TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS pairings (
    code TEXT PRIMARY KEY,
    token TEXT NOT NULL,
    expires_at TEXT NOT NULL,
    used INTEGER NOT NULL DEFAULT 0
);
CREATE TABLE IF NOT EXISTS globals (
    key TEXT PRIMARY KEY,
    value TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS tokens (
    token TEXT PRIMARY KEY,
    created_at TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS usage (
    package TEXT NOT NULL,
    day TEXT NOT NULL,
    seconds INTEGER NOT NULL,
    PRIMARY KEY(package, day)
);
-- Event log: written on every eval with allowed=false.
CREATE TABLE IF NOT EXISTS events (
    id INTEGER PRIMARY KEY,
    ts TEXT NOT NULL,
    package TEXT NOT NULL,
    verdict TEXT NOT NULL,
    reason TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS events_ts ON events(ts);
-- Grants: extra minutes added to a package's daily limit on a given day.
-- A separate table instead of a negative offset in `usage`, because `usage` holds values >= 0.
CREATE TABLE IF NOT EXISTS grants (
    package TEXT NOT NULL,
    day TEXT NOT NULL,
    minutes INTEGER NOT NULL,
    PRIMARY KEY(package, day)
);
-- TV launcher apps (pushed by Kotlin via `nativeSetApps`). Icon = PNG, NULL when missing.
CREATE TABLE IF NOT EXISTS apps (
    package TEXT PRIMARY KEY,
    label TEXT,
    icon BLOB,
    is_tv INTEGER NOT NULL DEFAULT 0,
    updated TEXT
);
";

/// `globals` key holding the end of the global lock (RFC3339, UTC). No entry = not locked.
pub const LOCK_KEY: &str = "lock_until";

/// Opens the database (file or `:memory:`) and creates missing tables.
pub fn init_db(path: &str) -> Result<Connection> {
    let conn = Connection::open(path)?;
    conn.execute_batch(SCHEMA)?;
    Ok(conn)
}

/// RFC3339 in UTC with fixed width (seconds) — safe for lexicographic comparison.
pub fn rfc3339(t: DateTime<Utc>) -> String {
    t.to_rfc3339_opts(SecondsFormat::Secs, true)
}

fn conv_err(idx: usize, msg: impl std::fmt::Display) -> rusqlite::Error {
    rusqlite::Error::FromSqlConversionFailure(idx, Type::Text, msg.to_string().into())
}

fn mode_to_str(m: &AppMode) -> &'static str {
    match m {
        AppMode::Allow => "allow",
        AppMode::Block => "block",
        AppMode::Limit => "limit",
    }
}

fn mode_from_str(s: &str) -> Option<AppMode> {
    match s {
        "allow" => Some(AppMode::Allow),
        "block" => Some(AppMode::Block),
        "limit" => Some(AppMode::Limit),
        _ => None,
    }
}

// ---------- rules ----------

/// Inserts or updates the rule for a package.
pub fn upsert_rule(conn: &Connection, p: &AppPolicy) -> Result<()> {
    let schedule_json = serde_json::to_string(&p.schedule).map_err(|e| conv_err(3, e))?;
    conn.execute(
        "INSERT INTO rules (package, mode, daily_minutes, schedule_json)
         VALUES (?1, ?2, ?3, ?4)
         ON CONFLICT(package) DO UPDATE SET
            mode = excluded.mode,
            daily_minutes = excluded.daily_minutes,
            schedule_json = excluded.schedule_json",
        params![
            p.package,
            mode_to_str(&p.mode),
            p.daily_minutes as i64,
            schedule_json
        ],
    )?;
    Ok(())
}

fn row_to_policy(row: &Row<'_>) -> Result<AppPolicy> {
    let package: String = row.get(0)?;
    let mode_s: String = row.get(1)?;
    let mode =
        mode_from_str(&mode_s).ok_or_else(|| conv_err(1, format!("unknown mode {mode_s}")))?;
    let daily: i64 = row.get(2)?;
    let daily_minutes = u32::try_from(daily).map_err(|e| conv_err(2, e))?;
    let schedule_s: String = row.get(3)?;
    let schedule: Vec<TimeRange> = serde_json::from_str(&schedule_s).map_err(|e| conv_err(3, e))?;
    Ok(AppPolicy {
        package,
        mode,
        daily_minutes,
        schedule,
    })
}

pub fn get_rule(conn: &Connection, package: &str) -> Result<Option<AppPolicy>> {
    conn.query_row(
        "SELECT package, mode, daily_minutes, schedule_json FROM rules WHERE package = ?1",
        params![package],
        row_to_policy,
    )
    .optional()
}

/// Rules sorted by package name.
pub fn list_rules(conn: &Connection) -> Result<Vec<AppPolicy>> {
    let mut stmt = conn.prepare(
        "SELECT package, mode, daily_minutes, schedule_json FROM rules ORDER BY package",
    )?;
    let rows = stmt.query_map([], row_to_policy)?;
    rows.collect()
}

/// Deletes a rule. Returns `true` if something was deleted.
pub fn delete_rule(conn: &Connection, package: &str) -> Result<bool> {
    let n = conn.execute("DELETE FROM rules WHERE package = ?1", params![package])?;
    Ok(n > 0)
}

// ---------- pairings ----------

/// Stores a pairing code together with the token issued when it is consumed.
/// Reusing the same code overwrites the previous entry.
pub fn create_pairing(
    conn: &Connection,
    code: &str,
    token: &str,
    expires: DateTime<Utc>,
) -> Result<()> {
    conn.execute(
        "INSERT OR REPLACE INTO pairings (code, token, expires_at, used)
         VALUES (?1, ?2, ?3, 0)",
        params![code, token, rfc3339(expires)],
    )?;
    Ok(())
}

/// Consumes a code once: only if unused and not expired.
/// Atomic (a single UPDATE ... RETURNING), so two concurrent requests
/// never both get the token.
pub fn consume_pairing(conn: &Connection, code: &str) -> Result<Option<String>> {
    let now = rfc3339(Utc::now());
    conn.query_row(
        "UPDATE pairings SET used = 1
         WHERE code = ?1 AND used = 0 AND expires_at > ?2
         RETURNING token",
        params![code, now],
        |r| r.get(0),
    )
    .optional()
}

/// Code state without consuming it: `(expires_at, used)`, `None` if the code does not exist.
/// Used to tell 404 (unknown) from 410 (used or expired).
pub fn pairing_status(conn: &Connection, code: &str) -> Result<Option<(String, bool)>> {
    conn.query_row(
        "SELECT expires_at, used FROM pairings WHERE code = ?1",
        params![code],
        |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)? != 0)),
    )
    .optional()
}

// ---------- tokens ----------

pub fn save_token(conn: &Connection, token: &str) -> Result<()> {
    conn.execute(
        "INSERT INTO tokens (token, created_at) VALUES (?1, ?2)
         ON CONFLICT(token) DO NOTHING",
        params![token, rfc3339(Utc::now())],
    )?;
    Ok(())
}

pub fn check_token(conn: &Connection, token: &str) -> Result<bool> {
    conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM tokens WHERE token = ?1)",
        params![token],
        |r| r.get::<_, bool>(0),
    )
}

// ---------- globals ----------

pub fn set_global(conn: &Connection, key: &str, value: &str) -> Result<()> {
    conn.execute(
        "INSERT OR REPLACE INTO globals (key, value) VALUES (?1, ?2)",
        params![key, value],
    )?;
    Ok(())
}

pub fn get_global(conn: &Connection, key: &str) -> Result<Option<String>> {
    conn.query_row(
        "SELECT value FROM globals WHERE key = ?1",
        params![key],
        |r| r.get(0),
    )
    .optional()
}

pub fn delete_global(conn: &Connection, key: &str) -> Result<bool> {
    let n = conn.execute("DELETE FROM globals WHERE key = ?1", params![key])?;
    Ok(n > 0)
}

// ---------- events (log) ----------

/// Log entry returned by `GET /api/events`.
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct EventRow {
    pub ts: String,
    pub package: String,
    pub verdict: String,
    pub reason: String,
}

/// Appends an event (e.g. `verdict = "blocked"`, `reason = "daily-limit"`).
pub fn insert_event(
    conn: &Connection,
    ts: &str,
    package: &str,
    verdict: &str,
    reason: &str,
) -> Result<()> {
    conn.execute(
        "INSERT INTO events (ts, package, verdict, reason) VALUES (?1, ?2, ?3, ?4)",
        params![ts, package, verdict, reason],
    )?;
    Ok(())
}

/// The last `limit` events, newest first (by `id`, i.e. insertion order).
pub fn list_events(conn: &Connection, limit: u32) -> Result<Vec<EventRow>> {
    let mut stmt =
        conn.prepare("SELECT ts, package, verdict, reason FROM events ORDER BY id DESC LIMIT ?1")?;
    let rows = stmt.query_map(params![limit as i64], |r| {
        Ok(EventRow {
            ts: r.get(0)?,
            package: r.get(1)?,
            verdict: r.get(2)?,
            reason: r.get(3)?,
        })
    })?;
    rows.collect()
}

// ---------- grants ----------

/// Adds `minutes` to the package's grant for day `day` (UTC). Adds up with earlier grants.
pub fn add_grant(conn: &Connection, package: &str, day: &str, minutes: u32) -> Result<u32> {
    conn.execute(
        "INSERT INTO grants (package, day, minutes) VALUES (?1, ?2, ?3)
         ON CONFLICT(package, day) DO UPDATE SET
            minutes = grants.minutes + excluded.minutes",
        params![package, day, minutes as i64],
    )?;
    get_grant_minutes(conn, package, day)
}

/// Total grants for the package on day `day`; 0 when none.
pub fn get_grant_minutes(conn: &Connection, package: &str, day: &str) -> Result<u32> {
    let m: Option<i64> = conn
        .query_row(
            "SELECT minutes FROM grants WHERE package = ?1 AND day = ?2",
            params![package, day],
            |r| r.get(0),
        )
        .optional()?;
    Ok(u32::try_from(m.unwrap_or(0)).unwrap_or(u32::MAX))
}

// ---------- apps (TV launcher) ----------

/// A launcher app, stored by `nativeSetApps`.
#[derive(Debug, Clone, PartialEq)]
pub struct AppRecord {
    pub package: String,
    pub label: String,
    /// PNG; `None` = no icon (stored as NULL).
    pub icon: Option<Vec<u8>>,
    pub is_tv: bool,
}

/// App list row (without the icon BLOB; the icon is fetched separately).
#[derive(Debug, Clone, PartialEq)]
pub struct AppRow {
    pub package: String,
    pub label: String,
    pub is_tv: bool,
    pub has_icon: bool,
}

/// Replaces the whole `apps` table with a new list (DELETE + INSERT in one transaction).
/// Duplicate packages in the input: the last one wins (INSERT OR REPLACE).
pub fn replace_apps(conn: &Connection, apps: &[AppRecord]) -> Result<()> {
    let tx = conn.unchecked_transaction()?;
    tx.execute("DELETE FROM apps", [])?;
    let now = rfc3339(Utc::now());
    {
        let mut stmt = tx.prepare(
            "INSERT OR REPLACE INTO apps (package, label, icon, is_tv, updated)
             VALUES (?1, ?2, ?3, ?4, ?5)",
        )?;
        for a in apps {
            stmt.execute(params![a.package, a.label, a.icon, a.is_tv as i64, now])?;
        }
    }
    tx.commit()
}

/// Apps sorted by label (case-insensitive).
pub fn list_apps(conn: &Connection) -> Result<Vec<AppRow>> {
    let mut stmt = conn.prepare(
        "SELECT package, COALESCE(label, package), is_tv, icon IS NOT NULL
         FROM apps ORDER BY COALESCE(label, package) COLLATE NOCASE, package",
    )?;
    let rows = stmt.query_map([], |r| {
        Ok(AppRow {
            package: r.get(0)?,
            label: r.get(1)?,
            is_tv: r.get::<_, i64>(2)? != 0,
            has_icon: r.get::<_, i64>(3)? != 0,
        })
    })?;
    rows.collect()
}

/// App icon as PNG; `None` when the package or the icon is missing.
pub fn get_app_icon(conn: &Connection, package: &str) -> Result<Option<Vec<u8>>> {
    let icon: Option<Option<Vec<u8>>> = conn
        .query_row(
            "SELECT icon FROM apps WHERE package = ?1",
            params![package],
            |r| r.get(0),
        )
        .optional()?;
    Ok(icon.flatten())
}

// ---------- packages known to the agent ----------

/// Packages the agent knows something about: they have a rule, usage, a grant or are in the
/// foreground. The full installed-app list is served by `/api/apps` instead.
pub fn known_packages(conn: &Connection, fg_pkg: Option<&str>) -> Result<Vec<String>> {
    let mut stmt = conn.prepare(
        "SELECT package FROM rules
         UNION SELECT package FROM usage
         UNION SELECT package FROM grants
         ORDER BY package",
    )?;
    let mut out: Vec<String> = stmt
        .query_map([], |r| r.get::<_, String>(0))?
        .collect::<Result<_>>()?;
    if let Some(fg) = fg_pkg {
        if !out.iter().any(|p| p == fg) {
            out.push(fg.to_string());
            out.sort();
        }
    }
    Ok(out)
}

// ---------- usage ----------

/// Adds `seconds` to the package's usage on day `day` (`YYYY-MM-DD`, UTC).
/// Summing UPSERT: repeated calls for the same key add up.
pub fn add_usage(conn: &Connection, package: &str, day: &str, seconds: u64) -> Result<()> {
    let secs = i64::try_from(seconds).map_err(|e| conv_err(2, e))?;
    conn.execute(
        "INSERT INTO usage (package, day, seconds) VALUES (?1, ?2, ?3)
         ON CONFLICT(package, day) DO UPDATE SET
            seconds = usage.seconds + excluded.seconds",
        params![package, day, secs],
    )?;
    Ok(())
}

/// Package usage on day `day` (UTC) in seconds; 0 when there is no entry.
pub fn get_usage_seconds(conn: &Connection, package: &str, day: &str) -> Result<u64> {
    let secs: Option<i64> = conn
        .query_row(
            "SELECT seconds FROM usage WHERE package = ?1 AND day = ?2",
            params![package, day],
            |r| r.get(0),
        )
        .optional()?;
    u64::try_from(secs.unwrap_or(0)).map_err(|e| conv_err(0, e))
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Duration;
    use tvlatch_core::model::TimeRange;

    fn mem() -> Connection {
        init_db(":memory:").expect("in-memory db")
    }

    fn policy(pkg: &str, mode: AppMode, daily: u32) -> AppPolicy {
        AppPolicy {
            package: pkg.into(),
            mode,
            daily_minutes: daily,
            schedule: vec![],
        }
    }

    #[test]
    fn rules_upsert_list_delete() {
        let conn = mem();
        assert!(list_rules(&conn).unwrap().is_empty());

        upsert_rule(&conn, &policy("com.b.app", AppMode::Block, 0)).unwrap();
        let mut limited = policy("com.a.app", AppMode::Limit, 30);
        limited.schedule = vec![TimeRange {
            start_minutes: 540,
            end_minutes: 600,
            days: [true, false, true, false, false, false, false],
        }];
        upsert_rule(&conn, &limited).unwrap();

        let all = list_rules(&conn).unwrap();
        assert_eq!(all.len(), 2);
        assert_eq!(all[0].package, "com.a.app"); // sorted by package
        assert_eq!(all[0], limited); // the schedule round-trips through JSON

        // upsert overwrites an existing rule
        upsert_rule(&conn, &policy("com.a.app", AppMode::Allow, 0)).unwrap();
        let got = get_rule(&conn, "com.a.app").unwrap().unwrap();
        assert_eq!(got.mode, AppMode::Allow);
        assert_eq!(got.daily_minutes, 0);
        assert!(got.schedule.is_empty());
        assert_eq!(list_rules(&conn).unwrap().len(), 2);

        assert!(delete_rule(&conn, "com.b.app").unwrap());
        assert!(!delete_rule(&conn, "com.b.app").unwrap());
        assert!(get_rule(&conn, "com.b.app").unwrap().is_none());
        assert_eq!(list_rules(&conn).unwrap().len(), 1);
    }

    #[test]
    fn pairing_consumed_once() {
        let conn = mem();
        create_pairing(&conn, "123456", "tok-1", Utc::now() + Duration::minutes(5)).unwrap();

        assert_eq!(
            consume_pairing(&conn, "123456").unwrap().as_deref(),
            Some("tok-1")
        );
        assert_eq!(consume_pairing(&conn, "123456").unwrap(), None);

        let (_, used) = pairing_status(&conn, "123456").unwrap().unwrap();
        assert!(used);
    }

    #[test]
    fn pairing_expired_is_rejected() {
        let conn = mem();
        create_pairing(&conn, "654321", "tok-2", Utc::now() - Duration::minutes(1)).unwrap();

        assert_eq!(consume_pairing(&conn, "654321").unwrap(), None);
        // expired, unused: the status exists, used = false
        let (_, used) = pairing_status(&conn, "654321").unwrap().unwrap();
        assert!(!used);
    }

    #[test]
    fn pairing_unknown_code() {
        let conn = mem();
        assert_eq!(consume_pairing(&conn, "000000").unwrap(), None);
        assert!(pairing_status(&conn, "000000").unwrap().is_none());
    }

    #[test]
    fn tokens_save_and_check() {
        let conn = mem();
        assert!(!check_token(&conn, "abc").unwrap());
        save_token(&conn, "abc").unwrap();
        assert!(check_token(&conn, "abc").unwrap());
        assert!(!check_token(&conn, "abd").unwrap());
    }

    #[test]
    fn usage_sums_per_package_and_day() {
        let conn = mem();
        assert_eq!(get_usage_seconds(&conn, "com.a", "2026-01-05").unwrap(), 0);

        add_usage(&conn, "com.a", "2026-01-05", 120).unwrap();
        add_usage(&conn, "com.a", "2026-01-05", 30).unwrap();
        add_usage(&conn, "com.a", "2026-01-06", 7).unwrap();
        add_usage(&conn, "com.b", "2026-01-05", 5).unwrap();

        assert_eq!(
            get_usage_seconds(&conn, "com.a", "2026-01-05").unwrap(),
            150
        );
        assert_eq!(get_usage_seconds(&conn, "com.a", "2026-01-06").unwrap(), 7);
        assert_eq!(get_usage_seconds(&conn, "com.b", "2026-01-05").unwrap(), 5);
        assert_eq!(get_usage_seconds(&conn, "com.a", "2026-01-07").unwrap(), 0);
    }

    #[test]
    fn schema_is_idempotent() {
        let path = std::env::temp_dir().join(format!("tvlatch-usage-{}.db", std::process::id()));
        let path_s = path.to_string_lossy().to_string();
        let _ = std::fs::remove_file(&path);
        {
            let conn = init_db(&path_s).unwrap();
            add_usage(&conn, "com.a", "2026-01-05", 60).unwrap();
        }
        // reopening neither wipes data nor fails on CREATE TABLE
        let conn = init_db(&path_s).unwrap();
        assert_eq!(get_usage_seconds(&conn, "com.a", "2026-01-05").unwrap(), 60);
        drop(conn);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn globals_set_get() {
        let conn = mem();
        assert_eq!(get_global(&conn, "lock_until").unwrap(), None);
        set_global(&conn, "lock_until", "2026-01-01T00:00:00Z").unwrap();
        set_global(&conn, "lock_until", "2026-02-01T00:00:00Z").unwrap();
        assert_eq!(
            get_global(&conn, "lock_until").unwrap().as_deref(),
            Some("2026-02-01T00:00:00Z")
        );
        assert!(delete_global(&conn, "lock_until").unwrap());
        assert!(!delete_global(&conn, "lock_until").unwrap());
        assert_eq!(get_global(&conn, "lock_until").unwrap(), None);
    }

    #[test]
    fn events_log_newest_first_with_limit() {
        let conn = mem();
        assert!(list_events(&conn, 10).unwrap().is_empty());
        insert_event(&conn, "2026-01-05T10:00:00Z", "com.a", "blocked", "blocked").unwrap();
        insert_event(
            &conn,
            "2026-01-05T10:01:00Z",
            "com.b",
            "blocked",
            "global-lock",
        )
        .unwrap();
        insert_event(
            &conn,
            "2026-01-05T10:02:00Z",
            "com.c",
            "blocked",
            "daily-limit",
        )
        .unwrap();

        let all = list_events(&conn, 10).unwrap();
        assert_eq!(all.len(), 3);
        assert_eq!(all[0].package, "com.c");
        assert_eq!(all[0].reason, "daily-limit");
        assert_eq!(all[2].package, "com.a");
        assert_eq!(list_events(&conn, 1).unwrap().len(), 1);
    }

    #[test]
    fn grants_sum_per_package_and_day() {
        let conn = mem();
        assert_eq!(get_grant_minutes(&conn, "com.a", "2026-01-05").unwrap(), 0);
        assert_eq!(add_grant(&conn, "com.a", "2026-01-05", 15).unwrap(), 15);
        assert_eq!(add_grant(&conn, "com.a", "2026-01-05", 10).unwrap(), 25);
        assert_eq!(get_grant_minutes(&conn, "com.a", "2026-01-06").unwrap(), 0);
        assert_eq!(get_grant_minutes(&conn, "com.b", "2026-01-05").unwrap(), 0);
    }

    #[test]
    fn apps_replace_list_and_icon() {
        let conn = mem();
        assert!(list_apps(&conn).unwrap().is_empty());

        let rec = |pkg: &str, label: &str, icon: Option<Vec<u8>>, tv: bool| AppRecord {
            package: pkg.into(),
            label: label.into(),
            icon,
            is_tv: tv,
        };
        replace_apps(
            &conn,
            &[
                rec("com.b", "beta", Some(vec![1, 2, 3]), false),
                rec("com.a", "Alpha", None, true),
            ],
        )
        .unwrap();

        let list = list_apps(&conn).unwrap();
        assert_eq!(list.len(), 2);
        assert_eq!(list[0].package, "com.a"); // "Alpha" before "beta" (case-insensitive)
        assert!(list[0].is_tv);
        assert!(!list[0].has_icon);
        assert_eq!(list[1].package, "com.b");
        assert!(list[1].has_icon);

        assert_eq!(get_app_icon(&conn, "com.b").unwrap(), Some(vec![1, 2, 3]));
        assert_eq!(get_app_icon(&conn, "com.a").unwrap(), None);
        assert_eq!(get_app_icon(&conn, "com.none").unwrap(), None);

        // replace = full swap, old entries disappear
        replace_apps(&conn, &[rec("com.c", "", None, false)]).unwrap();
        let list = list_apps(&conn).unwrap();
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].label, ""); // replacing an empty label with the package is done in the JNI layer
        assert_eq!(get_app_icon(&conn, "com.b").unwrap(), None);
    }

    #[test]
    fn known_packages_union_and_foreground() {
        let conn = mem();
        upsert_rule(&conn, &policy("com.r", AppMode::Block, 0)).unwrap();
        add_usage(&conn, "com.u", "2026-01-05", 60).unwrap();
        add_grant(&conn, "com.g", "2026-01-05", 5).unwrap();
        assert_eq!(
            known_packages(&conn, Some("com.fg")).unwrap(),
            vec!["com.fg", "com.g", "com.r", "com.u"]
        );
        assert_eq!(
            known_packages(&conn, Some("com.r")).unwrap(),
            vec!["com.g", "com.r", "com.u"]
        );
    }
}
