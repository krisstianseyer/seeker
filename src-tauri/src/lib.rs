mod models;
mod schedule;
mod tray;

use chrono::{DateTime, Local, TimeZone, Timelike, Utc};
use models::{app_info, Clock, Settings, Snapshot, STATUS_EVENT, DEFAULT_ACCENT};
use schedule::Rules;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use tauri::{AppHandle, Emitter, Manager, WindowEvent};
use tauri_plugin_autostart::{MacosLauncher, ManagerExt};
use tauri_plugin_notification::NotificationExt;

pub struct AppState {
    pub settings: Mutex<Settings>,
    pub focused: AtomicBool,
    pub prev_peak: Mutex<Option<bool>>,
    pub lead_sent_for: Mutex<Option<i64>>,
    pub config_dir: PathBuf,
    pub rules: Rules,
}

/// Twelve-hour clock parts for the zero-to-twenty-three hour value.
fn twelve_hour(hour: u32) -> (u32, &'static str) {
    let period = if hour < 12 { "AM" } else { "PM" };
    let hour12 = match hour % 12 {
        0 => 12,
        other => other,
    };
    (hour12, period)
}

fn clock_of<Tz: TimeZone>(moment: DateTime<Tz>) -> Clock
where
    Tz::Offset: std::fmt::Display,
{
    let (hour, period) = twelve_hour(moment.hour());
    Clock {
        time: format!("{hour}:{:02}:{:02} {period}", moment.minute(), moment.second()),
        date: moment.format("%a %d %b").to_string(),
        offset: format!("UTC{}", moment.format("%:z")),
    }
}

pub fn build_snapshot(app: &AppHandle) -> Result<Snapshot, String> {
    let state = app.state::<AppState>();
    let settings = state
        .settings
        .lock()
        .map_err(|_| "Settings lock is poisoned".to_string())?
        .clone();

    let now = Utc::now();
    let (is_peak, reason) = state.rules.peak_at(&settings, now);
    let (rolling, day) = schedule::chart_windows(&state.rules, &settings, now);
    let upcoming = schedule::upcoming(&state.rules, &settings, now, 4);
    let beijing = state.rules.beijing(now);

    Ok(Snapshot {
        now_ms: now.timestamp_millis(),
        is_peak,
        reason: reason.to_string(),
        holiday: (reason == "Chinese public holiday")
            .then(|| beijing.format("%Y-%m-%d").to_string()),
        until_ms: upcoming.first().map(|change| change.at_ms),
        beijing: clock_of(beijing),
        local: clock_of(Local::now()),
        rolling,
        day,
        upcoming,
        settings,
        app: app_info(),
    })
}

fn emit_snapshot(app: &AppHandle) {
    if let Ok(snapshot) = build_snapshot(app) {
        let _ = app.emit(STATUS_EVENT, &snapshot);
        tray::update(app, &snapshot);
    }
}

fn send(app: &AppHandle, title: &str, body: &str) {
    let _ = app
        .notification()
        .builder()
        .title(title)
        .body(body)
        .show();
}

fn beijing_time(app: &AppHandle, at_ms: i64) -> String {
    let rules = &app.state::<AppState>().rules;
    match DateTime::from_timestamp_millis(at_ms) {
        Some(instant) => {
            let local = rules.beijing(instant);
            let (hour, period) = twelve_hour(local.hour());
            format!("{hour}:{:02} {period}", local.minute())
        }
        None => "--:--".into(),
    }
}

fn check_notifications(app: &AppHandle, snapshot: &Snapshot) {
    let settings = snapshot.settings.clone();
    let state = app.state::<AppState>();
    let suppressed = settings.suppress_when_focused && state.focused.load(Ordering::SeqCst);

    let previous = {
        let Ok(mut guard) = state.prev_peak.lock() else {
            return;
        };
        let previous = *guard;
        *guard = Some(snapshot.is_peak);
        previous
    };

    if !settings.notifications {
        return;
    }

    if let Some(previous) = previous {
        if previous != snapshot.is_peak && !suppressed {
            if snapshot.is_peak && settings.notify_peak_begins {
                let body = match snapshot.upcoming.first() {
                    Some(next) => format!(
                        "DeepSeek bills peak rates now. Off-peak returns at {} Beijing.",
                        beijing_time(app, next.at_ms)
                    ),
                    None => "DeepSeek bills peak rates now.".to_string(),
                };
                send(app, "Peak hours began", &body);
            } else if !snapshot.is_peak && settings.notify_offpeak_begins {
                let body = match snapshot.upcoming.first() {
                    Some(next) => format!(
                        "Half-price rates are live until peak returns at {} Beijing.",
                        beijing_time(app, next.at_ms)
                    ),
                    None => "Half-price off-peak rates are live now.".to_string(),
                };
                send(app, "Off-peak began", &body);
            }
        }
    }

    if settings.notify_peak_begins && settings.peak_lead_minutes > 0 {
        if let Some(next) = snapshot.upcoming.iter().find(|change| change.peak) {
            let lead_ms = settings.peak_lead_minutes * 60_000;
            let remaining = next.at_ms - snapshot.now_ms;
            if remaining > 0 && remaining <= lead_ms {
                let first_time = {
                    let Ok(mut guard) = state.lead_sent_for.lock() else {
                        return;
                    };
                    if *guard == Some(next.at_ms) {
                        false
                    } else {
                        *guard = Some(next.at_ms);
                        true
                    }
                };
                if first_time {
                    let start = beijing_time(app, next.at_ms);
                    if !suppressed {
                        send(
                            app,
                            "Peek hours start soon",
                            &format!(
                                "Peak rates begin at {start} Beijing (in {} minutes).",
                                settings.peak_lead_minutes
                            ),
                        );
                    }
                }
            }
        }
    }
}

