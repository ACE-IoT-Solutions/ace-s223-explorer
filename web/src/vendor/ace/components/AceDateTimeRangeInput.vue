<template>
  <div class="date-time-range">
    <button class="date-time-range__trigger" type="button" :aria-expanded="open" @click="open = !open">
      <span>{{ summary }}</span>
      <small>{{ open ? 'Close calendar' : 'Open calendar' }}</small>
    </button>

    <div v-if="open" class="date-time-range__popover">
      <header class="date-time-range__header">
        <button type="button" aria-label="Previous month" @click="shiftMonth(-1)">‹</button>
        <strong>{{ monthLabel }}</strong>
        <button type="button" aria-label="Next month" :disabled="!canGoNext" @click="shiftMonth(1)">›</button>
      </header>

      <div class="date-time-range__weekdays" aria-hidden="true">
        <span v-for="day in weekdays" :key="day">{{ day }}</span>
      </div>

      <div class="date-time-range__calendar" role="grid" aria-label="Select date and time range">
        <button
          v-for="day in calendarDays"
          :key="day.key"
          type="button"
          role="gridcell"
          :aria-label="formatDate(day.iso)"
          :disabled="day.disabled"
          :class="{
            'is-muted': !day.inMonth,
            'is-today': day.iso === today,
            'is-start': day.iso === startDate,
            'is-end': day.iso === endDate,
            'is-in-range': isInRange(day.iso),
          }"
          @click="selectDay(day.iso)"
        >
          {{ day.date.getDate() }}
        </button>
      </div>

      <div v-if="modelValue.start" class="date-time-range__times">
        <div class="date-time-range__time-field">
          <span>Start time <small>Drag or type</small></span>
          <div class="date-time-range__time-control" role="group" aria-label="Start time">
            <input
              type="text"
              inputmode="numeric"
              maxlength="2"
              aria-label="Start hour"
              title="Drag up or down, or type an hour"
              :value="hour12(startTime)"
              @focus="selectTimeInput"
              @change="updateTimePart('start', 'hour', $event)"
              @keydown.up.prevent="nudgeTimePart('start', 'hour', 1, $event)"
              @keydown.down.prevent="nudgeTimePart('start', 'hour', -1, $event)"
              @pointerdown="beginTimeDrag('start', 'hour', $event)"
              @pointermove="moveTimeDrag"
              @pointerup="endTimeDrag"
              @pointercancel="endTimeDrag"
            />
            <b aria-hidden="true">:</b>
            <input
              type="text"
              inputmode="numeric"
              maxlength="2"
              aria-label="Start minute"
              title="Drag up or down, or type a minute"
              :value="minutePart(startTime)"
              @focus="selectTimeInput"
              @change="updateTimePart('start', 'minute', $event)"
              @keydown.up.prevent="nudgeTimePart('start', 'minute', 1, $event)"
              @keydown.down.prevent="nudgeTimePart('start', 'minute', -1, $event)"
              @pointerdown="beginTimeDrag('start', 'minute', $event)"
              @pointermove="moveTimeDrag"
              @pointerup="endTimeDrag"
              @pointercancel="endTimeDrag"
            />
            <div class="date-time-range__period" aria-label="Start period">
              <button type="button" :class="{ 'is-active': period(startTime) === 'AM' }" :aria-pressed="period(startTime) === 'AM'" @click="updatePeriod('start', 'AM')">AM</button>
              <button type="button" :class="{ 'is-active': period(startTime) === 'PM' }" :aria-pressed="period(startTime) === 'PM'" @click="updatePeriod('start', 'PM')">PM</button>
            </div>
          </div>
        </div>
        <div class="date-time-range__time-field" :class="{ 'is-disabled': !modelValue.end }">
          <span>End time <small>Drag or type</small></span>
          <div class="date-time-range__time-control" role="group" aria-label="End time">
            <input
              type="text"
              inputmode="numeric"
              maxlength="2"
              aria-label="End hour"
              title="Drag up or down, or type an hour"
              :value="hour12(endTime)"
              :disabled="!modelValue.end"
              @focus="selectTimeInput"
              @change="updateTimePart('end', 'hour', $event)"
              @keydown.up.prevent="nudgeTimePart('end', 'hour', 1, $event)"
              @keydown.down.prevent="nudgeTimePart('end', 'hour', -1, $event)"
              @pointerdown="beginTimeDrag('end', 'hour', $event)"
              @pointermove="moveTimeDrag"
              @pointerup="endTimeDrag"
              @pointercancel="endTimeDrag"
            />
            <b aria-hidden="true">:</b>
            <input
              type="text"
              inputmode="numeric"
              maxlength="2"
              aria-label="End minute"
              title="Drag up or down, or type a minute"
              :value="minutePart(endTime)"
              :disabled="!modelValue.end"
              @focus="selectTimeInput"
              @change="updateTimePart('end', 'minute', $event)"
              @keydown.up.prevent="nudgeTimePart('end', 'minute', 1, $event)"
              @keydown.down.prevent="nudgeTimePart('end', 'minute', -1, $event)"
              @pointerdown="beginTimeDrag('end', 'minute', $event)"
              @pointermove="moveTimeDrag"
              @pointerup="endTimeDrag"
              @pointercancel="endTimeDrag"
            />
            <div class="date-time-range__period" aria-label="End period">
              <button type="button" :disabled="!modelValue.end" :class="{ 'is-active': period(endTime) === 'AM' }" :aria-pressed="period(endTime) === 'AM'" @click="updatePeriod('end', 'AM')">AM</button>
              <button type="button" :disabled="!modelValue.end" :class="{ 'is-active': period(endTime) === 'PM' }" :aria-pressed="period(endTime) === 'PM'" @click="updatePeriod('end', 'PM')">PM</button>
            </div>
          </div>
        </div>
      </div>

      <footer class="date-time-range__footer">
        <span>{{ helperText }}</span>
        <div>
          <button v-if="clearable && modelValue.start" type="button" @click="clear">Clear</button>
          <button v-if="modelValue.start && modelValue.end" type="button" @click="open = false">Done</button>
        </div>
      </footer>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed, ref, watch } from 'vue'

