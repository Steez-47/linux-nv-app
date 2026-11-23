<script lang="ts">
  import { ArrowUpRight, Cpu, Gamepad2 } from '@lucide/svelte'
  import GlassSegmented from '../components/GlassSegmented.svelte'
  import Skeleton from '../components/Skeleton.svelte'
  import Sparkline from '../components/Sparkline.svelte'
  import { app } from '../lib/stores/app.svelte'
  import { telemetry } from '../lib/stores/telemetry.svelte'

  const gpu = $derived(app.selectedGpu)
  const latest = $derived(telemetry.latest(app.selectedGpuIndex))
  const hist = $derived(telemetry.history(app.selectedGpuIndex))

  const tempFrac = $derived(
    latest?.temperatureC != null ? Math.max(0, Math.min(1, latest.temperatureC / 95)) : 0,
  )
  const tempColor = $derived.by(() => {
    const t = latest?.temperatureC ?? 0
    if (t >= 83) return 'var(--danger)'
    if (t >= 72) return 'var(--warning)'
    return 'var(--accent)'
  })

  const loadFrac = $derived(
    latest?.gpuUtilPct != null ? Math.max(0, Math.min(1, latest.gpuUtilPct / 100)) : 0,
  )

  const powerLim = $derived(latest?.powerLimitW ?? gpu?.powerLimitDefaultW ?? 250)
  const powerFrac = $derived(
    latest?.powerDrawW != null && powerLim > 0 ? Math.max(0, Math.min(1, latest.powerDrawW / powerLim)) : 0,
  )

  const vramTotalMb = $derived(latest?.memoryTotalMb ?? gpu?.memoryTotalMb ?? 12288)
  const vramFrac = $derived(
    latest?.memoryUsedMb != null && vramTotalMb > 0
      ? Math.max(0, Math.min(1, latest.memoryUsedMb / vramTotalMb))
      : 0,
  )
  const vramUsedGb = $derived(latest?.memoryUsedMb != null ? (latest.memoryUsedMb / 1024).toFixed(1) : '—')
  const vramTotalGb = $derived((vramTotalMb / 1024).toFixed(1))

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

