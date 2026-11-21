import { api, events } from '../api'
import type { GpuTelemetry } from '../types'

const MAX_SAMPLES = 60

class TelemetryStore {
  byGpu = $state<Record<number, GpuTelemetry[]>>({})
  private unlisten: (() => void) | null = null
  private started = false

  async start(initialGpuIndex = 0) {
    if (this.started) return
    this.started = true

    try {
      const sample = await api.gpuTelemetry(initialGpuIndex)
      this.pushSample(sample)
    } catch {
      // Backend may emit shortly via event
    }

    this.unlisten = await events.onTelemetry((batch) => {
      for (const sample of batch) {
        this.pushSample(sample)
      }
    })
  }

  stop() {
    this.unlisten?.()
    this.unlisten = null
    this.started = false
  }

  private pushSample(sample: GpuTelemetry) {
    const prev = this.byGpu[sample.index] ?? []
    const next = prev.length >= MAX_SAMPLES ? [...prev.slice(prev.length - MAX_SAMPLES + 1), sample] : [...prev, sample]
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
