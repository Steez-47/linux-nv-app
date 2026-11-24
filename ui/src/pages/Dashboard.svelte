<script lang="ts">
  import {
    ArrowUpRight,
    Cpu,
    Eye,
    Gamepad2,
    Gauge,
    Layers,
    Sparkles,
    Terminal,
  } from '@lucide/svelte'
  import { onMount } from 'svelte'
  import GlassSegmented from '../components/GlassSegmented.svelte'
  import Skeleton from '../components/Skeleton.svelte'
  import Sparkline from '../components/Sparkline.svelte'
  import { api, errorMessage } from '../lib/api'
  import { formatControlValue, isControlModified } from '../lib/controlCatalog'
  import { app } from '../lib/stores/app.svelte'
  import { telemetry } from '../lib/stores/telemetry.svelte'
  import { toasts } from '../lib/stores/toasts.svelte'
  import { GLOBAL_PROFILE_ID, type Control, type Game } from '../lib/types'

  let games = $state<Game[]>([])
  let globalControls = $state<Control[]>([])
  let gpuControls = $state<Control[]>([])
  let togglingOverlay = $state(false)

  onMount(async () => {
    const [gList, glob, gpuC] = await Promise.all([
      api.gamesList(false).catch(() => [] as Game[]),
      api.profileControls(GLOBAL_PROFILE_ID).catch(() => [] as Control[]),
      api.gpuControls(app.selectedGpuIndex).catch(() => [] as Control[]),
    ])
    games = gList
    globalControls = glob
    gpuControls = gpuC
  })

  const gpu = $derived(app.selectedGpu)
  const latest = $derived(telemetry.latest(app.selectedGpuIndex))
  const hist = $derived(telemetry.history(app.selectedGpuIndex))

  const tempFrac = $derived(
    latest?.temperatureC != null ? Math.max(0, Math.min(1, latest.temperatureC / 95)) : 0,
  )
  const tempState = $derived.by<{ color: string; label: string }>(() => {
    const t = latest?.temperatureC
    if (t == null) return { color: 'var(--accent)', label: '—' }
    if (t >= 83) return { color: 'var(--danger)', label: 'Hot' }
    if (t >= 72) return { color: 'var(--warning)', label: 'Warm' }
    return { color: 'var(--accent)', label: 'Normal' }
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

  // Control Center Live Status Digests
  const activeGlobalControls = $derived(
    globalControls.filter((c) => c.available && isControlModified(c, c.value)),
  )
  const activeGlobalPreview = $derived.by(() => {
    const parts: string[] = []
    const srOn = Boolean(globalControls.find((c) => c.id === 'dlss.sr.override')?.value)
    const srPreset = globalControls.find((c) => c.id === 'dlss.sr.preset')
    if (srOn) {
      parts.push(`DLSS SR: ${srPreset ? formatControlValue(srPreset, srPreset.value) : 'On'}`)
    }
    if (globalControls.find((c) => c.id === 'dlss.ngxUpdater')?.value) parts.push('NGX Updater')
    if (globalControls.find((c) => c.id === 'nv.reflex')?.value) parts.push('Reflex')
    if (globalControls.find((c) => c.id === 'wrap.gamemode')?.value) parts.push('GameMode')
    if (globalControls.find((c) => c.id === 'nv.smoothMotion')?.value) parts.push('Smooth Motion')
    if (globalControls.find((c) => c.id === 'dlss.fg.override')?.value) parts.push('DLSS FG')
    return parts.slice(0, 3)
  })

  const wrappedCount = $derived(games.filter((g) => g.launchWrapperInstalled).length)
  const dlssGamesCount = $derived(games.filter((g) => g.dlss.hasDlss).length)
  const customGamesCount = $derived(games.filter((g) => g.hasProfile).length)

  const activeGameRecord = $derived(
    app.activeGame?.gameId ? games.find((g) => g.id === app.activeGame?.gameId) ?? null : null,
  )

  const modifiedGpuControls = $derived(
    gpuControls.filter((c) => c.available && isControlModified(c, c.value)),
  )
  const gpuPowerCtl = $derived(gpuControls.find((c) => c.id === 'gpu.powerLimit'))
  const gpuFanCtl = $derived(gpuControls.find((c) => c.id === 'gpu.fanMode'))

  async function quickToggleOverlay(e: MouseEvent) {
    e.stopPropagation()
    togglingOverlay = true
    try {
      const next = await api.overlayToggle()
      app.overlayStatus = next
    } catch (err) {
      toasts.error(errorMessage(err))
    } finally {
      togglingOverlay = false
    }
  }
</script>

<div class="overview page-enter">
  <!-- Top Hardware & Active Session Card -->
  <section class="glass hw-hero">
    {#if !app.ready}
      <div class="hero-pad stack">
        <Skeleton width="280px" height="30px" />
        <Skeleton width="420px" height="14px" />
      </div>
    {:else if gpu}
      <header class="hw-head hero-pad">
        <div class="hw-id">
          <div class="hw-title-row">
            <h1>{gpu.name.replace(/^NVIDIA\s+/i, '')}</h1>
            {#if latest?.pstate}
              <span class="badge mono">{latest.pstate}</span>
            {/if}
            {#if latest && latest.throttleReasons.length > 0}
              {#each latest.throttleReasons as reason}
                <span class="badge tone-warn">{reason}</span>
              {/each}
            {/if}
          </div>
          <p class="hw-specs mono">
            {#if gpu.architecture}<span>{gpu.architecture}</span><span class="dot">·</span>{/if}
            <span>Driver {gpu.driverVersion}</span>
            {#if gpu.cudaVersion}<span class="dot">·</span><span>CUDA {gpu.cudaVersion}</span>{/if}
            <span class="dot">·</span><span>{(gpu.memoryTotalMb / 1024).toFixed(0)} GB VRAM</span>
            {#if latest?.pcieGenCurrent && latest?.pcieWidthCurrent}
              <span class="dot">·</span><span>PCIe {latest.pcieGenCurrent}.0 ×{latest.pcieWidthCurrent}</span>
            {/if}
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
              class="active-game-btn pressable"
              onclick={() => {
                if (app.activeGame?.gameId) app.openGame(app.activeGame.gameId)
                else app.navigate('games')
              }}
            >
              <span class="live-dot" aria-hidden="true"></span>
              <Gamepad2 size={15} />
              <div class="ag-meta">
                <span class="ag-eyebrow">
                  Running now
                  {#if activeGameRecord}
                    · {activeGameRecord.launchWrapperInstalled ? 'Wrapped' : 'Not wrapped'}
                  {/if}
                </span>
                <span class="ag-name">{app.activeGame.name}</span>
              </div>
              <ArrowUpRight size={14} />
            </button>
          {:else}
            <span class="idle-pill caption">
              <Gamepad2 size={13} />
              <span>No game running</span>
            </span>
          {/if}
        </div>
      </header>
    {:else}
      <div class="hero-pad">
        <div class="empty">
          <div class="orb"><Cpu size={28} /></div>
          <h4>No NVIDIA GPU detected</h4>
          <p>Check that the NVIDIA driver and NVML library are installed.</p>
        </div>
      </div>
    {/if}

    <!-- 4-column Tabular Live Vitals -->
    <div class="vitals">
      <div class="vital">
        <div class="v-top">
          <span class="v-lbl">Temperature</span>
          <span class="v-tag mono">{tempState.label}</span>
        </div>
        <div class="v-num mono">
          {app.tempValue(latest?.temperatureC) ?? '—'}<span class="v-unit">{app.tempUnit()}</span>
        </div>
        <div class="v-bar">
          <span style="transform: scaleX({tempFrac}); background: {tempState.color}"></span>
        </div>
        <span class="v-sub mono">
          {latest?.fanSpeedPct?.length ? `Fans ${latest.fanSpeedPct.join('% / ')}%` : 'Passive / 0 RPM'}
        </span>
      </div>

      <div class="vital">
        <div class="v-top">
          <span class="v-lbl">GPU Load</span>
          <span class="v-tag mono">{latest?.clockGraphicsMhz != null ? `${latest.clockGraphicsMhz} MHz` : '—'}</span>
        </div>
        <div class="v-num mono">
          {latest?.gpuUtilPct ?? '—'}<span class="v-unit">%</span>
        </div>
        <div class="v-bar"><span style="transform: scaleX({loadFrac})"></span></div>
        <span class="v-sub mono">
          Mem {latest?.clockMemoryMhz ?? '—'} MHz · Enc {latest?.encoderUtilPct ?? 0}%
        </span>
      </div>

      <div class="vital">
        <div class="v-top">
          <span class="v-lbl">Board Power</span>
          <span class="v-tag mono">{Math.round(powerFrac * 100)}% of cap</span>
        </div>
        <div class="v-num mono">
          {latest?.powerDrawW != null ? Math.round(latest.powerDrawW) : '—'}<span class="v-unit">W</span>
        </div>
        <div class="v-bar"><span style="transform: scaleX({powerFrac})"></span></div>
        <span class="v-sub mono">
          Limit {latest?.powerLimitW != null ? `${Math.round(latest.powerLimitW)} W` : '—'}
        </span>
      </div>

      <div class="vital">
        <div class="v-top">
          <span class="v-lbl">VRAM</span>
          <span class="v-tag mono">{Math.round(vramFrac * 100)}% used</span>
        </div>
        <div class="v-num mono">
          {vramUsedGb}<span class="v-unit">GB</span>
        </div>
        <div class="v-bar"><span style="transform: scaleX({vramFrac})"></span></div>
        <span class="v-sub mono">of {vramTotalGb} GB · {latest?.memUtilPct ?? 0}% bus</span>
      </div>
    </div>
  </section>

  <!-- Control Center Status Bento — "What is NV Control doing right now?" -->
  <section class="status-bento" aria-label="NV Control status summary">
    <button type="button" class="glass status-card pressable" onclick={() => app.navigate('dlss-global')}>
      <div class="sc-top">
        <span class="sc-ico"><Sparkles size={16} /></span>
        <span class="sc-title">Global Profile</span>
        <ArrowUpRight size={14} class="sc-arrow" />
      </div>
      <div class="sc-value">
        {#if activeGlobalControls.length > 0}
          {activeGlobalControls.length} active override{activeGlobalControls.length === 1 ? '' : 's'}
        {:else}
          All stock defaults
        {/if}
      </div>
      <p class="sc-sub">
        {#if activeGlobalPreview.length > 0}
          {activeGlobalPreview.join(' · ')}
        {:else}
          Configure DLSS model, Reflex, and wrappers for all wrapped games.
        {/if}
      </p>
    </button>

    <button type="button" class="glass status-card pressable" onclick={() => app.navigate('games')}>
      <div class="sc-top">
        <span class="sc-ico"><Terminal size={16} /></span>
        <span class="sc-title">Games & Wrapper</span>
        <ArrowUpRight size={14} class="sc-arrow" />
      </div>
      <div class="sc-value">
        {wrappedCount} of {games.length} wrapped
      </div>
      <p class="sc-sub">
        {dlssGamesCount} with DLSS · {customGamesCount} custom profile{customGamesCount === 1 ? '' : 's'}
        {#if games.length > 0 && wrappedCount === 0}
          — install wrapper to enable overrides
        {/if}
      </p>
    </button>

    <button type="button" class="glass status-card pressable" onclick={() => app.navigate('gpu-tuning')}>
      <div class="sc-top">
        <span class="sc-ico"><Gauge size={16} /></span>
        <span class="sc-title">GPU Tuning</span>
        <ArrowUpRight size={14} class="sc-arrow" />
      </div>
      <div class="sc-value">
        {#if modifiedGpuControls.length > 0}
          {modifiedGpuControls.length} custom tweak{modifiedGpuControls.length === 1 ? '' : 's'}
        {:else}
          Stock hardware settings
        {/if}
      </div>
      <p class="sc-sub mono">
        Power {gpuPowerCtl ? formatControlValue(gpuPowerCtl, gpuPowerCtl.value) : `${Math.round(powerLim)} W`} ·
        Fans {gpuFanCtl ? formatControlValue(gpuFanCtl, gpuFanCtl.value) : 'Auto'}
      </p>
    </button>

    <div
      class="glass status-card status-card--interactive"
      role="button"
      tabindex="0"
      onclick={() => app.navigate('overlay')}
      onkeydown={(e) => {
        if (e.key === 'Enter' || e.key === ' ') {
          e.preventDefault()
          app.navigate('overlay')
        }
      }}
    >
      <div class="sc-top">
        <span class="sc-ico"><Layers size={16} /></span>
        <span class="sc-title">In-Game Overlay</span>
        <button
          type="button"
          class="btn btn--glass btn--sm pressable sc-ov-btn"
          disabled={togglingOverlay}
          onclick={quickToggleOverlay}
        >
          <Eye size={12} />
          <span>{app.overlayStatus?.visible ? 'Hide' : 'Preview'}</span>
        </button>
      </div>
      <div class="sc-value">
        <kbd>{app.settings.overlayHotkey}</kbd>
        <span class="sc-state">{app.overlayStatus?.visible ? 'Visible' : 'Ready'}</span>
      </div>
      <p class="sc-sub">
        {app.overlayStatus?.backend === 'portal'
          ? 'Wayland GlobalShortcuts portal'
          : app.overlayStatus?.backend === 'x11'
            ? 'X11 global shortcut'
            : 'External DE shortcut'}
        · Anchored {app.settings.overlayPosition}
      </p>
    </div>
  </section>

  <!-- Twin Live 60s Telemetry Graphs -->
  <section class="curves-grid">
    <div class="glass curve-card">
      <div class="curve-head">
        <div>
          <h3>Utilization & Clocks</h3>
          <span class="caption">Last 60 seconds</span>
        </div>
        <div class="legend mono">
          <span><i class="leg-dot" style="background: var(--accent)"></i> Core {latest?.gpuUtilPct ?? 0}%</span>
          <span><i class="leg-dot" style="background: var(--text-3)"></i> Bus {latest?.memUtilPct ?? 0}%</span>
        </div>
      </div>

      <Sparkline
        values={utilSeries}
        secondaryValues={memUtilSeries}
        min={0}
        max={100}
        height={92}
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

    <div class="glass curve-card">
      <div class="curve-head">
        <div>
          <h3>Thermals & Power</h3>
          <span class="caption">
            {latest && latest.throttleReasons.length > 0
              ? `Throttling: ${latest.throttleReasons.join(', ')}`
              : 'No throttling detected'}
          </span>
        </div>
        <div class="legend mono">
          <span><i class="leg-dot" style="background: var(--warning)"></i> Temp {app.formatTemp(latest?.temperatureC)}</span>
          <span><i class="leg-dot" style="background: var(--text-3)"></i> Power {Math.round(powerFrac * 100)}%</span>
        </div>
      </div>

      <Sparkline
        values={tempSeries}
        secondaryValues={powerSeries}
        min={20}
        max={100}
        height={92}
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
  </section>

  <!-- Active GPU Processes -->
  <section class="glass procs-card">
    <div class="procs-head">
      <div>
        <h3>Active GPU Processes</h3>
        <span class="caption">Apps currently holding VRAM or GPU compute contexts</span>
      </div>
      <span class="badge mono">{latest?.processes.length ?? 0} running</span>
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
  </section>
</div>

<style>
  .overview {
    display: grid;
    gap: var(--s-4);
  }

  .hw-hero {
    border-radius: var(--r-xl);
    overflow: hidden;
  }

  .hero-pad {
    padding: var(--s-5) var(--s-6);
  }

  .hw-head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--s-4);
    flex-wrap: wrap;
    border-bottom: var(--stroke-w) solid var(--hairline);
  }

  .hw-id {
    display: grid;
    gap: 5px;
    min-width: 0;
  }

  .hw-title-row {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: var(--s-2);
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

  .active-game-btn {
    display: inline-flex;
    align-items: center;
    gap: 10px;
    padding: 8px 14px;
    border-radius: var(--r-lg);
    background: var(--accent-soft);
    box-shadow: inset 0 0 0 var(--stroke-w) var(--accent-line);
    color: var(--accent-text);
    text-align: left;
  }

  .active-game-btn:hover {
    background: color-mix(in oklab, var(--accent) 26%, transparent);
  }

  .live-dot {
    width: 7px;
    height: 7px;
    border-radius: 50%;
    background: currentColor;
    flex: none;
  }

  .ag-meta {
    display: grid;
    line-height: 1.2;
  }

  .ag-eyebrow {
    font-size: 10px;
    text-transform: uppercase;
    letter-spacing: 0.06em;
    opacity: 0.82;
  }

  .ag-name {
    font-size: var(--t-callout);
    font-weight: 600;
    color: var(--text-1);
    max-width: 210px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .idle-pill {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    padding: 6px 12px;
    border-radius: var(--r-full);
    background: var(--fill);
    box-shadow: inset 0 0 0 var(--stroke-w) var(--hairline);
    color: var(--text-3);
  }

  /* 4-column Live Vitals */
  .vitals {
    display: grid;
    grid-template-columns: repeat(4, minmax(0, 1fr));
  }

  .vital {
    padding: var(--s-4) var(--s-5);
    display: grid;
    gap: 8px;
    align-content: start;
    border-right: var(--stroke-w) solid var(--hairline);
  }

  .vital:last-child {
    border-right: none;
  }

  .v-top {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 6px;
  }

  .v-lbl {
    font-size: var(--t-caption);
    font-weight: 500;
    color: var(--text-2);
  }

  .v-tag {
    font-size: 10.5px;
    color: var(--text-3);
  }

  .v-num {
    font-size: 1.9rem;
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

  /* Control Center Status Bento */
  .status-bento {
    display: grid;
    grid-template-columns: repeat(4, minmax(0, 1fr));
    gap: var(--s-3);
  }

  .status-card {
    padding: var(--s-4);
    border-radius: var(--r-xl);
    display: grid;
    gap: 8px;
    align-content: start;
    text-align: left;
    color: inherit;
    cursor: pointer;
    transition:
      transform var(--dur-1) var(--spring),
      box-shadow var(--dur-1) var(--ease-out),
      background-color var(--dur-1) var(--ease-out);
  }

  .status-card:hover {
    transform: translateY(-2px);
    box-shadow: var(--shadow-3), inset 0 0 0 var(--stroke-w) var(--glass-rim);
  }

  .sc-top {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .sc-ico {
    width: 28px;
    height: 28px;
    border-radius: var(--r-sm);
    display: inline-grid;
    place-items: center;
    background: var(--fill-2);
    color: var(--accent-text);
    flex: none;
  }

  .sc-title {
    font-size: var(--t-caption);
    font-weight: 600;
    color: var(--text-2);
    flex: 1;
  }

  :global(.sc-arrow) {
    color: var(--text-3);
  }

  .sc-ov-btn {
    height: 24px;
    padding: 0 8px;
    font-size: 11px;
  }

  .sc-value {
    display: flex;
    align-items: center;
    gap: 8px;
    font-size: var(--t-headline);
    font-weight: 650;
    color: var(--text-1);
  }

  .sc-state {
    font-size: var(--t-caption);
    font-weight: 500;
    color: var(--text-2);
  }

  .sc-sub {
    font-size: 11.5px;
    color: var(--text-2);
    line-height: 1.4;
  }

  /* Twin Charts */
  .curves-grid {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: var(--s-4);
  }

  .curve-card {
    padding: var(--s-5);
    border-radius: var(--r-xl);
    display: grid;
    gap: var(--s-3);
  }

  .curve-head {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: var(--s-2);
    flex-wrap: wrap;
  }

  .curve-head h3,
  .procs-head h3 {
    font-family: var(--font-body);
    font-size: var(--t-callout);
    font-weight: 650;
    letter-spacing: 0;
    text-transform: none;
    color: var(--text-1);
  }

  .legend {
    display: flex;
    align-items: center;
    gap: 10px;
    font-size: 11px;
    color: var(--text-2);
  }

  .legend span {
    display: inline-flex;
    align-items: center;
    gap: 5px;
  }

  .leg-dot {
    width: 7px;
    height: 7px;
    border-radius: 50%;
    display: inline-block;
  }

  .clocks {
    display: grid;
    grid-template-columns: repeat(4, minmax(0, 1fr));
    gap: var(--s-2);
    padding-top: var(--s-3);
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
  .procs-card {
    padding: var(--s-5);
    border-radius: var(--r-xl);
    display: grid;
    gap: var(--s-3);
  }

  .procs-head {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: var(--s-3);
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
    padding: var(--s-2) 0;
  }

  @media (max-width: 980px) {
    .status-bento {
      grid-template-columns: repeat(2, minmax(0, 1fr));
    }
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

    .curves-grid {
      grid-template-columns: 1fr;
    }
  }
</style>
