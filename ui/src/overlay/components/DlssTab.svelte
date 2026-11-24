<script lang="ts">
  import { api, errorMessage } from '../../lib/api'
  import { GLOBAL_PROFILE_ID, type Control, type Game, type Json } from '../../lib/types'
  import ControlRow from './ControlRow.svelte'
  import OverlayIcon from './OverlayIcon.svelte'

  let {
    profileId,
    game,
    controls,
    inheritedValues = {},
    loading = false,
    onControlsUpdated,
    onToast,
  }: {
    profileId: string
    game: Game | null
    controls: Control[]
    inheritedValues?: Record<string, Json>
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
  let primaryControls = $derived(controls.filter((c) => !c.advanced && PRIMARY_GROUPS.includes(c.group)))
  let extraControls = $derived(controls.filter((c) => c.advanced || !PRIMARY_GROUPS.includes(c.group)))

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
  let overrideCount = $derived(isGameProfile ? controls.filter((c) => !c.inherited).length : 0)

  let smoothMotionFgConflict = $derived.by(() => {
    const fg = controls.find((c) => c.id === 'dlss.fg.override')
    const sm = controls.find((c) => c.id === 'nv.smoothMotion')
    const fgVal = fg ? (fg.value ?? inheritedValues[fg.id] ?? fg.default) : false
    const smVal = sm ? (sm.value ?? inheritedValues[sm.id] ?? sm.default) : false
    return Boolean(fgVal) && Boolean(smVal)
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
  <div class="banner tone-info ov-banner">
    <OverlayIcon name="sparkles" size={14} class="ov-b-ico" />
    <div>
      <strong>Applies next launch</strong>
      <p>DLSS & driver overrides are read as environment variables when the game starts.</p>
    </div>
  </div>

  {#if isGameProfile && game && !game.launchWrapperInstalled}
    <div class="banner tone-warn ov-banner">
      <OverlayIcon name="info" size={14} class="ov-b-ico" />
      <div>
        <p>Steam launch wrapper isn't installed yet — install it in the main NV Control app.</p>
      </div>
    </div>
  {/if}

  {#if smoothMotionFgConflict}
    <div class="banner tone-warn ov-banner">
      <OverlayIcon name="alert-triangle" size={14} class="ov-b-ico" />
      <div>
        <strong>Conflict detected</strong>
        <p>Do not combine Smooth Motion with DLSS Frame Generation.</p>
      </div>
    </div>
  {/if}

  {#if isGameProfile && overrideCount > 0}
    <div class="ov-toolbar">
      <span class="caption">{overrideCount} game override{overrideCount === 1 ? '' : 's'}</span>
      <button
        type="button"
        class="btn btn--glass btn--sm pressable ov-mini-btn ov-focusable"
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
              inheritedValue={inheritedValues[ctl.id]}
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
    display: grid;
    gap: 10px;
  }

  .ov-banner {
    padding: 8px 10px;
    gap: 8px;
  }

  .ov-banner strong {
    font-size: 11.5px;
  }

  .ov-banner p {
    font-size: 11px;
    line-height: 1.35;
  }

  .ov-banner :global(.ov-b-ico) {
    color: var(--tone);
    flex-shrink: 0;
    margin-top: 2px;
  }

  .ov-toolbar {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 0 2px;
  }

  .ov-mini-btn {
    height: 26px;
    padding: 0 9px;
    font-size: 11px;
  }

  .ov-group {
    display: grid;
    gap: 5px;
  }

  .ov-group-title {
    margin: 2px 2px 0;
    font-family: var(--font-body);
    font-size: 10.5px;
    font-weight: 600;
    letter-spacing: 0.05em;
    text-transform: uppercase;
    color: var(--text-3);
  }

  .ov-group-list {
    display: grid;
    gap: 5px;
  }

  .ov-collapse-wrap {
    display: grid;
    gap: 8px;
  }

  .ov-collapse-btn {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 8px 10px;
    border-radius: var(--r-md);
    background: var(--fill);
    box-shadow: inset 0 0 0 var(--stroke-w) var(--hairline);
    color: var(--text-2);
    font-size: var(--t-caption);
    font-weight: 600;
    transition: background-color var(--dur-1) var(--ease-out), color var(--dur-1) var(--ease-out);
  }

  .ov-collapse-btn:hover {
    background: var(--fill-2);
    color: var(--text-1);
  }

  .ov-collapse-left {
    display: inline-flex;
    align-items: center;
    gap: 6px;
  }

  .ov-collapse-chev {
    display: inline-flex;
    transition: transform var(--dur-2) var(--spring);
  }

  .ov-collapse-chev.open {
    transform: rotate(180deg);
  }

  .ov-collapse-body {
    display: grid;
    gap: 10px;
  }

  .ov-empty {
    padding: 28px 14px;
    display: grid;
    justify-items: center;
    gap: 8px;
    color: var(--text-2);
    font-size: var(--t-caption);
  }
</style>
