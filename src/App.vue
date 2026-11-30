<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref, watch } from "vue";
import { getCurrentWindow } from "@tauri-apps/api/window";
import TitleBar from "./components/TitleBar.vue";
import PeakChart from "./components/PeakChart.vue";
import SettingsPanel from "./components/SettingsPanel.vue";
import Icon from "./components/Icon.vue";
import {
  applyZoom,
  checkForUpdate,
  getSnapshot,
  installUpdate,
  isTauri,
  listenSnapshot,
  openUrl,
  refreshPreview,
  saveSettings,
  setWindowFocused,
  shouldStartHidden,
} from "./lib/api";
import {
  DEFAULT_SETTINGS,
  FONT_FAMILIES,
  ZOOM_RANGE,
  type Settings,
  type Snapshot,
  type UpdateInfo,
} from "./lib/types";

const snapshot = ref<Snapshot | null>(null);
const settingsOpen = ref(false);
const clockNow = ref(Date.now());
const saving = ref(false);
const updateInfo = ref<UpdateInfo | null>(null);
const updateBusy = ref<"idle" | "checking" | "downloading">("idle");
const updatePercent = ref<number | null>(null);
const updateError = ref<string | null>(null);
const zoomHud = ref<string | null>(null);

const win = isTauri ? getCurrentWindow() : null;
let unlistenStatus: (() => void) | null = null;
let unlistenFocus: (() => void) | null = null;
let tickTimer: number | undefined;
let updateTimer: number | undefined;
let zoomSaveTimer: number | undefined;
let zoomHudTimer: number | undefined;

const darkMedia = window.matchMedia("(prefers-color-scheme: dark)");
const systemDark = ref(darkMedia.matches);

const settings = computed(() => snapshot.value?.settings ?? DEFAULT_SETTINGS);
const app = computed(
  () =>
    snapshot.value?.app ?? {
      version: __APP_VERSION__,
      os: "web",
      repoUrl: "https://github.com/krisstianseyer/seeker",
      giveBackUrl: "https://ko-fi.com/krisstian",
      releasesUrl: "https://github.com/krisstianseyer/seeker/releases/latest",
      tauri: false,
    },
);
const isPeak = computed(() => snapshot.value?.isPeak ?? false);
const resolvedTheme = computed<"light" | "dark">(() => {
  const mode = settings.value.theme;
  if (mode === "light" || mode === "dark") return mode;
  return systemDark.value ? "dark" : "light";
});
const chart = computed(() => (settings.value.chartMode === "day" ? snapshot.value?.day : snapshot.value?.rolling));

function onSystemTheme(event: MediaQueryListEvent): void {
  systemDark.value = event.matches;
}

function hexToRgb(hex: string): [number, number, number] {
  const clean = hex.replace("#", "");
  const value = Number.parseInt(clean.length === 3 ? clean.replace(/(.)/g, "$1$1") : clean, 16);
  return [(value >> 16) & 255, (value >> 8) & 255, value & 255];
}

function rgbToHex([r, g, b]: [number, number, number]): string {
  return `#${[r, g, b].map((channel) => Math.round(Math.min(255, Math.max(0, channel))).toString(16).padStart(2, "0")).join("")}`;
}

function mix([r, g, b]: [number, number, number], target: number, amount: number): [number, number, number] {
  return [r + (target - r) * amount, g + (target - g) * amount, b + (target - b) * amount];
}

function luminance([r, g, b]: [number, number, number]): number {
  return (0.2126 * r + 0.7152 * g + 0.0722 * b) / 255;
}

