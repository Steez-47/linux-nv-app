<script lang="ts">
  import {
    Gamepad2,
    RefreshCw,
    Search,
    Sparkles,
    Terminal,
  } from '@lucide/svelte'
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
    { key: 'profile', label: 'Has profile' },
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

  function fallbackGradient(name: string): string {
    let hash = 0
    for (let i = 0; i < name.length; i++) hash = (hash * 31 + name.charCodeAt(i)) | 0
    const h1 = Math.abs(hash) % 360
    const h2 = (h1 + 48) % 360
    return `linear-gradient(145deg, hsl(${h1} 45% 26%), hsl(${h2} 52% 14%))`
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

  function dlssBadge(g: Game): string | null {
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
    <div class="page-header">
      <div>
        <h1 class="page-title">Games Library</h1>
        <p class="page-subtitle">Per-game DLSS overrides, DLL library swaps, in-game settings, and Steam launch integration.</p>
      </div>

      <button type="button" class="btn" disabled={refreshing} onclick={() => loadGames(true)}>
        <RefreshCw size={14} class={refreshing ? 'spin' : ''} />
        <span>{refreshing ? 'Scanning…' : 'Rescan library'}</span>
      </button>
    </div>

    <div class="controls-bar">
      <div class="search-wrap">
        <span class="search-icon"><Search size={15} /></span>
        <input
          type="search"
          class="glass-input search-input"
          placeholder="Search games or Steam AppID…"
          bind:value={query}
        />
      </div>

      <div class="filter-chips" role="group" aria-label="Filter games">
        {#each FILTERS as f (f.key)}
          <button
            type="button"
            class="chip"
            class:active={filter === f.key}
            onclick={() => (filter = f.key)}
          >
            {f.label}
          </button>
        {/each}
      </div>
    </div>

    {#if loading}
      <div class="grid">
        {#each Array(6) as _}
          <div class="card-skel glass-card">
            <Skeleton width="100%" height="100%" radius="var(--radius-lg)" />
          </div>
        {/each}
      </div>
    {:else if filtered.length === 0}
      <div class="empty glass-card">
        <Gamepad2 size={28} />
        <h3>No matching games</h3>
        <p>Try clearing your search or selecting a different filter.</p>
        {#if query || filter !== 'all'}
          <button type="button" class="btn btn-sm" onclick={() => { query = ''; filter = 'all' }}>
            Clear filters
          </button>
        {/if}
      </div>
    {:else}
      <div class="grid">
        {#each filtered as game, idx (game.id)}
          {@const showImg = Boolean(game.coverUrl) && !failedImages[game.id]}
          {@const dlssText = dlssBadge(game)}
          <button
            type="button"
            class="game-card glass-card stagger-item"
            style="--i: {idx}"
            onclick={() => app.openGame(game.id)}
          >
            <div class="cover-wrap">
              {#if showImg}
                <img
                  src={imageSrc(game.coverUrl)}
                  alt={game.name}
                  loading="lazy"
                  onerror={() => { failedImages = { ...failedImages, [game.id]: true } }}
                />
              {:else}
                <div class="fallback-cover" style="background: {fallbackGradient(game.name)}">
                  <span class="fallback-initials">{initials(game.name)}</span>
                </div>
              {/if}

              <div class="cover-scrim"></div>

              <div class="top-badges">
                <span class="pill-runtime">{runtimeLabel(game)}</span>
                {#if dlssText}
                  <span class="pill-dlss">
                    <Sparkles size={10} />
                    <span>{dlssText}</span>
                  </span>
                {/if}
              </div>

              <div class="card-footer">
                <div class="game-title">{game.name}</div>
                <div class="game-meta">
                  {#if game.sizeBytes}
                    <span class="mono">{formatSize(game.sizeBytes)}</span>
                  {/if}
                  <div class="meta-dots">
                    {#if game.hasProfile}
                      <span class="mini-tag" title="Has custom DLSS/launch profile">Profile</span>
                    {/if}
                    {#if game.launchWrapperInstalled}
                      <span class="mini-tag mini-tag-wrap" title="nv-control-run wrapper installed">
                        <Terminal size={9} />
                        <span>Wrapped</span>
                      </span>
                    {/if}
                  </div>
                </div>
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
    display: flex;
    flex-direction: column;
    gap: 16px;
  }

  .controls-bar {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    flex-wrap: wrap;
  }

  .search-wrap {
    position: relative;
    flex: 1;
    min-width: 220px;
    max-width: 340px;
  }

  .search-icon {
    position: absolute;
    left: 11px;
    top: 50%;
    transform: translateY(-50%);
    color: var(--text-3);
    display: inline-flex;
    pointer-events: none;
  }

  .search-input {
    width: 100%;
    padding-left: 34px;
  }

  .filter-chips {
    display: flex;
    align-items: center;
    gap: 6px;
    flex-wrap: wrap;
  }

  .chip {
    height: 30px;
    padding: 0 12px;
    border-radius: 999px;
    border: 1px solid var(--glass-border);
    background: var(--surface-pill);
    color: var(--text-2);
    font-family: inherit;
    font-size: 12px;
    font-weight: 560;
    cursor: pointer;
    transition:
      background var(--dur-fast),
      border-color var(--dur-fast),
      color var(--dur-fast),
      transform var(--dur-fast) var(--ease-spring);
  }

  .chip:hover {
    background: var(--glass-bg-hover);
    color: var(--text);
  }

  .chip:active {
    transform: scale(0.96);
  }

  .chip.active {
    background: rgb(var(--accent-rgb) / 0.18);
    border-color: rgb(var(--accent-rgb) / 0.45);
    color: var(--text);
  }

  .grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(172px, 1fr));
    gap: 16px;
  }

  .card-skel {
    aspect-ratio: 2 / 3;
    overflow: hidden;
  }

  .game-card {
    padding: 0;
    overflow: hidden;
    aspect-ratio: 2 / 3;
    cursor: pointer;
    text-align: left;
    transition:
      transform var(--dur-med) var(--ease-spring),
      border-color var(--dur-fast) var(--ease-out),
      box-shadow var(--dur-med) var(--ease-out);
  }

  .game-card:hover {
    transform: translateY(-4px) scale(1.012);
    border-color: var(--glass-highlight);
    box-shadow:
      0 1px 0 0 rgb(255 255 255 / 0.25) inset,
      0 24px 44px -18px rgb(0 0 0 / 0.72);
  }

  .game-card:active {
    transform: scale(0.985);
  }

  .cover-wrap {
    position: relative;
    width: 100%;
    height: 100%;
    overflow: hidden;
  }

  .cover-wrap img {
    width: 100%;
    height: 100%;
    object-fit: cover;
    display: block;
    transition: transform var(--dur-slow) var(--ease-out);
  }

  .game-card:hover .cover-wrap img {
    transform: scale(1.04);
  }

  .fallback-cover {
    width: 100%;
    height: 100%;
    display: flex;
    align-items: center;
    justify-content: center;
  }

  .fallback-initials {
    font-size: 40px;
    font-weight: 760;
    letter-spacing: -0.04em;
    color: rgb(255 255 255 / 0.84);
    text-shadow: 0 6px 22px rgb(0 0 0 / 0.45);
  }

  .cover-scrim {
    position: absolute;
    inset: 0;
    background: linear-gradient(
      180deg,
      rgb(6 10 16 / 0.48) 0%,
      transparent 34%,
      rgb(6 10 16 / 0.16) 56%,
      rgb(6 10 16 / 0.92) 100%
    );
    pointer-events: none;
  }

  .top-badges {
    position: absolute;
    top: 10px;
    left: 10px;
    right: 10px;
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: 6px;
    flex-wrap: wrap;
  }

  .pill-runtime,
  .pill-dlss {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    padding: 3px 8px;
    border-radius: 999px;
    font-size: 10.5px;
    font-weight: 600;
    backdrop-filter: blur(12px);
    -webkit-backdrop-filter: blur(12px);
  }

  .pill-runtime {
    background: rgb(10 14 22 / 0.62);
    border: 1px solid rgb(255 255 255 / 0.18);
    color: rgb(255 255 255 / 0.9);
  }

  .pill-dlss {
    background: rgb(var(--accent-rgb) / 0.86);
    border: 1px solid rgb(255 255 255 / 0.35);
    color: var(--accent-contrast);
  }

  .card-footer {
    position: absolute;
    left: 0;
    right: 0;
    bottom: 0;
    padding: 12px 12px 11px;
    display: flex;
    flex-direction: column;
    gap: 5px;
  }

  .game-title {
    font-size: 13.5px;
    font-weight: 640;
    color: #ffffff;
    line-height: 1.25;
    display: -webkit-box;
    -webkit-line-clamp: 2;
    line-clamp: 2;
    -webkit-box-orient: vertical;
    overflow: hidden;
    text-shadow: 0 1px 6px rgb(0 0 0 / 0.6);
  }

  .game-meta {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 6px;
    font-size: 11px;
    color: rgb(255 255 255 / 0.72);
  }

  .meta-dots {
    display: inline-flex;
    align-items: center;
    gap: 4px;
  }

  .mini-tag {
    display: inline-flex;
    align-items: center;
    gap: 3px;
    padding: 1px 6px;
    border-radius: 999px;
    font-size: 10px;
    font-weight: 600;
    background: rgb(255 255 255 / 0.16);
    color: #ffffff;
  }

  .mini-tag-wrap {
    background: rgb(var(--accent-rgb) / 0.3);
  }

  .empty {
    padding: 44px 20px;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 8px;
    color: var(--text-2);
    text-align: center;
  }

  .empty h3 {
    color: var(--text);
    font-size: 15px;
  }

  .empty p {
    font-size: 12.5px;
    margin-bottom: 6px;
  }

  :global(.spin) {
    animation: spin 1s linear infinite;
  }

  @keyframes spin {
    to {
      transform: rotate(360deg);
    }
  }
</style>