export type DateTimeRangeValue = {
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

type TimeEndpoint = 'start' | 'end'
type TimePart = 'hour' | 'minute'

type TimeDragState = {
  endpoint: TimeEndpoint
  part: TimePart
  pointerId: number
  startY: number
  startValue: number
  lastStep: number
  input: HTMLInputElement
}

const props = withDefaults(
  defineProps<{
    modelValue: DateTimeRangeValue
    maxDateTime?: string
    clearable?: boolean
  }>(),
  {
    maxDateTime: () => {
      const now = new Date()
      const month = String(now.getMonth() + 1).padStart(2, '0')
      const day = String(now.getDate()).padStart(2, '0')
      const hour = String(now.getHours()).padStart(2, '0')
      const minute = String(now.getMinutes()).padStart(2, '0')
      return `${now.getFullYear()}-${month}-${day}T${hour}:${minute}`
    },
    clearable: true,
  },
)

const emit = defineEmits<{
  'update:modelValue': [value: DateTimeRangeValue]
}>()

const open = ref(false)
const today = toIso(new Date())
const weekdays = ['Su', 'Mo', 'Tu', 'We', 'Th', 'Fr', 'Sa']
const startDate = computed(() => datePart(props.modelValue.start))
const endDate = computed(() => datePart(props.modelValue.end))
const startTime = computed(() => timePart(props.modelValue.start) || '00:00')
const endTime = computed(() => timePart(props.modelValue.end) || '')
const maxDate = computed(() => datePart(props.maxDateTime))
const maxTime = computed(() => timePart(props.maxDateTime) || '23:59')
const visibleMonth = ref(monthFromIso(startDate.value || endDate.value || maxDate.value))
let timeDrag: TimeDragState | undefined

watch(
  () => [props.modelValue.start, props.modelValue.end, props.maxDateTime],
  ([start, end, maxDateTime]) => {
    const selectedDate = datePart(start || end)
    if (selectedDate) visibleMonth.value = monthFromIso(selectedDate)
    else if (visibleMonth.value > monthFromIso(datePart(maxDateTime))) visibleMonth.value = monthFromIso(datePart(maxDateTime))
  },
)

const summary = computed(() => {
  if (props.modelValue.start && props.modelValue.end) {
    return `${formatDateTime(props.modelValue.start)} to ${formatDateTime(props.modelValue.end)}`
  }
  if (props.modelValue.start) return `Starting ${formatDateTime(props.modelValue.start)}`
  return 'Select date and time range'
})

const helperText = computed(() => {
  if (!props.modelValue.start) return 'Select a start date'
  if (!props.modelValue.end) return 'Select an end date'
  return formatDuration(props.modelValue.start, props.modelValue.end)
})

const monthLabel = computed(() =>
  visibleMonth.value.toLocaleDateString(undefined, {
    month: 'long',
    year: 'numeric',
  }),
)

const canGoNext = computed(() => {
  const next = new Date(visibleMonth.value.getFullYear(), visibleMonth.value.getMonth() + 1, 1)
  return next <= monthFromIso(maxDate.value)
})

const startTimeMax = computed(() => (startDate.value === maxDate.value ? maxTime.value : undefined))
const endTimeMin = computed(() => (startDate.value === endDate.value ? startTime.value : undefined))
const endTimeMax = computed(() => (endDate.value === maxDate.value ? maxTime.value : undefined))

const calendarDays = computed<CalendarDay[]>(() => {
  const year = visibleMonth.value.getFullYear()
  const month = visibleMonth.value.getMonth()
  const first = new Date(year, month, 1)
  const start = new Date(year, month, 1 - first.getDay())
  const max = parseIso(maxDate.value)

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
  const { start, end } = props.modelValue

  if (!start || end || iso < startDate.value) {
    const time = iso === maxDate.value && '00:00' > maxTime.value ? maxTime.value : '00:00'
    emit('update:modelValue', { start: combine(iso, time), end: '' })
    return
  }

  const defaultEndTime = iso === startDate.value ? startTime.value : '23:59'
  const time = iso === maxDate.value && defaultEndTime > maxTime.value ? maxTime.value : defaultEndTime
  emit('update:modelValue', { start, end: combine(iso, time) })
}

function updateStartTime(time: string) {
  if (!startDate.value || !time) return
  const allowedTime = startTimeMax.value && time > startTimeMax.value ? startTimeMax.value : time
  const nextStart = combine(startDate.value, allowedTime)
  emit('update:modelValue', {
    start: nextStart,
    end: props.modelValue.end && props.modelValue.end >= nextStart ? props.modelValue.end : '',
  })
}

function updateEndTime(time: string) {
  if (!endDate.value || !time) return
  let allowedTime = endTimeMin.value && time < endTimeMin.value ? endTimeMin.value : time
  if (endTimeMax.value && allowedTime > endTimeMax.value) allowedTime = endTimeMax.value
  const nextEnd = combine(endDate.value, allowedTime)
  emit('update:modelValue', {
    start: props.modelValue.start,
    end: nextEnd < props.modelValue.start ? props.modelValue.start : nextEnd,
  })
}

function updateTimePart(endpoint: TimeEndpoint, part: TimePart, event: Event) {
  const input = event.target as HTMLInputElement
  const current = endpoint === 'start' ? startTime.value : endTime.value
  const value = Number(input.value)
  const valid = Number.isInteger(value) && (part === 'hour' ? value >= 1 && value <= 12 : value >= 0 && value <= 59)

  if (!current || !valid) {
    input.value = part === 'hour' ? hour12(current) : minutePart(current)
    return
  }

  setTimePart(endpoint, part, value)
}

function selectTimeInput(event: FocusEvent) {
  const input = event.target as HTMLInputElement
  input.select()
}

function setTimePart(endpoint: TimeEndpoint, part: TimePart, value: number) {
  const current = endpoint === 'start' ? startTime.value : endTime.value
  if (!current) return

  const [currentHour, currentMinute] = current.split(':').map(Number)
  const isPm = currentHour >= 12
  const hour = part === 'hour' ? (value % 12) + (isPm ? 12 : 0) : currentHour
  const minute = part === 'minute' ? value : currentMinute
  const nextTime = `${String(hour).padStart(2, '0')}:${String(minute).padStart(2, '0')}`

  if (endpoint === 'start') updateStartTime(nextTime)
  else updateEndTime(nextTime)
}

function nudgeTimePart(endpoint: TimeEndpoint, part: TimePart, amount: number, event: KeyboardEvent) {
  const input = event.target as HTMLInputElement
  const currentValue = Number(input.value)
  if (!Number.isFinite(currentValue)) return
  const nextValue = wrapTimePart(part, currentValue + amount)
  input.value = String(nextValue).padStart(2, '0')
  setTimePart(endpoint, part, nextValue)
}

function beginTimeDrag(endpoint: TimeEndpoint, part: TimePart, event: PointerEvent) {
  const input = event.currentTarget as HTMLInputElement
  if (input.disabled) return

  timeDrag = {
    endpoint,
    part,
    pointerId: event.pointerId,
    startY: event.clientY,
    startValue: Number(input.value),
    lastStep: 0,
    input,
  }
  input.setPointerCapture(event.pointerId)
}

function moveTimeDrag(event: PointerEvent) {
  if (!timeDrag || event.pointerId !== timeDrag.pointerId) return
  const step = Math.trunc((timeDrag.startY - event.clientY) / 6)
  if (step === timeDrag.lastStep) return

  event.preventDefault()
  timeDrag.lastStep = step
  const nextValue = wrapTimePart(timeDrag.part, timeDrag.startValue + step)
  timeDrag.input.value = String(nextValue).padStart(2, '0')
  setTimePart(timeDrag.endpoint, timeDrag.part, nextValue)
}

function endTimeDrag(event: PointerEvent) {
  if (!timeDrag || event.pointerId !== timeDrag.pointerId) return
  if (timeDrag.input.hasPointerCapture(event.pointerId)) timeDrag.input.releasePointerCapture(event.pointerId)
  timeDrag = undefined
}

function wrapTimePart(part: TimePart, value: number) {
  if (part === 'hour') return ((value - 1 + 12) % 12) + 1
  return ((value % 60) + 60) % 60
}

function updatePeriod(endpoint: TimeEndpoint, nextPeriod: 'AM' | 'PM') {
  const current = endpoint === 'start' ? startTime.value : endTime.value
  if (!current) return

  const [currentHour, currentMinute] = current.split(':').map(Number)
  let hour = currentHour
  if (nextPeriod === 'AM' && hour >= 12) hour -= 12
  if (nextPeriod === 'PM' && hour < 12) hour += 12
  const nextTime = `${String(hour).padStart(2, '0')}:${String(currentMinute).padStart(2, '0')}`

  if (endpoint === 'start') updateStartTime(nextTime)
  else updateEndTime(nextTime)
}

function hour12(time: string) {
  if (!time) return '--'
  const hour = Number(time.slice(0, 2))
  return String(hour % 12 || 12).padStart(2, '0')
}

function minutePart(time: string) {
  return time ? time.slice(3, 5) : '--'
}

function period(time: string) {
  return time && Number(time.slice(0, 2)) >= 12 ? 'PM' : 'AM'
}

function clear() {
  emit('update:modelValue', { start: '', end: '' })
}

function shiftMonth(amount: number) {
  visibleMonth.value = new Date(visibleMonth.value.getFullYear(), visibleMonth.value.getMonth() + amount, 1)
}

function isInRange(iso: string) {
  return Boolean(startDate.value && endDate.value && iso > startDate.value && iso < endDate.value)
}

function datePart(value: string) {
  return value.slice(0, 10)
}

function timePart(value: string) {
  return value.includes('T') ? value.slice(11, 16) : ''
}

function combine(date: string, time: string) {
  return `${date}T${time}`
}

function parseIso(iso: string) {
  const [year, month, day] = iso.split('-').map(Number)
  return new Date(year, month - 1, day)
}

function parseLocalDateTime(value: string) {
  const [date, time] = value.split('T')
  const [year, month, day] = date.split('-').map(Number)
  const [hour, minute] = time.split(':').map(Number)
  return new Date(year, month - 1, day, hour, minute)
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
  return parseIso(iso).toLocaleDateString(undefined, { month: 'long', day: 'numeric', year: 'numeric' })
}

function formatDateTime(value: string) {
  return parseLocalDateTime(value).toLocaleString(undefined, {
    month: 'short',
    day: 'numeric',
    year: 'numeric',
    hour: 'numeric',
    minute: '2-digit',
  })
}

function formatDuration(start: string, end: string) {
  const minutes = Math.round((parseLocalDateTime(end).getTime() - parseLocalDateTime(start).getTime()) / 60000)
  if (minutes < 60) return `${minutes} minutes selected`
  const hours = Math.floor(minutes / 60)
  const remainingMinutes = minutes % 60
  return remainingMinutes ? `${hours} hr ${remainingMinutes} min selected` : `${hours} hours selected`
}
</script>

<style scoped>
.date-time-range {
  position: relative;
}

.date-time-range__trigger {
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
  text-align: left;
}

.date-time-range__trigger:focus-visible {
  outline: 0;
  border-color: var(--ace-focus-border);
  box-shadow: 0 0 0 3px var(--ace-focus);
}

.date-time-range__trigger small {
  flex: 0 0 auto;
  color: var(--ace-text-subtle);
}

.date-time-range__popover {
  position: absolute;
  top: calc(100% + 0.45rem);
  left: 0;
  z-index: 20;
  width: min(24rem, calc(100vw - 2rem));
  border: 1px solid var(--ace-border);
  border-radius: var(--ace-radius-lg);
  background: var(--ace-bg-elevated);
  box-shadow: var(--ace-shadow);
  padding: 0.85rem;
}

.date-time-range__header,
.date-time-range__footer {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.75rem;
}

.date-time-range__header button,
.date-time-range__footer button {
  border: 1px solid var(--ace-border);
  border-radius: var(--ace-radius-md);
  background: transparent;
  color: var(--ace-text);
  padding: 0.35rem 0.55rem;
  cursor: pointer;
}

.date-time-range__footer > div {
  display: flex;
  gap: 0.4rem;
}

.date-time-range__header button:disabled {
  cursor: not-allowed;
  opacity: 0.4;
}

.date-time-range__weekdays,
.date-time-range__calendar {
  display: grid;
  grid-template-columns: repeat(7, 1fr);
  gap: 0.25rem;
}

.date-time-range__weekdays {
  margin: 0.8rem 0 0.35rem;
}

.date-time-range__weekdays span {
  color: var(--ace-text-subtle);
  font-size: 0.7rem;
  font-weight: 800;
  text-align: center;
}

.date-time-range__calendar button {
  aspect-ratio: 1;
  border-radius: var(--ace-radius-md);
  background: transparent;
  color: var(--ace-text);
  cursor: pointer;
}

.date-time-range__calendar button:hover:not(:disabled),
.date-time-range__calendar button:focus-visible {
  outline: 0;
  background: var(--ace-secondary-soft);
}

.date-time-range__calendar button:disabled {
  cursor: not-allowed;
  opacity: 0.25;
}

.date-time-range__calendar .is-muted {
  color: var(--ace-text-subtle);
}

.date-time-range__calendar .is-today {
  border: 1px solid var(--ace-secondary);
}

.date-time-range__calendar .is-in-range {
  background: var(--ace-primary-soft);
}

.date-time-range__calendar .is-start,
.date-time-range__calendar .is-end {
  background: var(--ace-primary);
  color: var(--ace-on-primary);
  font-weight: 800;
}

.date-time-range__times {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 0.65rem;
  margin-top: 0.8rem;
  border-top: 1px solid var(--ace-border);
  padding-top: 0.75rem;
}

.date-time-range__time-field {
  display: grid;
  gap: 0.3rem;
  color: var(--ace-text-muted);
  font-size: 0.72rem;
  font-weight: 700;
}

.date-time-range__time-field > span {
  display: flex;
  align-items: baseline;
  justify-content: space-between;
  gap: 0.4rem;
}

.date-time-range__time-field small {
  color: var(--ace-text-subtle);
  font-size: 0.64rem;
  font-weight: 500;
}

.date-time-range__time-field.is-disabled {
  opacity: 0.45;
}

.date-time-range__time-control {
  display: grid;
  grid-template-columns: 2rem auto 2rem minmax(3.5rem, 1fr);
  align-items: center;
  gap: 0.25rem;
  border: 1px solid var(--ace-control-border);
  border-radius: var(--ace-radius-md);
  background: var(--ace-control-bg);
  padding: 0.25rem;
}

.date-time-range__time-control:focus-within {
  border-color: var(--ace-focus-border);
  box-shadow: 0 0 0 3px var(--ace-focus);
}

.date-time-range__time-control input {
  width: 100%;
  min-width: 0;
  border: 0;
  border-radius: calc(var(--ace-radius-md) - 0.2rem);
  background: transparent;
  color: var(--ace-text);
  padding: 0.35rem 0.2rem;
  font: inherit;
  font-size: 1rem;
  font-weight: 400;
  line-height: 1.55;
  text-align: center;
  cursor: ns-resize;
  touch-action: none;
}

.date-time-range__time-control input:focus-visible {
  outline: 0;
  background: var(--ace-secondary-soft);
}

.date-time-range__time-control input:disabled {
  cursor: not-allowed;
}

.date-time-range__time-control b {
  color: var(--ace-text-subtle);
  font-size: 1rem;
  font-weight: 400;
}

.date-time-range__period {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 0.15rem;
  border-left: 1px solid var(--ace-border);
  padding-left: 0.25rem;
}

.date-time-range__period button {
  min-width: 0;
  border: 0;
  border-radius: calc(var(--ace-radius-md) - 0.2rem);
  background: transparent;
  color: var(--ace-text-subtle);
  padding: 0.35rem 0.2rem;
  cursor: pointer;
  font-size: 0.72rem;
  font-weight: 800;
}

.date-time-range__period button:hover:not(:disabled),
.date-time-range__period button:focus-visible {
  outline: 0;
  background: var(--ace-secondary-soft);
  color: var(--ace-text);
}

.date-time-range__period button.is-active {
  background: var(--ace-primary);
  color: var(--ace-on-primary);
}

.date-time-range__period button:disabled {
  cursor: not-allowed;
}

.date-time-range__footer {
  margin-top: 0.8rem;
  border-top: 1px solid var(--ace-border);
  padding-top: 0.75rem;
}

.date-time-range__footer span {
  color: var(--ace-text-muted);
  font-size: 0.76rem;
}
</style>
