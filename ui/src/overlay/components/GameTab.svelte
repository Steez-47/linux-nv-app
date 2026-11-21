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
      const next = controls.map((c) =>
        c.id === ctl.id ? (updated ?? { ...c, value }) : c,
      )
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
      <div class="ov-empty-ico">
        <OverlayIcon name="gamepad" size={22} />
      </div>
      <h4>No game selected</h4>
      <p>Select an installed game from the header to tweak its curated in-game settings and presets.</p>
      <button type="button" class="ov-cta-btn ov-focusable" onclick={onPickGame}>
        Pick a game
      </button>
    </div>
  {:else}
    <div class="ov-banner info">
      <OverlayIcon name="rotate-ccw" size={14} class="ov-banner-ico" />
      <div class="ov-banner-body">
        <strong>Applies after restarting the game</strong>
        <span>Edits the game's configuration files directly (backed up automatically).</span>
      </div>
    </div>

    {#if loading && controls.length === 0}
      <div class="ov-empty">
        <OverlayIcon name="loader" size={18} class="ov-spin" />
        <span>Scanning game config files…</span>
      </div>
    {:else if controls.length === 0}
      <div class="ov-empty-card">
        <div class="ov-empty-ico">
          <OverlayIcon name="gamepad" size={22} />
        </div>
        <h4>No curated settings for {game?.name ?? 'this game'}</h4>
        <p>
          This title doesn't have a curated preset map yet. You can still inspect raw config files in the main NV Control window or configure DLSS overrides.
        </p>
        <button type="button" class="ov-cta-btn ov-focusable" onclick={onOpenMain}>
          <OverlayIcon name="external-link" size={13} />
          <span>Open NV Control</span>
        </button>
      </div>
    {:else}
      {#if presets.length > 0}
        <div class="ov-presets-card">
          <span class="ov-presets-label">Presets</span>
          <div class="ov-presets-row">
            {#each presets as preset (preset)}
              <button
                type="button"
                class="ov-preset-chip ov-focusable"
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
    border: 1px solid rgb(90 169 255 / 0.35);
    background: rgb(90 169 255 / 0.10);
  }

  .ov-banner :global(.ov-banner-ico) {
    color: var(--info);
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

  .ov-presets-card {
    padding: 8px 10px;
    border-radius: 12px;
    background: var(--ov-surface);
    border: 1px solid var(--ov-border);
    display: flex;
    flex-direction: column;
    gap: 6px;
  }

  .ov-presets-label {
    font-size: 10px;
    font-weight: 700;
    letter-spacing: 0.06em;
    text-transform: uppercase;
    color: var(--text-3);
  }

  .ov-presets-row {
    display: flex;
    flex-wrap: wrap;
    gap: 5px;
  }

  .ov-preset-chip {
    flex: 1;
    min-width: 60px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: 4px;
    padding: 5px 8px;
    border-radius: 8px;
    border: 1px solid var(--ov-border);
    background: var(--ov-surface-sunk);
    color: var(--text);
    font-family: inherit;
    font-size: 11px;
    font-weight: 600;
    text-transform: capitalize;
    cursor: pointer;
    transition:
      background var(--dur-fast) var(--ease-out),
      border-color var(--dur-fast) var(--ease-out),
      transform var(--dur-fast) var(--ease-spring);
  }

  .ov-preset-chip:hover:not(:disabled) {
    background: rgb(var(--accent-rgb) / 0.18);
    border-color: rgb(var(--accent-rgb) / 0.48);
  }

  .ov-preset-chip:active:not(:disabled) {
    transform: scale(0.95);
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

  .ov-empty {
    padding: 28px 14px;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 8px;
    color: var(--text-2);
    font-size: 12px;
  }

  .ov-empty-card {
    padding: 24px 16px;
    border-radius: 14px;
    background: var(--ov-surface);
    border: 1px solid var(--ov-border);
    text-align: center;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 8px;
  }

  .ov-empty-ico {
    width: 44px;
    height: 44px;
    border-radius: 13px;
    display: grid;
    place-items: center;
    background: rgb(var(--accent-rgb) / 0.14);
    border: 1px solid rgb(var(--accent-rgb) / 0.35);
    color: var(--accent);
    margin-bottom: 2px;
  }

  .ov-empty-card h4 {
    margin: 0;
    font-size: 13.5px;
    font-weight: 650;
    color: var(--text);
  }

  .ov-empty-card p {
    margin: 0;
    font-size: 11.5px;
    line-height: 1.45;
    color: var(--text-2);
    max-width: 290px;
  }

  .ov-cta-btn {
    margin-top: 6px;
    display: inline-flex;
    align-items: center;
    gap: 6px;
    padding: 7px 14px;
    border-radius: 10px;
    border: 1px solid rgb(var(--accent-rgb) / 0.6);
    background: rgb(var(--accent-rgb) / 0.22);
    color: var(--text);
    font-family: inherit;
    font-size: 12px;
    font-weight: 600;
    cursor: pointer;
    transition:
      background var(--dur-fast) var(--ease-out),
      transform var(--dur-fast) var(--ease-spring);
  }

  .ov-cta-btn:hover {
    background: rgb(var(--accent-rgb) / 0.34);
  }

  .ov-cta-btn:active {
    transform: scale(0.96);
  }
</style>
