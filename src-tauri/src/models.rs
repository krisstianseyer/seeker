use serde::{Deserialize, Serialize};

pub const STATUS_EVENT: &str = "kairos://snapshot";
pub const DEFAULT_ACCENT: &str = "#ffffff";
const LEGACY_ACCENT: &str = "#0f766e";
pub const REPO_URL: &str = "https://github.com/krisstianseyer/kairos";
pub const GIVE_BACK_URL: &str = "https://ko-fi.com/krisstian";
pub const RELEASES_URL: &str = "https://github.com/krisstianseyer/kairos/releases/latest";

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Settings {
    pub theme: String,
    pub accent: String,
    pub chart_mode: String,
    pub font_family: String,
    pub font_scale: f64,
    pub zoom: f64,
    pub peak_band_strength: i64,
    pub notifications: bool,
    pub notify_offpeak_begins: bool,
    pub notify_peak_begins: bool,
    pub peak_lead_minutes: i64,
    pub suppress_when_focused: bool,
    pub minimize_to_tray: bool,
    pub start_on_login: bool,
    pub start_hidden_at_login: bool,
    pub auto_update: bool,
    pub check_updates_on_launch: bool,
    pub update_interval_hours: i64,
    pub use_holiday_calendar: bool,
    pub extra_holidays: Vec<String>,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            theme: "system".into(),
            accent: DEFAULT_ACCENT.into(),
            chart_mode: "rolling".into(),
            font_family: "verdana".into(),
            font_scale: 1.0,
            zoom: 1.0,
            peak_band_strength: 100,
            notifications: true,
            notify_offpeak_begins: true,
            notify_peak_begins: true,
            peak_lead_minutes: 15,
            suppress_when_focused: true,
            minimize_to_tray: false,
            start_on_login: true,
            start_hidden_at_login: true,
            auto_update: true,
            check_updates_on_launch: true,
            update_interval_hours: 24,
            use_holiday_calendar: true,
            extra_holidays: Vec::new(),
        }
    }
}

fn valid_hex(value: &str) -> bool {
    let bytes = value.as_bytes();
    bytes.len() == 7 && bytes[0] == b'#' && bytes[1..].iter().all(|b| b.is_ascii_hexdigit())
}

impl Settings {
    pub fn sanitized(mut self) -> Self {
        if !matches!(self.theme.as_str(), "system" | "light" | "dark") {
            self.theme = "system".into();
        }
        if !matches!(self.chart_mode.as_str(), "rolling" | "day") {
            self.chart_mode = "rolling".into();
        }
        if !matches!(
            self.font_family.as_str(),
            "verdana" | "segoe" | "tahoma" | "trebuchet" | "georgia" | "consolas"
        ) {
            self.font_family = "verdana".into();
        }
        if !self.font_scale.is_finite() {
            self.font_scale = 1.0;
        }
        self.font_scale = (self.font_scale.clamp(0.85, 1.35) * 100.0).round() / 100.0;
        if !self.zoom.is_finite() {
            self.zoom = 1.0;
        }
        self.zoom = (self.zoom.clamp(0.75, 1.75) * 100.0).round() / 100.0;
        self.peak_band_strength = self.peak_band_strength.clamp(10, 100);
        if !valid_hex(&self.accent) || self.accent.eq_ignore_ascii_case(LEGACY_ACCENT) {
            self.accent = DEFAULT_ACCENT.into();
        }
        self.accent = self.accent.to_lowercase();
        self.peak_lead_minutes = self.peak_lead_minutes.clamp(0, 120);
        self.update_interval_hours = self.update_interval_hours.clamp(1, 168);
        self.extra_holidays = self
            .extra_holidays
            .into_iter()
            .map(|value| value.trim().to_string())
            .filter(|value| chrono::NaiveDate::parse_from_str(value, "%Y-%m-%d").is_ok())
            .collect::<std::collections::BTreeSet<_>>()
            .into_iter()
            .take(400)
            .collect();
        self
    }
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Clock {
    pub time: String,
    pub date: String,
    pub offset: String,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Segment {
    pub start_ms: i64,
    pub end_ms: i64,
    pub peak: bool,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ChartWindow {
    pub start_ms: i64,
    pub end_ms: i64,
    pub segments: Vec<Segment>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Change {
    pub at_ms: i64,
    pub peak: bool,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppInfo {
    pub version: String,
    pub os: String,
    pub repo_url: String,
    pub give_back_url: String,
    pub releases_url: String,
    pub tauri: bool,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Snapshot {
    pub now_ms: i64,
    pub is_peak: bool,
    pub reason: String,
    pub holiday: Option<String>,
    pub until_ms: Option<i64>,
    pub beijing: Clock,
    pub local: Clock,
    pub rolling: ChartWindow,
    pub day: ChartWindow,
    pub upcoming: Vec<Change>,
    pub settings: Settings,
    pub app: AppInfo,
}

pub fn app_info() -> AppInfo {
    AppInfo {
        version: env!("CARGO_PKG_VERSION").into(),
        os: std::env::consts::OS.into(),
        repo_url: REPO_URL.into(),
        give_back_url: GIVE_BACK_URL.into(),
        releases_url: RELEASES_URL.into(),
        tauri: true,
    }
}
