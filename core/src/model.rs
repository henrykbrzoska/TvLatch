use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// Tryb polityki dla pojedynczej aplikacji.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum AppMode {
    Allow,
    Block,
    Limit,
}

/// Przedział czasu w ciągu doby z wyborem dni tygodnia.
/// `start_minutes` / `end_minutes` to minuty od północy (zakres [start, end)).
/// `days`: indeks 0 = poniedziałek ... 6 = niedziela.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct TimeRange {
    pub start_minutes: u16,
    pub end_minutes: u16,
    pub days: [bool; 7],
}

/// Harmonogram: lista przedziałów. Pusta lista = brak ograniczeń czasowych.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Schedule {
    pub ranges: Vec<TimeRange>,
}

/// Polityka dla aplikacji (pakietu Android).
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct AppPolicy {
    pub package: String,
    pub mode: AppMode,
    pub daily_minutes: u32,
    pub schedule: Vec<TimeRange>,
}

/// Globalna blokada całego TV (poza launcherem). `None` = brak blokady.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct GlobalLock {
    pub until: Option<DateTime<Utc>>,
}

/// Komenda od rodzica. `kind`: lock_now|unlock|grant|block_app|unblock_app.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Command {
    pub kind: String,
    pub package: Option<String>,
    pub minutes: Option<i32>,
}

/// Wpis dziennika zdarzeń.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Event {
    pub ts: DateTime<Utc>,
    pub kind: String,
    pub package: Option<String>,
    pub detail: Option<String>,
}
