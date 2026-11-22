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

  function sparkPoints(values: number[], minVal: number, maxVal: number, w = 52, h = 16): string {
    if (values.length === 0) return ''
    const span = Math.max(1, maxVal - minVal)
    const pts = values.map((v, idx) => {
      const x = values.length === 1 ? w : (idx / (values.length - 1)) * w
      const norm = Math.max(0, Math.min(1, (v - minVal) / span))
      const y = h - norm * (h - 3) - 1.5
      return `${x.toFixed(1)},${y.toFixed(1)}`
    })
    return pts.join(' ')
  }

  let utilSeries = $derived(history.map((t) => t.gpuUtilPct ?? 0))
  let tempSeries = $derived(history.map((t) => t.temperatureC ?? 0))
  let utilPolyline = $derived(sparkPoints(utilSeries, 0, 100))
  let tempPolyline = $derived(sparkPoints(tempSeries, 30, 95))

  let powerPct = $derived.by(() => {
    if (!telemetry?.powerDrawW || !telemetry?.powerLimitW) return 0
    return Math.min(100, Math.round((telemetry.powerDrawW / telemetry.powerLimitW) * 100))
  })

  let vramPct = $derived.by(() => {
    if (!telemetry?.memoryUsedMb || !telemetry?.memoryTotalMb) return 0
    return Math.min(100, Math.round((telemetry.memoryUsedMb / telemetry.memoryTotalMb) * 100))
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
    <!-- GPU Temp -->
    <div class="ov-pill" data-tone={tempTone(telemetry?.temperatureC)}>
      <div class="ov-pill-top">
        <span class="ov-pill-label">
          <OverlayIcon name="thermometer" size={11} />
          TEMP
        </span>
        <span class="ov-pill-val mono">{formatTemp(telemetry?.temperatureC)}</span>
      </div>
      <div class="ov-spark-wrap">
        {#if tempPolyline}
          <svg viewBox="0 0 52 16" class="ov-spark" preserveAspectRatio="none">
            <polyline points={tempPolyline} fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round" />
          </svg>
        {:else}
          <div class="ov-bar"><span style:transform="scaleX(0)"></span></div>
        {/if}
      </div>
    </div>

    <!-- GPU Util % -->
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
          <svg viewBox="0 0 52 16" class="ov-spark" preserveAspectRatio="none">
            <polyline points={utilPolyline} fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round" />
          </svg>
        {:else}
          <div class="ov-bar"><span style:transform="scaleX({(telemetry?.gpuUtilPct ?? 0) / 100})"></span></div>
        {/if}
      </div>
    </div>

    <!-- Power -->
    <div class="ov-pill">
      <div class="ov-pill-top">
        <span class="ov-pill-label">
          <OverlayIcon name="zap" size={11} />
          PWR
        </span>
        <span class="ov-pill-val mono">
          {telemetry?.powerDrawW != null ? `${Math.round(telemetry.powerDrawW)}W` : '—'}
          <small>/{telemetry?.powerLimitW != null ? `${Math.round(telemetry.powerLimitW)}` : '—'}</small>
        </span>
      </div>
      <div class="ov-bar">
        <span style:transform="scaleX({powerPct / 100})"></span>
      </div>
    </div>

    <!-- VRAM -->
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
      <div class="ov-bar">
        <span style:transform="scaleX({vramPct / 100})"></span>
      </div>
    </div>

    <!-- Core Clock -->
    <div class="ov-pill wide">
      <div class="ov-pill-top">
        <span class="ov-pill-label">
          <OverlayIcon name="gauge" size={11} />
          CORE CLOCK
        </span>
        <div class="ov-clock-right">
          <span class="ov-pill-val mono">
            {telemetry?.clockGraphicsMhz != null ? `${telemetry.clockGraphicsMhz} MHz` : '—'}
          </span>
          {#if telemetry?.pstate}
            <span class="ov-pstate">{telemetry.pstate}</span>
          {/if}
          {#if telemetry?.throttleReasons && telemetry.throttleReasons.length > 0}
            <span class="ov-throttle" title={telemetry.throttleReasons.join(', ')}>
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
    border-bottom: 1px solid var(--ov-border);
    flex-shrink: 0;
  }

  .ov-telem-grid {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 6px;
  }

  .ov-pill {
    padding: 6px 8px;
    border-radius: 10px;
    background: var(--ov-surface-sunk);
    border: 1px solid var(--ov-border);
    display: flex;
    flex-direction: column;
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
    font-size: 9.5px;
    font-weight: 700;
    letter-spacing: 0.05em;
    color: var(--text-2);
  }

  .ov-pill-val {
    font-size: 12px;
    font-weight: 650;
    color: var(--text);
    font-variant-numeric: tabular-nums;
    text-shadow: var(--ov-text-shadow);
  }

  .ov-pill-val small {
    font-size: 10px;
    font-weight: 500;
    color: var(--text-3);
  }

  .mono {
    font-family: var(--font-mono);
  }

  .ov-pill.accent .ov-spark-wrap {
    color: var(--accent);
  }

  .ov-pill[data-tone='normal'] .ov-spark-wrap {
    color: var(--info);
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
    border-radius: 999px;
    background: var(--ov-track);
    overflow: hidden;
  }

  .ov-bar span {
    display: block;
    width: 100%;
    height: 100%;
    border-radius: inherit;
    background: linear-gradient(90deg, rgb(var(--accent-rgb) / 0.75), var(--accent));
    transform-origin: left center;
    transition: transform var(--dur-med) var(--ease-out);
  }

  .ov-clock-right {
    display: inline-flex;
    align-items: center;
    gap: 5px;
  }

  .ov-pstate {
    font-family: var(--font-mono);
    font-size: 9.5px;
    font-weight: 700;
    padding: 1px 5px;
    border-radius: 5px;
    background: var(--ov-surface);
    border: 1px solid var(--ov-border);
    color: var(--text-2);
  }

  .ov-throttle {
    font-size: 9.5px;
    font-weight: 600;
    padding: 1px 5px;
    border-radius: 5px;
    background: rgb(255 181 71 / 0.16);
    border: 1px solid rgb(255 181 71 / 0.4);
    color: var(--warning);
  }
</style>
