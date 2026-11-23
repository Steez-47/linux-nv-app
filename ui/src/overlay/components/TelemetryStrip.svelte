<script lang="ts">
  import type { GpuTelemetry } from '../../lib/types'
  import OverlayIcon from './OverlayIcon.svelte'

  let {
    telemetry,
    history = [],
    tempUnit = 'c',
  }: {
    telemetry: GpuTelemetry | null
    history: GpuTelemetry[]
    tempUnit?: 'c' | 'f'
  } = $props()

  function formatTemp(c: number | null | undefined): string {
    if (c == null) return '—'
    const val = tempUnit === 'f' ? Math.round((c * 9) / 5 + 32) : Math.round(c)
    return `${val}°${tempUnit.toUpperCase()}`
  }

  function tempTone(c: number | null | undefined): 'normal' | 'warn' | 'hot' {
    if (c == null) return 'normal'
    if (c >= 86) return 'hot'
    if (c >= 76) return 'warn'
    return 'normal'
  }

  function sparkPoints(values: number[], minVal: number, maxVal: number, w = 52, h = 14): string {
    if (values.length === 0) return ''
    const span = Math.max(1, maxVal - minVal)
    return values
      .map((v, idx) => {
        const x = values.length === 1 ? w : (idx / (values.length - 1)) * w
        const norm = Math.max(0, Math.min(1, (v - minVal) / span))
        const y = h - norm * (h - 3) - 1.5
        return `${x.toFixed(1)},${y.toFixed(1)}`
      })
      .join(' ')
  }

  let utilSeries = $derived(history.map((t) => t.gpuUtilPct ?? 0))
  let tempSeries = $derived(history.map((t) => t.temperatureC ?? 0))
  let utilPolyline = $derived(sparkPoints(utilSeries, 0, 100))
  let tempPolyline = $derived(sparkPoints(tempSeries, 30, 95))

  let powerFrac = $derived.by(() => {
    if (!telemetry?.powerDrawW || !telemetry?.powerLimitW) return 0
    return Math.min(1, telemetry.powerDrawW / telemetry.powerLimitW)
  })

  let vramFrac = $derived.by(() => {
    if (!telemetry?.memoryUsedMb || !telemetry?.memoryTotalMb) return 0
    return Math.min(1, telemetry.memoryUsedMb / telemetry.memoryTotalMb)
  })

  let vramUsedGb = $derived(
    telemetry?.memoryUsedMb != null ? (telemetry.memoryUsedMb / 1024).toFixed(1) : '—',
  )
  let vramTotalGb = $derived(
    telemetry?.memoryTotalMb != null ? (telemetry.memoryTotalMb / 1024).toFixed(0) : '—',
  )
</script>

