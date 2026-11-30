<script setup lang="ts">
import { computed } from "vue";
import { PEAK_BAND_RANGE, type ChartMode, type ChartWindow } from "../lib/types";

const props = defineProps<{
  chart: ChartWindow;
  nowMs: number;
  mode: ChartMode;
  bandStrength: number;
}>();

const VIEW_W = 1000;
const VIEW_H = 100;

const bandFill = computed(() => {
  const strength = Math.min(PEAK_BAND_RANGE.max, Math.max(PEAK_BAND_RANGE.min, props.bandStrength));
  return `color-mix(in srgb, var(--color-peak-block) ${strength}%, var(--color-panel))`;
});

const geometry = computed(() => {
  const { startMs, endMs, segments } = props.chart;
  const span = Math.max(1, endMs - startMs);
  const x = (t: number): number => ((t - startMs) / span) * VIEW_W;

  const bands = segments
    .filter((segment) => segment.peak)
    .map((segment) => ({ x: x(segment.startMs), width: Math.max(1, x(segment.endMs) - x(segment.startMs)) }));

  const clamped = Math.min(Math.max(props.nowMs, startMs), endMs);
  const current =
    segments.find((segment) => props.nowMs >= segment.startMs && props.nowMs < segment.endMs) ??
    segments[segments.length - 1];

  return {
    bands,
    nowX: (x(clamped) / VIEW_W) * 100,
    nowPeak: current?.peak ?? false,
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
          :fill="bandFill"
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
        :style="{ left: `${geometry.nowX}%`, top: '50%' }"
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
          <span class="h-[6px] w-[6px] rounded-[1px] ring-1 ring-peak-block/45" :style="{ backgroundColor: bandFill }" />
          Peak
        </span>
        <span class="inline-flex items-center gap-1 text-muted">
          <span class="h-[6px] w-[6px] rounded-[1px] bg-panel ring-1 ring-line" />
          Off-peak
        </span>
      </div>
      <span class="text-faint">Beijing time · {{ nowLabel }}</span>
    </div>
  </div>
</template>
