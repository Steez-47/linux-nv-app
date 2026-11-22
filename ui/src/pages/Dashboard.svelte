<script lang="ts">
  import {
    Activity,
    AlertTriangle,
    ArrowUpRight,
    CheckCircle2,
    Cpu,
    Fan,
    Flame,
    Gamepad2,
    MemoryStick,
    Terminal,
    Zap,
  } from '@lucide/svelte'
  import RingGauge from '../components/RingGauge.svelte'
  import Skeleton from '../components/Skeleton.svelte'
  import Sparkline from '../components/Sparkline.svelte'
  import { app } from '../lib/stores/app.svelte'
  import { telemetry } from '../lib/stores/telemetry.svelte'

  const gpu = $derived(app.selectedGpu)
  const latest = $derived(telemetry.latest(app.selectedGpuIndex))
  const hist = $derived(telemetry.history(app.selectedGpuIndex))

  const tempTone = $derived.by<'accent' | 'warning' | 'danger'>(() => {
    const t = latest?.temperatureC ?? 0
    if (t >= 83) return 'danger'
    if (t >= 72) return 'warning'
    return 'accent'
  })

  const vramUsedGb = $derived(latest?.memoryUsedMb != null ? (latest.memoryUsedMb / 1024).toFixed(1) : '—')
  const vramTotalGb = $derived(
    (latest?.memoryTotalMb ?? gpu?.memoryTotalMb) != null
      ? (((latest?.memoryTotalMb ?? gpu?.memoryTotalMb) ?? 0) / 1024).toFixed(1)
      : '—',
  )

  const utilSeries = $derived(hist.map((s) => s.gpuUtilPct ?? 0))
  const memUtilSeries = $derived(hist.map((s) => s.memUtilPct ?? 0))
  const tempSeries = $derived(hist.map((s) => s.temperatureC ?? 0))
  const powerSeries = $derived(
    hist.map((s) => {
      const lim = s.powerLimitW ?? gpu?.powerLimitDefaultW ?? 250
      return lim > 0 && s.powerDrawW != null ? (s.powerDrawW / lim) * 100 : 0
    }),
  )
</script>

