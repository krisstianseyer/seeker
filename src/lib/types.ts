export type ThemeMode = "system" | "light" | "dark";
export type ChartMode = "rolling" | "day";
export type FontFamily = "verdana" | "segoe" | "tahoma" | "trebuchet" | "georgia" | "consolas";

export interface Settings {
  theme: ThemeMode;
  accent: string;
  chartMode: ChartMode;
  fontFamily: FontFamily;
  fontScale: number;
  zoom: number;
  peakBandStrength: number;
  notifications: boolean;
  notifyOffpeakBegins: boolean;
  notifyPeakBegins: boolean;
  peakLeadMinutes: number;
  suppressWhenFocused: boolean;
  minimizeToTray: boolean;
  startOnLogin: boolean;
  startHiddenAtLogin: boolean;
  autoUpdate: boolean;
  checkUpdatesOnLaunch: boolean;
  updateIntervalHours: number;
  useHolidayCalendar: boolean;
  extraHolidays: string[];
}

export interface Clock {
  time: string;
  date: string;
  offset: string;
}

export interface Segment {
  startMs: number;
  endMs: number;
  peak: boolean;
}

export interface ChartWindow {
  startMs: number;
  endMs: number;
  segments: Segment[];
}

export interface Change {
  atMs: number;
  peak: boolean;
}

export interface AppInfo {
  version: string;
  os: string;
  repoUrl: string;
  giveBackUrl: string;
  releasesUrl: string;
  tauri: boolean;
}

export interface Snapshot {
  nowMs: number;
  isPeak: boolean;
  reason: string;
  holiday: string | null;
  untilMs: number | null;
  beijing: Clock;
  local: Clock;
  rolling: ChartWindow;
  day: ChartWindow;
  upcoming: Change[];
  settings: Settings;
  app: AppInfo;
}

export interface UpdateInfo {
  version: string;
  notes: string | null;
  date: string | null;
}

export const SETTINGS_STORAGE_KEY = "kairos:settings";

export const DEFAULT_SETTINGS: Settings = {
  theme: "system",
  accent: "#ffffff",
  chartMode: "rolling",
  fontFamily: "verdana",
  fontScale: 1,
  zoom: 1,
  peakBandStrength: 100,
  notifications: true,
  notifyOffpeakBegins: true,
  notifyPeakBegins: true,
  peakLeadMinutes: 15,
  suppressWhenFocused: true,
  minimizeToTray: false,
  startOnLogin: true,
  startHiddenAtLogin: true,
  autoUpdate: true,
  checkUpdatesOnLaunch: true,
  updateIntervalHours: 24,
  useHolidayCalendar: true,
  extraHolidays: [],
};

export const FONT_FAMILIES: Array<{ id: FontFamily; name: string; stack: string }> = [
  { id: "verdana", name: "Verdana", stack: 'Verdana, Geneva, "Segoe UI", Tahoma, sans-serif' },
  { id: "segoe", name: "Segoe UI", stack: '"Segoe UI", Tahoma, Geneva, Verdana, sans-serif' },
  { id: "tahoma", name: "Tahoma", stack: 'Tahoma, Verdana, "Segoe UI", sans-serif' },
  { id: "trebuchet", name: "Trebuchet MS", stack: '"Trebuchet MS", "Segoe UI", Tahoma, sans-serif' },
  { id: "georgia", name: "Georgia", stack: 'Georgia, "Times New Roman", serif' },
  { id: "consolas", name: "Consolas", stack: 'Consolas, "Cascadia Mono", monospace' },
];

export const ZOOM_RANGE = { min: 0.75, max: 1.75, step: 0.05 } as const;
export const PEAK_BAND_RANGE = { min: 10, max: 100, step: 5 } as const;
export const FONT_SCALES = [0.9, 1, 1.1, 1.2, 1.3] as const;

export const ACCENT_PRESETS: Array<{ name: string; value: string }> = [
  { name: "White", value: "#ffffff" },
  { name: "Pine", value: "#166534" },
  { name: "Graphite", value: "#475569" },
  { name: "Cyan", value: "#0e7490" },
  { name: "Bronze", value: "#9a3412" },
  { name: "Amber", value: "#b45309" },
  { name: "Wine", value: "#9f1239" },
  { name: "Plum", value: "#86198f" },
];
