<script lang="ts">
  import { Check, Lock, RotateCcw, ShieldAlert, X } from '@lucide/svelte'
  import { onMount } from 'svelte'
  import ControlWorkspace from '../components/ControlWorkspace.svelte'
  import Modal from '../components/Modal.svelte'
  import Skeleton from '../components/Skeleton.svelte'
  import { api, errorMessage } from '../lib/api'
  import { formatControlValue, isControlModified } from '../lib/controlCatalog'
  import { app } from '../lib/stores/app.svelte'
  import { telemetry } from '../lib/stores/telemetry.svelte'
  import { toasts } from '../lib/stores/toasts.svelte'
  import type { Control, Json } from '../lib/types'

  const APPLY_PRIORITY: Record<string, number> = {
    'gpu.persistence': 1,
    'gpu.powerMizer': 2,
    'gpu.powerLimit': 3,
    'gpu.clockOffset': 4,
    'gpu.memOffset': 5,
    'gpu.lockedClocks': 6,
    'gpu.memLockedClocks': 7,
    'gpu.fanMode': 8,
    'gpu.fanSpeed': 9,
  }

  let controls = $state<Control[]>([])
  let loading = $state(true)
  let pending = $state<Record<string, Json>>({})
  let confirmOpen = $state(false)
  let applying = $state(false)
  let resetting = $state(false)

  const latest = $derived(telemetry.latest(app.selectedGpuIndex))
  const pendingIds = $derived(new Set(Object.keys(pending)))

  // Unlock Fan Speed slider immediately if user stages Fan Control -> Manual!
  const forceAvailableIds = $derived.by(() => {
    const set = new Set<string>()
    const fanModeCtl = controls.find((c) => c.id === 'gpu.fanMode')
    if (fanModeCtl?.available && pending['gpu.fanMode'] === 'manual') {
      set.add('gpu.fanSpeed')
    }
    return set
  })

  const modifiedCount = $derived(
    controls.filter((c) => c.available && isControlModified(c, c.value)).length,
  )

  const pendingList = $derived(
    Object.entries(pending)
      .sort(([a], [b]) => (APPLY_PRIORITY[a] ?? 50) - (APPLY_PRIORITY[b] ?? 50))
      .map(([id, value]) => {
        const c = controls.find((x) => x.id === id)
        return {
          id,
          label: c?.label ?? id,
          from: c ? formatControlValue(c, c.value) : String(c),
          to: c ? formatControlValue(c, value) : String(value),
          value,
        }
      }),
  )

  async function loadControls(gpuIndex = app.selectedGpuIndex) {
    loading = true
    pending = {}
    try {
      controls = await api.gpuControls(gpuIndex)
    } catch (e) {
      toasts.error(errorMessage(e))
    } finally {
      loading = false
    }
  }

  onMount(() => {
    loadControls(app.selectedGpuIndex)
  })

  async function handleControlChange(control: Control, value: Json) {
    if (control.requiresPrivilege) {
      if (JSON.stringify(value) === JSON.stringify(control.value)) {
        const next = { ...pending }
        delete next[control.id]
        // If reverting fanMode back to auto, also drop staged fanSpeed
        if (control.id === 'gpu.fanMode' && value !== 'manual') {
          delete next['gpu.fanSpeed']
        }
        pending = next
      } else {
        const next = { ...pending, [control.id]: value }
        if (control.id === 'gpu.fanMode' && value !== 'manual') {
          delete next['gpu.fanSpeed']
        }
        pending = next
      }
      return
    }

    const prev = controls
    controls = controls.map((c) => (c.id === control.id ? { ...c, value } : c))
    try {
      await api.gpuSetControl(app.selectedGpuIndex, control.id, value)
      controls = await api.gpuControls(app.selectedGpuIndex)
      toasts.success(`Updated ${control.label}`)
    } catch (e) {
      controls = prev
      toasts.error(errorMessage(e))
    }
  }

  async function applyPending() {
    if (pendingList.length === 0) return
    applying = true
    const snapshot = controls
    try {
      for (const item of pendingList) {
        await api.gpuSetControl(app.selectedGpuIndex, item.id, item.value)
      }
      controls = await api.gpuControls(app.selectedGpuIndex)
      pending = {}
      confirmOpen = false
      toasts.success(`Applied ${pendingList.length} tuning change${pendingList.length > 1 ? 's' : ''}`)
    } catch (e) {
      controls = snapshot
      confirmOpen = false
      toasts.error(errorMessage(e))
    } finally {
      applying = false
    }
  }

  async function handleResetAll() {
    resetting = true
    try {
      controls = await api.gpuResetControls(app.selectedGpuIndex)
      pending = {}
      toasts.success('GPU hardware controls reset to stock defaults')
    } catch (e) {
      toasts.error(errorMessage(e))
    } finally {
      resetting = false
    }
  }
