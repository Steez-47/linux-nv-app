<script lang="ts">
  import { api, errorMessage } from '../../lib/api'
  import type { Control, GpuInfo, Json } from '../../lib/types'
  import ControlRow from './ControlRow.svelte'
  import OverlayIcon from './OverlayIcon.svelte'

  let {
    gpu,
    controls,
    loading = false,
    onControlsUpdated,
    onToast,
  }: {
    gpu: GpuInfo | null
    controls: Control[]
    loading?: boolean
    onControlsUpdated: (controls: Control[]) => void
    onToast: (kind: 'error' | 'info' | 'success', msg: string) => void
  } = $props()

  let busyId = $state<string | null>(null)
  let resetting = $state(false)
  let showAdvanced = $state(false)

  const QUICK_IDS = new Set([
    'gpu.powerLimit',
    'gpu.powerMizer',
    'gpu.fanMode',
    'gpu.fanSpeed',
    'gpu.clockOffset',
    'gpu.memOffset',
  ])

  let primaryControls = $derived(
    controls.filter((c) => !c.advanced && (QUICK_IDS.has(c.id) || c.available)),
  )

  let extraControls = $derived(
    controls.filter((c) => c.advanced || (!QUICK_IDS.has(c.id) && !c.available)),
  )

  function groupControls(list: Control[]): [string, Control[]][] {
    const map = new Map<string, Control[]>()
    for (const c of list) {
      if (!map.has(c.group)) map.set(c.group, [])
      map.get(c.group)!.push(c)
    }
    return Array.from(map.entries())
  }

  let primaryGroups = $derived(groupControls(primaryControls))
  let extraGroups = $derived(groupControls(extraControls))

  async function updateControl(ctl: Control, value: Json) {
    busyId = ctl.id
    try {
      const updated = await api.gpuSetControl(0, ctl.id, value)
      let next = controls.map((c) => (c.id === ctl.id ? (updated ?? { ...c, value }) : c))
      if (ctl.id === 'gpu.fanMode') {
        const refreshed = await api.gpuControls(0).catch(() => null)
        if (refreshed) next = refreshed
      }
      onControlsUpdated(next)
    } catch (e) {
      onToast('error', errorMessage(e))
    } finally {
      busyId = null
    }
  }

  async function resetDefaults() {
    resetting = true
    try {
      const fresh = await api.gpuResetControls(0)
      onControlsUpdated(fresh)
      onToast('success', 'GPU controls reset to defaults')
    } catch (e) {
      onToast('error', errorMessage(e))
    } finally {
      resetting = false
    }
  }
</script>

