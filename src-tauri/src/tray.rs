use crate::models::Snapshot;
use tauri::image::Image;
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager};

pub struct TrayMenu {
    pub status: MenuItem<tauri::Wry>,
}

fn parse_hex(value: &str) -> (u8, u8, u8) {
    let trimmed = value.trim_start_matches('#');
    if trimmed.len() == 6 {
        if let (Ok(r), Ok(g), Ok(b)) = (
            u8::from_str_radix(&trimmed[0..2], 16),
            u8::from_str_radix(&trimmed[2..4], 16),
            u8::from_str_radix(&trimmed[4..6], 16),
        ) {
            return (r, g, b);
        }
    }
    (15, 118, 110)
}

/// Draws the radar tile at runtime so the tray colour can follow both the peak
/// state and the user's accent colour.
fn tray_image(accent: (u8, u8, u8), peak: bool, idle: bool) -> Image<'static> {
    const SIZE: u32 = 32;
    let (r, g, b) = if idle {
        (120, 126, 136)
    } else if peak {
        (201, 138, 18)
    } else {
        accent
    };
    let center = SIZE as f32 / 2.0;
    let radius = center - 0.6;
    let mut rgba = vec![0u8; (SIZE * SIZE * 4) as usize];

    let rings = [0.42f32, 0.72, 1.0];
    let sweep_angle = -0.7f32;

    for y in 0..SIZE {
        for x in 0..SIZE {
            let px = x as f32 + 0.5 - center;
            let py = y as f32 + 0.5 - center;
            let distance = (px * px + py * py).sqrt();
            let coverage = (radius - distance + 0.5).clamp(0.0, 1.0);
            if coverage <= 0.0 {
                continue;
            }

            let mut colour = (r, g, b);
            let mut alpha = coverage;

            // Radar rings.
            for factor in rings {
                let ring = radius * factor;
                if (distance - ring).abs() < 0.85 {
                    colour = (255, 255, 255);
                    alpha = coverage * 0.72;
                }
            }

            // Sweep wedge from -60 degrees up to the leading edge.
            let angle = py.atan2(px);
            let mut delta = angle - sweep_angle;
            while delta > std::f32::consts::PI {
                delta -= std::f32::consts::TAU;
            }
            while delta < -std::f32::consts::PI {
                delta += std::f32::consts::TAU;
            }
            let sweep = std::f32::consts::FRAC_PI_3;
            if delta < 0.0 && delta > -sweep {
                let strength = (1.0 - (-delta / sweep)).powi(2);
                colour = (
                    (colour.0 as f32 + (255.0 - colour.0 as f32) * strength) as u8,
                    (colour.1 as f32 + (255.0 - colour.1 as f32) * strength) as u8,
                    (colour.2 as f32 + (255.0 - colour.2 as f32) * strength) as u8,
                );
                alpha = coverage * (0.55 + 0.45 * strength);
            }

            // Leading edge of the sweep.
            if (angle - sweep_angle).abs() < 0.06 {
                colour = (255, 255, 255);
                alpha = coverage;
            }

            // Center dot.
            if distance < 1.9 {
                colour = (255, 255, 255);
                alpha = coverage;
            }

            let index = ((y * SIZE + x) * 4) as usize;
            rgba[index] = colour.0;
            rgba[index + 1] = colour.1;
            rgba[index + 2] = colour.2;
            rgba[index + 3] = (alpha * 255.0).round() as u8;
        }
    }

    Image::new_owned(rgba, SIZE, SIZE)
}

fn remaining_label(snapshot: &Snapshot) -> String {
    let Some(until) = snapshot.until_ms else {
        return String::new();
    };
    let minutes = ((until - snapshot.now_ms).max(0) + 30_000) / 60_000;
    if minutes >= 60 {
        format!("{}h {:02}m", minutes / 60, minutes % 60)
    } else {
        format!("{minutes}m")
    }
}

pub fn setup(app: &tauri::App) -> tauri::Result<()> {
    let status = MenuItem::with_id(app, "status", "Seeker — starting", false, None::<&str>)?;
    let show = MenuItem::with_id(app, "show", "Show Seeker", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "Quit Seeker", true, None::<&str>)?;
    let separator = PredefinedMenuItem::separator(app)?;
    let menu = Menu::with_items(app, &[&status, &separator, &show, &quit])?;
    app.manage(TrayMenu {
        status: status.clone(),
    });

    TrayIconBuilder::with_id("main-tray")
        .tooltip("Seeker — starting")
        .icon(tray_image((15, 118, 110), false, false))
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id.as_ref() {
            "show" => show_main_window(app),
            "quit" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                show_main_window(tray.app_handle());
            }
        })
        .build(app)?;
    Ok(())
}

pub fn show_main_window(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("main") {
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
    }
}

pub fn update(app: &AppHandle, snapshot: &Snapshot) {
    let Some(tray) = app.tray_by_id("main-tray") else {
        return;
    };
    let accent = parse_hex(&snapshot.settings.accent);
    let icon = tray_image(accent, snapshot.is_peak, false);
    if tray.set_icon(Some(icon)).is_err() {
        let _ = tray.set_visible(false);
        let _ = tray.set_icon(Some(tray_image(accent, snapshot.is_peak, false)));
        let _ = tray.set_visible(true);
    }

    let label = if snapshot.is_peak { "Peak" } else { "Off-peak" };
    let remaining = remaining_label(snapshot);
    let tooltip = if remaining.is_empty() {
        format!("Seeker — {label}")
    } else {
        format!("Seeker — {label} · {remaining} left")
    };
    let _ = tray.set_tooltip(Some(tooltip));

    if let Some(menu) = app.try_state::<TrayMenu>() {
        let text = if remaining.is_empty() {
            format!("{label} now")
        } else {
            format!("{label} · {remaining} left")
        };
        let _ = menu.status.set_text(text);
    }
}
