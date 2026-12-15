<script lang="ts">
  import { AlertTriangle, ArrowLeft, CheckCircle2, ChevronRight, RotateCcw, Terminal } from '@lucide/svelte'
  import { onMount, untrack, type ComponentProps } from 'svelte'
  import ConfirmDialog from '../components/ConfirmDialog.svelte'
  import ControlWorkspace from '../components/ControlWorkspace.svelte'
  import GameCover from '../components/GameCover.svelte'
  import Skeleton from '../components/Skeleton.svelte'
  import GameLibraries from '../components/game/GameLibraries.svelte'
  import GameSettings from '../components/game/GameSettings.svelte'
  import LaunchOptions from '../components/game/LaunchOptions.svelte'
  import { api, errorMessage } from '../lib/api'
  import { app } from '../lib/stores/app.svelte'
  import { useProfile } from '../lib/stores/profile.svelte'
  import type { Game } from '../lib/types'

  let { gameId, onback }: { gameId: string; onback: () => void } = $props()

  const tabs = [
    { id: 'profile', label: 'Profile & DLSS' },
    { id: 'libraries', label: 'DLSS libraries' },
    { id: 'settings', label: 'Game settings' },
    { id: 'launch', label: 'Launch options' },
  ]

  // Games keys this component by ID. Each game gets independent drafts and filters.
  const profile = useProfile(untrack(() => gameId))
  let fetched = $state<Game | null>(null)
  let error = $state('')
  let tab = $state('profile')
  let settingsOpened = $state(false)
  let librariesOpened = $state(false)
  let confirmation = $state<ComponentProps<typeof ConfirmDialog>['confirmation']>(null)

  const game = $derived(app.games.find((g) => g.id === gameId) ?? fetched)
  const runtime = $derived(game?.runtime)
  const overrides = $derived(profile.controls.filter((c) => !c.inherited).length)
  const dlss = $derived(game?.dlss.ngxUpdaterSrVersion ?? game?.dlss.srVersion)

  async function loadGame() {
    error = ''
    try {
      fetched = await api.gameGet(gameId)
      app.updateGame(fetched)
    } catch (e) {
      error = errorMessage(e)
    }
  }

  onMount(loadGame)

  function reset() {
    confirmation = {
      title: 'Remove game overrides?',
      message: `${game?.name} will inherit all settings from the global profile. Game files and launch options stay unchanged.`,
      action: 'Use global profile',
      onconfirm: profile.reset,
    }
  }
</script>

<button class="back" onclick={onback}><ArrowLeft size={14} />All games</button>

{#if !game}
  {#if error}
    <div class="empty"><p>{error}</p><button class="btn btn--secondary" onclick={loadGame}>Try again</button></div>
  {:else}
    <div class="skel-panel"><Skeleton width="260px" height="24px" /><Skeleton height="88px" /></div>
  {/if}
{:else}
  <header>
    <div class="art"><GameCover {game} /></div>
    <div class="identity">
      <h1 class="page-title selectable">{game.name}</h1>
      <p class="subtitle">
        <span class="source">{game.source}</span>{game.appId ? ` ${game.appId}` : ''} ·
        {runtime?.type === 'native' ? 'Native Linux' : runtime?.type === 'proton' ? (runtime.version ?? 'Proton')
          : runtime?.type === 'wine' ? (runtime.version ?? 'Wine') : 'Unknown runtime'}
        {#if dlss} · DLSS {dlss}{/if}
      </p>
      <p class="path mono selectable" title={game.installDir}>{game.installDir}</p>
    </div>
    {#if game.launchWrapperInstalled}
      <button class="wrapped" onclick={() => (tab = 'launch')}><CheckCircle2 size={14} />Wrapper installed</button>
    {:else if tab !== 'launch'}
      <button class="btn btn--secondary btn--sm" onclick={() => (tab = 'launch')}>
        <Terminal size={14} />Launch setup
      </button>
    {/if}
  </header>

  <nav class="tabs" aria-label="Game sections">
    {#each tabs as item}
      <button aria-pressed={tab === item.id} onclick={() => {
        tab = item.id
        if (tab === 'settings') settingsOpened = true
        if (tab === 'libraries') librariesOpened = true
      }}>{item.label}
        {#if item.id === 'profile' && overrides}<small>{overrides}</small>{/if}
      </button>
    {/each}
  </nav>

  {#if tab === 'profile'}
    {#if profile.loading}
      <div class="skel-panel"><Skeleton height="36px" /><Skeleton height="120px" /></div>
    {:else if profile.error}
      <div class="empty">
        <p>{profile.error}</p>
        <button class="btn btn--secondary" onclick={profile.refresh}>Try again</button>
      </div>
    {:else}
      <div class="profile-summary">
        <span>
          {#if !game.launchWrapperInstalled}
            <button class="setup" onclick={() => (tab = 'launch')}>
              <AlertTriangle size={14} />Set up the wrapper to apply this profile <ChevronRight size={13} />
            </button>
          {:else if overrides}
            {overrides} game {overrides === 1 ? 'override' : 'overrides'} · Other settings follow the global profile.
          {:else}
            Changes override global settings for this game on its next launch.
          {/if}
        </span>
        {#if overrides}
          <button class="btn btn--sm" onclick={reset} disabled={profile.saving}><RotateCcw size={13} />Reset to global</button>
        {/if}
      </div>
      {#if profile.conflict}
        <div class="banner tone-warn">
          <AlertTriangle size={16} />
          <p>Turn off either Smooth Motion or DLSS Frame Generation to prevent uneven frame pacing.</p>
        </div>
      {/if}
      <ControlWorkspace controls={profile.controls} domain="profile" inheritable inheritedValues={profile.inherited}
        onchange={profile.change} onresetInherit={(c) => profile.change(c, null)} />
    {/if}
  {/if}

  {#if librariesOpened}
    <div hidden={tab !== 'libraries'}><GameLibraries {game} /></div>
  {/if}
  {#if settingsOpened}
    <div hidden={tab !== 'settings'}><GameSettings {gameId} /></div>
  {/if}
  {#if tab === 'launch'}
    <LaunchOptions {game} preview={profile.preview} />
  {/if}
  <ConfirmDialog bind:confirmation />
{/if}

<style>
  .back, .wrapped, .setup {
    display: inline-flex; align-items: center; gap: 6px; font-size: 12px; color: var(--text-2); font-weight: 490;
  }
  .back { margin: 14px 0; min-height: 25px; }
  .back:hover, .wrapped:hover, .setup:hover { color: var(--text-1); }
  header { display: flex; align-items: center; gap: 18px; padding-bottom: 10px; }
  .art { flex: none; width: 60px; height: 85px; border-radius: 5px; }
  .identity { flex: 1; min-width: 0; }
  h1 { overflow-wrap: anywhere; }
  .subtitle { font-size: 12.5px; color: var(--text-2); margin-top: 5px; }
  .source { text-transform: capitalize; }
  .path { font-size: 11px; color: var(--text-3); margin-top: 4px; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .wrapped { color: var(--success); min-height: 32px; }
  .tabs { gap: 28px; }
  .profile-summary {
    padding-top: 12px; min-height: 43px; color: var(--text-2);
    display: flex; align-items: center; justify-content: space-between; gap: 10px; font-size: 12.5px;
  }
  .setup { color: var(--warning); min-height: 31px; }
  @media (max-height: 675px) {
    .back { margin: 8px 0; }
    .art { width: 50px; height: 72px; }
  }
</style>