<div class="monitor page-enter">
  <section class="glass monitor-sheet">
    <!-- Hardware Header -->
    {#if !app.ready}
      <div class="sheet-pad stack">
        <Skeleton width="280px" height="32px" />
        <Skeleton width="420px" height="14px" />
      </div>
    {:else if gpu}
      <header class="hw-head sheet-pad">
        <div class="hw-id">
          <h1>{gpu.name.replace(/^NVIDIA\s+/i, '')}</h1>
          <p class="hw-specs mono">
            {#if gpu.architecture}<span>{gpu.architecture}</span><span class="dot">·</span>{/if}
            <span>Driver {gpu.driverVersion}</span>
            {#if gpu.cudaVersion}<span class="dot">·</span><span>CUDA {gpu.cudaVersion}</span>{/if}
            <span class="dot">·</span><span>{(gpu.memoryTotalMb / 1024).toFixed(0)} GB</span>
            {#if latest?.pcieGenCurrent && latest?.pcieWidthCurrent}
              <span class="dot">·</span><span>PCIe {latest.pcieGenCurrent}.0 ×{latest.pcieWidthCurrent}</span>
            {/if}
            {#if gpu.vbiosVersion}<span class="dot">·</span><span>vBIOS {gpu.vbiosVersion}</span>{/if}
          </p>
        </div>

        <div class="hw-actions">
          {#if app.gpus.length > 1}
            <GlassSegmented
              options={app.gpus.map((g) => ({ value: g.index, label: `GPU ${g.index}` }))}
              value={app.selectedGpuIndex}
              size="sm"
              ariaLabel="Select GPU"
              onchange={(idx) => (app.selectedGpuIndex = idx)}
            />
          {/if}

          {#if app.activeGame}
            <button
              type="button"
              class="btn btn--tinted btn--sm pressable active-pill"
              onclick={() => {
                if (app.activeGame?.gameId) app.openGame(app.activeGame.gameId)
                else app.navigate('games')
              }}
            >
              <span class="live-dot" aria-hidden="true"></span>
              <Gamepad2 size={14} />
              <span class="ag-name">{app.activeGame.name}</span>
              <ArrowUpRight size={13} class="i-trail" />
            </button>
          {/if}
        </div>
      </header>
    {:else}
      <div class="sheet-pad">
        <div class="empty">
          <div class="orb"><Cpu size={28} /></div>
          <h4>No NVIDIA GPU detected</h4>
          <p>Check that the NVIDIA driver and NVML library are installed.</p>
        </div>
      </div>
    {/if}

    <!-- 4-column Tabular Vitals (no ring gauges) -->
    <div class="vitals">
      <div class="vital">
        <span class="v-lbl">Temperature</span>
        <div class="v-num mono">
          {app.tempValue(latest?.temperatureC) ?? '—'}<span class="v-unit">{app.tempUnit()}</span>
        </div>
        <div class="v-bar"><span style="transform: scaleX({tempFrac}); background: {tempColor}"></span></div>
        <span class="v-sub mono">
          {latest?.fanSpeedPct?.length ? `Fans ${latest.fanSpeedPct.join('% / ')}%` : 'Passive'}
        </span>
      </div>

      <div class="vital">
        <span class="v-lbl">GPU Load</span>
        <div class="v-num mono">
          {latest?.gpuUtilPct ?? '—'}<span class="v-unit">%</span>
        </div>
        <div class="v-bar"><span style="transform: scaleX({loadFrac})"></span></div>
        <span class="v-sub mono">{latest?.clockGraphicsMhz != null ? `${latest.clockGraphicsMhz} MHz` : '—'}</span>
      </div>

      <div class="vital">
        <span class="v-lbl">Board Power</span>
        <div class="v-num mono">
          {latest?.powerDrawW != null ? Math.round(latest.powerDrawW) : '—'}<span class="v-unit">W</span>
        </div>
        <div class="v-bar"><span style="transform: scaleX({powerFrac})"></span></div>
        <span class="v-sub mono">
          Limit {latest?.powerLimitW != null ? `${Math.round(latest.powerLimitW)} W` : '—'}
        </span>
      </div>

      <div class="vital">
        <span class="v-lbl">VRAM</span>
        <div class="v-num mono">
          {vramUsedGb}<span class="v-unit">GB</span>
        </div>
        <div class="v-bar"><span style="transform: scaleX({vramFrac})"></span></div>
        <span class="v-sub mono">of {vramTotalGb} GB · {latest?.memUtilPct ?? 0}% bus</span>
      </div>
    </div>

    <!-- Twin 60s Telemetry Curves -->
    <div class="curves">
      <div class="curve-col">
        <div class="curve-head">
          <span class="curve-title">Utilization</span>
          <span class="curve-meta mono">
            Core {latest?.gpuUtilPct ?? 0}% · Mem {latest?.memUtilPct ?? 0}%
          </span>
        </div>

        <Sparkline
          values={utilSeries}
          secondaryValues={memUtilSeries}
          min={0}
          max={100}
          height={88}
          color="var(--accent)"
          secondaryColor="var(--text-3)"
        />

        <div class="clocks mono">
          <div><span class="faint">Graphics</span><b>{latest?.clockGraphicsMhz ?? '—'} MHz</b></div>
          <div><span class="faint">Memory</span><b>{latest?.clockMemoryMhz ?? '—'} MHz</b></div>
          <div><span class="faint">SM</span><b>{latest?.clockSmMhz ?? '—'} MHz</b></div>
          <div><span class="faint">Enc / Dec</span><b>{latest?.encoderUtilPct ?? 0}% / {latest?.decoderUtilPct ?? 0}%</b></div>
        </div>
      </div>

      <div class="curve-col">
        <div class="curve-head">
          <span class="curve-title">Thermals & power</span>
          <div class="curve-meta">
            {#if latest && latest.throttleReasons.length > 0}
              {#each latest.throttleReasons as reason}
                <span class="badge tone-warn">{reason}</span>
              {/each}
            {:else}
              <span class="caption">No throttling</span>
            {/if}
          </div>
        </div>

        <Sparkline
          values={tempSeries}
          secondaryValues={powerSeries}
          min={20}
          max={100}
          height={88}
          color="var(--warning)"
          secondaryColor="var(--text-3)"
        />

        <div class="clocks mono">
          <div>
            <span class="faint">Draw</span>
            <b>{latest?.powerDrawW != null ? `${latest.powerDrawW.toFixed(1)} W` : '—'}</b>
          </div>
          <div>
            <span class="faint">Fans</span>
            <b>{latest?.fanSpeedPct?.length ? latest.fanSpeedPct.map((f) => `${f}%`).join(' · ') : '0%'}</b>
          </div>
          <div><span class="faint">Video</span><b>{latest?.clockVideoMhz ?? '—'} MHz</b></div>
          <div><span class="faint">P-State</span><b>{latest?.pstate ?? '—'}</b></div>
        </div>
      </div>
    </div>

    <!-- Active GPU Processes -->
    <div class="procs sheet-pad">
      <div class="procs-head">
        <span class="curve-title">Active GPU processes</span>
        <span class="caption mono">{latest?.processes.length ?? 0} running</span>
      </div>

      {#if latest && latest.processes.length > 0}
        <div class="table-wrap proc-tbl-wrap">
          <table class="tbl proc-tbl">
            <thead>
              <tr>
                <th>Process</th>
                <th>PID</th>
                <th>VRAM share</th>
                <th class="num">Memory</th>
              </tr>
            </thead>
            <tbody>
              {#each latest.processes as proc (proc.pid)}
                {@const share = proc.usedMemoryMb && vramTotalMb ? Math.min(1, proc.usedMemoryMb / vramTotalMb) : 0}
                <tr>
                  <td class="proc-name">{proc.name}</td>
                  <td class="mono faint">{proc.pid}</td>
                  <td class="share-cell">
                    <div class="progress proc-prog"><span style="--p: {share}"></span></div>
                  </td>
                  <td class="num mono">
                    {proc.usedMemoryMb != null ? `${proc.usedMemoryMb.toLocaleString()} MB` : '—'}
                  </td>
                </tr>
              {/each}
            </tbody>
          </table>
        </div>
      {:else}
        <p class="caption proc-empty">No active compute or graphics processes reported by NVML.</p>
      {/if}
    </div>
  </section>
</div>

<style>
  .monitor {
    display: grid;
  }

  .monitor-sheet {
    border-radius: var(--r-xl);
    overflow: hidden;
  }

  .sheet-pad {
    padding: var(--s-5) var(--s-6);
  }

  .hw-head {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: var(--s-4);
    flex-wrap: wrap;
    border-bottom: var(--stroke-w) solid var(--hairline);
  }

  .hw-id {
    display: grid;
    gap: 6px;
    min-width: 0;
  }

  .hw-id h1 {
    font-size: var(--t-title-1);
    color: var(--text-1);
  }

  .hw-specs {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: 6px;
    font-size: var(--t-caption);
    color: var(--text-2);
  }

  .hw-specs .dot {
    color: var(--text-3);
  }

  .hw-actions {
    display: flex;
    align-items: center;
    gap: var(--s-2);
    flex-wrap: wrap;
  }

  .active-pill {
    border-radius: var(--r-full);
  }

  .live-dot {
    width: 6px;
    height: 6px;
    border-radius: 50%;
    background: currentColor;
  }

  .ag-name {
    max-width: 190px;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  /* 4-column typographic vitals */
  .vitals {
    display: grid;
    grid-template-columns: repeat(4, minmax(0, 1fr));
    border-bottom: var(--stroke-w) solid var(--hairline);
  }

  .vital {
    padding: var(--s-5) var(--s-6);
    display: grid;
    gap: 8px;
    align-content: start;
    border-right: var(--stroke-w) solid var(--hairline);
  }

  .vital:last-child {
    border-right: none;
  }

  .v-lbl {
    font-size: var(--t-caption);
    font-weight: 500;
    color: var(--text-2);
  }

  .v-num {
    font-size: 2rem;
    font-weight: 600;
    letter-spacing: -0.03em;
    line-height: 1;
    color: var(--text-1);
  }

  .v-unit {
    font-size: var(--t-callout);
    font-weight: 500;
    color: var(--text-3);
    margin-left: 3px;
  }

  .v-bar {
    height: 3px;
    border-radius: 99px;
    background: var(--fill-2);
    overflow: hidden;
  }

  .v-bar span {
    display: block;
    width: 100%;
    height: 100%;
    border-radius: inherit;
    background: var(--accent);
    transform-origin: left;
    transition: transform var(--dur-2) var(--ease-out);
  }

  .v-sub {
    font-size: 11px;
    color: var(--text-3);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  /* Twin curves */
  .curves {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    border-bottom: var(--stroke-w) solid var(--hairline);
  }

  .curve-col {
    padding: var(--s-5) var(--s-6);
    display: grid;
    gap: var(--s-3);
    border-right: var(--stroke-w) solid var(--hairline);
  }

  .curve-col:last-child {
    border-right: none;
  }

  .curve-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--s-2);
  }

  .curve-title {
    font-size: var(--t-callout);
    font-weight: 600;
    color: var(--text-1);
  }

  .curve-meta {
    display: flex;
    align-items: center;
    gap: 6px;
    font-size: var(--t-caption);
    color: var(--text-2);
  }

  .clocks {
    display: grid;
    grid-template-columns: repeat(4, minmax(0, 1fr));
    gap: var(--s-2);
    padding-top: var(--s-2);
    border-top: var(--stroke-w) solid var(--hairline);
    font-size: 11.5px;
  }

  .clocks > div {
    display: grid;
    gap: 2px;
  }

  .clocks b {
    font-weight: 600;
    color: var(--text-1);
  }

  /* Processes */
  .procs {
    display: grid;
    gap: var(--s-3);
  }

  .procs-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
  }

  .proc-tbl-wrap {
    border-radius: var(--r-md);
  }

  .proc-tbl th {
    padding: 8px 12px;
  }

  .proc-tbl td {
    padding: 9px 12px;
    font-size: var(--t-caption);
  }

  .proc-name {
    font-weight: 500;
    color: var(--text-1);
  }

  .share-cell {
    width: 34%;
  }

  .proc-prog {
    height: 5px;
  }

  .proc-empty {
    padding: var(--s-3) 0;
  }

  @media (max-width: 860px) {
    .vitals {
      grid-template-columns: repeat(2, minmax(0, 1fr));
    }

    .vital:nth-child(2) {
      border-right: none;
    }

    .vital:nth-child(1),
    .vital:nth-child(2) {
      border-bottom: var(--stroke-w) solid var(--hairline);
    }

    .curves {
      grid-template-columns: 1fr;
    }

    .curve-col {
      border-right: none;
      border-bottom: var(--stroke-w) solid var(--hairline);
    }

    .curve-col:last-child {
      border-bottom: none;
    }
  }
</style>