<div class="dashboard page-enter">
  <!-- GPU Hero Card -->
  <section class="hero glass-card-strong">
    <div class="hero-glow" aria-hidden="true"></div>

    {#if !app.ready}
      <div class="hero-skeleton">
        <Skeleton width="280px" height="24px" />
        <Skeleton width="420px" height="14px" />
      </div>
    {:else if gpu}
      <div class="hero-top">
        <div class="hero-title-group">
          <div class="hero-eyebrow">
            <span class="badge badge-accent">
              <Cpu size={11} />
              <span>{gpu.architecture ?? 'NVIDIA GPU'}</span>
            </span>
            {#if latest?.pstate}
              <span class="badge mono">{latest.pstate}</span>
            {/if}
            {#if latest?.pcieGenCurrent && latest?.pcieWidthCurrent}
              <span class="badge mono">PCIe {latest.pcieGenCurrent}.0 ×{latest.pcieWidthCurrent}</span>
            {/if}
          </div>

          <h1 class="gpu-name">{gpu.name}</h1>

          <div class="hero-specs mono">
            <span>Driver {gpu.driverVersion}</span>
            {#if gpu.cudaVersion}
              <span class="sep">·</span>
              <span>CUDA {gpu.cudaVersion}</span>
            {/if}
            <span class="sep">·</span>
            <span>{(gpu.memoryTotalMb / 1024).toFixed(0)} GB VRAM</span>
            {#if gpu.vbiosVersion}
              <span class="sep">·</span>
              <span>vBIOS {gpu.vbiosVersion}</span>
            {/if}
          </div>
        </div>

        <div class="hero-actions">
          {#if app.gpus.length > 1}
            <div class="gpu-switcher">
              {#each app.gpus as g (g.index)}
                <button
                  type="button"
                  class="btn btn-sm"
                  class:btn-primary={g.index === app.selectedGpuIndex}
                  onclick={() => (app.selectedGpuIndex = g.index)}
                >
                  GPU {g.index}
                </button>
              {/each}
            </div>
          {/if}

          {#if app.activeGame}
            <button
              type="button"
              class="active-game-card"
              onclick={() => {
                if (app.activeGame?.gameId) app.openGame(app.activeGame.gameId)
                else app.navigate('games')
              }}
            >
              <span class="live-dot"></span>
              <Gamepad2 size={16} class="ag-icon" />
              <div class="ag-info">
                <span class="ag-label">Active game</span>
                <span class="ag-name">{app.activeGame.name}</span>
              </div>
              <ArrowUpRight size={15} class="ag-arrow" />
            </button>
          {:else}
            <div class="idle-chip">
              <Gamepad2 size={14} />
              <span>No active game</span>
            </div>
          {/if}
        </div>
      </div>
    {:else}
      <div class="empty-gpu">
        <Cpu size={24} />
        <div>
          <h3>No NVIDIA GPU detected</h3>
          <p>Check that the NVIDIA driver and NVML library are installed.</p>
        </div>
      </div>
    {/if}
  </section>

  <!-- 4 Live Telemetry Ring Gauges -->
  <section class="gauges-grid">
    <div class="gauge-card glass-card stagger-item" style="--i: 0">
      <RingGauge
        value={latest?.temperatureC ?? null}
        max={95}
        display={app.tempValue(latest?.temperatureC) != null ? String(app.tempValue(latest?.temperatureC)) : '—'}
        unit={app.tempUnit()}
        label="Temperature"
        sublabel={latest?.fanSpeedPct?.length ? `Fans ${latest.fanSpeedPct.join('% / ')}%` : 'Passive'}
        tone={tempTone}
      />
    </div>

    <div class="gauge-card glass-card stagger-item" style="--i: 1">
      <RingGauge
        value={latest?.gpuUtilPct ?? null}
        max={100}
        display={latest?.gpuUtilPct != null ? String(latest.gpuUtilPct) : '—'}
        unit="%"
        label="GPU Load"
        sublabel={latest?.clockGraphicsMhz != null ? `${latest.clockGraphicsMhz} MHz` : '—'}
        tone="accent"
      />
    </div>

    <div class="gauge-card glass-card stagger-item" style="--i: 2">
      <RingGauge
        value={latest?.powerDrawW ?? null}
        max={latest?.powerLimitW ?? gpu?.powerLimitDefaultW ?? 250}
        display={latest?.powerDrawW != null ? String(Math.round(latest.powerDrawW)) : '—'}
        unit="W"
        label="Power Draw"
        sublabel={latest?.powerLimitW != null ? `Limit ${Math.round(latest.powerLimitW)} W` : '—'}
        tone="info"
      />
    </div>

    <div class="gauge-card glass-card stagger-item" style="--i: 3">
      <RingGauge
        value={latest?.memoryUsedMb ?? null}
        max={latest?.memoryTotalMb ?? gpu?.memoryTotalMb ?? 12288}
        display={vramUsedGb}
        unit="GB"
        label="VRAM Used"
        sublabel="of {vramTotalGb} GB · {latest?.memUtilPct ?? 0}% bus"
        tone="success"
      />
    </div>
  </section>

  <!-- Live 60s Sparklines -->
  <section class="charts-grid">
    <div class="chart-card glass-card stagger-item" style="--i: 4">
      <div class="chart-head">
        <div class="chart-title">
          <Activity size={15} />
          <h3>Utilization & Clocks</h3>
        </div>
        <span class="chart-window mono">Last 60s</span>
      </div>

      <Sparkline
        values={utilSeries}
        secondaryValues={memUtilSeries}
        min={0}
        max={100}
        height={92}
        color="var(--accent)"
        secondaryColor="var(--info)"
      />

      <div class="metrics-strip">
        <div class="metric">
          <span class="m-label">Graphics</span>
          <span class="m-val mono">{latest?.clockGraphicsMhz ?? '—'} <small>MHz</small></span>
        </div>
        <div class="metric">
          <span class="m-label">Memory</span>
          <span class="m-val mono">{latest?.clockMemoryMhz ?? '—'} <small>MHz</small></span>
        </div>
        <div class="metric">
          <span class="m-label">SM Clock</span>
          <span class="m-val mono">{latest?.clockSmMhz ?? '—'} <small>MHz</small></span>
        </div>
        <div class="metric">
          <span class="m-label">Enc / Dec</span>
          <span class="m-val mono">{latest?.encoderUtilPct ?? 0}% / {latest?.decoderUtilPct ?? 0}%</span>
        </div>
      </div>
    </div>

    <div class="chart-card glass-card stagger-item" style="--i: 5">
      <div class="chart-head">
        <div class="chart-title">
          <Flame size={15} />
          <h3>Thermals, Power & Fans</h3>
        </div>
        <div class="throttle-row">
          {#if latest && latest.throttleReasons.length > 0}
            {#each latest.throttleReasons as reason}
              <span class="badge badge-warning">
                <AlertTriangle size={11} />
                <span>{reason}</span>
              </span>
            {/each}
          {:else}
            <span class="badge badge-success">
              <CheckCircle2 size={11} />
              <span>No throttling</span>
            </span>
          {/if}
        </div>
      </div>

      <Sparkline
        values={tempSeries}
        secondaryValues={powerSeries}
        min={20}
        max={100}
        height={92}
        color="var(--warning)"
        secondaryColor="var(--info)"
      />

      <div class="metrics-strip">
        <div class="metric">
          <span class="m-label"><Zap size={11} /> Board Power</span>
          <span class="m-val mono">
            {latest?.powerDrawW != null ? `${latest.powerDrawW.toFixed(1)}` : '—'}
            <small>/ {latest?.powerLimitW ? Math.round(latest.powerLimitW) : '—'} W</small>
          </span>
        </div>
        <div class="metric">
          <span class="m-label"><Fan size={11} /> Fan Speeds</span>
          <span class="m-val mono">
            {#if latest?.fanSpeedPct && latest.fanSpeedPct.length > 0}
              {latest.fanSpeedPct.map((f) => `${f}%`).join(' · ')}
            {:else}
              0%
            {/if}
          </span>
        </div>
        <div class="metric">
          <span class="m-label"><MemoryStick size={11} /> Video Clock</span>
          <span class="m-val mono">{latest?.clockVideoMhz ?? '—'} <small>MHz</small></span>
        </div>
      </div>
    </div>
  </section>

  <!-- GPU Processes -->
  <section class="processes-card glass-card stagger-item" style="--i: 6">
    <div class="proc-head">
      <div class="chart-title">
        <Terminal size={15} />
        <h3>Active GPU Processes</h3>
      </div>
      <span class="badge mono">{latest?.processes.length ?? 0} running</span>
    </div>

    {#if latest && latest.processes.length > 0}
      <div class="proc-list">
        {#each latest.processes as proc (proc.pid)}
          {@const vramPct =
            proc.usedMemoryMb && (latest.memoryTotalMb ?? gpu?.memoryTotalMb)
              ? Math.min(100, (proc.usedMemoryMb / (latest.memoryTotalMb ?? gpu?.memoryTotalMb ?? 12288)) * 100)
              : 0}
          <div class="proc-row">
            <div class="proc-name-col">
              <span class="proc-monogram">{proc.name.slice(0, 2).toUpperCase()}</span>
              <span class="proc-name">{proc.name}</span>
            </div>
            <span class="proc-pid mono">PID {proc.pid}</span>
            <div class="proc-bar-wrap">
              <div class="proc-bar">
                <div class="proc-bar-fill" style="width: {vramPct}%"></div>
              </div>
              <span class="proc-mem mono">
                {proc.usedMemoryMb != null ? `${proc.usedMemoryMb.toLocaleString()} MB` : '—'}
              </span>
            </div>
          </div>
        {/each}
      </div>
    {:else}
      <div class="proc-empty">No active compute or graphics processes reported by NVML.</div>
    {/if}
  </section>
</div>

<style>
  .dashboard {
    display: flex;
    flex-direction: column;
    gap: 16px;
  }

  .hero {
    padding: 20px 22px;
    overflow: hidden;
    contain: layout paint;
  }

  .hero-glow {
    position: absolute;
    top: -60px;
    left: -40px;
    width: 340px;
    height: 180px;
    background: radial-gradient(ellipse, rgb(var(--accent-rgb) / 0.2), transparent 72%);
    pointer-events: none;
  }

  .hero-skeleton {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }

  .hero-top {
    position: relative;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 18px;
    flex-wrap: wrap;
  }

  .hero-title-group {
    display: flex;
    flex-direction: column;
    gap: 7px;
    min-width: 0;
  }

  .hero-eyebrow {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 6px;
  }

  .gpu-name {
    font-size: 23px;
    font-weight: 700;
    letter-spacing: -0.03em;
    color: var(--text);
    line-height: 1.15;
  }

  .hero-specs {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 8px;
    font-size: 12px;
    color: var(--text-2);
  }

  .sep {
    color: var(--text-3);
  }

  .hero-actions {
    display: flex;
    align-items: center;
    gap: 10px;
    flex-wrap: wrap;
  }

  .gpu-switcher {
    display: flex;
    gap: 6px;
  }

  .active-game-card {
    display: inline-flex;
    align-items: center;
    gap: 10px;
    padding: 9px 14px;
    border-radius: var(--radius-md);
    border: 1px solid rgb(var(--accent-rgb) / 0.35);
    background: rgb(var(--accent-rgb) / 0.12);
    color: var(--text);
    font-family: inherit;
    text-align: left;
    cursor: pointer;
    box-shadow: 0 1px 0 rgb(255 255 255 / 0.18) inset;
    transition:
      transform var(--dur-fast) var(--ease-spring),
      background var(--dur-fast),
      border-color var(--dur-fast);
  }

  .active-game-card:hover {
    background: rgb(var(--accent-rgb) / 0.18);
    border-color: rgb(var(--accent-rgb) / 0.55);
    transform: translateY(-1px);
  }

  .active-game-card:active {
    transform: scale(0.98);
  }

  .ag-info {
    display: flex;
    flex-direction: column;
    line-height: 1.2;
  }

  .ag-label {
    font-size: 10.5px;
    text-transform: uppercase;
    letter-spacing: 0.06em;
    color: var(--text-2);
  }

  .ag-name {
    font-size: 13px;
    font-weight: 620;
    color: var(--text);
  }

  .idle-chip {
    display: inline-flex;
    align-items: center;
    gap: 7px;
    padding: 8px 13px;
    border-radius: var(--radius-md);
    background: var(--surface-subtle);
    border: 1px solid var(--divider);
    color: var(--text-3);
    font-size: 12px;
  }

  .empty-gpu {
    display: flex;
    align-items: center;
    gap: 14px;
    color: var(--text-2);
  }

  .gauges-grid {
    display: grid;
    grid-template-columns: repeat(4, minmax(0, 1fr));
    gap: 14px;
  }

  .gauge-card {
    padding: 16px 12px 14px;
    display: flex;
    align-items: center;
    justify-content: center;
    contain: layout paint;
  }

  .charts-grid {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: 14px;
  }

  .chart-card {
    padding: 16px 18px;
    display: flex;
    flex-direction: column;
    gap: 12px;
    contain: layout paint;
  }

  .chart-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 10px;
  }

  .chart-title {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    color: var(--text);
  }

  .chart-title h3 {
    font-size: 13.5px;
    font-weight: 620;
    letter-spacing: -0.01em;
  }

  .chart-window {
    font-size: 11px;
    color: var(--text-3);
  }

  .throttle-row {
    display: flex;
    align-items: center;
    gap: 6px;
    flex-wrap: wrap;
  }

  .metrics-strip {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(82px, 1fr));
    gap: 10px;
    padding-top: 10px;
    border-top: 1px solid var(--divider);
  }

  .metric {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .m-label {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    font-size: 11px;
    color: var(--text-3);
  }

  .m-val {
    font-size: 13px;
    font-weight: 600;
    color: var(--text);
  }

  .m-val small {
    font-size: 11px;
    font-weight: 450;
    color: var(--text-2);
  }

  .processes-card {
    padding: 16px 18px;
    display: flex;
    flex-direction: column;
    gap: 12px;
    contain: layout paint;
  }

  .proc-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
  }

  .proc-list {
    display: flex;
    flex-direction: column;
  }

  .proc-row {
    display: grid;
    grid-template-columns: minmax(150px, 1.4fr) 100px minmax(160px, 1.3fr);
    align-items: center;
    gap: 12px;
    padding: 9px 6px;
    border-bottom: 1px solid var(--divider);
  }

  .proc-row:last-child {
    border-bottom: none;
  }

  .proc-name-col {
    display: flex;
    align-items: center;
    gap: 10px;
    min-width: 0;
  }

  .proc-monogram {
    width: 26px;
    height: 26px;
    border-radius: 7px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    font-size: 10.5px;
    font-weight: 700;
    background: var(--surface-pill);
    border: 1px solid var(--divider);
    color: var(--text-2);
    flex-shrink: 0;
  }

  .proc-name {
    font-size: 13px;
    font-weight: 560;
    color: var(--text);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .proc-pid {
    font-size: 12px;
    color: var(--text-3);
  }

  .proc-bar-wrap {
    display: flex;
    align-items: center;
    gap: 10px;
  }

  .proc-bar {
    flex: 1;
    height: 6px;
    border-radius: 999px;
    background: var(--surface-input);
    overflow: hidden;
  }

  .proc-bar-fill {
    height: 100%;
    border-radius: 999px;
    background: linear-gradient(90deg, rgb(var(--accent-rgb) / 0.7), var(--accent));
  }

  .proc-mem {
    min-width: 72px;
    text-align: right;
    font-size: 12px;
    color: var(--text-2);
  }

  .proc-empty {
    padding: 18px 0 6px;
    text-align: center;
    font-size: 12.5px;
    color: var(--text-3);
  }

  @media (max-width: 960px) {
    .gauges-grid {
      grid-template-columns: repeat(2, minmax(0, 1fr));
    }

    .charts-grid {
      grid-template-columns: 1fr;
    }
  }
</style>
