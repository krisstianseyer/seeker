<script setup lang="ts">
const props = defineProps<{
  modelValue: boolean;
  disabled?: boolean;
}>();

const emit = defineEmits<{ "update:modelValue": [value: boolean] }>();

function toggle(): void {
  if (props.disabled) return;
  emit("update:modelValue", !props.modelValue);
}
</script>

<template>
  <button
    type="button"
    role="switch"
    :aria-checked="props.modelValue"
    :disabled="props.disabled"
    :class="[
      'relative h-[18px] w-[32px] shrink-0 rounded-full border transition-colors duration-150',
      props.modelValue ? 'border-transparent bg-brand' : 'border-toggle-off-line bg-toggle-off',
      props.disabled ? 'cursor-not-allowed opacity-60' : '',
    ]"
    @click="toggle"
  >
    <span
      :class="[
        'absolute top-1/2 h-[13px] w-[13px] -translate-y-1/2 rounded-full transition-all duration-150',
        props.modelValue ? 'left-[16px] bg-on-brand' : 'left-[2px] bg-knob',
      ]"
    />
  </button>
</template>
