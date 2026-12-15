import { api, events } from '../api'
import type { GpuTelemetry } from '../types'

// Retain a full minute at the fastest supported polling rate.
const MAX_SAMPLES = 601

class TelemetryStore {
  byGpu = $state.raw<Record<number, GpuTelemetry[]>>({})
  private buffer: Record<number, GpuTelemetry[]> = {}
  private unlisten: (() => void) | null = null
  private visHandler: (() => void) | null = null
  private started = false

  async start(initialGpuIndex = 0) {
    if (this.started) return
    this.started = true

    if (typeof document !== 'undefined') {
      this.visHandler = () => {
        if (!document.hidden) {
          // Flush buffered telemetry once the window becomes visible again.
          this.byGpu = { ...this.buffer }
        }
      }
      document.addEventListener('visibilitychange', this.visHandler)
    }

    try {
      const sample = await api.gpuTelemetry(initialGpuIndex)
      this.pushSample(sample)
    } catch (e) {
      console.warn('initial telemetry failed; waiting for events', e)
    }

    try {
      this.unlisten = await events.onTelemetry((batch) => {
        for (const sample of batch) this.pushSample(sample)
      })
    } catch (e) {
      console.warn('telemetry event subscription failed; falling back to polling', e)
      const id = setInterval(() => {
        api.gpuTelemetry(initialGpuIndex).then((s) => this.pushSample(s)).catch(() => {})
      }, 1000)
      this.unlisten = () => clearInterval(id)
    }
  }

  stop() {
    this.unlisten?.()
    this.unlisten = null
    if (typeof document !== 'undefined' && this.visHandler) {
      document.removeEventListener('visibilitychange', this.visHandler)
      this.visHandler = null
    }
    this.started = false
  }

  private pushSample(sample: GpuTelemetry) {
    let prev = this.buffer[sample.index] ?? []
    if (prev.length && sample.timestampMs <= prev[prev.length - 1].timestampMs) prev = []
    const next = [...prev.slice(1 - MAX_SAMPLES).filter((s) => sample.timestampMs - s.timestampMs <= 60_000), sample]
    this.buffer[sample.index] = next
    if (typeof document !== 'undefined' && document.hidden) return
    this.byGpu = { ...this.byGpu, [sample.index]: next }
  }

  history(index = 0): GpuTelemetry[] {
    return this.byGpu[index] ?? []
  }

  latest(index = 0): GpuTelemetry | null {
    const h = this.byGpu[index]
    return h && h.length > 0 ? h[h.length - 1] : null
  }
}

export const telemetry = new TelemetryStore()
