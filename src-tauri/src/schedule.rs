use chrono::{DateTime, Datelike, Duration, FixedOffset, NaiveDate, TimeZone, Timelike, Utc};
use serde::Deserialize;
use std::collections::HashSet;

use crate::models::{Change, ChartWindow, Segment, Settings};

#[derive(Deserialize)]
struct RawRules {
    #[serde(rename = "utcWindows")]
    utc_windows: Vec<[String; 2]>,
    weekdays: Vec<u32>,
    holidays: Vec<String>,
}

pub struct Rules {
    windows: Vec<(u32, u32)>,
    weekdays: HashSet<u32>,
    builtin: HashSet<NaiveDate>,
    tz: FixedOffset,
}

fn parse_hhmm(value: &str) -> Option<u32> {
    let (hours, minutes) = value.split_once(':')?;
    let hours: u32 = hours.trim().parse().ok()?;
    let minutes: u32 = minutes.trim().parse().ok()?;
    if hours > 23 || minutes > 59 {
        return None;
    }
    Some(hours * 60 + minutes)
}

/// DeepSeek publishes its peak windows in UTC, so the windows are matched against
/// the UTC clock. Chinese holiday dates and weekdays are matched against the
/// Beijing calendar (the two coincide for every published window).
impl Rules {
    pub fn load() -> Self {
        let raw: RawRules = serde_json::from_str(include_str!("../../shared/deepseek-hours.json"))
            .expect("shared/deepseek-hours.json must be valid");
        let windows = raw
            .utc_windows
            .iter()
            .filter_map(|pair| {
                let start = parse_hhmm(&pair[0])?;
                let end = parse_hhmm(&pair[1])?;
                (end > start).then_some((start, end))
            })
            .collect();
        Rules {
            windows,
            weekdays: raw.weekdays.into_iter().collect(),
            builtin: raw
                .holidays
                .iter()
                .filter_map(|value| NaiveDate::parse_from_str(value, "%Y-%m-%d").ok())
                .collect(),
            tz: FixedOffset::east_opt(8 * 3600).expect("UTC+8 is valid"),
        }
    }

    pub fn beijing(&self, at: DateTime<Utc>) -> DateTime<FixedOffset> {
        at.with_timezone(&self.tz)
    }

    pub fn beijing_day_start(&self, at: DateTime<Utc>) -> DateTime<Utc> {
        let local = self.beijing(at);
        let naive = local.date_naive().and_hms_opt(0, 0, 0).expect("midnight is valid");
        self.tz
            .from_local_datetime(&naive)
            .single()
            .expect("UTC+8 has no gaps")
            .with_timezone(&Utc)
    }

    pub fn holiday_on(&self, settings: &Settings, date: NaiveDate) -> Option<bool> {
        if settings
            .extra_holidays
            .iter()
            .any(|value| NaiveDate::parse_from_str(value, "%Y-%m-%d").ok() == Some(date))
        {
            return Some(true);
        }
        if settings.use_holiday_calendar && self.builtin.contains(&date) {
            return Some(true);
        }
        None
    }

    /// Returns whether `at` falls inside a DeepSeek peak window, plus the reason.
    pub fn peak_at(&self, settings: &Settings, at: DateTime<Utc>) -> (bool, &'static str) {
        let local = self.beijing(at);
        if self.holiday_on(settings, local.date_naive()).is_some() {
            return (false, "Chinese public holiday");
        }
        let weekday = local.weekday().number_from_monday();
        if !self.weekdays.contains(&weekday) {
            return (false, "Weekend");
        }
        let minutes = at.hour() * 60 + at.minute();
        for (start, end) in &self.windows {
            if minutes >= *start && minutes < *end {
                return (true, "Peak window");
            }
        }
        (false, "Outside peak hours")
    }
}

fn next_hour(at: DateTime<Utc>) -> DateTime<Utc> {
    let base = at
        .with_minute(0)
        .and_then(|value| value.with_second(0))
        .and_then(|value| value.with_nanosecond(0))
        .unwrap_or(at);
    if base <= at {
        base + Duration::hours(1)
    } else {
        base
    }
}

pub fn segments(rules: &Rules, settings: &Settings, from: DateTime<Utc>, to: DateTime<Utc>) -> Vec<Segment> {
    let mut out: Vec<Segment> = Vec::new();
    let mut cursor = from;
    while cursor < to {
        let (peak, _) = rules.peak_at(settings, cursor);
        let end = next_hour(cursor).min(to);
        match out.last_mut() {
            Some(last) if last.peak == peak => last.end_ms = end.timestamp_millis(),
            _ => out.push(Segment {
                start_ms: cursor.timestamp_millis(),
                end_ms: end.timestamp_millis(),
                peak,
            }),
        }
        cursor = end;
    }
    out
}

