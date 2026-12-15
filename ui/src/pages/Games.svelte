<script lang="ts">
  import { ChevronRight, Gamepad2, LayoutGrid, List, RefreshCw, Search, X } from '@lucide/svelte'
  import { tick } from 'svelte'
  import GameCover from '../components/GameCover.svelte'
  import Select from '../components/Select.svelte'
  import Skeleton from '../components/Skeleton.svelte'
  import { app } from '../lib/stores/app.svelte'
  import { toasts } from '../lib/stores/toasts.svelte'
  import type { Game } from '../lib/types'
  import GameDetail from './GameDetail.svelte'

  const filters: { label: string; value: string; matches: (g: Game) => boolean }[] = [
    { label: 'All games', value: 'all', matches: () => true },
    { label: 'DLSS', value: 'dlss', matches: (g) => g.dlss.hasDlss },
    { label: 'Wrapped', value: 'wrapped', matches: (g) => g.launchWrapperInstalled },
    { label: 'Needs wrapper', value: 'unwrapped', matches: (g) => !g.launchWrapperInstalled },
    { label: 'Custom profile', value: 'profile', matches: (g) => g.hasProfile },
    { label: 'Proton', value: 'proton', matches: (g) => g.runtime.type === 'proton' },
    { label: 'Native Linux', value: 'native', matches: (g) => g.runtime.type === 'native' },
  ]
  const orderings = [
    { value: 'recent', label: 'Recently played' },
    { value: 'az', label: 'Name (A–Z)' },
    { value: 'size', label: 'Largest first' },
  ]
  let query = $state('')
  let filter = $state('all')
  let sort = $state('recent')
  let grid = $state(localStorage.getItem('nvctl.gameView') === 'grid')
  const games = $derived(app.games)
  const counts = $derived({
    dlss: games.filter((g) => g.dlss.hasDlss).length,
    wrapped: games.filter((g) => g.launchWrapperInstalled).length,
    custom: games.filter((g) => g.hasProfile).length,
  })
  const filtered = $derived.by(() => {
    const q = query.trim().toLocaleLowerCase()
    const matches = filters.find((f) => f.value === filter)!.matches
    return games.filter((g) => matches(g) && (g.name.toLocaleLowerCase().includes(q) || g.appId?.includes(q)))
      .sort((a, b) => {
        const order = sort === 'recent' ? (b.lastPlayed ?? 0) - (a.lastPlayed ?? 0)
          : sort === 'size' ? (b.sizeBytes ?? 0) - (a.sizeBytes ?? 0) : 0
        return order || a.name.localeCompare(b.name)
      })
  })

  function setGrid(next: boolean) {
    grid = next
    localStorage.setItem('nvctl.gameView', next ? 'grid' : 'list')
  }

  async function backToGames() {
    const id = app.route.gameId
    app.navigate('games')
    await tick()
    if (id) document.getElementById(id)?.focus()
  }

  async function rescan() {
    await app.loadLibrary(true)
    if (!app.libraryError) toasts.success(`Found ${games.length} game${games.length === 1 ? '' : 's'}`)
  }

  function formatSize(bytes: number | null) {
    if (!bytes) return ''
    return bytes >= 1e9 ? `${(bytes / 1e9).toFixed(1)} GB` : `${Math.round(bytes / 1e6)} MB`
  }

  function runtime(g: Game) {
    if (g.runtime.type === 'native') return 'Native Linux'
    if (g.runtime.type === 'proton') return (g.runtime.version || 'Proton').replace(/Proton\s*-\s*Experimental/i, 'Proton Exp.')
    if (g.runtime.type === 'wine') return g.runtime.version ?? 'Wine'
    return 'Unknown'
  }
</script>

