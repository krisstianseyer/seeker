<script setup lang="ts">
import { computed } from "vue";
import type { ChartMode, ChartWindow } from "../lib/types";

const props = defineProps<{
  chart: ChartWindow;
  nowMs: number;
  mode: ChartMode;
}>();

const VIEW_W = 1000;
const VIEW_H = 100;
const Y_PEAK = 26;
const Y_OFF = 74;

const levelY = (peak: boolean): number => (peak ? Y_PEAK : Y_OFF);

const geometry = computed(() => {
  const { startMs, endMs, segments } = props.chart;
  const span = Math.max(1, endMs - startMs);
  const x = (t: number): number => ((t - startMs) / span) * VIEW_W;

  const first = segments[0];
  if (!first) return { line: "", area: "", bands: [], nowX: 50, nowY: Y_OFF, nowPeak: false };

  let line = `M ${x(first.startMs)} ${levelY(first.peak)}`;
  for (let index = 0; index < segments.length; index += 1) {
    const segment = segments[index];
    line += ` H ${x(segment.endMs)}`;
    const next = segments[index + 1];
    if (next) line += ` V ${levelY(next.peak)}`;
  }
  const area = `${line} V ${VIEW_H} H ${x(first.startMs)} Z`;
  const bands = segments
    .filter((segment) => segment.peak)
    .map((segment) => ({ x: x(segment.startMs), width: Math.max(1, x(segment.endMs) - x(segment.startMs)) }));

  const clamped = Math.min(Math.max(props.nowMs, startMs), endMs);
  const current = segments.find((segment) => props.nowMs >= segment.startMs && props.nowMs < segment.endMs) ?? segments[segments.length - 1];

  return {
    line,
    area,
    bands,
    nowX: (x(clamped) / VIEW_W) * 100,
    nowY: current.peak ? Y_PEAK : Y_OFF,
    nowPeak: current.peak,
  };
});

const ticks = computed(() => {
  const { startMs, endMs } = props.chart;
  const dateFormat = new Intl.DateTimeFormat("en-GB", { timeZone: "Asia/Shanghai", weekday: "short" });
  const timeFormat = new Intl.DateTimeFormat("en-US", {
    timeZone: "Asia/Shanghai",
    hour: "numeric",
    minute: "2-digit",
    hour12: true,
  });
  const dayOf = (ms: number): string => dateFormat.format(new Date(ms));
  const out: Array<{ time: string; day: string }> = [];
  for (let index = 0; index < 5; index += 1) {
    const ms = startMs + ((endMs - startMs) * index) / 4;
    const day = dayOf(ms);
    const previous = out.length ? dayOf(startMs + ((endMs - startMs) * (index - 1)) / 4) : null;
    out.push({ time: timeFormat.format(new Date(ms)), day: previous === null || previous !== day ? day : "" });
  }
  return out;
});

const nowLabel = computed(() => (props.mode === "rolling" ? "now centered" : "Beijing day"));
</script>

<template>
  <div class="select-none">
    <div class="relative h-[104px] w-full">
      <svg
        :viewBox="`0 0 ${VIEW_W} ${VIEW_H}`"
        preserveAspectRatio="none"
        class="absolute inset-0 h-full w-full"
        aria-hidden="true"
      >
        <rect
          v-for="(band, index) in geometry.bands"
          :key="`band-${index}`"
          :x="band.x"
          y="0"
          :width="band.width"
          :height="VIEW_H"
          fill="var(--color-peak-band)"
        />
        <line x1="0" :y1="Y_PEAK" :x2="VIEW_W" :y2="Y_PEAK" stroke="var(--color-line-soft)" stroke-width="1" vector-effect="non-scaling-stroke" />
        <line x1="0" :y1="Y_OFF" :x2="VIEW_W" :y2="Y_OFF" stroke="var(--color-line-soft)" stroke-width="1" vector-effect="non-scaling-stroke" />
        <path :d="geometry.area" fill="var(--color-brand)" fill-opacity="0.06" />
        <path
          :d="geometry.line"
          fill="none"
          stroke="var(--color-muted)"
          stroke-opacity="0.7"
          stroke-width="1.5"
          stroke-linejoin="round"
          stroke-linecap="round"
          vector-effect="non-scaling-stroke"
        />
        <line
          :x1="geometry.nowX * 10"
          y1="0"
          :x2="geometry.nowX * 10"
          :y2="VIEW_H"
          stroke="var(--color-ink)"
          stroke-opacity="0.32"
          stroke-width="1"
          stroke-dasharray="3 3"
          vector-effect="non-scaling-stroke"
        />
      </svg>

      <span
        class="pointer-events-none absolute h-[7px] w-[7px] -translate-x-1/2 -translate-y-1/2 rounded-full ring-2 ring-panel"
        :class="geometry.nowPeak ? 'bg-peak' : 'bg-brand'"
        :style="{ left: `${geometry.nowX}%`, top: `${geometry.nowY}%` }"
      />
    </div>

    <div class="mt-1.5 flex justify-between [font-size:calc(8.5px*var(--fs))] tabular-nums">
      <span
        v-for="(tick, index) in ticks"
        :key="`tick-${index}`"
        class="flex flex-col leading-[1.15]"
        :class="[
          index === 0 ? 'items-start' : index === ticks.length - 1 ? 'items-end' : 'items-center',
          'w-10',
        ]"
      >
        <span class="h-[9px] [font-size:calc(7.5px*var(--fs))] uppercase tracking-[0.04em] text-faint">{{ tick.day }}</span>
        <span class="whitespace-nowrap text-muted">{{ tick.time }}</span>
      </span>
    </div>

    <div class="mt-2 flex items-center justify-between border-t border-line-soft pt-1.5 [font-size:calc(8.5px*var(--fs))]">
      <div class="flex items-center gap-3">
        <span class="inline-flex items-center gap-1 text-muted">
          <span class="h-[6px] w-[6px] rounded-[1px] bg-peak/30 ring-1 ring-peak/60" />
          Peak
        </span>
        <span class="inline-flex items-center gap-1 text-muted">
          <span class="h-[6px] w-[6px] rounded-[1px] bg-brand/25 ring-1 ring-brand/50" />
          Off-peak
        </span>
      </div>
      <span class="text-faint">Beijing time · {{ nowLabel }}</span>
    </div>
  </div>
</template>