pub fn chart_windows(rules: &Rules, settings: &Settings, now: DateTime<Utc>) -> (ChartWindow, ChartWindow) {
    let rolling_start = now - Duration::hours(12);
    let rolling_end = now + Duration::hours(12);
    let day_start = rules.beijing_day_start(now);
    let day_end = day_start + Duration::hours(24);

    let rolling = ChartWindow {
        start_ms: rolling_start.timestamp_millis(),
        end_ms: rolling_end.timestamp_millis(),
        segments: segments(rules, settings, rolling_start, rolling_end),
    };
    let day = ChartWindow {
        start_ms: day_start.timestamp_millis(),
        end_ms: day_end.timestamp_millis(),
        segments: segments(rules, settings, day_start, day_end),
    };
    (rolling, day)
}

pub fn upcoming(
    rules: &Rules,
    settings: &Settings,
    now: DateTime<Utc>,
    limit: usize,
) -> Vec<Change> {
    let mut changes = Vec::with_capacity(limit);
    let (mut state, _) = rules.peak_at(settings, now);
    let mut cursor = next_hour(now);
    for _ in 0..(24 * 21) {
        let (next, _) = rules.peak_at(settings, cursor);
        if next != state {
            changes.push(Change {
                at_ms: cursor.timestamp_millis(),
                peak: next,
            });
            state = next;
            if changes.len() >= limit {
                break;
            }
        }
        cursor += Duration::hours(1);
    }
    changes
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::TimeZone;

    fn at(date: (i32, u32, u32), hour: u32) -> DateTime<Utc> {
        Utc.with_ymd_and_hms(date.0, date.1, date.2, hour, 0, 0)
            .single()
            .expect("valid instant")
    }

    #[test]
    fn weekday_peak_windows() {
        let rules = Rules::load();
        let settings = Settings::default();
        let day = (2026, 12, 1); // Tuesday
        assert!(rules.peak_at(&settings, at(day, 2)).0);
        assert!(rules.peak_at(&settings, at(day, 7)).0);
        assert!(!rules.peak_at(&settings, at(day, 4)).0);
        assert!(!rules.peak_at(&settings, at(day, 5)).0);
        assert!(!rules.peak_at(&settings, at(day, 10)).0);
    }

    #[test]
    fn weekends_are_off_peak() {
        let rules = Rules::load();
        let settings = Settings::default();
        let saturday = (2026, 12, 5);
        let (peak, reason) = rules.peak_at(&settings, at(saturday, 2));
        assert!(!peak);
        assert_eq!(reason, "Weekend");
    }

    #[test]
    fn public_holidays_are_off_peak() {
        let rules = Rules::load();
        let settings = Settings::default();
        let national_day = (2026, 10, 2); // Friday
        let (peak, reason) = rules.peak_at(&settings, at(national_day, 2));
        assert!(!peak);
        assert_eq!(reason, "Chinese public holiday");
    }

    #[test]
    fn calendar_can_be_disabled() {
        let rules = Rules::load();
        let mut settings = Settings::default();
        settings.use_holiday_calendar = false;
        let national_day = (2026, 10, 2);
        assert!(rules.peak_at(&settings, at(national_day, 2)).0);
    }

    #[test]
    fn extra_holidays_apply() {
        let rules = Rules::load();
        let mut settings = Settings::default();
        let day = (2026, 12, 2);
        assert!(rules.peak_at(&settings, at(day, 2)).0);
        settings.extra_holidays = vec!["2026-12-02".into()];
        assert!(!rules.peak_at(&settings, at(day, 2)).0);
    }

    #[test]
    fn transitions_line_up_with_windows() {
        let rules = Rules::load();
        let settings = Settings::default();
        let now = at((2026, 12, 1), 0);
        let changes = upcoming(&rules, &settings, now, 3);
        assert_eq!(changes.len(), 3);
        assert!(changes[0].peak);
        assert_eq!(changes[0].at_ms, at((2026, 12, 1), 1).timestamp_millis());
        assert_eq!(changes[1].at_ms, at((2026, 12, 1), 4).timestamp_millis());
        assert_eq!(changes[2].at_ms, at((2026, 12, 1), 6).timestamp_millis());
    }

    #[test]
    fn rolling_window_covers_now() {
        let rules = Rules::load();
        let settings = Settings::default();
        let now = at((2026, 12, 1), 2);
        let (rolling, day) = chart_windows(&rules, &settings, now);
        assert!(rolling.start_ms < now.timestamp_millis());
        assert!(rolling.end_ms > now.timestamp_millis());
        assert_eq!(day.end_ms - day.start_ms, 24 * 3_600_000);
        let peak_span: i64 = rolling
            .segments
            .iter()
            .filter(|segment| segment.peak)
            .map(|segment| segment.end_ms - segment.start_ms)
            .sum();
        assert_eq!(peak_span, 7 * 3_600_000);
    }
}
