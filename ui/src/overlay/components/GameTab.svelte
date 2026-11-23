<script lang="ts">
  import { api, errorMessage } from '../../lib/api'
  import { GLOBAL_PROFILE_ID, type Control, type Game, type Json } from '../../lib/types'
  import ControlRow from './ControlRow.svelte'
  import OverlayIcon from './OverlayIcon.svelte'

  let {
    profileId,
    game,
    controls,
    presets,
    loading = false,
    onControlsUpdated,
    onPickGame,
    onOpenMain,
    onToast,
  }: {
    profileId: string
    game: Game | null
    controls: Control[]
    presets: string[]
    loading?: boolean
    onControlsUpdated: (controls: Control[]) => void
    onPickGame: () => void
    onOpenMain: () => void
    onToast: (kind: 'error' | 'info' | 'success', msg: string) => void
  } = $props()

  let busyId = $state<string | null>(null)
  let applyingPreset = $state<string | null>(null)

  let isGlobal = $derived(profileId === GLOBAL_PROFILE_ID)

  let grouped = $derived.by(() => {
    const map = new Map<string, Control[]>()
    for (const c of controls) {
      if (!map.has(c.group)) map.set(c.group, [])
      map.get(c.group)!.push(c)
    }
    return Array.from(map.entries())
  })

  async function updateSetting(ctl: Control, value: Json) {
    busyId = ctl.id
    try {
      const updated = await api.gameSetSetting(profileId, ctl.id, value)
      const next = controls.map((c) => (c.id === ctl.id ? (updated ?? { ...c, value }) : c))
      onControlsUpdated(next)
    } catch (e) {
      onToast('error', errorMessage(e))
    } finally {
      busyId = null
    }
  }

  async function applyPreset(preset: string) {
    applyingPreset = preset
    try {
      const res = await api.gameApplyPreset(profileId, preset)
      if (res && res.length > 0) {
        onControlsUpdated(res)
      } else {
        const fresh = await api.gameSettings(profileId)
        onControlsUpdated(fresh)
      }
      onToast('success', `Applied "${preset}" preset`)
    } catch (e) {
      onToast('error', errorMessage(e))
    } finally {
      applyingPreset = null
    }
  }
</script>

<div class="ov-tab-pane">
  {#if isGlobal}
    <div class="ov-empty-card">
      <div class="empty">
        <div class="orb ov-orb"><OverlayIcon name="gamepad" size={22} /></div>
        <h4>No game selected</h4>
        <p>Select an installed game from the header to tweak its curated in-game settings and presets.</p>
        <button type="button" class="btn btn--filled btn--sm pressable ov-focusable" onclick={onPickGame}>
          Pick a game
        </button>
      </div>
    </div>
  {:else}
    <div class="banner tone-info ov-banner">
      <OverlayIcon name="rotate-ccw" size={14} class="ov-b-ico" />
      <div>
        <strong>Applies after restarting the game</strong>
        <p>Edits configuration files directly with automatic backups.</p>
      </div>
    </div>

    {#if loading && controls.length === 0}
      <div class="ov-empty">
        <OverlayIcon name="loader" size={18} class="ov-spin" />
        <span>Scanning game config files…</span>
      </div>
    {:else if controls.length === 0}
      <div class="ov-empty-card">
        <div class="empty">
          <div class="orb ov-orb"><OverlayIcon name="gamepad" size={22} /></div>
          <h4>No curated settings for {game?.name ?? 'this game'}</h4>
          <p>Inspect raw config files in the main NV Control window or configure DLSS overrides.</p>
          <button type="button" class="btn btn--filled btn--sm pressable ov-focusable" onclick={onOpenMain}>
            <OverlayIcon name="external-link" size={13} />
            <span>Open NV Control</span>
          </button>
        </div>
      </div>
    {:else}
      {#if presets.length > 0}
        <div class="ov-presets-card">
          <span class="ov-group-title">Presets</span>
          <div class="ov-presets-row">
            {#each presets as preset (preset)}
              <button
                type="button"
                class="btn btn--glass btn--sm pressable ov-preset-btn ov-focusable"
                disabled={applyingPreset !== null}
                onclick={() => applyPreset(preset)}
              >
                {#if applyingPreset === preset}
                  <OverlayIcon name="loader" size={11} class="ov-spin" />
                {/if}
                <span>{preset}</span>
              </button>
            {/each}
          </div>
        </div>
      {/if}

      {#each grouped as [groupName, items] (groupName)}
        <section class="ov-group">
          <h3 class="ov-group-title">{groupName}</h3>
          <div class="ov-group-list">
            {#each items as ctl (ctl.id)}
              <ControlRow
                control={ctl}
                busy={busyId === ctl.id}
                onChange={(val) => updateSetting(ctl, val)}
              />
            {/each}
          </div>
        </section>
      {/each}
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

  .ov-presets-card {
    padding: 8px 10px;
    border-radius: var(--r-md);
    background: var(--fill);
    box-shadow: inset 0 0 0 var(--stroke-w) var(--hairline);
    display: grid;
    gap: 6px;
  }

  .ov-presets-row {
    display: flex;
    flex-wrap: wrap;
    gap: 5px;
  }

  .ov-preset-btn {
    flex: 1;
    min-width: 60px;
    height: 28px;
    text-transform: capitalize;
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

  .ov-empty {
    padding: 28px 14px;
    display: grid;
    justify-items: center;
    gap: 8px;
    color: var(--text-2);
    font-size: var(--t-caption);
  }

  .ov-empty-card {
    padding: 16px 12px;
    border-radius: var(--r-lg);
    background: var(--fill);
    box-shadow: inset 0 0 0 var(--stroke-w) var(--hairline);
  }

  .ov-orb {
    width: 52px;
    height: 52px;
  }
</style>
