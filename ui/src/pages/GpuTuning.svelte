<script lang="ts">
  import { ArrowRight, Check, Lock, RotateCcw, X } from '@lucide/svelte'
  import type { ComponentProps } from 'svelte'
  import ConfirmDialog from '../components/ConfirmDialog.svelte'
  import ControlWorkspace from '../components/ControlWorkspace.svelte'
  import Modal from '../components/Modal.svelte'
  import Skeleton from '../components/Skeleton.svelte'
  import { api, errorMessage } from '../lib/api'
  import { formatControlValue } from '../lib/controlCatalog'
  import { app } from '../lib/stores/app.svelte'
  import { telemetry } from '../lib/stores/telemetry.svelte'
  import { toasts } from '../lib/stores/toasts.svelte'
  import type { Control, Json } from '../lib/types'

  const order = [
    'gpu.persistence', 'gpu.powerMizer', 'gpu.powerLimit', 'gpu.clockOffset', 'gpu.memOffset',
    'gpu.lockedClocks', 'gpu.memLockedClocks', 'gpu.fanMode', 'gpu.fanSpeed',
  ]

  let controls = $state<Control[]>([])
  let loading = $state(true)
  let error = $state('')
  let pending = $state<Record<string, Json>>({})
  let review = $state(false)
  let applying = $state(false)
  let confirmation = $state<ComponentProps<typeof ConfirmDialog>['confirmation']>(null)
  const latest = $derived(telemetry.latest(app.selectedGpuIndex))
  const name = $derived(app.selectedGpu?.name.replace(/^NVIDIA\s+/i, '') ?? 'GPU')

  // Manual mode must be applied before a staged fan speed. Reverting to
  // automatic should also disable the slider until the change is discarded.
  const visible = $derived(controls.map((c) => {
    if (c.id !== 'gpu.fanSpeed' || !('gpu.fanMode' in pending)) return c
    const manual = pending['gpu.fanMode'] === 'manual'
    return { ...c, available: manual, unavailableReason: manual ? undefined : 'Set fan control to Manual first' }
  }))

  const pendingList = $derived(controls.filter((c) => c.id in pending)
    .sort((a, b) => order.indexOf(a.id) - order.indexOf(b.id))
    .map((c) => ({
      id: c.id, label: c.label, value: pending[c.id],
      from: formatControlValue(c, c.value),
      to: formatControlValue(c, pending[c.id]),
    })))

  $effect(() => {
    if (!pendingList.length) return
    return app.guardEdits((proceed) => {
      confirmation = {
        title: 'Discard staged tuning?',
        message: 'These changes have not been applied to your GPU. Leave this page and discard them?',
        action: 'Discard and leave',
        onconfirm: proceed,
      }
    })
  })

  async function load(index: number) {
    loading = true
    error = ''
    try {
      controls = await api.gpuControls(index)
    } catch (e) {
      error = errorMessage(e)
    } finally {
      loading = false
    }
  }

  $effect(() => {
    if (app.ready) void load(app.selectedGpuIndex)
  })

  async function change(control: Control, value: Json) {
    if (control.requiresPrivilege) {
      const next = { ...pending, [control.id]: value }
      if (value === control.value) delete next[control.id]
      if (control.id === 'gpu.fanMode' && value !== 'manual') delete next['gpu.fanSpeed']
      pending = next
      return
    }

    const previous = controls
    controls = controls.map((c) => c.id === control.id ? { ...c, value } : c)
    try {
      await api.gpuSetControl(app.selectedGpuIndex, control.id, value)
      controls = await api.gpuControls(app.selectedGpuIndex)
    } catch (e) {
      controls = previous
      toasts.error(errorMessage(e))
    }
  }

  async function applyPending() {
    const edits = pendingList
    if (!edits.length) return
    applying = true
    let applied = 0
    try {
      for (const item of edits) {
        await api.gpuSetControl(app.selectedGpuIndex, item.id, item.value)
        applied++
      }
      toasts.success(`Applied ${applied} tuning change${applied === 1 ? '' : 's'}`)
    } catch (e) {
      toasts.error(`Applied ${applied} of ${edits.length}. ${errorMessage(e)}`)
    } finally {
      // Privileged writes are sequential. Only offer a retry for outstanding edits.
      pending = Object.fromEntries(edits.slice(applied).map((e) => [e.id, e.value]))
      applying = false
      review = false
      await load(app.selectedGpuIndex)
    }
  }

  function reset() {
    confirmation = {
      title: 'Restore GPU defaults?',
      message: `Reset the power, clock, fan and display controls for ${name} and discard any staged edits. You may be asked to authenticate.`,
      action: 'Restore defaults',
      onconfirm: async () => {
        try {
          controls = await api.gpuResetControls(app.selectedGpuIndex)
          pending = {}
          toasts.success('GPU defaults restored')
        } catch (e) {
          toasts.error(errorMessage(e))
          await load(app.selectedGpuIndex)
        }
      },
    }
  }
