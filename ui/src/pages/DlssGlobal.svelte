<script lang="ts">
  import { AlertTriangle, ArrowUpRight, ChevronRight, ListFilter, RotateCcw, Terminal } from '@lucide/svelte'
  import type { ComponentProps } from 'svelte'
  import ConfirmDialog from '../components/ConfirmDialog.svelte'
  import ControlWorkspace from '../components/ControlWorkspace.svelte'
  import LaunchEnvironment from '../components/LaunchEnvironment.svelte'
  import Modal from '../components/Modal.svelte'
  import Skeleton from '../components/Skeleton.svelte'
  import { formatControlValue } from '../lib/controlCatalog'
  import { app } from '../lib/stores/app.svelte'
  import { useProfile } from '../lib/stores/profile.svelte'
  import { GLOBAL_PROFILE_ID, type Json } from '../lib/types'

  const presets: { label: string; description: string; settings: Record<string, Json> }[] = [
    {
      label: 'Latest DLSS model',
      description: 'Use the latest Super Resolution model with automatic updates, Reflex and GameMode.',
      settings: {
        'dlss.sr.override': true, 'dlss.sr.preset': 'render_preset_latest',
        'dlss.ngxUpdater': true, 'nv.reflex': true, 'wrap.gamemode': true,
      },
    },
    {
      label: 'Low latency',
      description: 'Enable Reflex and GameMode and leave upscaling and frame generation to each game.',
      settings: {
        'dlss.sr.override': false, 'dlss.fg.override': false, 'nv.smoothMotion': false,
        'nv.reflex': true, 'wrap.gamemode': true,
      },
    },
  ]
  const profile = useProfile(GLOBAL_PROFILE_ID)
  const controls = $derived(profile.controls)
  const preview = $derived(profile.preview)
  const busy = $derived(profile.saving)
  let showPresets = $state(false)
  let showEnv = $state(false)
  let preset = $state(0)
  let confirmation = $state<ComponentProps<typeof ConfirmDialog>['confirmation']>(null)
  const wrapped = $derived(app.games.filter((game) => game.launchWrapperInstalled).length)
  const changes = $derived(controls.filter((c) => c.id in presets[preset].settings))
  const edits = $derived(changes.filter((c) => c.available && c.value !== presets[preset].settings[c.id]))

  async function applyPreset() {
    const { settings, label } = presets[preset]
    await profile.applyPreset(edits.map((c) => [c.id, settings[c.id]]), label)
    showPresets = false
  }

  function reset() {
    confirmation = {
      title: 'Reset global profile?',
      message: 'Restore the default launch settings for all wrapped games. Individual game overrides will stay in place.',
      action: 'Reset profile',
      onconfirm: profile.reset,
    }
  }
</script>

<div class="page-header">
  <div>
    <h1 class="page-title">Global profile</h1>
    <p class="page-subtitle">
      {#if wrapped}
        Changes apply on the next launch of
        <button class="link" onclick={() => app.navigate('games')}>
          {wrapped} wrapped {wrapped === 1 ? 'game' : 'games'} <ArrowUpRight size={13} />
        </button>
      {:else}
        <button class="link" onclick={() => app.navigate('games')}>Set up a game’s launch wrapper <ArrowUpRight size={13} /></button>
        to use these settings.
      {/if}
    </p>
  </div>
  <div class="row">
    <button class="btn btn--secondary" disabled={!controls.length || busy} onclick={() => (showPresets = true)}>
      <ListFilter size={15} />Presets
    </button>
    <button class="btn btn--secondary" disabled={!preview || busy} onclick={() => (showEnv = true)}>
      <Terminal size={15} />Launch preview
    </button>
    <button class="icon-btn" aria-label="Reset global profile" title="Reset global profile" disabled={!controls.length || busy} onclick={reset}>
      <RotateCcw size={16} />
    </button>
  </div>
</div>

{#if profile.conflict}
  <div class="banner tone-warn"><AlertTriangle size={16} />
    <div><strong>Frame generation conflict</strong>
      <p>Turn off either Smooth Motion or DLSS Frame Generation to prevent uneven frame pacing.</p>
    </div>
  </div>
{/if}

{#if profile.loading}
  <div class="skel-panel"><Skeleton height="36px"/><Skeleton height="120px"/></div>
{:else if profile.error}
  <div class="empty"><p>{profile.error}</p><button class="btn btn--secondary" onclick={profile.refresh}>Try again</button></div>
{:else}
  <ControlWorkspace {controls} domain="profile" onchange={profile.change} />
{/if}

<ConfirmDialog bind:confirmation />
<Modal open={showPresets} title="Profile presets" busy={busy} onclose={() => (showPresets = false)}>
  <div class="presets">
    {#each presets as p, i}
      <button aria-pressed={i === preset} onclick={() => (preset = i)} disabled={busy}>{p.label}</button>
    {/each}
  </div>
  <p class="caption">{presets[preset].description}</p>
  <dl>
    {#each changes as c}
      <div>
        <dt>{c.label}</dt>
        <dd>{#if c.available && c.value === presets[preset].settings[c.id]}
          <span>{formatControlValue(c, c.value)}</span>
        {:else if c.available}
          <span>{formatControlValue(c, c.value)}</span><ChevronRight size={12} />
          {formatControlValue(c, presets[preset].settings[c.id])}
        {:else}
          <span>Unavailable · skipped</span>
        {/if}</dd>
      </div>
    {/each}
  </dl>
  {#snippet actions()}
    <button class="btn" disabled={busy} onclick={() => (showPresets = false)}>Cancel</button>
    <button class="btn btn--filled" disabled={busy || !edits.length} onclick={applyPreset}>{busy ? 'Applying…' : edits.length ? 'Apply preset' : 'Already applied'}</button>
  {/snippet}
</Modal>
<Modal open={showEnv} title="Launch preview" wide onclose={() => (showEnv = false)}>
  {#if preview}
    <div class="preview">
      <p class="caption">These values apply to games launched with <code>nv-control-run %command%</code>. Game overrides take priority.</p>
      <LaunchEnvironment {preview} />
    </div>
  {/if}
</Modal>

<style>
  .page-header { padding-bottom: 12px; }
  .link { color: var(--accent); display: inline-flex; gap: 3px; align-items: center; }
  .link:hover { text-decoration: underline; }
  .presets { display: flex; gap: 20px; border-bottom: 1px solid var(--hairline); margin-bottom: 15px; }
  .presets button { font-size: 14px; padding: 0 0 9px; font-weight: 570; color: var(--text-2); }
  .presets button[aria-pressed="true"] { color: var(--accent); border-bottom: 2px solid currentColor; }
  dl { margin-top: 14px; }
  dl > div { display: flex; justify-content: space-between; gap: 12px; padding: 10px 0; }
  dl > div + div { border-top: 1px solid var(--hairline); }
  dd { display: flex; gap: 5px; align-items: center; font-weight: 530; text-align: right; }
  dd span { color: var(--text-3); font-weight: 410; }
  .preview { padding: 18px 22px; }
</style>
