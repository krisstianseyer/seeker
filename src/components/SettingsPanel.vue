<script setup lang="ts">
import { computed, ref } from "vue";
import Icon from "./Icon.vue";
import ToggleSwitch from "./ToggleSwitch.vue";
import { ACCENT_PRESETS, FONT_FAMILIES, FONT_SCALES, PEAK_BAND_RANGE, ZOOM_RANGE, type AppInfo, type Settings, type ThemeMode, type UpdateInfo } from "../lib/types";

const props = defineProps<{
  settings: Settings;
  app: AppInfo;
  saving: boolean;
  updateInfo: UpdateInfo | null;
  updateBusy: "idle" | "checking" | "downloading";
  updatePercent: number | null;
  updateError: string | null;
}>();

const emit = defineEmits<{
  update: [patch: Partial<Settings>];
  close: [];
  checkUpdate: [];
  installUpdate: [];
  openUrl: [url: string];
}>();

const draftHoliday = ref("");

const themes: Array<{ id: ThemeMode; label: string; icon: string }> = [
  { id: "system", label: "System", icon: "monitor" },
  { id: "light", label: "Light", icon: "sun" },
  { id: "dark", label: "Dark", icon: "moon" },
];

const intervals = [6, 12, 24, 48, 72, 168];

const customHolidays = computed(() => [...props.settings.extraHolidays].sort());

function patch(change: Partial<Settings>): void {
  emit("update", change);
}

function setNumber(key: "peakLeadMinutes" | "updateIntervalHours" | "peakBandStrength", value: string, min: number, max: number): void {
  const parsed = Number.parseInt(value, 10);
  if (Number.isNaN(parsed)) return;
  patch({ [key]: Math.min(max, Math.max(min, parsed)) } as Partial<Settings>);
}

function setPercent(key: "fontScale" | "zoom", value: string, min: number, max: number): void {
  const parsed = Number.parseFloat(value);
  if (Number.isNaN(parsed)) return;
  const clamped = Math.min(max, Math.max(min, parsed));
  patch({ [key]: Math.round(clamped * 100) / 100 } as Partial<Settings>);
}

function validHex(value: string): boolean {
  return /^#[0-9a-f]{6}$/i.test(value.trim());
}

function swatchInk(value: string): string {
  const hex = Number.parseInt(value.replace("#", ""), 16);
  const luminance = (0.2126 * ((hex >> 16) & 255) + 0.7152 * ((hex >> 8) & 255) + 0.0722 * (hex & 255)) / 255;
  return luminance > 0.62 ? "text-ink/70" : "text-white";
}

function onCustomColour(value: string): void {
  if (validHex(value)) patch({ accent: value.toLowerCase() });
}

function addHoliday(): void {
  const value = draftHoliday.value.trim();
  if (!/^\d{4}-\d{2}-\d{2}$/.test(value)) return;
  if (props.settings.extraHolidays.includes(value)) {
    draftHoliday.value = "";
    return;
  }
  patch({ extraHolidays: [...props.settings.extraHolidays, value].sort() });
  draftHoliday.value = "";
}

function removeHoliday(date: string): void {
  patch({ extraHolidays: props.settings.extraHolidays.filter((value) => value !== date) });
}

function formatDay(date: string): string {
  const parsed = new Date(`${date}T12:00:00Z`);
  if (Number.isNaN(parsed.getTime())) return date;
  return new Intl.DateTimeFormat("en-GB", { weekday: "short", day: "2-digit", month: "short", year: "numeric" }).format(parsed);
}
</script>

