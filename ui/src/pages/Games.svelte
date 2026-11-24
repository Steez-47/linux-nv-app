<script lang="ts">
  import {
    Check,
    Gamepad2,
    LayoutGrid,
    List,
    RefreshCw,
    Search,
    Sparkles,
    Terminal,
    X,
  } from '@lucide/svelte'
  import { onMount } from 'svelte'
  import Skeleton from '../components/Skeleton.svelte'
  import { api, errorMessage, imageSrc } from '../lib/api'
  import { app } from '../lib/stores/app.svelte'
  import { toasts } from '../lib/stores/toasts.svelte'
  import type { Game } from '../lib/types'
  import GameDetail from './GameDetail.svelte'

  type FilterKey = 'all' | 'dlss' | 'wrapped' | 'unwrapped' | 'profile' | 'proton' | 'native'
  type ViewMode = 'grid' | 'list'

  let games = $state<Game[]>([])
  let loading = $state(true)
  let refreshing = $state(false)
  let query = $state('')
  let filter = $state<FilterKey>('all')
  let view = $state<ViewMode>('grid')
  let failedImages = $state<Record<string, boolean>>({})

  const FILTERS: { key: FilterKey; label: string }[] = [
    { key: 'all', label: 'All' },
    { key: 'dlss', label: 'DLSS' },
    { key: 'wrapped', label: 'Wrapped' },
    { key: 'unwrapped', label: 'Needs wrapper' },
    { key: 'profile', label: 'Custom profile' },
    { key: 'proton', label: 'Proton' },
    { key: 'native', label: 'Native' },
  ]

  async function loadGames(refresh = false) {
    if (refresh) refreshing = true
    else loading = true
    try {
      games = await api.gamesList(refresh)
      app.gamesCount = games.length
      if (refresh) toasts.success(`Library refreshed (${games.length} games)`)
    } catch (e) {
      toasts.error(errorMessage(e))
    } finally {
      loading = false
      refreshing = false
    }
  }

  onMount(() => {
    loadGames(false)
  })

  const stats = $derived({
    total: games.length,
    dlss: games.filter((g) => g.dlss.hasDlss).length,
    wrapped: games.filter((g) => g.launchWrapperInstalled).length,
    custom: games.filter((g) => g.hasProfile).length,
  })

  const filtered = $derived.by(() => {
    const q = query.trim().toLowerCase()
    return games.filter((g) => {
      if (q && !g.name.toLowerCase().includes(q) && !(g.appId ?? '').includes(q)) return false
      if (filter === 'dlss' && !g.dlss.hasDlss) return false
      if (filter === 'wrapped' && !g.launchWrapperInstalled) return false
      if (filter === 'unwrapped' && g.launchWrapperInstalled) return false
      if (filter === 'profile' && !g.hasProfile) return false
      if (filter === 'proton' && g.runtime.type !== 'proton') return false
      if (filter === 'native' && g.runtime.type !== 'native') return false
      return true
    })
  })

  function initials(name: string): string {
    const words = name.split(/\s+/).filter(Boolean)
    if (words.length === 1) return words[0].slice(0, 2).toUpperCase()
    return (words[0][0] + words[1][0]).toUpperCase()
  }

  function formatSize(bytes: number | null): string {
    if (!bytes) return ''
    const gb = bytes / 1e9
    return gb >= 1 ? `${gb.toFixed(1)} GB` : `${Math.round(bytes / 1e6)} MB`
  }

  function runtimeLabel(g: Game): string {
    if (g.runtime.type === 'native') return 'Native'
    if (g.runtime.type === 'proton') {
      const v = g.runtime.version ?? 'Proton'
      return v.replace(/Proton\s*-\s*Experimental/i, 'Proton Exp.')
    }
    if (g.runtime.type === 'wine') return g.runtime.version ?? 'Wine'
    return 'Unknown'
  }

  function dlssVersion(g: Game): string | null {
    if (!g.dlss.hasDlss) return null
    const ver = g.dlss.ngxUpdaterSrVersion ?? g.dlss.srVersion
    return ver ? `DLSS ${ver.split('.').slice(0, 2).join('.')}` : 'DLSS'
  }

  function isRunning(g: Game): boolean {
    return Boolean(app.activeGame?.gameId && app.activeGame.gameId === g.id)
  }

  function handleGameUpdated(updated: Game) {
    games = games.map((g) => (g.id === updated.id ? updated : g))
  }
