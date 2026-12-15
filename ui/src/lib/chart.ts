import type { GpuTelemetry } from './types'

export type Reading = (sample: GpuTelemetry) => number | null

export function timeWindow(history: GpuTelemetry[], maxSeconds: number) {
  const end = history.at(-1)?.timestampMs ?? 0
  // Expand from a short window on startup. Never stretch a handful of samples
  // to a full minute, or assume that the polling interval is one second.
  const elapsed = end - (history[0]?.timestampMs ?? end)
  const seconds = Math.min(maxSeconds, Math.max(4, Math.ceil(elapsed / 4000) * 4))
  const start = end - seconds * 1000
  const samples = history.filter((s) => s.timestampMs >= start)
  const positions = samples.map((s) => (s.timestampMs - start) / (seconds * 1000))
  return { seconds, samples, positions }
}

export function nearestSample(positions: number[], fraction: number) {
  let best = -1
  let distance = Infinity
  for (const [i, x] of positions.entries()) {
    if (Math.abs(x - fraction) < distance) {
      distance = Math.abs(x - fraction)
      best = i
    }
  }
  return best
}

export function trace(
  window: ReturnType<typeof timeWindow>, read: Reading, max: number, gapMs: number,
) {
  const { samples, positions } = window
  const values = samples.map(read)
  let line = ''
  let area = ''
  let startX: number | null = null
  let lastX = 0

  function closeArea() {
    if (startX !== null) area += ` L${lastX},100 H${startX} Z`
    startX = null
  }

  for (const [i, value] of values.entries()) {
    if (i && samples[i].timestampMs - samples[i - 1].timestampMs > gapMs) closeArea()
    if (value === null) {
      closeArea()
      continue
    }
    const x = Math.round(positions[i] * 10000) / 10
    const y = Math.max(0, Math.min(100, 100 - value / max * 100))
    const segment = `${startX === null ? 'M' : 'L'}${x},${y.toFixed(2)}`
    line += segment
    area += segment
    startX ??= x
    lastX = x
  }
  closeArea()
  return { line, area, values }
}
