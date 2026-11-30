import hours from "../../shared/deepseek-hours.json";
import {
  DEFAULT_SETTINGS,
  SETTINGS_STORAGE_KEY,
  type Change,
  type ChartWindow,
  type Clock,
  type Segment,
  type Settings,
  type Snapshot,
} from "./types";

const BEIJING_OFFSET_MS = 8 * 60 * 60 * 1000;
const HOUR_MS = 60 * 60 * 1000;
const REPO_URL = "https://github.com/krisstianseyer/seeker";

function toMinutes(value: string): number {
  const [hours, minutes] = value.split(":").map(Number);
  return hours * 60 + minutes;
}

const WINDOWS = hours.utcWindows.map(([start, end]) => [toMinutes(start), toMinutes(end)] as const);
const BUILTIN_HOLIDAYS = new Set(hours.holidays);

function beijingDate(ms: number): string {
  return new Date(ms + BEIJING_OFFSET_MS).toISOString().slice(0, 10);
}

function beijingState(ms: number): { date: string; weekday: number } {
  const shifted = new Date(ms + BEIJING_OFFSET_MS);
  return {
    date: shifted.toISOString().slice(0, 10),
    weekday: shifted.getUTCDay(),
  };
}

export function evaluate(settings: Settings, ms: number): { peak: boolean; reason: string } {
  const { date, weekday } = beijingState(ms);
  const holiday =
    settings.extraHolidays.includes(date) ||
    (settings.useHolidayCalendar && BUILTIN_HOLIDAYS.has(date));
  if (holiday) return { peak: false, reason: "Chinese public holiday" };
  if (weekday === 0 || weekday === 6) return { peak: false, reason: "Weekend" };
  const utc = new Date(ms);
  const minutes = utc.getUTCHours() * 60 + utc.getUTCMinutes();
  for (const [start, end] of WINDOWS) {
    if (minutes >= start && minutes < end) return { peak: true, reason: "Peak window" };
  }
  return { peak: false, reason: "Outside peak hours" };
}

function nextHour(ms: number): number {
  return Math.floor(ms / HOUR_MS) * HOUR_MS + HOUR_MS;
}

function segmentsBetween(from: number, to: number, settings: Settings): Segment[] {
  const out: Segment[] = [];
  let cursor = from;
  while (cursor < to) {
    const peak = evaluate(settings, cursor).peak;
    const end = Math.min(nextHour(cursor), to);
    const last = out[out.length - 1];
    if (last && last.peak === peak) last.endMs = end;
    else out.push({ startMs: cursor, endMs: end, peak });
    cursor = end;
  }
  return out;
}

function upcomingChanges(now: number, settings: Settings, limit: number): Change[] {
  const changes: Change[] = [];
  let state = evaluate(settings, now).peak;
  let cursor = nextHour(now);
  for (let index = 0; index < 24 * 21 && changes.length < limit; index += 1) {
    const next = evaluate(settings, cursor).peak;
    if (next !== state) {
      changes.push({ atMs: cursor, peak: next });
      state = next;
    }
    cursor += HOUR_MS;
  }
  return changes;
}

function offsetLabel(ms: number): string {
  const total = -new Date(ms).getTimezoneOffset();
  const sign = total < 0 ? "-" : "+";
  const abs = Math.abs(total);
  return `UTC${sign}${String(Math.floor(abs / 60)).padStart(2, "0")}:${String(abs % 60).padStart(2, "0")}`;
}

function clockAt(ms: number, timeZone: string | undefined, offset: string): Clock {
  const parts = new Intl.DateTimeFormat("en-US", {
    timeZone,
    hour: "numeric",
    minute: "2-digit",
    second: "2-digit",
    hour12: true,
    weekday: "short",
    day: "2-digit",
    month: "short",
  }).formatToParts(new Date(ms));
  const pick = (type: string): string => parts.find((part) => part.type === type)?.value ?? "";
  return {
    time: `${pick("hour")}:${pick("minute")}:${pick("second")} ${pick("dayPeriod")}`,
    date: `${pick("weekday")} ${pick("day")} ${pick("month")}`,
    offset,
  };
}

function readPreviewSettings(): Settings {
  try {
    const raw = localStorage.getItem(SETTINGS_STORAGE_KEY);
    if (!raw) return DEFAULT_SETTINGS;
    return { ...DEFAULT_SETTINGS, ...(JSON.parse(raw) as Partial<Settings>) };
  } catch {
    return DEFAULT_SETTINGS;
  }
}

function windowFor(from: number, to: number, settings: Settings): ChartWindow {
  return { startMs: from, endMs: to, segments: segmentsBetween(from, to, settings) };
}

export function previewSnapshot(now = Date.now()): Snapshot {
  const settings = readPreviewSettings();
  const state = evaluate(settings, now);
  const upcoming = upcomingChanges(now, settings, 4);
  const dayStart = Math.floor((now + BEIJING_OFFSET_MS) / (24 * HOUR_MS)) * 24 * HOUR_MS - BEIJING_OFFSET_MS;

  return {
    nowMs: now,
    isPeak: state.peak,
    reason: state.reason,
    holiday: state.reason === "Chinese public holiday" ? beijingDate(now) : null,
    untilMs: upcoming[0]?.atMs ?? null,
    beijing: clockAt(now, "Asia/Shanghai", "UTC+08:00"),
    local: clockAt(now, undefined, offsetLabel(now)),
    rolling: windowFor(now - 12 * HOUR_MS, now + 12 * HOUR_MS, settings),
    day: windowFor(dayStart, dayStart + 24 * HOUR_MS, settings),
    upcoming,
    settings,
    app: {
      version: __APP_VERSION__,
      os: "web",
      repoUrl: REPO_URL,
      giveBackUrl: "https://ko-fi.com/krisstian",
      releasesUrl: `${REPO_URL}/releases/latest`,
      tauri: false,
    },
  };
}
