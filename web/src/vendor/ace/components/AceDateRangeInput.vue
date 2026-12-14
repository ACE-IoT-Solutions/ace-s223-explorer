<template>
  <div class="date-range">
    <button class="date-range__trigger" type="button" :aria-expanded="open" @click="open = !open">
      <span>{{ summary }}</span>
      <small>{{ open ? 'Close calendar' : 'Open calendar' }}</small>
    </button>

    <div v-if="open" class="date-range__popover">
      <header class="date-range__header">
        <button type="button" aria-label="Previous month" @click="shiftMonth(-1)">‹</button>
        <strong>{{ monthLabel }}</strong>
        <button type="button" aria-label="Next month" :disabled="!canGoNext" @click="shiftMonth(1)">›</button>
      </header>

      <div class="date-range__weekdays" aria-hidden="true">
        <span v-for="day in weekdays" :key="day">{{ day }}</span>
      </div>

      <div class="date-range__calendar" role="grid" aria-label="Select date range">
        <button
          v-for="day in calendarDays"
          :key="day.key"
          type="button"
          role="gridcell"
          :disabled="day.disabled"
          :class="{
            'is-muted': !day.inMonth,
            'is-today': day.iso === today,
            'is-start': day.iso === modelValue.start,
            'is-end': day.iso === modelValue.end,
            'is-in-range': isInRange(day.iso),
          }"
          @click="selectDay(day.iso)"
        >
          {{ day.date.getDate() }}
        </button>
      </div>

      <footer class="date-range__footer">
        <span>{{ helperText }}</span>
        <button v-if="clearable" type="button" @click="clear">Clear</button>
      </footer>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed, ref, watch } from 'vue'

export type DateRangeValue = {
  start: string
  end: string
}

type CalendarDay = {
  key: string
  iso: string
  date: Date
  inMonth: boolean
  disabled: boolean
}

const props = withDefaults(
  defineProps<{
    modelValue: DateRangeValue
    maxDate?: string
    clearable?: boolean
  }>(),
  {
    maxDate: () => new Date().toISOString().slice(0, 10),
    clearable: true,
  },
)

const emit = defineEmits<{
  'update:modelValue': [value: DateRangeValue]
}>()

const open = ref(false)
const today = new Date().toISOString().slice(0, 10)
const weekdays = ['Su', 'Mo', 'Tu', 'We', 'Th', 'Fr', 'Sa']
const visibleMonth = ref(monthFromIso(props.modelValue.start || props.modelValue.end || props.maxDate))

watch(
  () => [props.modelValue.start, props.modelValue.end, props.maxDate],
  ([start, end, maxDate]) => {
    if (start || end) visibleMonth.value = monthFromIso(start || end || maxDate)
  },
)

const summary = computed(() => {
  if (props.modelValue.start && props.modelValue.end) return `${formatDate(props.modelValue.start)} to ${formatDate(props.modelValue.end)}`
  if (props.modelValue.start) return `Starting ${formatDate(props.modelValue.start)}`
  if (props.modelValue.end) return `Ending ${formatDate(props.modelValue.end)}`
  return 'Select time range'
})

const helperText = computed(() => {
  if (!props.modelValue.start) return 'Select a start date'
  if (!props.modelValue.end) return 'Select an end date'
  return `${daysInSelectedRange.value} days selected`
})

const monthLabel = computed(() =>
  visibleMonth.value.toLocaleDateString(undefined, {
    month: 'long',
    year: 'numeric',
  }),
)

const canGoNext = computed(() => {
  const next = new Date(visibleMonth.value.getFullYear(), visibleMonth.value.getMonth() + 1, 1)
  const max = monthFromIso(props.maxDate)
  return next <= max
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

const daysInSelectedRange = computed(() => {
  if (!props.modelValue.start || !props.modelValue.end) return 0
  return Math.round((parseIso(props.modelValue.end).getTime() - parseIso(props.modelValue.start).getTime()) / 86400000) + 1
})

function selectDay(iso: string) {
  const { start, end } = props.modelValue

  if (!start || end || iso < start) {
    emit('update:modelValue', { start: iso, end: '' })
    return
  }

  emit('update:modelValue', { start, end: iso })
}

function clear() {
  emit('update:modelValue', { start: '', end: '' })
}

function shiftMonth(amount: number) {
  visibleMonth.value = new Date(visibleMonth.value.getFullYear(), visibleMonth.value.getMonth() + amount, 1)
}

function isInRange(iso: string) {
  const { start, end } = props.modelValue
  return Boolean(start && end && iso > start && iso < end)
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
.date-range {
  position: relative;
}

.date-range__trigger {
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

.date-range__trigger:focus-visible {
  outline: 0;
  border-color: var(--ace-focus-border);
  box-shadow: 0 0 0 3px var(--ace-focus);
}

.date-range__trigger small {
  color: var(--ace-text-subtle);
}

.date-range__popover {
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

.date-range__header,
.date-range__footer {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.75rem;
}

.date-range__header button,
.date-range__footer button {
  border: 1px solid var(--ace-border);
  border-radius: var(--ace-radius-md);
  background: transparent;
  color: var(--ace-text);
  padding: 0.35rem 0.55rem;
  cursor: pointer;
}

.date-range__header button:disabled {
  cursor: not-allowed;
  opacity: 0.4;
}

.date-range__weekdays,
.date-range__calendar {
  display: grid;
  grid-template-columns: repeat(7, 1fr);
  gap: 0.25rem;
}

.date-range__weekdays {
  margin: 0.8rem 0 0.35rem;
}

.date-range__weekdays span {
  color: var(--ace-text-subtle);
  font-size: 0.7rem;
  font-weight: 800;
  text-align: center;
}

.date-range__calendar button {
  aspect-ratio: 1;
  border-radius: var(--ace-radius-md);
  background: transparent;
  color: var(--ace-text);
  cursor: pointer;
}

.date-range__calendar button:hover:not(:disabled),
.date-range__calendar button:focus-visible {
  outline: 0;
  background: var(--ace-secondary-soft);
}

.date-range__calendar button:disabled {
  cursor: not-allowed;
  opacity: 0.25;
}

.date-range__calendar .is-muted {
  color: var(--ace-text-subtle);
}

.date-range__calendar .is-today {
  border: 1px solid var(--ace-secondary);
}

.date-range__calendar .is-in-range {
  background: var(--ace-primary-soft);
}

.date-range__calendar .is-start,
.date-range__calendar .is-end {
  background: var(--ace-primary);
  color: var(--ace-on-primary);
  font-weight: 800;
}

.date-range__footer {
  margin-top: 0.8rem;
  border-top: 1px solid var(--ace-border);
  padding-top: 0.75rem;
}

.date-range__footer span {
  color: var(--ace-text-muted);
  font-size: 0.76rem;
}
</style>