fn read_settings(dir: &Path) -> Settings {
    let path = dir.join("settings.json");
    let mut settings = std::fs::read_to_string(path)
        .ok()
        .and_then(|raw| serde_json::from_str::<Settings>(&raw).ok())
        .unwrap_or_default()
        .sanitized();

    // 1.2.0 moved the accent to a neutral (white in dark mode, dark gray in
    // light mode). Reset a saved accent once, then leave the setting alone.
    let migrated = dir.join(".accent-neutral");
    if !migrated.exists() {
        settings.accent = DEFAULT_ACCENT.into();
        let _ = write_json(dir, "settings.json", &settings);
        let _ = std::fs::write(migrated, b"1");
    }
    settings
}

fn write_json<T: serde::Serialize>(dir: &Path, name: &str, value: &T) -> Result<(), String> {
    let path = dir.join(name);
    let temp = dir.join(format!(".{name}.tmp"));
    let bytes = serde_json::to_vec_pretty(value).map_err(|err| err.to_string())?;
    std::fs::write(&temp, bytes).map_err(|err| format!("Could not write {name}: {err}"))?;
    if path.exists() {
        let _ = std::fs::remove_file(&path);
    }
    std::fs::rename(&temp, &path).map_err(|err| format!("Could not save {name}: {err}"))
}

fn sync_autostart(app: &AppHandle, settings: &Settings) {
    let manager = app.autolaunch();
    let enabled = manager.is_enabled().unwrap_or(false);
    if settings.start_on_login && !enabled {
        let _ = manager.enable();
    } else if !settings.start_on_login && enabled {
        let _ = manager.disable();
    }
}

#[tauri::command]
fn get_snapshot(app: AppHandle) -> Result<Snapshot, String> {
    build_snapshot(&app)
}

#[tauri::command]
fn save_settings(app: AppHandle, settings: Settings) -> Result<Settings, String> {
    let settings = settings.sanitized();
    {
        let state = app.state::<AppState>();
        write_json(&state.config_dir, "settings.json", &settings)?;
        *state
            .settings
            .lock()
            .map_err(|_| "Settings lock is poisoned".to_string())? = settings.clone();
        let lead_reset = state.lead_sent_for.lock();
        if let Ok(mut guard) = lead_reset {
            *guard = None;
        }
    }
    sync_autostart(&app, &settings);
    emit_snapshot(&app);
    Ok(settings)
}

#[tauri::command]
fn set_window_focused(app: AppHandle, focused: bool) {
    if let Some(state) = app.try_state::<AppState>() {
        state.focused.store(focused, Ordering::SeqCst);
    }
}

#[tauri::command]
fn should_start_hidden(app: AppHandle) -> bool {
    let state = app.state::<AppState>();
    let settings = state
        .settings
        .lock()
        .map(|value| value.clone())
        .unwrap_or_default();
    let hidden_flag = std::env::args().any(|arg| arg == "--hidden" || arg == "--autostart");
    hidden_flag && settings.start_hidden_at_login
}

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            tray::show_main_window(app);
        }))
        .plugin(tauri_plugin_autostart::init(
            MacosLauncher::LaunchAgent,
            Some(vec!["--hidden"]),
        ))
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .invoke_handler(tauri::generate_handler![
            get_snapshot,
            save_settings,
            set_window_focused,
            should_start_hidden
        ])
        .setup(|app| {
            let handle = app.handle().clone();
            let dir = handle.path().app_config_dir()?;
            std::fs::create_dir_all(&dir)?;
            let settings = read_settings(&dir);
            let rules = Rules::load();
            app.manage(AppState {
                settings: Mutex::new(settings.clone()),
                focused: AtomicBool::new(false),
                prev_peak: Mutex::new(None),
                lead_sent_for: Mutex::new(None),
                config_dir: dir,
                rules,
            });
            sync_autostart(&handle, &settings);
            tray::setup(app)?;
            if let Some(window) = app.get_webview_window("main") {
                // Pin the window (and therefore taskbar) icon to the bundled mark.
                if let Ok(icon) =
                    tauri::image::Image::from_bytes(include_bytes!("../icons/128x128@2x.png"))
                {
                    let _ = window.set_icon(icon);
                }
                let closer = handle.clone();
                window.on_window_event(move |event| {
                    if let WindowEvent::CloseRequested { .. } = event {
                        closer.exit(0);
                    }
                });
            }

            let worker = handle.clone();
            std::thread::spawn(move || loop {
                if let Ok(snapshot) = build_snapshot(&worker) {
                    let _ = worker.emit(STATUS_EVENT, &snapshot);
                    tray::update(&worker, &snapshot);
                    check_notifications(&worker, &snapshot);
                }
                std::thread::sleep(std::time::Duration::from_secs(5));
            });
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running Seeker");
}
