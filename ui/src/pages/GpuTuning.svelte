<script lang="ts">
  import { Check, Lock, RotateCcw, ShieldAlert, X } from '@lucide/svelte'
  import { onMount } from 'svelte'
  import ControlRenderer from '../components/ControlRenderer.svelte'
  import Modal from '../components/Modal.svelte'
  import Skeleton from '../components/Skeleton.svelte'
  import { api, errorMessage } from '../lib/api'
  import { app } from '../lib/stores/app.svelte'
  import { telemetry } from '../lib/stores/telemetry.svelte'
  import { toasts } from '../lib/stores/toasts.svelte'
  import type { Control, Json } from '../lib/types'

  let controls = $state<Control[]>([])
  let loading = $state(true)
  let pending = $state<Record<string, Json>>({})
  let confirmOpen = $state(false)
  let applying = $state(false)
  let resetting = $state(false)

  const latest = $derived(telemetry.latest(app.selectedGpuIndex))
  const pendingIds = $derived(new Set(Object.keys(pending)))
  const pendingList = $derived(
    Object.entries(pending).map(([id, value]) => {
      const c = controls.find((x) => x.id === id)
      const unit = c?.kind.type === 'slider' && c.kind.unit ? ` ${c.kind.unit}` : ''
      return { id, label: c?.label ?? id, from: `${c?.value}${unit}`, to: `${value}${unit}`, value }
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
        pending = next
      } else {
        pending = { ...pending, [control.id]: value }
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
      toasts.success('GPU controls reset to defaults')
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
        Power limits, clock offsets, and fan control for {app.selectedGpu?.name.replace(/^NVIDIA\s+/i, '') ?? 'your GPU'}.
      </p>
    </div>

    <button type="button" class="btn btn--glass btn--sm pressable" disabled={resetting} onclick={handleResetAll}>
      <RotateCcw size={14} />
      <span>{resetting ? 'Resetting…' : 'Reset defaults'}</span>
    </button>
  </div>

  <!-- Quiet live readout strip -->
  <div class="live-line mono">
    <span><em class="faint">Temp</em> {app.formatTemp(latest?.temperatureC)}</span>
    <span class="dot">·</span>
    <span>
      <em class="faint">Power</em>
      {latest?.powerDrawW != null ? `${Math.round(latest.powerDrawW)}W` : '—'}
      <span class="faint">/ {latest?.powerLimitW ? `${Math.round(latest.powerLimitW)}W` : '—'}</span>
    </span>
    <span class="dot">·</span>
    <span><em class="faint">Core</em> {latest?.clockGraphicsMhz ?? '—'} MHz</span>
    <span class="dot">·</span>
    <span><em class="faint">Mem</em> {latest?.clockMemoryMhz ?? '—'} MHz</span>
    <span class="dot">·</span>
    <span><em class="faint">Fans</em> {latest?.fanSpeedPct?.length ? `${latest.fanSpeedPct[0]}%` : '0%'}</span>
  </div>

  {#if loading}
    <div class="glass skel-panel">
      <Skeleton height="36px" />
      <Skeleton height="36px" />
      <Skeleton height="36px" />
    </div>
  {:else}
    <ControlRenderer
      {controls}
      {pendingIds}
      pendingValues={pending}
      onchange={handleControlChange}
    />
  {/if}

  {#if pendingList.length > 0}
    <div class="apply-bar glass glass--thick">
      <div class="bar-left">
        <span class="bar-lock"><Lock size={15} /></span>
        <div class="bar-text">
          <div class="bar-title">
            {pendingList.length} pending privileged change{pendingList.length > 1 ? 's' : ''}
          </div>
          <div class="caption bar-sub">
            {pendingList.map((p) => `${p.label}: ${p.to}`).join(' · ')}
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
          <span>Apply changes</span>
        </button>
      </div>
    </div>
  {/if}

  <Modal open={confirmOpen} title="Apply privileged GPU tuning" onclose={() => (confirmOpen = false)}>
    <div class="confirm-body">
      <div class="confirm-lead">
        <ShieldAlert size={18} />
        <p>These hardware controls run through the <code>pkexec</code> helper and will prompt for administrator authentication.</p>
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
    max-width: 820px;
    margin: 0 auto;
    display: grid;
    gap: var(--s-4);
  }

  .tuning-page.has-bar {
    padding-bottom: 76px;
  }

  .live-line {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: var(--s-2) var(--s-3);
    padding: 10px var(--s-4);
    border-radius: var(--r-lg);
    background: var(--glass);
    box-shadow: inset 0 0 0 var(--stroke-w) var(--glass-edge);
    font-size: var(--t-caption);
    color: var(--text-1);
  }

  .live-line em {
    font-style: normal;
    margin-right: 4px;
  }

  .live-line .dot {
    color: var(--text-3);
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
    max-width: 420px;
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
</style>
