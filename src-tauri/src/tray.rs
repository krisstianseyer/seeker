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
    (255, 255, 255)
}

/// A neutral accent is white in dark mode, so the icon would vanish on a light
/// taskbar. Match the UI instead, which resolves it to dark gray in light mode.
fn visible_accent(app: &AppHandle, accent: (u8, u8, u8)) -> (u8, u8, u8) {
    let light = app
        .get_webview_window("main")
        .and_then(|window| window.theme().ok())
        .map(|theme| theme == tauri::Theme::Light)
        .unwrap_or(false);
    let luminance =
        (0.2126 * accent.0 as f32 + 0.7152 * accent.1 as f32 + 0.0722 * accent.2 as f32) / 255.0;
    if light && luminance > 0.86 {
        (0x2f, 0x33, 0x39)
    } else {
        accent
    }
}

/// Draws the radar mark at runtime so the tray colour can follow both the peak
/// state and the user's accent colour. Rendered at 4x and box-filtered down so
/// the rings stay legible at 16 px.
fn tray_image(accent: (u8, u8, u8), peak: bool) -> Image<'static> {
    const OUT: u32 = 32;
    const SS: u32 = 4;
    const N: u32 = OUT * SS;

    let base = if peak { (201.0, 138.0, 18.0) } else { (accent.0 as f32, accent.1 as f32, accent.2 as f32) };
    let white = (255.0, 255.0, 255.0);
    let mix = |colour: (f32, f32, f32), amount: f32| -> (f32, f32, f32) {
        (
            colour.0 + (white.0 - colour.0) * amount,
            colour.1 + (white.1 - colour.1) * amount,
            colour.2 + (white.2 - colour.2) * amount,
        )
    };

    let mut rgba = vec![0u8; (OUT * OUT * 4) as usize];
    let mut acc = vec![[0f32; 4]; (OUT * OUT) as usize];

    for y in 0..N {
        for x in 0..N {
            let u = (x as f32 + 0.5) / N as f32;
            let v = (y as f32 + 0.5) / N as f32;
            let (dx, dy) = (u - 0.5, v - 0.5);
            let dist = (dx * dx + dy * dy).sqrt();

            // Rounded tile.
            let radius = 0.235f32;
            let qx = (dx.abs() - (0.5 - radius)).max(0.0);
            let qy = (dy.abs() - (0.5 - radius)).max(0.0);
            if radius - (qx * qx + qy * qy).sqrt() < 0.0 {
                continue;
            }

            let mut colour = base;
            let outer = 0.345f32;
            let angle = dy.atan2(dx);

            // Fading sweep tail.
            let start = -96f32.to_radians();
            let end = -45f32.to_radians();
            if dist <= outer && angle >= start && angle <= end {
                let t = (angle - start) / (end - start);
                colour = mix(colour, 0.06 + 0.24 * t * t);
            }

            // Rings.
            for (factor, width, alpha) in [(1.0f32, 0.030f32, 0.90f32), (0.70, 0.024, 0.60), (0.40, 0.022, 0.45)] {
                if (dist - outer * factor).abs() <= width * 0.5 {
                    colour = mix(colour, alpha);
                }
            }

            // Needle.
            let (nx, ny) = (end.cos(), end.sin());
            let along = (dx * nx + dy * ny).clamp(0.0, outer);
            let (px, py) = (dx - nx * along, dy - ny * along);
            if (px * px + py * py).sqrt() <= 0.017 {
                colour = white;
            }

            // Blips and centre marker.
            for (angle_deg, spread, radius) in [(26f32, 0.54f32, 0.046f32), (148.0, 0.80, 0.032)] {
                let ang = angle_deg.to_radians();
                let bx = (ang.cos() * outer * spread) - dx;
                let by = (ang.sin() * outer * spread) - dy;
                if (bx * bx + by * by).sqrt() <= radius {
                    colour = white;
                }
            }
            if dist <= 0.05 {
                colour = white;
            }

            let cell = (y / SS * OUT + x / SS) as usize;
            acc[cell][0] += colour.0;
            acc[cell][1] += colour.1;
            acc[cell][2] += colour.2;
            acc[cell][3] += 255.0;
        }
    }

    let samples = (SS * SS) as f32;
    for (index, pixel) in acc.iter().enumerate() {
        let alpha = (pixel[3] / samples).round().clamp(0.0, 255.0) as u8;
        if alpha == 0 {
            continue;
        }
        let weight = (pixel[3] / 255.0).max(1.0);
        let offset = index * 4;
        rgba[offset] = (pixel[0] / weight).round().clamp(0.0, 255.0) as u8;
        rgba[offset + 1] = (pixel[1] / weight).round().clamp(0.0, 255.0) as u8;
        rgba[offset + 2] = (pixel[2] / weight).round().clamp(0.0, 255.0) as u8;
        rgba[offset + 3] = alpha;
    }

    Image::new_owned(rgba, OUT, OUT)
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
        .icon(tray_image(visible_accent(app.handle(), (255, 255, 255)), false))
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
    let accent = visible_accent(app, parse_hex(&snapshot.settings.accent));
    let icon = tray_image(accent, snapshot.is_peak);
    if tray.set_icon(Some(icon)).is_err() {
        let _ = tray.set_visible(false);
        let _ = tray.set_icon(Some(tray_image(accent, snapshot.is_peak)));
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