{#if app.route.gameId}
  {#key app.route.gameId}
    <GameDetail gameId={app.route.gameId} onback={backToGames} />
  {/key}
{:else}
  <div class="page-header">
    <div>
      <h1 class="page-title">Game library</h1>
      <p class="page-subtitle tabular">
        {#if app.libraryLoading}
          Scanning your library…
        {:else}
          {games.length} installed · {counts.dlss} with DLSS · {counts.wrapped} wrapped · {counts.custom} custom {counts.custom === 1 ? 'profile' : 'profiles'}
        {/if}
      </p>
    </div>
    <button class="btn btn--secondary" disabled={app.libraryLoading} onclick={rescan}>
      <RefreshCw size={14} class={app.libraryLoading ? 'spin' : ''} />Rescan
    </button>
  </div>

  <div class="toolbar">
    <div class="search" class:has-value={!!query}>
      <Search size={15} />
      <input type="search" aria-label="Search games" placeholder="Search by game or Steam ID" bind:value={query}
        onkeydown={(e) => { if (e.key === 'Escape') query = '' }} />
      <button class="clear" aria-label="Clear search" onclick={() => (query = '')}><X size={13} /></button>
    </div>
    <Select options={filters} value={filter} ariaLabel="Filter games" onchange={(v) => (filter = v)} />
    <Select options={orderings} value={sort} ariaLabel="Sort games" onchange={(v) => (sort = v)} />
    <div class="switch-view" role="group" aria-label="View layout">
      <button class="icon-btn" aria-label="List view" title="List view" aria-pressed={!grid} onclick={() => setGrid(false)}><List size={16} /></button>
      <button class="icon-btn" aria-label="Grid view" title="Grid view" aria-pressed={grid} onclick={() => setGrid(true)}><LayoutGrid size={15} /></button>
    </div>
  </div>

  {#if app.libraryError}
    <p class="banner tone-warn">{app.libraryError}</p>
  {/if}
  {#if app.libraryLoading && !games.length}
    <div class="skel-panel">
      {#each Array(5) as _}<Skeleton height="55px" />{/each}
    </div>
  {:else if !filtered.length}
    <div class="empty">
      <div class="orb"><Gamepad2 size={30} /></div>
      {#if games.length}
        <h2>No games match these filters</h2>
        <button class="btn btn--secondary" onclick={() => { query = ''; filter = 'all' }}>Clear filters</button>
      {:else}
        <h2>No installed games found</h2>
        <p>Install a game with Steam, Heroic or Lutris, then rescan your library.</p>
      {/if}
    </div>
  {:else}
    <div class="library" class:grid aria-label="Installed games" role="group">
      {#if !grid}
        <div class="columns" aria-hidden="true">
          <span>Game</span><span>Runtime</span><span>DLSS</span><span>Profile</span><span>Wrapper</span>
        </div>
      {/if}
      {#each filtered as g (g.id)}
        {@const running = app.activeGame?.gameId === g.id}
        <button id={g.id} class="game columns" onclick={() => app.openGame(g.id)}>
          <span class="identity">
            <span class="art"><GameCover game={g} /></span>
            <span class="meta">
              <b title={g.name}>{g.name}</b>
              <span class="sub">
                {#if running}<span class="running">Running</span>{/if}
                {#if grid}
                  {runtime(g)}
                {:else}
                  <span class="source">{g.source}</span>{g.appId ? ` ${g.appId}` : ''}
                {/if}
                {#if g.sizeBytes} · {formatSize(g.sizeBytes)}{/if}
              </span>
            </span>
          </span>
          {#if !grid}
            <span class="runtime" title={runtime(g)}>{runtime(g)}</span>
            <span class="tabular">{g.dlss.hasDlss ? g.dlss.ngxUpdaterSrVersion ?? g.dlss.srVersion ?? 'Detected' : '—'}</span>
            <span class:custom={g.hasProfile}>{g.hasProfile ? 'Custom' : 'Global'}</span>
            <span class:installed={g.launchWrapperInstalled}>{g.launchWrapperInstalled ? 'Installed' : 'Not installed'}</span>
            <ChevronRight size={15} />
          {/if}
        </button>
      {/each}
    </div>
  {/if}
{/if}

<style>
  .toolbar { --select-width: 162px; display: flex; gap: 9px; align-items: center; margin-bottom: 18px; }
  .search { flex: 1; min-width: 0; margin-right: auto; max-width: 410px; }
  .switch-view { display: flex; padding: 2px; gap: 2px; border: 1px solid var(--hairline); border-radius: 6px; }
  .switch-view button { height: 28px; width: 31px; border-radius: 4px; }
  .switch-view [aria-pressed="true"] { color: var(--text-1); background: var(--fill-2); }
  .columns {
    display: grid; grid-template-columns: minmax(0, 2.35fr) 1fr .8fr .7fr .87fr 16px;
    align-items: center; column-gap: 14px; min-height: 38px; font-size: 12px; color: var(--text-3);
    border-bottom: 1px solid var(--hairline); font-weight: 510;
  }
  .game {
    text-align: left; color: var(--text-2); width: 100%; padding: 12px 0; font-weight: 440; font-size: 12.5px;
  }
  .game:last-child { border-color: transparent; }
  .library:not(.grid) .game:hover { background: var(--fill); box-shadow: 10px 0 var(--fill), -10px 0 var(--fill); }
  .identity { display: flex; align-items: center; gap: 14px; min-width: 0; }
  .art { width: 40px; height: 55px; flex: none; border-radius: 4px; }
  .meta { min-width: 0; display: grid; gap: 4px; }
  .meta b { font-size: 13.5px; letter-spacing: -.01em; color: var(--text-1); font-weight: 550; }
  .runtime, .meta b, .sub { overflow: hidden; white-space: nowrap; text-overflow: ellipsis; }
  .source { text-transform: capitalize; }
  .sub { color: var(--text-3); font-size: 11.5px; font-variant-numeric: tabular-nums; }
  .running { color: var(--success); margin-right: 7px; }
  .custom { color: var(--accent); }
  .installed { color: var(--success); }
  .game :global(svg) { color: var(--text-3); }
  .game:hover :global(svg) { color: var(--text-1); }
  .grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(156px, 1fr));
    gap: 25px 17px;
  }
  .grid .game { display: block; border: 0; padding: 0; }
  .grid .identity { display: grid; grid-template-columns: minmax(0, 1fr); gap: 10px; }
  .grid .art { width: 100%; height: auto; aspect-ratio: 2 / 3; border-radius: 6px; font-size: 28px; }
  .grid .game:hover .art { outline: 2px solid var(--accent); outline-offset: 2px; }
  .grid .meta { gap: 3px; }
  @media (max-width: 1050px) {
    .columns { column-gap: 9px; grid-template-columns: minmax(0, 2.25fr) 1fr .8fr .65fr .87fr 14px; }
    .toolbar { --select-width: 151px; }
    .identity { gap: 10px; }
    .game { font-size: 12px; }
  }
</style>
