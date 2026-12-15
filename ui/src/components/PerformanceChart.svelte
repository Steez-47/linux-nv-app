<script lang="ts">
  import { Activity, Fan, MemoryStick, Pause, Play, Thermometer, Zap } from '@lucide/svelte'
  import { nearestSample, timeWindow, trace, type Reading } from '../lib/chart'
  import { app } from '../lib/stores/app.svelte'
  import type { GpuInfo, GpuTelemetry } from '../lib/types'

  let { history, gpu }: { history: GpuTelemetry[]; gpu: GpuInfo } = $props()
  let frozen = $state.raw<GpuTelemetry[] | null>(null)
  let selected = $state(0)
  let range = $state(60)
  let cursor = $state<number | null>(null)
  const samples = $derived(frozen ?? history)
  const latest = $derived(samples.at(-1))
  const timeline = $derived(timeWindow(samples, range))
  const mb = $derived(latest?.memoryTotalMb ?? gpu.memoryTotalMb)
  const power = $derived(latest?.powerLimitW ?? gpu.powerLimitDefaultW)

  interface Metric {
    name: string
    icon: typeof Fan
    unit: string
    read: Reading
    limit: number
    label: string
    extra?: { label: string; read: Reading }
    decimals?: number
  }

  const metrics = $derived<Metric[]>([
    {
      name: 'GPU usage', icon: Activity, unit: '%', read: (s) => s.gpuUtilPct,
      limit: 100, label: 'GPU core',
      extra: { label: 'Memory bus', read: (s) => s.memUtilPct },
    },
    {
      name: 'Temperature', icon: Thermometer, unit: app.tempUnit(), read: (s) => app.tempValue(s.temperatureC),
      limit: app.settings.temperatureUnit === 'f' ? 240 : 100, label: 'GPU temperature',
    },
    {
      name: 'Power draw', icon: Zap, unit: 'W', read: (s) => s.powerDrawW,
      limit: power ?? 0, label: 'Board power',
      extra: { label: 'Power limit', read: (s) => s.powerLimitW },
    },
    {
      name: 'VRAM used', icon: MemoryStick, unit: 'GB',
      read: (s) => s.memoryUsedMb === null ? null : s.memoryUsedMb / 1024,
      limit: Math.ceil(mb / 1024), label: 'Video memory', decimals: 1,
    },
    {
      name: 'Fan speed', icon: Fan, unit: '%', read: (s) => s.fanSpeedPct[0] ?? null,
      limit: 100, label: 'Fan 1',
      extra: latest && latest.fanSpeedPct.length > 1
        ? { label: 'Fan 2', read: (s) => s.fanSpeedPct[1] ?? null } : undefined,
    },
  ])

  const metric = $derived(metrics[selected])
  const ceiling = $derived(Math.max(metric.limit, 1,
    ...timeline.samples.map((s) => Math.ceil(Math.max(metric.read(s) ?? 0, metric.extra?.read(s) ?? 0)))))
  const gap = $derived(Math.max(3000, app.settings.telemetryIntervalMs * 2.5))
  const lines = $derived([
    { ...trace(timeline, metric.read, ceiling, gap), label: metric.label, color: 'var(--accent)' },
    ...(metric.extra ? [{ ...trace(timeline, metric.extra.read, ceiling, gap), label: metric.extra.label, color: 'var(--trace-alt)' }] : []),
  ])
  const index = $derived(cursor === null ? timeline.samples.length - 1 : nearestSample(timeline.positions, cursor))
  const timestamp = $derived(timeline.samples[index]?.timestampMs)
  const x = $derived(timeline.positions[index] * 100)
  const clock = new Intl.DateTimeFormat(undefined, { hour: '2-digit', minute: '2-digit', second: '2-digit' })

  function format(value: number | null | undefined, m = metric) {
    if (value == null) return '—'
    return value.toFixed(m.decimals ?? 0)
  }

  function inspect(event: PointerEvent) {
    const rect = (event.currentTarget as HTMLElement).getBoundingClientRect()
    cursor = (event.clientX - rect.left) / rect.width
  }

  function step(event: KeyboardEvent) {
    if (!timeline.samples.length) return
    let target = index
    if (event.key === 'ArrowLeft' || event.key === 'ArrowDown') target--
    else if (event.key === 'ArrowRight' || event.key === 'ArrowUp') target++
    else if (event.key === 'Home') target = 0
    else if (event.key === 'End') target = timeline.samples.length - 1
    else if (event.key === 'Escape') {
      cursor = null
      return
    } else return
    event.preventDefault()
    cursor = timeline.positions[Math.min(Math.max(0, target), timeline.positions.length - 1)]
  }
