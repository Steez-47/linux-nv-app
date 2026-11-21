<script lang="ts">
  import {
    Check,
    Cpu,
    Fan,
    Flame,
    Lock,
    RotateCcw,
    ShieldAlert,
    X,
    Zap,
  } from '@lucide/svelte'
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
      // Stage privileged changes for explicit confirm-on-apply
      if (JSON.stringify(value) === JSON.stringify(control.value)) {
        const next = { ...pending }
        delete next[control.id]
        pending = next
      } else {
        pending = { ...pending, [control.id]: value }
      }
      return
    }

    // Live unprivileged control: optimistic apply on release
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
      toasts.success(`Applied ${pendingList.length} GPU tuning change${pendingList.length > 1 ? 's' : ''}`)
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
        Power limits, clock offsets, and fan control for {app.selectedGpu?.name ?? 'your GPU'}. Controls marked with a lock require root authorization on apply.
      </p>
    </div>

    <button type="button" class="btn" disabled={resetting} onclick={handleResetAll}>
      <RotateCcw size={14} />
      <span>{resetting ? 'Resetting…' : 'Reset defaults'}</span>
    </button>
  </div>

  <!-- Live Telemetry Strip -->
  <section class="live-strip glass-card">
    <div class="strip-item">
      <span class="s-label"><Flame size={12} /> Temp</span>
      <span class="s-val mono">{app.formatTemp(latest?.temperatureC)}</span>
    </div>
    <div class="strip-item">
      <span class="s-label"><Zap size={12} /> Power</span>
      <span class="s-val mono">
        {latest?.powerDrawW != null ? `${Math.round(latest.powerDrawW)}W` : '—'}
        <small>/ {latest?.powerLimitW ? `${Math.round(latest.powerLimitW)}W` : '—'}</small>
      </span>
    </div>
    <div class="strip-item">
      <span class="s-label"><Cpu size={12} /> Core Clock</span>
      <span class="s-val mono">{latest?.clockGraphicsMhz ?? '—'} <small>MHz</small></span>
    </div>
    <div class="strip-item">
      <span class="s-label"><Cpu size={12} /> Mem Clock</span>
      <span class="s-val mono">{latest?.clockMemoryMhz ?? '—'} <small>MHz</small></span>
    </div>
    <div class="strip-item">
      <span class="s-label"><Fan size={12} /> Fans</span>
      <span class="s-val mono">
        {latest?.fanSpeedPct?.length ? `${latest.fanSpeedPct[0]}%` : '0%'}
      </span>
    </div>
  </section>

  {#if loading}
    <div class="glass-card" style="padding: 20px; display: flex; flex-direction: column; gap: 12px">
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

  <!-- Floating Apply / Reset Bar for staged privileged edits -->
  {#if pendingList.length > 0}
    <div class="apply-bar glass-card-strong">
      <div class="bar-left">
        <span class="bar-lock"><Lock size={14} /></span>
        <div>
          <div class="bar-title">
            {pendingList.length} pending privileged change{pendingList.length > 1 ? 's' : ''}
          </div>
          <div class="bar-sub">
            {pendingList.map((p) => `${p.label}: ${p.to}`).join(' · ')}
          </div>
        </div>
      </div>

      <div class="bar-actions">
        <button type="button" class="btn btn-sm" onclick={() => (pending = {})}>
          <X size={13} />
          <span>Discard</span>
        </button>
        <button type="button" class="btn btn-primary btn-sm" onclick={() => (confirmOpen = true)}>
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

      <div class="diff-list">
        {#each pendingList as item (item.id)}
          <div class="diff-row">
            <span class="diff-label">{item.label}</span>
            <span class="diff-val mono">
              <span class="old">{item.from}</span>
              <span class="arrow">→</span>
              <span class="new">{item.to}</span>
            </span>
          </div>
        {/each}
      </div>
    </div>

    {#snippet actions()}
      <button type="button" class="btn" disabled={applying} onclick={() => (confirmOpen = false)}>
        Cancel
      </button>
      <button type="button" class="btn btn-primary" disabled={applying} onclick={applyPending}>
        <Lock size={13} />
        <span>{applying ? 'Applying…' : 'Authenticate & Apply'}</span>
      </button>
    {/snippet}
  </Modal>
</div>

<style>
  .tuning-page {
    display: flex;
    flex-direction: column;
    gap: 16px;
  }

  .tuning-page.has-bar {
    padding-bottom: 76px;
  }

  .live-strip {
    display: grid;
    grid-template-columns: repeat(5, minmax(0, 1fr));
    gap: 8px;
    padding: 13px 16px;
  }

  .strip-item {
    display: flex;
    flex-direction: column;
    gap: 3px;
    padding: 0 8px;
    border-right: 1px solid var(--divider);
  }

  .strip-item:last-child {
    border-right: none;
  }

  .s-label {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    font-size: 11px;
    color: var(--text-3);
  }

  .s-val {
    font-size: 14.5px;
    font-weight: 640;
    color: var(--text);
  }

  .s-val small {
    font-size: 11px;
    font-weight: 450;
    color: var(--text-2);
  }

  .apply-bar {
    position: sticky;
    bottom: 12px;
    z-index: 30;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 14px;
    flex-wrap: wrap;
    padding: 12px 16px;
    background: var(--popover-bg);
    border-color: rgb(var(--accent-rgb) / 0.42);
    box-shadow:
      0 1px 0 0 rgb(255 255 255 / 0.22) inset,
      0 20px 44px -12px rgb(0 0 0 / 0.65);
    animation: barSlide var(--dur-med) var(--ease-spring) both;
  }

  @keyframes barSlide {
    from {
      opacity: 0;
      transform: translateY(16px);
    }
    to {
      opacity: 1;
      transform: translateY(0);
    }
  }

  .bar-left {
    display: flex;
    align-items: center;
    gap: 11px;
    min-width: 0;
  }

  .bar-lock {
    width: 32px;
    height: 32px;
    border-radius: 9px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    background: rgb(255 184 77 / 0.16);
    color: var(--warning);
    flex-shrink: 0;
  }

  .bar-title {
    font-size: 13px;
    font-weight: 630;
    color: var(--text);
  }

  .bar-sub {
    font-size: 11.5px;
    color: var(--text-2);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    max-width: 440px;
  }

  .bar-actions {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .confirm-body {
    display: flex;
    flex-direction: column;
    gap: 14px;
  }

  .confirm-lead {
    display: flex;
    align-items: flex-start;
    gap: 10px;
    color: var(--text-2);
  }

  .diff-list {
    display: flex;
    flex-direction: column;
    border-radius: var(--radius-sm);
    border: 1px solid var(--divider);
    overflow: hidden;
  }

  .diff-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 9px 12px;
    border-top: 1px solid var(--divider);
    font-size: 12.5px;
  }

  .diff-row:first-child {
    border-top: none;
  }

  .diff-label {
    color: var(--text);
    font-weight: 560;
  }

  .diff-val {
    display: inline-flex;
    align-items: center;
    gap: 6px;
  }

  .diff-val .old {
    color: var(--text-3);
  }

  .diff-val .arrow {
    color: var(--text-3);
  }

  .diff-val .new {
    color: var(--accent);
    font-weight: 640;
  }

  @media (max-width: 820px) {
    .live-strip {
      grid-template-columns: repeat(3, minmax(0, 1fr));
    }
    .strip-item {
      border-right: none;
    }
  }
</style>