function applyAccent(): void {
  const hex = settings.value.accent;
  const base = hexToRgb(hex);
  const dark = resolvedTheme.value === "dark";
  // A neutral accent is white in dark mode and dark gray in light mode.
  const neutral = luminance(base) > 0.86;
  const neutralDisplay: [number, number, number] = [0x2f, 0x33, 0x39];
  const neutralStrong: [number, number, number] = [0x17, 0x1a, 0x1e];
  const display = dark ? mix(base, 255, 0.34) : neutral ? neutralDisplay : base;
  const strong = dark ? mix(base, 255, 0.55) : neutral ? neutralStrong : mix(base, 0, 0.18);
  const onAccent = luminance(display) > 0.62 ? "#101614" : "#ffffff";
  const root = document.documentElement.style;
  root.setProperty("--accent", rgbToHex(display));
  root.setProperty("--accent-strong", rgbToHex(strong));
  root.setProperty("--accent-on", onAccent);
}

function applyTheme(): void {
  const theme = resolvedTheme.value;
  document.documentElement.classList.toggle("dark", theme === "dark");
  document.documentElement.style.colorScheme = theme;
  if (win) {
    const mode = settings.value.theme;
    void win.setTheme(mode === "light" || mode === "dark" ? mode : null).catch(() => {});
  }
}

watch(
  [resolvedTheme, () => settings.value.accent],
  () => {
    applyTheme();
    applyAccent();
  },
  { immediate: true },
);

function applyTypography(): void {
  const family = FONT_FAMILIES.find((entry) => entry.id === settings.value.fontFamily) ?? FONT_FAMILIES[0];
  const root = document.documentElement;
  root.style.setProperty("--font-app", family.stack);
  root.style.setProperty("--fs", String(settings.value.fontScale));
}

function clampZoom(value: number): number {
  const rounded = Math.round(value * 100) / 100;
  return Math.min(ZOOM_RANGE.max, Math.max(ZOOM_RANGE.min, rounded));
}

function setZoom(value: number): void {
  const zoom = clampZoom(value);
  if (snapshot.value) snapshot.value.settings = { ...settings.value, zoom };
  void applyZoom(zoom);
  zoomHud.value = `${Math.round(zoom * 100)}%`;
  window.clearTimeout(zoomHudTimer);
  zoomHudTimer = window.setTimeout(() => (zoomHud.value = null), 1_100);
  window.clearTimeout(zoomSaveTimer);
  zoomSaveTimer = window.setTimeout(() => void updateSettings({ zoom }), 450);
}

function onWheel(event: WheelEvent): void {
  if (!event.ctrlKey) return;
  event.preventDefault();
  setZoom(settings.value.zoom + (event.deltaY < 0 ? ZOOM_RANGE.step : -ZOOM_RANGE.step));
}

watch([() => settings.value.fontFamily, () => settings.value.fontScale], applyTypography, {
  immediate: true,
});
watch(() => settings.value.zoom, (zoom) => void applyZoom(zoom), { immediate: true });

const beijingTime = (ms: number): string =>
  new Intl.DateTimeFormat("en-US", { timeZone: "Asia/Shanghai", hour: "numeric", minute: "2-digit", hour12: true }).format(new Date(ms));
const localTime = (ms: number): string =>
  new Intl.DateTimeFormat("en-US", { hour: "numeric", minute: "2-digit", hour12: true }).format(new Date(ms));
const beijingDay = (ms: number): string =>
  new Intl.DateTimeFormat("en-GB", { timeZone: "Asia/Shanghai", weekday: "short" }).format(new Date(ms));

const beijingClock = computed(() => {
  const parts = new Intl.DateTimeFormat("en-US", {
    timeZone: "Asia/Shanghai",
    hour: "numeric",
    minute: "2-digit",
    second: "2-digit",
    hour12: true,
    weekday: "short",
    day: "2-digit",
    month: "short",
  }).formatToParts(new Date(clockNow.value));
  const pick = (type: string): string => parts.find((part) => part.type === type)?.value ?? "";
  return {
    time: `${pick("hour")}:${pick("minute")}:${pick("second")} ${pick("dayPeriod")}`,
    date: `${pick("weekday")} ${pick("day")} ${pick("month")}`,
  };
});