</script>

<section aria-label="Performance history">
  <div class="metrics" role="group" aria-label="Choose a metric">
    {#each metrics as item, i (item.name)}
      {@const Icon = item.icon}
      {@const reading = latest ? item.read(latest) : null}
      <button aria-pressed={i === selected} onclick={() => (selected = i)} title="Chart {item.name.toLowerCase()}">
        <span class="metric"><Icon size={15} />{item.name}</span>
        <span class="reading tabular">
          {format(reading, item)}
          {#if reading !== null}<small>{item.unit}</small>{/if}
        </span>
      </button>
    {/each}
  </div>

  <div class="tools">
    <div class="legend">
      {#each lines as series}
        <span class="key" style:--color={series.color}>
          {series.label}
          {#if series.values.at(-1) != null}
            <b class="tabular">{format(series.values.at(-1))}{metric.unit}</b>
          {/if}
        </span>
      {/each}
    </div>
    <div class="ranges" role="group" aria-label="History duration">
      {#each [15, 30, 60] as n}
        <button aria-pressed={range === n} title="Last {n} seconds" onclick={() => (range = n)}>{n}s</button>
      {/each}
    </div>
    <button class="pause" aria-label={frozen ? 'Resume chart' : 'Pause chart'}
      title={frozen ? 'Resume chart' : 'Pause chart'} disabled={!latest}
      onclick={() => (frozen = frozen ? null : history)}>
      {#if frozen}<Play size={12} />Paused{:else}<Pause size={12} />Live{/if}
    </button>
  </div>

  <div class="plot">
    {#each [0, .25, .5, .75, 1] as tick}
      <span class="tick mono" style:top="{tick * 100}%">
        {Number(((1-tick)*ceiling).toFixed(1))}{metric.unit}
      </span>
      <span class="axis mono" style:left="{tick * 100}%">
        {tick === 1 ? (frozen ? '0s' : 'Now') : `−${(1-tick)*timeline.seconds}s`}
      </span>
    {/each}
    {#if !lines.some((l) => l.line)}
      <span class="no-data">{latest ? 'No readings for this sensor' : 'Waiting for telemetry…'}</span>
    {:else}
      <svg viewBox="0 0 1000 100" preserveAspectRatio="none" aria-hidden="true">
        <defs>
          <linearGradient id="signal" x1="0" y1="0" x2="0" y2="1" gradientUnits="objectBoundingBox">
            <stop offset="0" stop-color="currentColor" stop-opacity=".23"/>
            <stop offset="1" stop-color="currentColor" stop-opacity=".015"/>
          </linearGradient>
        </defs>
        <path d={lines[0].area} fill="url(#signal)" />
        {#each lines as series, i}
          <path d={series.line} fill="none" stroke={series.color} stroke-width={i ? 1.5 : 2.2}
            vector-effect="non-scaling-stroke" stroke-linejoin="round" stroke-linecap="round" />
        {/each}
      </svg>
      <div class="inspector" role="slider" tabindex="0" aria-label="Inspect {metric.name} history"
        aria-valuemin={0} aria-valuemax={timeline.samples.length - 1} aria-valuenow={index}
        aria-valuetext="{clock.format(timestamp)}, {format(lines[0].values[index])} {metric.unit}"
        onpointermove={inspect} onpointerleave={() => (cursor = null)}
        onblur={() => (cursor = null)} onkeydown={step}>
        {#each lines as series}
          {@const value = series.values[index]}
          {#if value != null}
            <span class="point" style:left="{x}%" style:top="{100 - 100 * value / ceiling}%" style:background={series.color}></span>
          {/if}
        {/each}
        {#if cursor !== null}
          <span class="crosshair" style:left="{x}%">
            <span class="tooltip" class:flip={x > 65}>
              <span class="mono">{clock.format(timestamp)}</span>
              {#each lines as series}
                <span class="key" style:--color={series.color}>
                  {series.label} <b>{format(series.values[index])}{series.values[index] != null ? metric.unit : ''}</b>
                </span>
              {/each}
            </span>
          </span>
        {/if}
      </div>
    {/if}
  </div>
</section>

<style>
  .metrics {
    display: grid;
    grid-template-columns: repeat(5, 1fr);
    border-bottom: 1px solid var(--hairline);
  }
  .metrics button {
    display: grid;
    justify-items: start;
    gap: 7px;
    padding: 14px 0 17px;
    margin-bottom: -1px;
    border-bottom: 2px solid transparent;
  }
  .metric { display: flex; align-items: center; gap: 7px; color: var(--text-2); font-size: 12.5px; font-weight: 500; }
  .metrics button:hover .metric { color: var(--text-1); }
  .metrics button[aria-pressed="true"] { border-color: var(--accent); }
  .metrics button[aria-pressed="true"] .metric { color: var(--accent); }
  .reading { font-size: 30px; line-height: 1.12; letter-spacing: -.042em; font-weight: 550; }
  .reading small { color: var(--text-3); font-weight: 470; font-size: 16px; letter-spacing: -.01em; margin-left: 2px; }
  .tools, .legend, .key, .ranges, .pause { display: flex; align-items: center; }
  .tools { gap: 12px; padding: 17px 0 18px; }
  .legend { gap: 21px; flex: 1; }
  .key { font-size: 12px; color: var(--text-2); gap: 7px; white-space: nowrap; }
  .key::before { content: ''; width: 14px; height: 3px; border-radius: 1px; background: var(--color); }
  .key b { color: var(--text-1); font-weight: 530; }
  .ranges { gap: 2px; }
  .tools button { font-size: 11.5px; font-weight: 520; color: var(--text-3); height: 25px; border-radius: 4px; padding: 0 8px; }
  .tools button:hover { color: var(--text-1); background: var(--fill); }
  .tools button[aria-pressed="true"] { color: var(--text-1); background: var(--fill-2); }
  .tools .pause { gap: 6px; color: var(--text-2); position: relative; }
  .pause::before { content: ''; position: absolute; left: -6px; height: 13px; border-left: 1px solid var(--edge); }
  .pause :global(svg) { fill: currentColor; }
  .plot {
    height: clamp(135px, 21vh, 320px);
    position: relative;
    margin: 2px 49px 48px 0;
  }
  .plot > svg, .inspector { position: absolute; inset: 0; height: 100%; width: 100%; color: var(--accent); overflow: visible; }
  .tick, .axis { position: absolute; font-size: 10.5px; color: var(--text-3); white-space: nowrap; }
  .tick { transform: translateY(-50%); width: 100%; display: flex; align-items: center; }
  .tick::before { content: ''; min-width: 100%; border-bottom: 1px dashed var(--hairline); margin-right: 11px; }
  .tick:nth-last-of-type(2)::before { border-bottom-style: solid; }
  .axis { top: calc(100% + 8px); transform: translateX(-50%); }
  .axis:nth-child(2) { transform: none; }
  .axis:nth-child(10) { transform: translateX(-100%); }
  .inspector { cursor: crosshair; }
  .inspector:focus-visible { outline-offset: 7px; }
  .point { position: absolute; width: 8px; height: 8px; border-radius: 50%; transform: translate(-50%, -50%); box-shadow: 0 0 0 2px var(--bg); }
  .crosshair { position: absolute; top: 0; bottom: 0; border-left: 1px dashed var(--text-3); pointer-events: none; }
  .tooltip {
    display: grid; gap: 5px;
    position: absolute; top: 6px; left: 12px;
    padding: 10px 13px;
    font-size: 11px;
    color: var(--text-3);
    border-radius: 6px;
    border: 1px solid var(--edge);
    background: var(--popup);
    box-shadow: var(--shadow-3);
  }
  .tooltip.flip { left: auto; right: 12px; }
  .tooltip b { margin-left: auto; padding-left: 10px; }
  .no-data { color: var(--text-2); background: var(--bg); padding: 4px 10px; position: absolute; top: 50%; left: 50%; transform: translate(-50%, -50%); }
  @media (max-height: 675px), (max-width: 1050px) {
    .metrics button { padding: 9px 0 13px; gap: 6px; }
    .reading { font-size: 26px; }
    .tools { padding: 11px 0 16px; }
    .plot { margin-bottom: 40px; }
  }
</style>