</script>

{#if app.route.gameId}
  <GameDetail
    gameId={app.route.gameId}
    onback={() => app.navigate('games')}
    onupdated={handleGameUpdated}
  />
{:else}
  <div class="games-page page-enter">
    <div class="page-header">
      <div>
        <h1 class="page-title">Games Library</h1>
        <p class="page-subtitle">
          Pick any title to customize DLSS overrides, swap DLL versions, edit in-game config files, or install the Steam launch wrapper.
        </p>
      </div>

      <div class="row">
        <div class="view-toggle" role="group" aria-label="View layout">
          <button
            type="button"
            class="icon-btn icon-btn--sm pressable"
            aria-pressed={view === 'grid'}
            aria-label="Grid view"
            title="Poster grid"
            onclick={() => (view = 'grid')}
          >
            <LayoutGrid size={15} />
          </button>
          <button
            type="button"
            class="icon-btn icon-btn--sm pressable"
            aria-pressed={view === 'list'}
            aria-label="List view"
            title="Detailed list"
            onclick={() => (view = 'list')}
          >
            <List size={15} />
          </button>
        </div>

        <button
          type="button"
          class="btn btn--glass btn--sm pressable"
          disabled={refreshing}
          onclick={() => loadGames(true)}
        >
          <RefreshCw size={14} class={refreshing ? 'spin' : ''} />
          <span>{refreshing ? 'Scanning…' : 'Rescan'}</span>
        </button>
      </div>
    </div>

    <!-- Library Status Summary Strip -->
    {#if !loading && games.length > 0}
      <div class="glass stats-strip">
        <div class="st-item">
          <span class="st-num mono">{stats.total}</span>
          <span class="st-lbl">Detected games</span>
        </div>
        <div class="st-item">
          <span class="st-num mono">{stats.dlss}</span>
          <span class="st-lbl">DLSS-capable</span>
        </div>
        <div class="st-item">
          <span class="st-num mono" class:st-good={stats.wrapped > 0}>{stats.wrapped}</span>
          <span class="st-lbl">Wrapped & ready</span>
        </div>
        <div class="st-item">
          <span class="st-num mono">{stats.custom}</span>
          <span class="st-lbl">Custom profiles</span>
        </div>
      </div>
    {/if}

    <div class="toolbar">
      <div class="search" class:has-value={query.length > 0}>
        <span class="i-search" aria-hidden="true"><Search size={16} /></span>
        <input
          type="search"
          placeholder="Filter games or Steam AppID…"
          aria-label="Search games"
          bind:value={query}
        />
        <button type="button" class="clear" aria-label="Clear search" onclick={() => (query = '')}>
          <X size={12} />
        </button>
      </div>

      <div class="chips" role="group" aria-label="Filter games">
        {#each FILTERS as f (f.key)}
          <button
            type="button"
            class="chip pressable"
            aria-pressed={filter === f.key}
            onclick={() => (filter = f.key)}
          >
            <span class="chip-check" aria-hidden="true"><span><Check size={14} strokeWidth={2.5} /></span></span>
            <span>{f.label}</span>
          </button>
        {/each}
      </div>
    </div>

    {#if loading}
      <div class="grid">
        {#each Array(6) as _}
          <div class="skel-item">
            <div class="skel-art"><Skeleton width="100%" height="100%" radius="var(--r-lg)" /></div>
            <Skeleton width="75%" height="14px" />
          </div>
        {/each}
      </div>
    {:else if filtered.length === 0}
      <div class="glass empty-sheet">
        <div class="empty">
          <div class="orb"><Gamepad2 size={26} /></div>
          <h4>No matching games</h4>
          <p>Try clearing your search or choosing another filter.</p>
          {#if query || filter !== 'all'}
            <button
              type="button"
              class="btn btn--glass btn--sm pressable"
              onclick={() => {
                query = ''
                filter = 'all'
              }}
            >
              Clear filters
            </button>
          {/if}
        </div>
      </div>
    {:else if view === 'grid'}
      <div class="grid">
        {#each filtered as game (game.id)}
          {@const showImg = Boolean(game.coverUrl) && !failedImages[game.id]}
          {@const dlss = dlssVersion(game)}
          {@const running = isRunning(game)}
          <button type="button" class="g-item pressable" onclick={() => app.openGame(game.id)}>
            <div class="g-art" class:is-running={running}>
              {#if showImg}
                <img
                  src={imageSrc(game.coverUrl)}
                  alt={game.name}
                  loading="lazy"
                  onerror={() => {
                    failedImages = { ...failedImages, [game.id]: true }
                  }}
                />
              {:else}
                <div class="g-fallback">
                  <span>{initials(game.name)}</span>
                </div>
              {/if}

              <div class="g-badges-top">
                {#if running}
                  <span class="g-pill g-pill--live">
                    <span class="dot"></span>
                    <span>Running</span>
                  </span>
                {/if}
                {#if dlss}
                  <span class="g-pill mono">{dlss}</span>
                {/if}
              </div>

              <div class="g-badges-bottom">
                {#if game.launchWrapperInstalled}
                  <span class="g-pill g-pill--ok" title="Launch wrapper installed — receives Global & custom overrides">
                    <Terminal size={10} />
                    <span>Wrapped</span>
                  </span>
                {/if}
                {#if game.hasProfile}
                  <span class="g-pill g-pill--info" title="Has per-game overrides">
                    <Sparkles size={10} />
                    <span>Custom</span>
                  </span>
                {/if}
              </div>
            </div>

            <div class="g-meta">
              <div class="g-name">{game.name}</div>
              <div class="g-sub mono">
                <span>{runtimeLabel(game)}</span>
                {#if game.sizeBytes}
                  <span class="dot">·</span>
                  <span>{formatSize(game.sizeBytes)}</span>
                {/if}
              </div>
            </div>
          </button>
        {/each}
      </div>
    {:else}
      <!-- Detailed List View -->
      <section class="glass list-sheet">
        <div class="list nv-list">
          {#each filtered as game (game.id)}
            {@const showImg = Boolean(game.coverUrl) && !failedImages[game.id]}
            {@const dlss = dlssVersion(game)}
            {@const running = isRunning(game)}
            <button type="button" class="list-row gl-row" onclick={() => app.openGame(game.id)}>
              <div class="gl-thumb">
                {#if showImg}
                  <img
                    src={imageSrc(game.coverUrl)}
                    alt=""
                    loading="lazy"
                    onerror={() => {
                      failedImages = { ...failedImages, [game.id]: true }
                    }}
                  />
                {:else}
                  <span>{initials(game.name)}</span>
                {/if}
              </div>

              <div class="lbl">
                <div class="gl-title-row">
                  <span>{game.name}</span>
                  {#if running}
                    <span class="badge tone-ok gl-badge"><span class="dot live"></span>Running</span>
                  {/if}
                </div>
                <small class="mono">
                  {runtimeLabel(game)}
                  {#if game.appId} · AppID {game.appId}{/if}
                  {#if game.sizeBytes} · {formatSize(game.sizeBytes)}{/if}
                </small>
              </div>

              <div class="gl-tags">
                {#if dlss}
                  <span class="badge mono gl-badge">{dlss}</span>
                {/if}
                {#if game.hasProfile}
                  <span class="badge tone-info gl-badge">Custom profile</span>
                {/if}
                {#if game.launchWrapperInstalled}
                  <span class="badge tone-ok gl-badge">Wrapped</span>
                {:else}
                  <span class="badge gl-badge">Not wrapped</span>
                {/if}
              </div>
            </button>
          {/each}
        </div>
      </section>
    {/if}
  </div>
{/if}

<style>
  .games-page {
    display: grid;
    gap: var(--s-4);
  }

  .view-toggle {
    display: inline-flex;
    gap: 4px;
  }

  .stats-strip {
    display: grid;
    grid-template-columns: repeat(4, minmax(0, 1fr));
    border-radius: var(--r-xl);
    overflow: hidden;
  }

  .st-item {
    padding: 12px var(--s-4);
    display: flex;
    align-items: baseline;
    gap: 8px;
    border-right: var(--stroke-w) solid var(--hairline);
  }

  .st-item:last-child {
    border-right: none;
  }

  .st-num {
    font-size: var(--t-title-2);
    font-weight: 650;
    color: var(--text-1);
  }

  .st-num.st-good {
    color: var(--success);
  }

  .st-lbl {
    font-size: var(--t-caption);
    color: var(--text-2);
  }

  .toolbar {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--s-3);
    flex-wrap: wrap;
  }

  .toolbar .search {
    max-width: 320px;
  }

  .toolbar .search input {
    padding-right: 36px;
  }

  .toolbar .search .clear {
    right: 10px;
  }

  .toolbar .search .i-search {
    display: inline-grid;
    place-items: center;
  }

  .grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(176px, 1fr));
    gap: var(--s-5) var(--s-4);
  }

  .skel-item {
    display: grid;
    gap: var(--s-2);
  }

  .skel-art {
    aspect-ratio: 2 / 3;
  }

  .g-item {
    display: grid;
    gap: var(--s-2);
    align-content: start;
    text-align: left;
    color: inherit;
  }

  .g-art {
    position: relative;
    aspect-ratio: 2 / 3;
    border-radius: var(--r-lg);
    overflow: hidden;
    background: var(--fill);
    box-shadow: var(--shadow-1), inset 0 0 0 var(--stroke-w) var(--hairline);
    transition: transform var(--dur-2) var(--ease-out), box-shadow var(--dur-2) var(--ease-out);
  }

  .g-art.is-running {
    box-shadow: var(--shadow-2), inset 0 0 0 1.5px var(--accent);
  }

  .g-item:hover .g-art {
    transform: translateY(-4px);
    box-shadow: var(--shadow-3), inset 0 0 0 var(--stroke-w) var(--glass-rim);
  }

  .g-art img {
    width: 100%;
    height: 100%;
    object-fit: cover;
    display: block;
  }

  .g-fallback {
    width: 100%;
    height: 100%;
    display: grid;
    place-items: center;
    background:
      radial-gradient(circle at 20% 20%, var(--wp-1), transparent 55%),
      radial-gradient(circle at 80% 80%, var(--wp-2), transparent 55%),
      var(--glass);
  }

  .g-fallback span {
    font-family: var(--font-display);
    font-size: 32px;
    font-weight: var(--display-weight);
    color: var(--text-1);
    opacity: 0.78;
  }

  .g-badges-top,
  .g-badges-bottom {
    position: absolute;
    left: 8px;
    right: 8px;
    display: flex;
    align-items: center;
    gap: 5px;
    flex-wrap: wrap;
    pointer-events: none;
  }

  .g-badges-top {
    top: 8px;
    justify-content: flex-end;
  }

  .g-badges-bottom {
    bottom: 8px;
  }

  .g-pill {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    padding: 3px 8px;
    border-radius: var(--r-full);
    font-size: 10.5px;
    font-weight: 600;
    background: var(--glass-thick);
    color: var(--text-1);
    box-shadow: inset 0 0 0 var(--stroke-w) var(--glass-rim), var(--shadow-1);
  }

  .g-pill--live {
    margin-right: auto;
    color: var(--success);
  }

  .g-pill--live .dot {
    width: 6px;
    height: 6px;
    border-radius: 50%;
    background: currentColor;
  }

  .g-pill--ok {
    color: var(--success);
  }

  .g-pill--info {
    color: var(--accent-text);
  }

  .g-meta {
    display: grid;
    gap: 2px;
    padding: 0 2px;
  }

  .g-name {
    font-size: var(--t-callout);
    font-weight: 600;
    color: var(--text-1);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .g-sub {
    font-size: 11px;
    color: var(--text-2);
    display: flex;
    align-items: center;
    gap: 5px;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .g-sub .dot {
    color: var(--text-3);
  }

  /* List View */
  .list-sheet {
    padding: var(--s-2);
    border-radius: var(--r-xl);
  }

  .gl-row {
    min-height: 62px;
    padding: 8px var(--s-3);
  }

  .gl-thumb {
    width: 34px;
    height: 46px;
    border-radius: var(--r-xs);
    overflow: hidden;
    background: var(--fill-2);
    display: grid;
    place-items: center;
    font-size: 11px;
    font-weight: 700;
    color: var(--text-2);
    flex: none;
  }

  .gl-thumb img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }

  .gl-title-row {
    display: flex;
    align-items: center;
    gap: 8px;
  }

  .gl-tags {
    display: flex;
    align-items: center;
    gap: 6px;
    flex-wrap: wrap;
    justify-content: flex-end;
  }

  .gl-badge {
    height: 22px;
    padding: 0 8px;
    font-size: 11px;
  }

  .empty-sheet {
    padding: var(--s-8) var(--s-5);
    border-radius: var(--r-xl);
  }

  @media (max-width: 780px) {
    .stats-strip {
      grid-template-columns: repeat(2, minmax(0, 1fr));
    }

    .st-item {
      border-right: none;
      border-bottom: var(--stroke-w) solid var(--hairline);
    }
  }
</style>