const localClock = computed(() => {
  const parts = new Intl.DateTimeFormat("en-US", {
    hour: "numeric",
    minute: "2-digit",
    second: "2-digit",
    hour12: true,
    weekday: "short",
    day: "2-digit",
    month: "short",
  }).formatToParts(new Date(clockNow.value));
  const pick = (type: string): string => parts.find((part) => part.type === type)?.value ?? "";
  return {
    time: `${pick("hour")}:${pick("minute")}:${pick("second")} ${pick("dayPeriod")}`,
    date: `${pick("weekday")} ${pick("day")} ${pick("month")}`,
  };
});

function formatDuration(ms: number): string {
  const totalMinutes = Math.round(ms / 60_000);
  if (totalMinutes <= 0) return "now";
  const days = Math.floor(totalMinutes / 1440);
  if (days >= 1) return `${days}d ${Math.floor((totalMinutes % 1440) / 60)}h`;
  const hours = Math.floor(totalMinutes / 60);
  const minutes = totalMinutes % 60;
  return hours ? `${hours}h ${String(minutes).padStart(2, "0")}m` : `${minutes}m`;
}

const hero = computed(() => {
  const data = snapshot.value;
  if (!data) {
    return {
      title: "Starting…",
      detail: "Reading the DeepSeek billing window.",
      caption: "loading",
      rate: "",
      reason: "",
      peak: false,
      countdown: "—",
    };
  }
  const until = data.untilMs;
  return {
    title: data.isPeak ? "Peak" : "Off-peak",
    detail: until
      ? data.isPeak
        ? `Double rates until ${beijingTime(until)} Beijing · ${localTime(until)} local`
        : `Half price until ${beijingTime(until)} Beijing · ${localTime(until)} local`
      : data.isPeak
        ? "Double rates are in effect."
        : "Half-price rates are in effect.",
    caption: data.isPeak ? "until off-peak" : "until peak",
    rate: data.isPeak ? "2× rate" : "−50%",
    reason: data.reason,
    peak: data.isPeak,
    countdown: until ? formatDuration(until - clockNow.value) : "—",
  };
});

const heroTone = computed(() =>
  hero.value.peak ? "border-hero-peak-line bg-hero-peak-soft" : "border-hero-off-line bg-hero-off-soft",
);
const heroAccent = computed(() => (hero.value.peak ? "text-hero-peak" : "text-hero-off"));

const chartCaption = computed(() =>
  settings.value.chartMode === "day"
    ? "Beijing calendar day with both peak windows"
    : "Twelve hours either side of now",
);

function stamp(ms: number): string {
  return `${beijingDay(ms)} ${beijingTime(ms)} Beijing · ${localTime(ms)} local`;
}

async function applySnapshot(next: Snapshot): Promise<void> {
  snapshot.value = next;
}

async function load(): Promise<void> {
  try {
    snapshot.value = await getSnapshot();
  } catch {
    /* keep the last snapshot */
  }
}

async function updateSettings(patch: Partial<Settings>): Promise<void> {
  const next = { ...settings.value, ...patch };
  if (snapshot.value) snapshot.value.settings = next;
  saving.value = true;
  try {
    const saved = await saveSettings(next);
    if (snapshot.value) snapshot.value.settings = saved;
  } catch {
    await load();
  } finally {
    saving.value = false;
  }
  const fresh = refreshPreview();
  if (fresh) snapshot.value = fresh;
}

async function runUpdateCheck(manual = false): Promise<void> {
  if (!isTauri) {
    if (manual) updateError.value = "Updates are checked in the desktop app only.";
    return;
  }
  if (updateBusy.value !== "idle") return;
  updateBusy.value = "checking";
  updateError.value = null;
  try {
    updateInfo.value = await checkForUpdate();
    localStorage.setItem("seeker:last-update-check", String(Date.now()));
    if (manual && !updateInfo.value) updateError.value = "Seeker is up to date.";
  } catch (error) {
    if (manual) updateError.value = String(error).replace(/^Error:\s*/, "");
  } finally {
    updateBusy.value = "idle";
  }
}

