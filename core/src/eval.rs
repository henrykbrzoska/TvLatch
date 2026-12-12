use chrono::{DateTime, Datelike, Timelike, Utc};

use crate::model::{AppMode, AppPolicy, GlobalLock, TimeRange};

/// Whether the package is allowed right now.
///
/// - Active global lock (`until > now`) => `false`
///   (exception: the launcher is handled by the Kotlin layer).
/// - No policy => `true`.
/// - `Block` => `false`; `Allow` => checks the schedule;
///   `Limit` => checks the schedule and `used_minutes_today >= daily_minutes`.
pub fn is_package_allowed(
    policy: Option<&AppPolicy>,
    lock: &GlobalLock,
    now: DateTime<Utc>,
    used_minutes_today: u32,
) -> bool {
    if let Some(until) = lock.until {
        if until > now {
            return false;
        }
    }

    let policy = match policy {
        Some(p) => p,
        None => return true,
    };

    match policy.mode {
        AppMode::Block => false,
        AppMode::Allow => schedule_allows(&policy.schedule, now),
        AppMode::Limit => {
            if !schedule_allows(&policy.schedule, now) {
                return false;
            }
            used_minutes_today < policy.daily_minutes
        }
    }
}

/// Empty schedule => no restriction. Non-empty => at least one range must match.
fn schedule_allows(ranges: &[TimeRange], now: DateTime<Utc>) -> bool {
    if ranges.is_empty() {
        return true;
    }
    let day = now.weekday().num_days_from_monday() as usize;
    let minute = now.hour() * 60 + now.minute();
    ranges
        .iter()
        .any(|r| r.days[day] && minute >= r.start_minutes as u32 && minute < r.end_minutes as u32)
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    // 2026-01-05 is a Monday.
    fn at(day_offset: i64, hour: u32, minute: u32) -> DateTime<Utc> {
        Utc.with_ymd_and_hms(2026, 1, 5, hour, minute, 0).unwrap()
            + chrono::Duration::days(day_offset)
    }

    fn no_lock() -> GlobalLock {
        GlobalLock { until: None }
    }

    fn policy(mode: AppMode, daily: u32, schedule: Vec<TimeRange>) -> AppPolicy {
        AppPolicy {
            package: "com.example.app".into(),
            mode,
            daily_minutes: daily,
            schedule,
        }
    }

    fn range(start: u16, end: u16, days: [bool; 7]) -> TimeRange {
        TimeRange {
            start_minutes: start,
            end_minutes: end,
            days,
        }
    }

    const ALL_DAYS: [bool; 7] = [true; 7];

    #[test]
    fn lock_blocks_everything() {
        let lock = GlobalLock {
            until: Some(at(0, 12, 0)),
        };
        let now = at(0, 10, 0);
        assert!(!is_package_allowed(None, &lock, now, 0));
        let allow = policy(AppMode::Allow, 0, vec![]);
        assert!(!is_package_allowed(Some(&allow), &lock, now, 0));
    }

    #[test]
    fn expired_lock_does_not_block() {
        let lock = GlobalLock {
            until: Some(at(0, 9, 0)),
        };
        assert!(is_package_allowed(None, &lock, at(0, 10, 0), 0));
    }

    #[test]
    fn block_mode_always_false() {
        let p = policy(AppMode::Block, 0, vec![]);
        assert!(!is_package_allowed(Some(&p), &no_lock(), at(0, 10, 0), 0));
        assert!(!is_package_allowed(Some(&p), &no_lock(), at(3, 23, 59), 0));
    }

    #[test]
    fn limit_false_after_daily_minutes_exhausted() {
        let p = policy(AppMode::Limit, 30, vec![]);
        let now = at(0, 10, 0);
        assert!(is_package_allowed(Some(&p), &no_lock(), now, 29));
        assert!(!is_package_allowed(Some(&p), &no_lock(), now, 30));
        assert!(!is_package_allowed(Some(&p), &no_lock(), now, 45));
    }

    #[test]
    fn schedule_window_allow_block() {
        // Monday 09:00-10:00.
        let sched = vec![range(
            540,
            600,
            [true, false, false, false, false, false, false],
        )];
        let p = policy(AppMode::Allow, 0, sched);
        let lock = no_lock();

        assert!(is_package_allowed(Some(&p), &lock, at(0, 9, 0), 0)); // start inclusive
        assert!(is_package_allowed(Some(&p), &lock, at(0, 9, 30), 0));
        assert!(!is_package_allowed(Some(&p), &lock, at(0, 10, 0), 0)); // end exclusive
        assert!(!is_package_allowed(Some(&p), &lock, at(0, 8, 59), 0));
        assert!(!is_package_allowed(Some(&p), &lock, at(1, 9, 30), 0)); // Tuesday
    }

    #[test]
    fn limit_respects_schedule() {
        let sched = vec![range(540, 600, ALL_DAYS)];
        let p = policy(AppMode::Limit, 60, sched);
        // Outside the schedule window – blocked despite remaining minutes.
        assert!(!is_package_allowed(Some(&p), &no_lock(), at(0, 12, 0), 0));
        // Inside the window with minutes left – allowed.
        assert!(is_package_allowed(Some(&p), &no_lock(), at(0, 9, 15), 10));
    }

    #[test]
    fn no_policy_no_lock_allowed() {
        assert!(is_package_allowed(None, &no_lock(), at(0, 10, 0), 999));
    }
}
