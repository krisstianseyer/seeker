<script setup lang="ts">
import { getCurrentWindow } from "@tauri-apps/api/window";
import Icon from "./Icon.vue";
import { isTauri } from "../lib/api";

const props = withDefaults(
  defineProps<{
    minimizeToTray?: boolean;
    peak?: boolean;
  }>(),
  { minimizeToTray: false, peak: false },
);

const win = isTauri ? getCurrentWindow() : null;
const appVersion = __APP_VERSION__;

function minimize(): void {
  if (!win) return;
  if (props.minimizeToTray) {
    void win.hide();
    return;
  }
  void win.minimize();
}

function toggleMaximize(): void {
  void win?.toggleMaximize();
}

function close(): void {
  void win?.close();
}
</script>

<template>
  <header
    data-tauri-drag-region
    class="flex h-10 shrink-0 select-none items-center justify-between pl-3 pr-1"
    @dblclick="toggleMaximize"
  >
    <div data-tauri-drag-region class="flex min-w-0 items-center gap-2">
      <span class="grid h-[22px] w-[22px] shrink-0 place-items-center rounded-[6px] bg-brand text-on-brand">
        <Icon name="radar" :size="14" :stroke="1.8" />
      </span>
      <span class="truncate [font-size:calc(12.5px*var(--fs))] font-medium tracking-[-0.01em] text-ink/85">Seeker</span>
      <span class="rounded-[4px] border border-brand-line bg-brand-soft px-1 py-px [font-size:calc(9.5px*var(--fs))] font-medium tracking-[0.02em] text-brand">
        v{{ appVersion }}
      </span>
      <span
        class="rounded-[4px] border px-1 py-px [font-size:calc(9px*var(--fs))] font-medium uppercase tracking-[0.06em]"
        :class="peak ? 'border-peak-line bg-peak-soft text-peak' : 'border-brand-line bg-brand-soft text-brand'"
      >
        {{ peak ? "Peak" : "Off-peak" }}
      </span>
    </div>

    <div class="flex items-center">
      <button
        type="button"
        :aria-label="minimizeToTray ? 'Minimize to system tray' : 'Minimize'"
        :title="minimizeToTray ? 'Minimize to system tray' : 'Minimize'"
        class="grid h-8 w-9 place-items-center rounded-md text-muted transition-colors duration-100 hover:bg-brand-soft hover:text-brand"
        @click="minimize"
      >
        <Icon name="minimize" :size="14" :stroke="1.7" />
      </button>
      <button
        type="button"
        aria-label="Maximize"
        title="Maximize"
        class="grid h-8 w-9 place-items-center rounded-md text-muted transition-colors duration-100 hover:bg-brand-soft hover:text-brand"
        @click="toggleMaximize"
      >
        <Icon name="maximize" :size="12" :stroke="1.7" />
      </button>
      <button
        type="button"
        aria-label="Close"
        title="Quit Seeker"
        class="grid h-8 w-9 place-items-center rounded-md text-muted transition-colors duration-100 hover:bg-danger hover:text-on-danger"
        @click="close"
      >
        <Icon name="close" :size="14" :stroke="1.7" />
      </button>
    </div>
  </header>
</template>