<div class="ov-tab-pane">
  <div class="ov-banner live">
    <span class="ov-live-pulse"></span>
    <div class="ov-banner-body">
      <strong>Applies live{gpu ? ` · ${gpu.name.replace('NVIDIA GeForce ', '')}` : ''}</strong>
      <span>Changes take effect immediately. Locked controls prompt for authorization.</span>
    </div>
    <button
      type="button"
      class="ov-mini-action ov-focusable"
      disabled={resetting || controls.length === 0}
      onclick={resetDefaults}
      title="Reset GPU controls to default"
    >
      <OverlayIcon name="rotate-ccw" size={11} />
      <span>Reset</span>
    </button>
  </div>

  {#if loading && controls.length === 0}
    <div class="ov-empty">
      <OverlayIcon name="loader" size={18} class="ov-spin" />
      <span>Reading GPU controls…</span>
    </div>
  {:else}
    {#each primaryGroups as [groupName, items] (groupName)}
      <section class="ov-group">
        <h3 class="ov-group-title">{groupName}</h3>
        <div class="ov-group-list">
          {#each items as ctl (ctl.id)}
            <ControlRow
              control={ctl}
              busy={busyId === ctl.id}
              onChange={(val) => updateControl(ctl, val)}
            />
          {/each}
        </div>
      </section>
    {/each}

    {#if extraGroups.length > 0}
      <div class="ov-collapse-wrap">
        <button
          type="button"
          class="ov-collapse-btn ov-focusable"
          aria-expanded={showAdvanced}
          onclick={() => (showAdvanced = !showAdvanced)}
        >
          <span class="ov-collapse-left">
            <OverlayIcon name="cpu" size={13} />
            <span>Advanced & Session-limited ({extraControls.length})</span>
          </span>
          <span class="ov-collapse-chev" class:open={showAdvanced}>
            <OverlayIcon name="chevron-down" size={13} />
          </span>
        </button>

        {#if showAdvanced}
          <div class="ov-collapse-body">
            {#each extraGroups as [groupName, items] (groupName)}
              <section class="ov-group">
                <h3 class="ov-group-title">{groupName}</h3>
                <div class="ov-group-list">
                  {#each items as ctl (ctl.id)}
                    <ControlRow
                      control={ctl}
                      busy={busyId === ctl.id}
                      onChange={(val) => updateControl(ctl, val)}
                    />
                  {/each}
                </div>
              </section>
            {/each}
          </div>
        {/if}
      </div>
    {/if}
  {/if}
</div>

<style>
  .ov-tab-pane {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }

  .ov-banner.live {
    display: flex;
    align-items: center;
    gap: 9px;
    padding: 8px 10px;
    border-radius: 11px;
    font-size: 11px;
    line-height: 1.35;
    border: 1px solid rgb(87 214 141 / 0.35);
    background: rgb(87 214 141 / 0.10);
  }

  .ov-live-pulse {
    width: 8px;
    height: 8px;
    border-radius: 999px;
    background: var(--success);
    box-shadow: 0 0 8px var(--success);
    flex-shrink: 0;
  }

  .ov-banner-body {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    gap: 1px;
    color: var(--text-2);
  }

  .ov-banner-body strong {
    color: var(--text);
    font-size: 11.5px;
    font-weight: 650;
  }

  .ov-mini-action {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    padding: 5px 8px;
    border-radius: 8px;
    border: 1px solid var(--ov-border);
    background: var(--ov-surface);
    color: var(--text);
    font-family: inherit;
    font-size: 10.5px;
    font-weight: 600;
    cursor: pointer;
    flex-shrink: 0;
    transition: background var(--dur-fast) var(--ease-out);
  }

  .ov-mini-action:hover:not(:disabled) {
    background: var(--ov-surface-hover);
  }

  .ov-group {
    display: flex;
    flex-direction: column;
    gap: 5px;
  }

  .ov-group-title {
    margin: 2px 2px 0;
    font-size: 10px;
    font-weight: 700;
    letter-spacing: 0.06em;
    text-transform: uppercase;
    color: var(--text-3);
  }

  .ov-group-list {
    display: flex;
    flex-direction: column;
    gap: 5px;
  }

  .ov-collapse-wrap {
    margin-top: 2px;
    display: flex;
    flex-direction: column;
    gap: 8px;
  }

  .ov-collapse-btn {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 8px 10px;
    border-radius: 11px;
    border: 1px solid var(--ov-border);
    background: var(--ov-surface-sunk);
    color: var(--text-2);
    font-family: inherit;
    font-size: 11.5px;
    font-weight: 600;
    cursor: pointer;
  }

  .ov-collapse-btn:hover {
    background: var(--ov-surface);
    color: var(--text);
  }

  .ov-collapse-left {
    display: inline-flex;
    align-items: center;
    gap: 6px;
  }

  .ov-collapse-chev {
    display: inline-flex;
    transition: transform var(--dur-fast) var(--ease-out);
  }

  .ov-collapse-chev.open {
    transform: rotate(180deg);
  }

  .ov-collapse-body {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }

  .ov-empty {
    padding: 28px 14px;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 8px;
    color: var(--text-2);
    font-size: 12px;
  }
</style>