async function installFoundUpdate(): Promise<void> {
  if (!updateInfo.value) return;
  updateBusy.value = "downloading";
  updateError.value = null;
  updatePercent.value = 0;
  try {
    await installUpdate((percent) => {
      updatePercent.value = percent;
    });
  } catch (error) {
    updateError.value = String(error).replace(/^Error:\s*/, "");
    updateBusy.value = "idle";
  }
}

function runUpdateSchedule(): void {
  if (!isTauri || !settings.value.autoUpdate) return;
  const last = Number(localStorage.getItem("seeker:last-update-check") ?? 0);
  if (Date.now() - last >= settings.value.updateIntervalHours * 3_600_000) void runUpdateCheck(false);
}

function onKeydown(event: KeyboardEvent): void {
  if (event.key === "Escape" && settingsOpen.value) {
    settingsOpen.value = false;
    return;
  }
  const mod = event.ctrlKey || event.metaKey;
  if (!mod) return;
  if (event.key === ",") {
    event.preventDefault();
    settingsOpen.value = !settingsOpen.value;
    return;
  }
  if (event.key === "=" || event.key === "+") {
    event.preventDefault();
    setZoom(settings.value.zoom + ZOOM_RANGE.step);
    return;
  }
  if (event.key === "-") {
    event.preventDefault();
    setZoom(settings.value.zoom - ZOOM_RANGE.step);
    return;
  }
  if (event.key === "0") {
    event.preventDefault();
    setZoom(1);
  }
}

onMounted(async () => {
  window.addEventListener("keydown", onKeydown);
  window.addEventListener("wheel", onWheel, { passive: false });
  darkMedia.addEventListener("change", onSystemTheme);
  tickTimer = window.setInterval(() => (clockNow.value = Date.now()), 1_000);

  unlistenStatus = await listenSnapshot((next) => void applySnapshot(next));
  await load();

  if (win) {
    try {
      if (!(await shouldStartHidden())) {
        await win.show();
        await win.setFocus();
      }
    } catch {
      /* leave the window hidden if the startup flag cannot be read */
    }
    try {
      unlistenFocus = await win.onFocusChanged(({ payload }) => {
        void setWindowFocused(payload);
      });
      void setWindowFocused(await win.isFocused());
    } catch {
      /* notifications fall back to always-on */
    }
  }

  if (settings.value.autoUpdate && settings.value.checkUpdatesOnLaunch) {
    window.setTimeout(() => void runUpdateCheck(false), 2_500);
  }
  updateTimer = window.setInterval(runUpdateSchedule, 10 * 60_000);
});

onUnmounted(() => {
  window.removeEventListener("keydown", onKeydown);
  window.removeEventListener("wheel", onWheel);
  darkMedia.removeEventListener("change", onSystemTheme);
  window.clearInterval(tickTimer);
  window.clearInterval(updateTimer);
  window.clearTimeout(zoomSaveTimer);
  window.clearTimeout(zoomHudTimer);
  unlistenStatus?.();
  unlistenFocus?.();
});
</script>

