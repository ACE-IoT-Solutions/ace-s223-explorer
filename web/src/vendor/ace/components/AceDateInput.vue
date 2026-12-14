<template>
  <div class="date-input">
    <button class="date-input__trigger" type="button" :aria-expanded="open" @click="open = !open">
      <span>{{ summary }}</span>
      <small>{{ open ? 'Close calendar' : 'Open calendar' }}</small>
    </button>

    <div v-if="open" class="date-input__popover">
      <header class="date-input__header">
        <button type="button" aria-label="Previous month" @click="shiftMonth(-1)">‹</button>
        <strong>{{ monthLabel }}</strong>
        <button type="button" aria-label="Next month" :disabled="!canGoNext" @click="shiftMonth(1)">›</button>
      </header>

      <div class="date-input__weekdays" aria-hidden="true">
        <span v-for="day in weekdays" :key="day">{{ day }}</span>
      </div>

      <div class="date-input__calendar" role="grid" aria-label="Select date">
        <button
          v-for="day in calendarDays"
          :key="day.key"
          type="button"
          role="gridcell"
          :aria-label="formatDate(day.iso)"
          :aria-pressed="day.iso === modelValue"
          :disabled="day.disabled"
          :class="{
            'is-muted': !day.inMonth,
            'is-today': day.iso === today,
            'is-selected': day.iso === modelValue,
          }"
          @click="selectDay(day.iso)"
        >
          {{ day.date.getDate() }}
        </button>
      </div>

      <footer class="date-input__footer">
        <span>{{ modelValue ? 'Date selected' : 'Select a date' }}</span>
        <button v-if="clearable && modelValue" type="button" @click="clear">Clear</button>
      </footer>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed, ref, watch } from 'vue'

type CalendarDay = {
  key: string
  iso: string
  date: Date
  inMonth: boolean
  disabled: boolean
}

const props = withDefaults(
  defineProps<{
    modelValue: string
    maxDate?: string
    clearable?: boolean
  }>(),
  {
    maxDate: () => {
      const now = new Date()
      const month = String(now.getMonth() + 1).padStart(2, '0')
      const day = String(now.getDate()).padStart(2, '0')
      return `${now.getFullYear()}-${month}-${day}`
    },
    clearable: true,
  },
)

const emit = defineEmits<{
  'update:modelValue': [value: string]
}>()

const open = ref(false)
const today = toIso(new Date())
const weekdays = ['Su', 'Mo', 'Tu', 'We', 'Th', 'Fr', 'Sa']
const visibleMonth = ref(monthFromIso(props.modelValue || props.maxDate))

watch(
  () => [props.modelValue, props.maxDate],
  ([value, maxDate]) => {
    if (value) visibleMonth.value = monthFromIso(value)
    else if (visibleMonth.value > monthFromIso(maxDate)) visibleMonth.value = monthFromIso(maxDate)
  },
)

const summary = computed(() => (props.modelValue ? formatDate(props.modelValue) : 'Select date'))

const monthLabel = computed(() =>
  visibleMonth.value.toLocaleDateString(undefined, {
    month: 'long',
    year: 'numeric',
  }),
)

const canGoNext = computed(() => {
  const next = new Date(visibleMonth.value.getFullYear(), visibleMonth.value.getMonth() + 1, 1)
  return next <= monthFromIso(props.maxDate)
})

const calendarDays = computed<CalendarDay[]>(() => {
  const year = visibleMonth.value.getFullYear()
  const month = visibleMonth.value.getMonth()
  const first = new Date(year, month, 1)
  const start = new Date(year, month, 1 - first.getDay())
  const max = parseIso(props.maxDate)

  return Array.from({ length: 42 }, (_, index) => {
    const date = new Date(start)
    date.setDate(start.getDate() + index)
    const iso = toIso(date)
    return {
      key: iso,
      iso,
      date,
      inMonth: date.getMonth() === month,
      disabled: date > max,
    }
  })
})