</script>

<div class="tuning-page page-enter" class:has-bar={pendingList.length > 0}>
  <div class="page-header">
    <div>
      <h1 class="page-title">GPU Tuning</h1>
      <p class="page-subtitle">
        Hardware power limits, clock offsets, and fan targets for {app.selectedGpu?.name.replace(/^NVIDIA\s+/i, '') ?? 'your GPU'}. Controls marked Admin batch together before prompting for authentication.
      </p>
    </div>

    <div class="row">
      {#if modifiedCount > 0}
        <span class="badge tone-info mono">{modifiedCount} non-stock</span>
      {/if}
      <button type="button" class="btn btn--glass btn--sm pressable" disabled={resetting} onclick={handleResetAll}>
        <RotateCcw size={14} />
        <span>{resetting ? 'Resetting…' : 'Reset all to stock'}</span>
      </button>
    </div>
  </div>

  <!-- Live Hardware Readout Strip -->
  <section class="glass live-strip" aria-label="Live GPU metrics">
    <div class="ls-cell">
      <span class="ls-lbl">Temp</span>
      <span class="ls-val mono">{app.formatTemp(latest?.temperatureC)}</span>
    </div>
    <div class="ls-cell">
      <span class="ls-lbl">Power draw</span>
      <span class="ls-val mono">
        {latest?.powerDrawW != null ? `${Math.round(latest.powerDrawW)} W` : '—'}
        <small class="faint">/ {latest?.powerLimitW ? `${Math.round(latest.powerLimitW)} W` : '—'}</small>
      </span>
    </div>
    <div class="ls-cell">
      <span class="ls-lbl">Core clock</span>
      <span class="ls-val mono">{latest?.clockGraphicsMhz ?? '—'} <small class="faint">MHz</small></span>
    </div>
    <div class="ls-cell">
      <span class="ls-lbl">Memory clock</span>
      <span class="ls-val mono">{latest?.clockMemoryMhz ?? '—'} <small class="faint">MHz</small></span>
    </div>
    <div class="ls-cell">
      <span class="ls-lbl">Fan speed</span>
      <span class="ls-val mono">
        {latest?.fanSpeedPct?.length ? latest.fanSpeedPct.map((f) => `${f}%`).join(' / ') : '0%'}
      </span>
    </div>
  </section>

  {#if loading}
    <div class="glass skel-panel">
      <Skeleton height="36px" />
      <Skeleton height="120px" />
      <Skeleton height="120px" />
    </div>
  {:else}
    <ControlWorkspace
      {controls}
      domain="gpu"
      {pendingIds}
      pendingValues={pending}
      {forceAvailableIds}
      timingHint="Live hardware controls (Admin controls apply together)"
      onchange={handleControlChange}
    />
  {/if}

  <!-- Floating Apply Bar for Staged Admin Edits -->
  {#if pendingList.length > 0}
    <div class="apply-bar glass glass--thick">
      <div class="bar-left">
        <span class="bar-lock"><Lock size={15} /></span>
        <div class="bar-text">
          <div class="bar-title">
            {pendingList.length} staged hardware change{pendingList.length > 1 ? 's' : ''} ready to apply
          </div>
          <div class="caption bar-sub">
            {pendingList.map((p) => `${p.label}: ${p.from} → ${p.to}`).join(' · ')}
          </div>
        </div>
      </div>

      <div class="row">
        <button type="button" class="btn btn--glass btn--sm pressable" onclick={() => (pending = {})}>
          <X size={13} />
          <span>Discard</span>
        </button>
        <button type="button" class="btn btn--filled btn--sm pressable" onclick={() => (confirmOpen = true)}>
          <Check size={13} />
          <span>Review & apply</span>
        </button>
      </div>
    </div>
  {/if}

  <Modal open={confirmOpen} title="Apply hardware GPU tuning" onclose={() => (confirmOpen = false)}>
    <div class="confirm-body">
      <div class="confirm-lead">
        <ShieldAlert size={18} />
        <p>
          These hardware controls run through the privileged <code>nv-control-helper</code> via <code>pkexec</code> and will prompt for administrator authentication.
        </p>
      </div>

      <div class="list">
        {#each pendingList as item (item.id)}
          <div class="list-row diff-row">
            <span class="lbl">{item.label}</span>
            <span class="diff-val mono">
              <span class="faint">{item.from}</span>
              <span class="faint">→</span>
              <span class="new-val">{item.to}</span>
            </span>
          </div>
        {/each}
      </div>
    </div>

    {#snippet actions()}
      <button type="button" class="btn btn--plain pressable" disabled={applying} onclick={() => (confirmOpen = false)}>
        Cancel
      </button>
      <button type="button" class="btn btn--filled pressable" disabled={applying} onclick={applyPending}>
        <Lock size={14} />
        <span>{applying ? 'Applying…' : 'Authenticate & apply'}</span>
      </button>
    {/snippet}
  </Modal>
</div>

<style>
  .tuning-page {
    display: grid;
    gap: var(--s-4);
  }

  .tuning-page.has-bar {
    padding-bottom: 84px;
  }

  .live-strip {
    display: grid;
    grid-template-columns: repeat(5, minmax(0, 1fr));
    border-radius: var(--r-xl);
    overflow: hidden;
  }

  .ls-cell {
    padding: 12px var(--s-4);
    display: grid;
    gap: 2px;
    border-right: var(--stroke-w) solid var(--hairline);
  }

  .ls-cell:last-child {
    border-right: none;
  }

  .ls-lbl {
    font-size: 11px;
    color: var(--text-3);
    font-weight: 500;
  }

  .ls-val {
    font-size: var(--t-callout);
    font-weight: 650;
    color: var(--text-1);
  }

  .ls-val small {
    font-size: 11px;
    font-weight: 500;
  }

  .skel-panel {
    padding: var(--s-5);
    display: grid;
    gap: var(--s-3);
    border-radius: var(--r-xl);
  }

  .apply-bar {
    position: sticky;
    bottom: 12px;
    z-index: 30;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--s-4);
    flex-wrap: wrap;
    padding: var(--s-3) var(--s-4);
    border-radius: var(--r-lg);
    box-shadow: var(--shadow-4), inset 0 0 0 var(--stroke-w) var(--accent-line);
    animation: pageRise var(--dur-2) var(--spring) both;
  }

  .bar-left {
    display: flex;
    align-items: center;
    gap: var(--s-3);
    min-width: 0;
  }

  .bar-lock {
    width: 32px;
    height: 32px;
    border-radius: var(--r-sm);
    display: inline-grid;
    place-items: center;
    background: var(--warning-soft);
    color: var(--warning);
    flex: none;
  }

  .bar-title {
    font-size: var(--t-callout);
    font-weight: 600;
    color: var(--text-1);
  }

  .bar-sub {
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    max-width: 520px;
  }

  .confirm-body {
    display: grid;
    gap: var(--s-4);
  }

  .confirm-lead {
    display: flex;
    align-items: flex-start;
    gap: var(--s-3);
    color: var(--text-2);
  }

  .diff-row {
    min-height: 44px;
  }

  .diff-row + .diff-row::before {
    left: var(--s-3);
  }

  .diff-val {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    font-size: var(--t-caption);
  }

  .new-val {
    color: var(--accent-text);
    font-weight: 600;
  }

  @media (max-width: 820px) {
    .live-strip {
      grid-template-columns: repeat(2, minmax(0, 1fr));
    }

    .ls-cell {
      border-right: none;
      border-bottom: var(--stroke-w) solid var(--hairline);
    }
  }
</style>