<template>
  <div class="flex h-full min-h-0 flex-col">
    <div class="flex shrink-0 items-center justify-between gap-2">
      <div class="flex min-w-0 items-center gap-1.5">
        <button
          type="button"
          aria-label="Back"
          title="Back (Esc)"
          class="grid h-7 w-7 place-items-center rounded-lg border border-line bg-panel text-muted transition-colors hover:border-brand-line hover:bg-brand-soft hover:text-brand"
          @click="emit('close')"
        >
          <Icon name="chevron-left" :size="13" />
        </button>
        <h1 class="truncate [font-size:calc(13px*var(--fs))] font-semibold tracking-[-0.01em] text-ink">Settings</h1>
        <span class="[font-size:calc(9px*var(--fs))] text-faint">{{ props.saving ? "saving…" : "saved" }}</span>
      </div>
    </div>

    <div class="mt-2.5 min-h-0 flex-1 space-y-2 overflow-y-auto pr-0.5">
      <section class="rounded-xl border border-line">
        <div class="flex items-center gap-1.5 px-3 pb-1 pt-2.5">
          <Icon name="palette" :size="11" class="text-brand" />
          <h2 class="[font-size:calc(11.5px*var(--fs))] font-semibold text-ink">Appearance</h2>
        </div>
        <div class="divide-y divide-line-soft px-3 pb-1.5">
          <div class="flex items-center justify-between gap-3 py-2" title="Follow Windows, or force light or dark (dark gray).">
            <div>
              <p class="[font-size:calc(11px*var(--fs))] font-medium text-ink">Theme</p>
              <p class="[font-size:calc(9px*var(--fs))] text-faint">Light, dark gray, or follow Windows</p>
            </div>
            <div class="seg shrink-0">
              <button
                v-for="item in themes"
                :key="item.id"
                type="button"
                class="seg-item inline-flex items-center gap-1"
                :data-active="props.settings.theme === item.id"
                @click="patch({ theme: item.id })"
              >
                <Icon :name="item.icon" :size="10" />
                {{ item.label }}
              </button>
            </div>
          </div>

          <div class="py-2" title="Accent colour for highlights, the chart, and the tray icon while off-peak.">
            <div class="flex items-center justify-between gap-3">
              <div>
                <p class="[font-size:calc(11px*var(--fs))] font-medium text-ink">Accent</p>
                <p class="[font-size:calc(9px*var(--fs))] text-faint">Highlights and tray icon</p>
              </div>
              <label class="flex items-center gap-1.5" title="Pick any accent colour">
                <span
                  class="h-6 w-6 overflow-hidden rounded-full border border-line"
                  :style="{ background: props.settings.accent }"
                >
                  <input
                    type="color"
                    :value="props.settings.accent"
                    aria-label="Custom accent colour"
                    class="h-8 w-8 -translate-x-1 -translate-y-1 cursor-pointer opacity-0"
                    @input="onCustomColour(($event.target as HTMLInputElement).value)"
                  />
                </span>
                <input
                  class="field h-7 w-[86px] px-1.5 text-center [font-size:calc(10px*var(--fs))] tabular-nums"
                  :value="props.settings.accent"
                  spellcheck="false"
                  aria-label="Accent hex value"
                  @change="onCustomColour(($event.target as HTMLInputElement).value)"
                />
              </label>
            </div>
            <div class="mt-2.5 flex flex-wrap gap-1.5 pb-0.5">
              <button
                v-for="preset in ACCENT_PRESETS"
                :key="preset.value"
                type="button"
                :title="preset.name"
                :aria-label="preset.name"
                class="grid h-5 w-5 place-items-center rounded-full border transition-transform hover:scale-110"
                :class="props.settings.accent === preset.value ? 'border-ink/40 ring-2 ring-brand-line' : 'border-line'"
                :style="{ background: preset.value }"
                @click="patch({ accent: preset.value })"
              >
                <Icon v-if="props.settings.accent === preset.value" name="check" :size="9" :stroke="2.4" :class="swatchInk(preset.value)" />
              </button>
            </div>
          </div>

          <div class="flex items-center justify-between gap-3 py-2" title="Typeface for the whole interface. Verdana is the default.">
            <div>
              <p class="[font-size:calc(11px*var(--fs))] font-medium text-ink">Font family</p>
              <p class="[font-size:calc(9px*var(--fs))] text-faint">Verdana is the default</p>
            </div>
            <label class="relative flex shrink-0 items-center">
              <select
                :value="props.settings.fontFamily"
                aria-label="Font family"
                class="field h-7 w-[116px] cursor-pointer appearance-none pl-1.5 pr-5 [font-size:calc(10px*var(--fs))]"
                @change="patch({ fontFamily: ($event.target as HTMLSelectElement).value as Settings['fontFamily'] })"
              >
                <option v-for="font in FONT_FAMILIES" :key="font.id" :value="font.id">{{ font.name }}</option>
              </select>
              <Icon name="chevron-down" :size="9" class="pointer-events-none absolute right-1.5 text-faint" />
            </label>
          </div>

          <div class="flex items-center justify-between gap-3 py-2" title="Scale the type without changing the layout.">
            <div>
              <p class="[font-size:calc(11px*var(--fs))] font-medium text-ink">Text size</p>
              <p class="[font-size:calc(9px*var(--fs))] text-faint">Same layout, larger type</p>
            </div>
            <label class="relative flex shrink-0 items-center">
              <select
                :value="props.settings.fontScale"
                aria-label="Text size"
                class="field h-7 w-[76px] cursor-pointer appearance-none pl-1.5 pr-5 [font-size:calc(10px*var(--fs))] tabular-nums"
                @change="setPercent('fontScale', ($event.target as HTMLSelectElement).value, 0.85, 1.35)"
              >
                <option v-for="scale in FONT_SCALES" :key="scale" :value="scale">{{ Math.round(scale * 100) }}%</option>
              </select>
              <Icon name="chevron-down" :size="9" class="pointer-events-none absolute right-1.5 text-faint" />
            </label>
          </div>

          <div class="flex items-center justify-between gap-3 py-2" title="Zoom the whole interface. Ctrl + scroll wheel works anywhere in the window.">
            <div>
              <p class="[font-size:calc(11px*var(--fs))] font-medium text-ink">Interface zoom</p>
              <p class="[font-size:calc(9px*var(--fs))] text-faint">Ctrl + scroll wheel, or Ctrl +/−</p>
            </div>
            <div class="flex shrink-0 items-center gap-1">
              <button
                type="button"
                aria-label="Zoom out"
                title="Zoom out"
                class="grid h-7 w-7 place-items-center rounded-lg border border-line bg-panel text-muted transition-colors hover:border-brand-line hover:bg-brand-soft hover:text-brand"
                @click="setPercent('zoom', String(props.settings.zoom - ZOOM_RANGE.step), ZOOM_RANGE.min, ZOOM_RANGE.max)"
              >
                <Icon name="minimize" :size="11" :stroke="2" />
              </button>
              <span class="w-[38px] text-center [font-size:calc(10px*var(--fs))] tabular-nums text-ink">
                {{ Math.round(props.settings.zoom * 100) }}%
              </span>
              <button
                type="button"
                aria-label="Zoom in"
                title="Zoom in"
                class="grid h-7 w-7 place-items-center rounded-lg border border-line bg-panel text-muted transition-colors hover:border-brand-line hover:bg-brand-soft hover:text-brand"
                @click="setPercent('zoom', String(props.settings.zoom + ZOOM_RANGE.step), ZOOM_RANGE.min, ZOOM_RANGE.max)"
              >
                <Icon name="plus" :size="11" :stroke="2" />
              </button>
              <button
                type="button"
                title="Reset zoom to 100%"
                class="rounded-lg border border-line bg-panel px-1.5 py-1 [font-size:calc(9px*var(--fs))] font-medium text-muted transition-colors hover:border-brand-line hover:bg-brand-soft hover:text-brand"
                @click="setPercent('zoom', '1', ZOOM_RANGE.min, ZOOM_RANGE.max)"
              >
                Reset
              </button>
            </div>
          </div>

          <div class="flex items-center justify-between gap-3 py-2" title="Rolling keeps now in the middle of the chart; Beijing day pins the axis to 00:00-24:00 Beijing time.">
            <div>
              <p class="[font-size:calc(11px*var(--fs))] font-medium text-ink">Chart window</p>
              <p class="[font-size:calc(9px*var(--fs))] text-faint">Now centered, or the Beijing day</p>
            </div>
            <div class="seg shrink-0">
              <button
                type="button"
                class="seg-item"
                :data-active="props.settings.chartMode === 'rolling'"
                @click="patch({ chartMode: 'rolling' })"
              >
                Rolling
              </button>
              <button
                type="button"
                class="seg-item"
                :data-active="props.settings.chartMode === 'day'"
                @click="patch({ chartMode: 'day' })"
              >
                Beijing day
              </button>
            </div>
          </div>

          <div class="flex items-center justify-between gap-3 py-2" title="How red the peak blocks are in the rate timeline. Higher is stronger.">
            <div>
              <p class="[font-size:calc(11px*var(--fs))] font-medium text-ink">Peak band shade</p>
              <p class="[font-size:calc(9px*var(--fs))] text-faint">Red strength of the peak blocks</p>
            </div>
            <div class="flex shrink-0 items-center gap-1">
              <button
                type="button"
                aria-label="Lighter peak band"
                title="Lighter"
                class="grid h-7 w-7 place-items-center rounded-lg border border-line bg-panel text-muted transition-colors hover:border-brand-line hover:bg-brand-soft hover:text-brand"
                @click="setNumber('peakBandStrength', String(props.settings.peakBandStrength - PEAK_BAND_RANGE.step), PEAK_BAND_RANGE.min, PEAK_BAND_RANGE.max)"
              >
                <Icon name="minimize" :size="11" :stroke="2" />
              </button>
              <span class="w-[38px] text-center [font-size:calc(10px*var(--fs))] tabular-nums text-ink">
                {{ Math.round(props.settings.peakBandStrength) }}%
              </span>
              <button
                type="button"
                aria-label="Stronger peak band"
                title="Stronger"
                class="grid h-7 w-7 place-items-center rounded-lg border border-line bg-panel text-muted transition-colors hover:border-brand-line hover:bg-brand-soft hover:text-brand"
                @click="setNumber('peakBandStrength', String(props.settings.peakBandStrength + PEAK_BAND_RANGE.step), PEAK_BAND_RANGE.min, PEAK_BAND_RANGE.max)"
              >
                <Icon name="plus" :size="11" :stroke="2" />
              </button>
            </div>
          </div>
        </div>
      </section>

      <section class="rounded-xl border border-line">
        <div class="flex items-center justify-between px-3 py-2.5" title="Kairos only notifies when a rate window starts, never repeatedly.">
          <div class="flex items-center gap-1.5">
            <Icon name="bell" :size="11" class="text-brand" />
            <div>
              <h2 class="[font-size:calc(11.5px*var(--fs))] font-semibold text-ink">Notifications</h2>
              <p class="mt-0.5 [font-size:calc(9px*var(--fs))] text-faint">Windows notifications on rate changes</p>
            </div>
          </div>
          <ToggleSwitch :model-value="props.settings.notifications" @update:model-value="patch({ notifications: $event })" />
        </div>
        <div class="divide-y divide-line-soft border-t border-line px-3 pb-1" :class="props.settings.notifications ? '' : 'opacity-50'">
          <div class="flex items-center justify-between gap-3 py-1.5" title="Notify the moment DeepSeek drops back to half price.">
            <p class="[font-size:calc(10.5px*var(--fs))] text-ink">Off-peak begins</p>
            <ToggleSwitch
              :model-value="props.settings.notifyOffpeakBegins"
              :disabled="!props.settings.notifications"
              @update:model-value="patch({ notifyOffpeakBegins: $event })"
            />
          </div>
          <div class="flex items-center justify-between gap-3 py-1.5" title="Notify the moment peak billing starts.">
            <p class="[font-size:calc(10.5px*var(--fs))] text-ink">Peak begins</p>
            <ToggleSwitch
              :model-value="props.settings.notifyPeakBegins"
              :disabled="!props.settings.notifications"
              @update:model-value="patch({ notifyPeakBegins: $event })"
            />
          </div>
          <div class="flex items-center justify-between gap-3 py-1.5" title="Warn this many minutes before peak billing starts. Set 0 to disable the warning.">
            <div>
              <p class="[font-size:calc(10.5px*var(--fs))] text-ink">Lead time before peak</p>
              <p class="[font-size:calc(9px*var(--fs))] text-faint">0 turns the warning off</p>
            </div>
            <label class="flex items-center gap-1">
              <input
                class="field h-7 w-[52px] px-1 text-center [font-size:calc(10.5px*var(--fs))] tabular-nums"
                type="number"
                min="0"
                max="120"
                step="5"
                :value="props.settings.peakLeadMinutes"
                :disabled="!props.settings.notifications || !props.settings.notifyPeakBegins"
                @change="setNumber('peakLeadMinutes', ($event.target as HTMLInputElement).value, 0, 120)"
              />
              <span class="[font-size:calc(9px*var(--fs))] text-faint">min</span>
            </label>
          </div>
          <div class="flex items-center justify-between gap-3 py-1.5" title="Skip notifications while the Kairos window has focus.">
            <div>
              <p class="[font-size:calc(10.5px*var(--fs))] text-ink">Suppress while focused</p>
              <p class="[font-size:calc(9px*var(--fs))] text-faint">No pop-ups while you are looking at it</p>
            </div>
            <ToggleSwitch
              :model-value="props.settings.suppressWhenFocused"
              :disabled="!props.settings.notifications"
              @update:model-value="patch({ suppressWhenFocused: $event })"
            />
          </div>
        </div>
      </section>

      <section class="rounded-xl border border-line">
        <div class="flex items-center gap-1.5 px-3 pb-1 pt-2.5">
          <Icon name="tray" :size="11" class="text-brand" />
          <h2 class="[font-size:calc(11.5px*var(--fs))] font-semibold text-ink">Startup &amp; tray</h2>
        </div>
        <div class="divide-y divide-line-soft px-3 pb-1.5">
          <div class="flex items-center justify-between gap-3 py-2" title="Launch Kairos when you sign in. No admin rights required.">
            <div>
              <p class="[font-size:calc(11px*var(--fs))] font-medium text-ink">Start at login</p>
              <p class="[font-size:calc(9px*var(--fs))] text-faint">Runs from the tray after sign-in</p>
            </div>
            <ToggleSwitch :model-value="props.settings.startOnLogin" @update:model-value="patch({ startOnLogin: $event })" />
          </div>
          <div class="flex items-center justify-between gap-3 py-2" :class="props.settings.startOnLogin ? '' : 'opacity-50'" title="Start hidden in the tray with no window.">
            <div>
              <p class="[font-size:calc(11px*var(--fs))] font-medium text-ink">Start hidden in tray</p>
              <p class="[font-size:calc(9px*var(--fs))] text-faint">No window at sign-in</p>
            </div>
            <ToggleSwitch
              :model-value="props.settings.startHiddenAtLogin"
              :disabled="!props.settings.startOnLogin"
              @update:model-value="patch({ startHiddenAtLogin: $event })"
            />
          </div>
          <div class="flex items-center justify-between gap-3 py-2" title="Minimize hides the window in the tray instead of the taskbar.">
            <div>
              <p class="[font-size:calc(11px*var(--fs))] font-medium text-ink">Minimize to tray</p>
              <p class="[font-size:calc(9px*var(--fs))] text-faint">Off minimizes to the taskbar</p>
            </div>
            <ToggleSwitch :model-value="props.settings.minimizeToTray" @update:model-value="patch({ minimizeToTray: $event })" />
          </div>
        </div>
      </section>

      <section class="rounded-xl border border-line">
        <div class="flex items-center gap-1.5 px-3 pb-1 pt-2.5">
          <Icon name="calendar" :size="11" class="text-brand" />
          <h2 class="[font-size:calc(11.5px*var(--fs))] font-semibold text-ink">Holidays</h2>
        </div>
        <div class="divide-y divide-line-soft px-3 pb-1.5">
          <div class="flex items-center justify-between gap-3 py-2" title="Chinese public holidays are off-peak all day. The built-in calendar covers 2026 and 2027.">
            <div>
              <p class="[font-size:calc(11px*var(--fs))] font-medium text-ink">Use built-in calendar</p>
              <p class="[font-size:calc(9px*var(--fs))] text-faint">Chinese public holidays, 2026–2027</p>
            </div>
            <ToggleSwitch :model-value="props.settings.useHolidayCalendar" @update:model-value="patch({ useHolidayCalendar: $event })" />
          </div>
          <div class="py-2" title="Extra dates treated as off-peak all day, in Beijing time.">
            <div class="flex items-center justify-between gap-2">
              <p class="[font-size:calc(10.5px*var(--fs))] text-ink">Extra holiday dates</p>
              <div class="flex items-center gap-1">
                <input
                  v-model="draftHoliday"
                  type="date"
                  aria-label="Holiday date to add"
                  class="field h-7 w-[122px] px-1.5 [font-size:calc(10px*var(--fs))]"
                  @keydown.enter.prevent="addHoliday"
                />
                <button
                  type="button"
                  class="grid h-7 w-7 place-items-center rounded-lg bg-brand text-on-brand transition-colors hover:bg-brand-strong"
                  title="Add holiday date"
                  aria-label="Add holiday date"
                  @click="addHoliday"
                >
                  <Icon name="plus" :size="11" :stroke="2.2" />
                </button>
              </div>
            </div>
            <div v-if="customHolidays.length" class="mt-1.5 space-y-1">
              <div
                v-for="date in customHolidays"
                :key="date"
                class="flex items-center justify-between gap-2 rounded-lg border border-line-soft bg-fill-soft px-2 py-1"
              >
                <span class="[font-size:calc(9.5px*var(--fs))] text-muted">{{ formatDay(date) }}</span>
                <button
                  type="button"
                  class="grid h-5 w-5 place-items-center rounded-md text-faint transition-colors hover:bg-panel hover:text-danger"
                  :aria-label="`Remove ${date}`"
                  title="Remove"
                  @click="removeHoliday(date)"
                >
                  <Icon name="trash" :size="9" />
                </button>
              </div>
            </div>
            <p v-else class="mt-1.5 [font-size:calc(9px*var(--fs))] text-faint">No extra dates. Weekends and built-in holidays are already off-peak.</p>
          </div>
        </div>
      </section>

      <section class="rounded-xl border border-line">
        <div class="flex items-center justify-between px-3 py-2.5" title="Windows self-updates are signed and install in place.">
          <div class="flex items-center gap-1.5">
            <Icon name="download" :size="11" class="text-brand" />
            <div>
              <h2 class="[font-size:calc(11.5px*var(--fs))] font-semibold text-ink">Updates</h2>
              <p class="mt-0.5 [font-size:calc(9px*var(--fs))] text-faint">Signed Windows installer, in place</p>
            </div>
          </div>
          <ToggleSwitch :model-value="props.settings.autoUpdate" @update:model-value="patch({ autoUpdate: $event })" />
        </div>
        <div class="divide-y divide-line-soft border-t border-line px-3 pb-1.5" :class="props.settings.autoUpdate ? '' : 'opacity-50'">
          <div class="flex items-center justify-between gap-3 py-2" title="Check once shortly after Kairos launches.">
            <p class="[font-size:calc(10.5px*var(--fs))] text-ink">Check on launch</p>
            <ToggleSwitch
              :model-value="props.settings.checkUpdatesOnLaunch"
              :disabled="!props.settings.autoUpdate"
              @update:model-value="patch({ checkUpdatesOnLaunch: $event })"
            />
          </div>
          <div class="flex items-center justify-between gap-3 py-2" title="How often Kairos checks for a new release while running.">
            <p class="[font-size:calc(10.5px*var(--fs))] text-ink">Check every</p>
            <label class="relative flex items-center">
              <select
                :value="props.settings.updateIntervalHours"
                aria-label="Update check interval"
                class="field h-7 w-[92px] cursor-pointer appearance-none pl-1.5 pr-5 [font-size:calc(10px*var(--fs))]"
                :disabled="!props.settings.autoUpdate"
                @change="setNumber('updateIntervalHours', ($event.target as HTMLSelectElement).value, 1, 168)"
              >
                <option v-for="hours in intervals" :key="hours" :value="hours">
                  {{ hours >= 24 ? `${hours / 24} day${hours > 24 ? "s" : ""}` : `${hours} hours` }}
                </option>
              </select>
              <Icon name="chevron-down" :size="9" class="pointer-events-none absolute right-1.5 text-faint" />
            </label>
          </div>
          <div class="py-2">
            <div class="flex items-center justify-between gap-2">
              <p class="[font-size:calc(10.5px*var(--fs))] text-ink">Kairos v{{ props.app.version }}</p>
              <button
                type="button"
                class="rounded-lg border border-line bg-panel px-2 py-1 [font-size:calc(9.5px*var(--fs))] font-medium text-muted transition-colors hover:border-brand-line hover:bg-brand-soft hover:text-brand disabled:opacity-50"
                :disabled="props.updateBusy !== 'idle'"
                @click="emit('checkUpdate')"
              >
                {{ props.updateBusy === "checking" ? "Checking…" : "Check now" }}
              </button>
            </div>
            <div v-if="props.updateInfo" class="mt-2 rounded-lg border border-brand-line bg-brand-soft px-2 py-1.5">
              <div class="flex items-center justify-between gap-2">
                <p class="[font-size:calc(9.5px*var(--fs))] text-brand">
                  Version <span class="font-medium">{{ props.updateInfo.version }}</span> is available
                </p>
                <button
                  type="button"
                  class="rounded-md bg-brand px-2 py-1 [font-size:calc(9px*var(--fs))] font-medium text-on-brand transition-colors hover:bg-brand-strong disabled:opacity-70"
                  :disabled="props.updateBusy === 'downloading'"
                  @click="emit('installUpdate')"
                >
                  {{ props.updateBusy === "downloading" ? `${props.updatePercent ?? 0}%` : "Install" }}
                </button>
              </div>
            </div>
            <p v-else-if="props.updateError" class="mt-1.5 [font-size:calc(9px*var(--fs))] text-danger">{{ props.updateError }}</p>
            <p v-else-if="props.updateBusy === 'idle'" class="mt-1.5 [font-size:calc(9px*var(--fs))] text-faint">
              {{ props.app.os === "windows" ? "Windows installer updates itself." : "Download the latest package from the release page." }}
            </p>
          </div>
        </div>
      </section>

      <section class="rounded-xl border border-line">
        <div class="flex items-center gap-1.5 px-3 pb-1 pt-2.5">
          <Icon name="info" :size="11" class="text-brand" />
          <h2 class="[font-size:calc(11.5px*var(--fs))] font-semibold text-ink">About</h2>
        </div>
        <div class="divide-y divide-line-soft px-3 pb-2">
          <p class="py-2 [font-size:calc(9.5px*var(--fs))] leading-4 text-muted">
            Peak hours are 01:00–04:00 and 06:00–10:00 UTC, Monday to Friday, excluding Chinese public
            holidays. Every other hour is off-peak at half price.
          </p>
          <div class="flex flex-wrap items-center gap-x-3 gap-y-1 py-2 [font-size:calc(9.5px*var(--fs))]">
            <button type="button" class="inline-flex items-center gap-1 text-muted transition-colors hover:text-brand" @click="emit('openUrl', props.app.repoUrl)">
              <Icon name="external" :size="9" />
              Repository
            </button>
            <button type="button" class="inline-flex items-center gap-1 text-muted transition-colors hover:text-brand" @click="emit('openUrl', props.app.releasesUrl)">
              <Icon name="download" :size="9" />
              Releases
            </button>
            <button type="button" class="inline-flex items-center gap-1 text-muted transition-colors hover:text-brand" @click="emit('openUrl', props.app.giveBackUrl)">
              ❤️ Give Back
            </button>
          </div>
        </div>
      </section>
    </div>
  </div>
</template>