<section class="ov-telemetry" aria-label="Live GPU telemetry">
  <div class="ov-telem-grid">
    <div class="ov-pill" data-tone={tempTone(telemetry?.temperatureC)}>
      <div class="ov-pill-top">
        <span class="ov-pill-label">
          <OverlayIcon name="thermometer" size={11} />
          Temp
        </span>
        <span class="ov-pill-val mono">{formatTemp(telemetry?.temperatureC)}</span>
      </div>
      <div class="ov-spark-wrap">
        {#if tempPolyline}
          <svg viewBox="0 0 52 14" class="ov-spark" preserveAspectRatio="none">
            <polyline points={tempPolyline} fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" />
          </svg>
        {:else}
          <div class="progress ov-bar"><span style="--p: 0"></span></div>
        {/if}
      </div>
    </div>

    <div class="ov-pill accent">
      <div class="ov-pill-top">
        <span class="ov-pill-label">
          <OverlayIcon name="activity" size={11} />
          GPU
        </span>
        <span class="ov-pill-val mono">
          {telemetry?.gpuUtilPct != null ? `${telemetry.gpuUtilPct}%` : '—'}
        </span>
      </div>
      <div class="ov-spark-wrap">
        {#if utilPolyline}
          <svg viewBox="0 0 52 14" class="ov-spark" preserveAspectRatio="none">
            <polyline points={utilPolyline} fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round" />
          </svg>
        {:else}
          <div class="progress ov-bar"><span style="--p: {(telemetry?.gpuUtilPct ?? 0) / 100}"></span></div>
        {/if}
      </div>
    </div>

    <div class="ov-pill">
      <div class="ov-pill-top">
        <span class="ov-pill-label">
          <OverlayIcon name="zap" size={11} />
          Power
        </span>
        <span class="ov-pill-val mono">
          {telemetry?.powerDrawW != null ? `${Math.round(telemetry.powerDrawW)}W` : '—'}
          <small>/{telemetry?.powerLimitW != null ? `${Math.round(telemetry.powerLimitW)}` : '—'}</small>
        </span>
      </div>
      <div class="progress ov-bar"><span style="--p: {powerFrac}"></span></div>
    </div>

    <div class="ov-pill">
      <div class="ov-pill-top">
        <span class="ov-pill-label">
          <OverlayIcon name="hard-drive" size={11} />
          VRAM
        </span>
        <span class="ov-pill-val mono">
          {vramUsedGb}<small>/{vramTotalGb}G</small>
        </span>
      </div>
      <div class="progress ov-bar"><span style="--p: {vramFrac}"></span></div>
    </div>

    <div class="ov-pill wide">
      <div class="ov-pill-top">
        <span class="ov-pill-label">
          <OverlayIcon name="gauge" size={11} />
          Core clock
        </span>
        <div class="ov-clock-right">
          <span class="ov-pill-val mono">
            {telemetry?.clockGraphicsMhz != null ? `${telemetry.clockGraphicsMhz} MHz` : '—'}
          </span>
          {#if telemetry?.pstate}
            <span class="badge mono ov-mini-badge">{telemetry.pstate}</span>
          {/if}
          {#if telemetry?.throttleReasons && telemetry.throttleReasons.length > 0}
            <span class="badge tone-warn ov-mini-badge" title={telemetry.throttleReasons.join(', ')}>
              {telemetry.throttleReasons[0]}
            </span>
          {/if}
        </div>
      </div>
    </div>
  </div>
</section>

<style>
  .ov-telemetry {
    padding: 9px 14px 8px;
    border-bottom: var(--stroke-w) solid var(--hairline);
    flex-shrink: 0;
  }

  .ov-telem-grid {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 6px;
  }

  .ov-pill {
    padding: 6px 8px;
    border-radius: var(--r-sm);
    background: var(--fill);
    box-shadow: inset 0 0 0 var(--stroke-w) var(--hairline);
    display: grid;
    gap: 4px;
    min-width: 0;
  }

  .ov-pill.wide {
    grid-column: 1 / -1;
    padding: 5px 8px;
  }

  .ov-pill-top {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 6px;
  }

  .ov-pill-label {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    font-size: 11px;
    font-weight: 500;
    color: var(--text-2);
  }

  .ov-pill-val {
    font-size: var(--t-caption);
    font-weight: 600;
    color: var(--text-1);
  }

  .ov-pill-val small {
    font-size: 10px;
    font-weight: 400;
    color: var(--text-3);
  }

  .ov-pill.accent .ov-spark-wrap {
    color: var(--accent);
  }

  .ov-pill[data-tone='normal'] .ov-spark-wrap {
    color: var(--text-2);
  }

  .ov-pill[data-tone='warn'] .ov-pill-val,
  .ov-pill[data-tone='warn'] .ov-spark-wrap {
    color: var(--warning);
  }

  .ov-pill[data-tone='hot'] .ov-pill-val,
  .ov-pill[data-tone='hot'] .ov-spark-wrap {
    color: var(--danger);
  }

  .ov-spark-wrap {
    height: 14px;
    display: flex;
    align-items: center;
  }

  .ov-spark {
    width: 100%;
    height: 14px;
    display: block;
    overflow: visible;
  }

  .ov-bar {
    height: 4px;
  }

  .ov-clock-right {
    display: inline-flex;
    align-items: center;
    gap: 5px;
  }

  .ov-mini-badge {
    height: 18px;
    padding: 0 6px;
    font-size: 10px;
  }
</style>