<template>
  <div class="flex h-full flex-col overflow-hidden rounded-[12px] border border-line bg-shell">
    <TitleBar :minimize-to-tray="settings.minimizeToTray" :peak="isPeak" />

    <main
      class="relative mx-1.5 mb-1.5 flex min-h-0 flex-1 flex-col px-4 pb-2 pt-3"
    >
      <SettingsPanel
        v-if="snapshot && settingsOpen"
        :settings="settings"
        :app="app"
        :saving="saving"
        :update-info="updateInfo"
        :update-busy="updateBusy"
        :update-percent="updatePercent"
        :update-error="updateError"
        @close="settingsOpen = false"
        @update="updateSettings"
        @check-update="runUpdateCheck(true)"
        @install-update="installFoundUpdate"
        @open-url="openUrl"
      />

      <template v-else-if="snapshot">
        <div class="flex min-h-0 flex-1 flex-col overflow-y-auto pr-0.5">
        <div class="flex shrink-0 items-center justify-between gap-2">
          <div class="flex min-w-0 items-center gap-1.5 [font-size:calc(10px*var(--fs))]">
            <span class="relative grid h-[7px] w-[7px] shrink-0 place-items-center">
              <span
                v-if="!hero.peak"
                class="pulse-ring absolute inset-0 rounded-full text-brand/40"
              />
              <span class="relative h-[7px] w-[7px] rounded-full" :class="hero.peak ? 'bg-peak' : 'bg-brand'" />
            </span>
            <span class="truncate text-muted">{{ hero.reason }}</span>
            <span class="text-faint-line">·</span>
            <span class="truncate text-faint">live</span>
          </div>

          <div class="flex shrink-0 items-center gap-1">
            <button
              type="button"
              aria-label="Settings"
              title="Settings (Ctrl+,)"
              class="grid h-7 w-7 place-items-center rounded-lg border border-line bg-panel text-muted transition-colors hover:border-brand-line hover:bg-brand-soft hover:text-brand"
              @click="settingsOpen = true"
            >
              <Icon name="settings" :size="12" />
            </button>
          </div>
        </div>

        <section class="mt-2.5 shrink-0 rounded-2xl border px-3.5 pb-2.5 pt-3" :class="heroTone">
          <div class="flex items-start justify-between gap-3">
            <div class="min-w-0">
              <div class="flex min-w-0 items-center gap-1.5">
                <span class="[font-size:calc(8.5px*var(--fs))] font-medium uppercase tracking-[0.13em] text-hero-label">
                  DeepSeek API hours
                </span>
              </div>
              <h1 class="mt-1.5 [font-size:calc(26px*var(--fs))] font-semibold leading-none tracking-[-0.03em]" :class="heroAccent">
                {{ hero.title }}
              </h1>
              <p class="mt-1.5 max-w-[300px] [font-size:calc(10px*var(--fs))] leading-4 text-muted">{{ hero.detail }}</p>
            </div>
            <div class="shrink-0 text-right">
              <p class="[font-size:calc(16px*var(--fs))] font-semibold tabular-nums leading-none tracking-[-0.02em]" :class="heroAccent">
                {{ hero.countdown }}
              </p>
              <p class="mt-1 [font-size:calc(8px*var(--fs))] uppercase tracking-[0.06em] text-faint">{{ hero.caption }}</p>
              <p class="mt-1.5 rounded-[4px] border border-panel/70 bg-panel/60 px-1 py-px [font-size:calc(8px*var(--fs))] tabular-nums text-muted">
                {{ hero.rate }}
              </p>
            </div>
          </div>

          <div class="mt-2.5 grid grid-cols-2 divide-x divide-split border-t border-split pt-2">
            <div class="pr-2">
              <p class="[font-size:calc(8px*var(--fs))] uppercase tracking-[0.08em] text-faint">Beijing · {{ snapshot.beijing.offset }}</p>
              <p class="mt-0.5 [font-size:calc(15px*var(--fs))] font-medium tabular-nums leading-none text-ink">{{ beijingClock.time }}</p>
              <p class="mt-0.5 [font-size:calc(8.5px*var(--fs))] text-faint">{{ beijingClock.date }}</p>
            </div>
            <div class="pl-3">
              <p class="[font-size:calc(8px*var(--fs))] uppercase tracking-[0.08em] text-faint">Local · {{ snapshot.local.offset }}</p>
              <p class="mt-0.5 [font-size:calc(15px*var(--fs))] font-medium tabular-nums leading-none text-ink">{{ localClock.time }}</p>
              <p class="mt-0.5 [font-size:calc(8.5px*var(--fs))] text-faint">{{ localClock.date }}</p>
            </div>
          </div>
        </section>

        <section class="mt-2.5 shrink-0 rounded-2xl border border-line bg-panel-soft px-3 pb-2 pt-2.5">
          <div class="flex items-start justify-between gap-2">
            <div class="min-w-0">
              <p class="[font-size:calc(8.5px*var(--fs))] font-medium uppercase tracking-[0.12em] text-faint">Rate timeline</p>
              <p class="mt-0.5 truncate [font-size:calc(9px*var(--fs))] text-muted">{{ chartCaption }}</p>
            </div>
            <span
              class="shrink-0 rounded-[4px] border border-line bg-panel px-1.5 py-0.5 [font-size:calc(8px*var(--fs))] uppercase tracking-[0.05em] text-faint"
            >
              {{ settings.chartMode === "day" ? "00–24 Beijing" : "now ±12h" }}
            </span>
          </div>
          <PeakChart
            v-if="chart"
            class="mt-1.5"
            :chart="chart"
            :now-ms="clockNow"
            :mode="settings.chartMode"
            :band-strength="settings.peakBandStrength"
          />
        </section>

        <section class="mt-2.5 shrink-0 rounded-2xl border border-line bg-panel px-3 py-2">
          <p class="shrink-0 [font-size:calc(8.5px*var(--fs))] font-medium uppercase tracking-[0.12em] text-faint">Next changes</p>
          <ul class="mt-1 divide-y divide-line-soft">
            <li v-for="change in snapshot.upcoming" :key="change.atMs" class="flex items-center gap-2 py-[7px]">
              <span class="h-[6px] w-[6px] shrink-0 rounded-full" :class="change.peak ? 'bg-peak' : 'bg-brand'" />
              <div class="min-w-0 flex-1">
                <p class="[font-size:calc(10px*var(--fs))] font-medium leading-tight text-ink">
                  {{ change.peak ? "Peak begins" : "Off-peak begins" }}
                </p>
                <p class="mt-0.5 truncate [font-size:calc(8.5px*var(--fs))] leading-tight text-faint">{{ stamp(change.atMs) }}</p>
              </div>
              <span class="shrink-0 [font-size:calc(9px*var(--fs))] tabular-nums text-muted">
                {{ change.atMs <= clockNow ? "now" : `in ${formatDuration(change.atMs - clockNow)}` }}
              </span>
            </li>
          </ul>
        </section>

        </div>


        <footer class="flex shrink-0 items-center justify-between gap-2 border-t border-line pt-1.5 [font-size:calc(8.5px*var(--fs))] text-faint">
          <button
            type="button"
            class="inline-flex min-w-0 items-center gap-1 transition-colors hover:text-brand"
            title="Support Seeker on Ko-fi"
            @click="openUrl(app.giveBackUrl)"
          >
            <span class="truncate">❤️ Give Back</span>
          </button>
          <button
            type="button"
            class="inline-flex min-w-0 items-center gap-1 transition-colors hover:text-brand"
            title="Open the repository on GitHub"
            @click="openUrl(app.repoUrl)"
          >
            <span class="truncate">github.com/krisstianseyer/seeker</span>
            <Icon name="external" :size="9" class="shrink-0" />
          </button>
        </footer>
      </template>

      <div v-else class="flex h-full flex-col items-center justify-center gap-2">
        <span class="relative grid h-10 w-10 place-items-center rounded-2xl border border-brand-line bg-brand-soft text-brand">
          <Icon name="radar" :size="18" />
        </span>
        <p class="[font-size:calc(11px*var(--fs))] text-faint">Reading the DeepSeek billing clock…</p>
      </div>

      <div
        v-if="zoomHud"
        class="pointer-events-none absolute bottom-9 left-1/2 z-20 -translate-x-1/2 rounded-full border border-line bg-panel px-2.5 py-1 [font-size:calc(10px*var(--fs))] tabular-nums text-muted shadow-sm"
      >
        Zoom {{ zoomHud }}
      </div>
    </main>
  </div>
</template>
