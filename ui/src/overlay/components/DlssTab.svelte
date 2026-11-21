<script lang="ts">
  import { api, errorMessage } from '../../lib/api'
  import { GLOBAL_PROFILE_ID, type Control, type Game, type Json } from '../../lib/types'
  import ControlRow from './ControlRow.svelte'
  import OverlayIcon from './OverlayIcon.svelte'

  let {
    profileId,
    game,
    controls,
    loading = false,
    onControlsUpdated,
    onToast,
  }: {
    profileId: string
    game: Game | null
    controls: Control[]
    loading?: boolean
    onControlsUpdated: (controls: Control[]) => void
    onToast: (kind: 'error' | 'info' | 'success', msg: string) => void
  } = $props()

  let busyId = $state<string | null>(null)
  let resettingAll = $state(false)
  let showAdvanced = $state(false)

  const PRIMARY_GROUPS = [
    'Super Resolution',
    'Ray Reconstruction',
    'Frame Generation',
    'Latency & Frame pacing',
    'Libraries',
  ]

  let isGameProfile = $derived(profileId !== GLOBAL_PROFILE_ID)

  let primaryControls = $derived(
    controls.filter((c) => !c.advanced && PRIMARY_GROUPS.includes(c.group)),
  )

  let extraControls = $derived(
    controls.filter((c) => c.advanced || !PRIMARY_GROUPS.includes(c.group)),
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

  let overrideCount = $derived(
    isGameProfile ? controls.filter((c) => !c.inherited).length : 0,
  )

  let smoothMotionFgConflict = $derived.by(() => {
    const fg = controls.find((c) => c.id === 'dlss.fg.override')
    const sm = controls.find((c) => c.id === 'nv.smoothMotion')
    const fgOn = Boolean(fg && (fg.value === null ? fg.default : fg.value))
    const smOn = Boolean(sm && (sm.value === null ? sm.default : sm.value))
    return fgOn && smOn
  })

  async function updateControl(ctl: Control, value: Json) {
    busyId = ctl.id
    try {
      const updated = await api.profileSetControl(profileId, ctl.id, value)
      let next = controls.map((c) => (c.id === ctl.id ? (updated ?? { ...c, value, inherited: value === null }) : c))
      if (ctl.id === 'dlss.sr.mode' || ctl.id === 'dlss.sr.override') {
        const refreshed = await api.profileControls(profileId).catch(() => null)
        if (refreshed) next = refreshed
      }
      onControlsUpdated(next)
    } catch (e) {
      onToast('error', errorMessage(e))
    } finally {
      busyId = null
    }
  }

  async function resetAll() {
    resettingAll = true
    try {
      const fresh = await api.profileReset(profileId)
      onControlsUpdated(fresh)
      onToast('success', 'Profile overrides reset')
    } catch (e) {
      onToast('error', errorMessage(e))
    } finally {
      resettingAll = false
    }
  }
</script>

<div class="ov-tab-pane">
  <div class="ov-banner info">
    <OverlayIcon name="sparkles" size={14} class="ov-banner-ico" />
    <div class="ov-banner-body">
      <strong>Applies next launch</strong>
      <span>DLSS & driver overrides are read as environment variables when the game starts.</span>
    </div>
  </div>

  {#if isGameProfile && game && !game.launchWrapperInstalled}
    <div class="ov-banner subtle">
      <OverlayIcon name="info" size={13} class="ov-banner-ico" />
      <div class="ov-banner-body">
        <span>Steam launch wrapper isn't installed for this game yet — install it in the main NV Control app.</span>
      </div>
    </div>
  {/if}

  {#if smoothMotionFgConflict}
    <div class="ov-banner warn">
      <OverlayIcon name="alert-triangle" size={14} class="ov-banner-ico" />
      <div class="ov-banner-body">
        <strong>Conflict detected</strong>
        <span>Do not combine Smooth Motion with DLSS Frame Generation.</span>
      </div>
    </div>
  {/if}

  {#if isGameProfile && overrideCount > 0}
    <div class="ov-toolbar">
      <span class="ov-toolbar-count">{overrideCount} game override{overrideCount === 1 ? '' : 's'}</span>
      <button
        type="button"
        class="ov-mini-action ov-focusable"
        disabled={resettingAll}
        onclick={resetAll}
      >
        <OverlayIcon name="rotate-ccw" size={11} />
        <span>Reset to Global</span>
      </button>
    </div>
  {/if}

  {#if loading && controls.length === 0}
    <div class="ov-empty">
      <OverlayIcon name="loader" size={18} class="ov-spin" />
      <span>Loading DLSS profile…</span>
    </div>
  {:else}
    {#each primaryGroups as [groupName, items] (groupName)}
      <section class="ov-group">
        <h3 class="ov-group-title">{groupName}</h3>
        <div class="ov-group-list">
          {#each items as ctl (ctl.id)}
            <ControlRow
              control={ctl}
              showInheritedBadge={isGameProfile}
              busy={busyId === ctl.id}
              onChange={(val) => updateControl(ctl, val)}
              onReset={isGameProfile ? () => updateControl(ctl, null) : undefined}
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
            <OverlayIcon name="layers" size={13} />
            <span>Wrappers, Proton & Advanced ({extraControls.length})</span>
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
                      showInheritedBadge={isGameProfile}
                      busy={busyId === ctl.id}
                      onChange={(val) => updateControl(ctl, val)}
                      onReset={isGameProfile ? () => updateControl(ctl, null) : undefined}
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

  .ov-banner {
    display: flex;
    align-items: flex-start;
    gap: 8px;
    padding: 8px 10px;
    border-radius: 11px;
    font-size: 11px;
    line-height: 1.35;
    border: 1px solid var(--ov-border);
    background: var(--ov-surface-sunk);
  }

  .ov-banner.info {
    border-color: rgb(var(--accent-rgb) / 0.35);
    background: rgb(var(--accent-rgb) / 0.10);
  }

  .ov-banner.info :global(.ov-banner-ico) {
    color: var(--accent);
    flex-shrink: 0;
    margin-top: 1px;
  }

  .ov-banner.warn {
    border-color: rgb(255 181 71 / 0.45);
    background: rgb(255 181 71 / 0.12);
  }

  .ov-banner.warn :global(.ov-banner-ico) {
    color: var(--warning);
    flex-shrink: 0;
    margin-top: 1px;
  }

  .ov-banner.subtle :global(.ov-banner-ico) {
    color: var(--text-2);
    flex-shrink: 0;
    margin-top: 1px;
  }

  .ov-banner-body {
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

  .ov-toolbar {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 0 2px;
  }

  .ov-toolbar-count {
    font-size: 11px;
    color: var(--text-2);
    font-weight: 550;
  }

  .ov-mini-action {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    padding: 4px 8px;
    border-radius: 8px;
    border: 1px solid var(--ov-border);
    background: var(--ov-surface);
    color: var(--text);
    font-family: inherit;
    font-size: 10.5px;
    font-weight: 600;
    cursor: pointer;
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
    transition:
      background var(--dur-fast) var(--ease-out),
      color var(--dur-fast) var(--ease-out);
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
