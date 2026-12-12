use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// Policy mode for a single app.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum AppMode {
    Allow,
    Block,
    Limit,
}

/// A time range within a day with a choice of weekdays.
/// `start_minutes` / `end_minutes` are minutes since midnight (range [start, end)).
/// `days`: index 0 = Monday ... 6 = Sunday.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct TimeRange {
    pub start_minutes: u16,
    pub end_minutes: u16,
    pub days: [bool; 7],
}

/// Schedule: a list of ranges. Empty list = no time restrictions.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Schedule {
    pub ranges: Vec<TimeRange>,
}

/// Policy for an app (Android package).
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct AppPolicy {
    pub package: String,
    pub mode: AppMode,
    pub daily_minutes: u32,
    pub schedule: Vec<TimeRange>,
}

/// Global lock of the whole TV (except the launcher). `None` = not locked.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct GlobalLock {
    pub until: Option<DateTime<Utc>>,
}

/// A command from the parent. `kind`: lock_now|unlock|grant|block_app|unblock_app.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Command {
    pub kind: String,
    pub package: Option<String>,
    pub minutes: Option<i32>,
}

/// An event log entry.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Event {
    pub ts: DateTime<Utc>,
    pub kind: String,
    pub package: Option<String>,
    pub detail: Option<String>,
}
