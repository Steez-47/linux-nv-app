<script lang="ts">
  import { Check, Gamepad2, RefreshCw, Search, X } from '@lucide/svelte'
  import { onMount } from 'svelte'
  import Skeleton from '../components/Skeleton.svelte'
  import { api, errorMessage, imageSrc } from '../lib/api'
  import { app } from '../lib/stores/app.svelte'
  import { toasts } from '../lib/stores/toasts.svelte'
  import type { Game } from '../lib/types'
  import GameDetail from './GameDetail.svelte'

  type FilterKey = 'all' | 'dlss' | 'proton' | 'native' | 'profile'

  let games = $state<Game[]>([])
  let loading = $state(true)
  let refreshing = $state(false)
  let query = $state('')
  let filter = $state<FilterKey>('all')
  let failedImages = $state<Record<string, boolean>>({})

  const FILTERS: { key: FilterKey; label: string }[] = [
    { key: 'all', label: 'All' },
    { key: 'dlss', label: 'DLSS' },
    { key: 'proton', label: 'Proton' },
    { key: 'native', label: 'Native' },
    { key: 'profile', label: 'Customized' },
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

  const filtered = $derived.by(() => {
    const q = query.trim().toLowerCase()
    return games.filter((g) => {
      if (q && !g.name.toLowerCase().includes(q) && !(g.appId ?? '').includes(q)) return false
      if (filter === 'dlss' && !g.dlss.hasDlss) return false
      if (filter === 'proton' && g.runtime.type !== 'proton') return false
      if (filter === 'native' && g.runtime.type !== 'native') return false
      if (filter === 'profile' && !g.hasProfile) return false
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
    <div class="lib-head">
      <div class="lib-title">
        <h1>Games</h1>
        {#if !loading}
          <span class="caption mono">{filtered.length} of {games.length}</span>
        {/if}
      </div>

      <button type="button" class="btn btn--glass btn--sm pressable" disabled={refreshing} onclick={() => loadGames(true)}>
        <RefreshCw size={14} class={refreshing ? 'spin' : ''} />
        <span>{refreshing ? 'Scanning…' : 'Rescan'}</span>
      </button>
    </div>

    <div class="toolbar">
      <div class="search" class:has-value={query.length > 0}>
        <span class="i-search" aria-hidden="true"><Search size={16} /></span>
        <input
          type="search"
          placeholder="Filter games or AppID…"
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
    {:else}
      <div class="grid">
        {#each filtered as game (game.id)}
          {@const showImg = Boolean(game.coverUrl) && !failedImages[game.id]}
          {@const dlss = dlssVersion(game)}
          <button type="button" class="g-item pressable" onclick={() => app.openGame(game.id)}>
            <div class="g-art">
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

              {#if dlss}
                <span class="g-dlss mono">{dlss}</span>
              {/if}
            </div>

            <div class="g-meta">
              <div class="g-name">{game.name}</div>
              <div class="g-sub mono">
                <span>{runtimeLabel(game)}</span>
                {#if game.sizeBytes}
                  <span class="dot">·</span>
                  <span>{formatSize(game.sizeBytes)}</span>
                {/if}
                {#if game.launchWrapperInstalled || game.hasProfile}
                  <span class="dot">·</span>
                  <span class="g-flag">{game.launchWrapperInstalled ? 'Wrapped' : 'Profile'}</span>
                {/if}
              </div>
            </div>
          </button>
        {/each}
      </div>
    {/if}
  </div>
{/if}

<style>
  .games-page {
    display: grid;
    gap: var(--s-4);
  }

  .lib-head {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    gap: var(--s-3);
  }

  .lib-title {
    display: flex;
    align-items: baseline;
    gap: var(--s-3);
  }

  .lib-title h1 {
    font-size: var(--t-title-1);
    color: var(--text-1);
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
    grid-template-columns: repeat(auto-fill, minmax(168px, 1fr));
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

  .g-dlss {
    position: absolute;
    top: 8px;
    right: 8px;
    padding: 3px 8px;
    border-radius: var(--r-full);
    font-size: 10.5px;
    font-weight: 600;
    background: var(--glass-thick);
    color: var(--text-1);
    box-shadow: inset 0 0 0 var(--stroke-w) var(--glass-rim), var(--shadow-1);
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

  .g-flag {
    color: var(--accent-text);
  }

  .empty-sheet {
    padding: var(--s-8) var(--s-5);
    border-radius: var(--r-xl);
  }
</style>
