# Seeker

DeepSeek API peak and off-peak hours, live in your tray.

Seeker answers one question at a glance: **is DeepSeek billing at peak rates right now, and when does it change?** It shows a 24-hour step chart with the two peak windows, both clocks (Beijing and yours), a countdown to the next rate change, and optional desktop notifications.

## The rule it tracks

> Peak hours are 01:00–04:00 and 06:00–10:00 UTC, Monday through Friday, excluding Chinese public holidays. All other hours are off-peak, including weekends and Chinese public holidays in full. Off-peak rates are half of the peak rates.
>
> — [DeepSeek API pricing](https://api-docs.deepseek.com/quick_start/pricing)

In Beijing time that is 09:00–12:00 and 14:00–18:00 on working weekdays.

## Highlights

- **Live state** — off-peak or peak, with the reason (peak window, weekend, Chinese public holiday) and the exact moment it changes next. The hero card runs green off-peak and red at peak.
- **24-hour step chart** — peak bands, the off-peak baseline, a now marker, and the current rate level. Switch between *now centred* (±12h) and the *Beijing calendar day* in Settings.
- **Two clocks** — Beijing time is primary because DeepSeek publishes its billing windows in UTC/Beijing terms; your local time sits beside it.
- **Desktop notifications** — off-peak begins, peak begins, and a lead-time warning before peak. Suppress while the window is focused. Every event toggles independently.
- **Chinese public holiday calendar** — 2026 and 2027 statutory holidays built in (`shared/deepseek-hours.json`), plus your own extra off-peak dates.
- **Tray first** — the tray icon follows the accent colour while off-peak and turns amber during peak. Start at login, start hidden, and minimize to tray are all settings.
- **Light, dark (dark gray), and system themes** with a neutral default accent (white in dark mode, dark gray in light mode), eight presets, and a custom colour picker.
- **Zoom and type controls** — Ctrl + scroll wheel (or Ctrl +/−/0) zooms the interface, and Settings offers font family (Verdana default), text size, and an explicit zoom control.
- **Signed Windows self-updates** with configurable automatic checks.

## Packages

- Windows: NSIS installer (per-user, signed updater artifacts) and a portable `.exe`.
- Debian / Ubuntu: `.deb`. Fedora / RHEL: `.rpm`.

## Where the hours live

`shared/deepseek-hours.json` is the single source of truth for the peak windows, weekdays, and Chinese public holidays. The Rust backend embeds it (`include_str!`) and the browser preview imports the same file, so both engines always agree.

## Development

```bash
npm install
npm run tauri dev     # desktop app
npm run dev           # browser preview at http://127.0.0.1:20000
npm run build         # typecheck + production frontend
cargo test --manifest-path src-tauri/Cargo.toml
```

## Data

Settings are stored as JSON in the app config directory:

- Windows: `%APPDATA%\com.krisstian.seeker\settings.json`
- Linux: `~/.config/com.krisstian.seeker/settings.json`

## Stack

Tauri 2 (Rust) + Vue 3 + TypeScript + Vite + Tailwind CSS v4. The Rust side owns the clock, the tray, notifications, autostart, and the updater; the Vue side renders and configures.

## License

MIT