</script>

<div class="page-header">
  <div>
    <h1 class="page-title">GPU tuning</h1>
    <p class="page-subtitle">{name} · Locked controls require review and authentication.</p>
  </div>
  <button class="btn btn--secondary" disabled={loading || !controls.length} onclick={reset}>
    <RotateCcw size={14} />Restore defaults
  </button>
</div>
{#if latest}
  <dl class="live tabular" aria-label="Live GPU metrics">
    <div><dt>Temperature</dt><dd>{app.formatTemp(latest.temperatureC)}</dd></div>
    <div><dt>Power draw</dt><dd>{latest.powerDrawW != null ? `${Math.round(latest.powerDrawW)} W` : '—'}
      {#if latest.powerLimitW}<small> / {Math.round(latest.powerLimitW)} W</small>{/if}</dd></div>
    <div><dt>Core clock</dt><dd>{latest.clockGraphicsMhz != null ? `${latest.clockGraphicsMhz} MHz` : '—'}</dd></div>
    <div><dt>Memory clock</dt><dd>{latest.clockMemoryMhz != null ? `${latest.clockMemoryMhz} MHz` : '—'}</dd></div>
    <div><dt>Fan speed</dt><dd>{latest.fanSpeedPct.length ? latest.fanSpeedPct.map((f) => `${f}%`).join(' / ') : '—'}</dd></div>
  </dl>
{/if}

{#if loading}
  <div class="skel-panel"><Skeleton height="36px" /><Skeleton height="120px" /></div>
{:else if error}
  <div class="empty">
    <h2>GPU controls unavailable</h2>
    <p>{error}</p>
    <button class="btn btn--secondary" onclick={() => load(app.selectedGpuIndex)}>Try again</button>
  </div>
{:else}
  <ControlWorkspace controls={visible} domain="gpu" pendingValues={pending} onchange={change} />
{/if}

{#if pendingList.length > 0}
  <div class="apply-bar">
    <Lock size={15} />
    <div class="edits">
      <strong>{pendingList.length} staged {pendingList.length === 1 ? 'change' : 'changes'}</strong>
      <p class="caption">{pendingList.map((p) => `${p.label} ${p.to}`).join(' · ')}</p>
    </div>
    <button class="btn" onclick={() => (pending = {})}><X size={14} />Discard</button>
    <button class="btn btn--filled" onclick={() => (review = true)}><Check size={15} />Review & apply</button>
  </div>
{/if}

<ConfirmDialog bind:confirmation />
<Modal open={review} title="Review GPU tuning" busy={applying} onclose={() => (review = false)}>
  <p>These changes take effect immediately on {name}. Your system may ask for administrator authorization for each change.</p>
  <dl class="changes">
    {#each pendingList as item (item.id)}
      <div>
        <dt>{item.label}</dt>
        <dd><span class="faint">{item.from}</span><ArrowRight size={13} />{item.to}</dd>
      </div>
    {/each}
  </dl>

  {#snippet actions()}
    <button class="btn" disabled={applying} onclick={() => (review = false)}>Cancel</button>
    <button class="btn btn--filled" disabled={applying} onclick={applyPending}>
      <Lock size={14} />{applying ? 'Applying…' : 'Authenticate & apply'}
    </button>
  {/snippet}
</Modal>

<style>
  .live { display: grid; grid-template-columns: repeat(5, 1fr); border-block: 1px solid var(--hairline); padding: 14px 0; margin-bottom: 6px; }
  .live dt { color: var(--text-3); font-size: 12px; }
  .live dd { font-size: 16px; font-weight: 550; margin-top: 3px; letter-spacing: -.02em; }
  .live small { color: var(--text-3); font-size: 12px; font-weight: 460; }
  .apply-bar {
    display: flex; align-items: center; gap: 12px;
    position: sticky; z-index: 5; bottom: 0;
    margin: 12px calc(-1 * var(--gutter)) -32px;
    padding: 14px var(--gutter);
    background: var(--surface); border-top: 1px solid var(--edge);
  }
  .edits { flex: 1; min-width: 0; }
  .edits p { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .changes { margin-top: 15px; }
  .changes > div, .changes dd { display: flex; gap: 10px; align-items: center; }
  .changes > div { padding: 9px 0; justify-content: space-between; }
  .changes > div + div { border-top: 1px solid var(--hairline); }
  .changes dd { font-weight: 560; color: var(--accent); }
  @media (max-width: 1050px) { .live dd { font-size: 14px; } }
</style>