function selectDay(iso: string) {
  emit('update:modelValue', iso)
  open.value = false
}

function clear() {
  emit('update:modelValue', '')
}

function shiftMonth(amount: number) {
  visibleMonth.value = new Date(visibleMonth.value.getFullYear(), visibleMonth.value.getMonth() + amount, 1)
}

function parseIso(iso: string) {
  const [year, month, day] = iso.split('-').map(Number)
  return new Date(year, month - 1, day)
}

function toIso(date: Date) {
  const year = date.getFullYear()
  const month = String(date.getMonth() + 1).padStart(2, '0')
  const day = String(date.getDate()).padStart(2, '0')
  return `${year}-${month}-${day}`
}

function monthFromIso(iso: string) {
  const date = parseIso(iso)
  return new Date(date.getFullYear(), date.getMonth(), 1)
}

function formatDate(iso: string) {
  return parseIso(iso).toLocaleDateString(undefined, { month: 'short', day: 'numeric', year: 'numeric' })
}
</script>

<style scoped>
.date-input {
  position: relative;
}

.date-input__trigger {
  display: flex;
  width: 100%;
  min-height: 2.6rem;
  align-items: center;
  justify-content: space-between;
  gap: 1rem;
  border: 1px solid var(--ace-control-border);
  border-radius: var(--ace-radius-md);
  background: var(--ace-control-bg);
  color: var(--ace-text);
  padding: 0.55rem 0.75rem;
  cursor: pointer;
}

.date-input__trigger:focus-visible {
  outline: 0;
  border-color: var(--ace-focus-border);
  box-shadow: 0 0 0 3px var(--ace-focus);
}

.date-input__trigger small {
  color: var(--ace-text-subtle);
}

.date-input__popover {
  position: absolute;
  top: calc(100% + 0.45rem);
  left: 0;
  z-index: 20;
  width: min(22rem, calc(100vw - 2rem));
  border: 1px solid var(--ace-border);
  border-radius: var(--ace-radius-lg);
  background: var(--ace-bg-elevated);
  box-shadow: var(--ace-shadow);
  padding: 0.85rem;
}

.date-input__header,
.date-input__footer {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.75rem;
}

.date-input__header button,
.date-input__footer button {
  border: 1px solid var(--ace-border);
  border-radius: var(--ace-radius-md);
  background: transparent;
  color: var(--ace-text);
  padding: 0.35rem 0.55rem;
  cursor: pointer;
}

.date-input__header button:disabled {
  cursor: not-allowed;
  opacity: 0.4;
}

.date-input__weekdays,
.date-input__calendar {
  display: grid;
  grid-template-columns: repeat(7, 1fr);
  gap: 0.25rem;
}

.date-input__weekdays {
  margin: 0.8rem 0 0.35rem;
}

.date-input__weekdays span {
  color: var(--ace-text-subtle);
  font-size: 0.7rem;
  font-weight: 800;
  text-align: center;
}

.date-input__calendar button {
  aspect-ratio: 1;
  border-radius: var(--ace-radius-md);
  background: transparent;
  color: var(--ace-text);
  cursor: pointer;
}

.date-input__calendar button:hover:not(:disabled),
.date-input__calendar button:focus-visible {
  outline: 0;
  background: var(--ace-secondary-soft);
}

.date-input__calendar button:disabled {
  cursor: not-allowed;
  opacity: 0.25;
}

.date-input__calendar .is-muted {
  color: var(--ace-text-subtle);
}

.date-input__calendar .is-today {
  border: 1px solid var(--ace-secondary);
}

.date-input__calendar .is-selected {
  background: var(--ace-primary);
  color: var(--ace-on-primary);
  font-weight: 800;
}

.date-input__footer {
  margin-top: 0.8rem;
  border-top: 1px solid var(--ace-border);
  padding-top: 0.75rem;
}

.date-input__footer span {
  color: var(--ace-text-muted);
  font-size: 0.76rem;
}
</style>
