<script lang="ts">
  import type { ActiveGame, Game } from '../../lib/types'
  import { GLOBAL_PROFILE_ID } from '../../lib/types'
  import OverlayIcon from './OverlayIcon.svelte'
  import { imageSrc } from '../../lib/api'

  let {
    activeGame,
    games,
    selectedProfileId,
    pickerOpen = $bindable(false),
    onSelectProfile,
    onClose,
  }: {
    activeGame: ActiveGame | null
    games: Game[]
    selectedProfileId: string
    pickerOpen?: boolean
    onSelectProfile: (profileId: string) => void
    onClose: () => void
  } = $props()

  let query = $state('')
  let coverFailed = $state(false)
  let searchInput = $state<HTMLInputElement | null>(null)

  let matchedGame = $derived.by(() => {
    if (selectedProfileId !== GLOBAL_PROFILE_ID) {
      return games.find((g) => g.id === selectedProfileId) ?? null
    }
    if (activeGame?.gameId) {
      return games.find((g) => g.id === activeGame.gameId) ?? null
    }
    if (activeGame?.appId) {
      return games.find((g) => g.appId === activeGame.appId) ?? null
    }
    return null
  })

  let isLiveActive = $derived.by(() => {
    if (!activeGame) return false
    if (selectedProfileId === GLOBAL_PROFILE_ID) return false
    return (
      activeGame.gameId === selectedProfileId ||
      (!!activeGame.appId && matchedGame?.appId === activeGame.appId)
    )
  })

  let displayName = $derived.by(() => {
    if (matchedGame) return matchedGame.name
    if (activeGame && selectedProfileId === activeGame.gameId) return activeGame.name
    if (selectedProfileId === GLOBAL_PROFILE_ID) {
      return activeGame ? activeGame.name : 'No game detected'
    }
    return selectedProfileId
  })

  let subtitle = $derived.by(() => {
    if (isLiveActive && activeGame) {
      const rt = matchedGame?.runtime
      const rtLabel =
        rt?.type === 'proton'
          ? (rt.version ?? 'Proton')
          : rt?.type === 'wine'
            ? (rt.version ?? 'Wine')
            : rt?.type === 'native'
              ? 'Native'
              : null
      return rtLabel ? `Running · ${rtLabel}` : `Running · PID ${activeGame.pid}`
    }
    if (matchedGame) {
      const rt = matchedGame.runtime
      const rtLabel =
        rt.type === 'proton'
          ? (rt.version ?? 'Proton')
          : rt.type === 'wine'
            ? (rt.version ?? 'Wine')
            : rt.type === 'native'
              ? 'Native Linux'
              : 'Profile'
      return `${rtLabel}${matchedGame.launchWrapperInstalled ? ' · Wrapper ready' : ''}`
    }
    if (selectedProfileId === GLOBAL_PROFILE_ID) {
      return 'Editing Global profile · Pick a game'
    }
    return 'Game profile'
  })

  let filteredGames = $derived.by(() => {
    const q = query.trim().toLowerCase()
    if (!q) return games
    return games.filter(
      (g) => g.name.toLowerCase().includes(q) || (g.appId ?? '').toLowerCase().includes(q),
    )
  })

  $effect(() => {
    // Reset failed flag when cover changes
    void matchedGame?.coverUrl
    coverFailed = false
  })

  $effect(() => {
    if (pickerOpen) {
      query = ''
      queueMicrotask(() => searchInput?.focus())
    }
  })

  function pick(id: string) {
    onSelectProfile(id)
    pickerOpen = false
  }
</script>

<header class="ov-header">
  <div class="ov-header-row">
    <button
      type="button"
      class="ov-game-trigger ov-focusable"
      aria-expanded={pickerOpen}
      aria-haspopup="listbox"
      onclick={() => (pickerOpen = !pickerOpen)}
      title="Switch active game or Global profile"
    >
      <div class="ov-cover" class:is-live={isLiveActive}>
        {#if matchedGame?.coverUrl && !coverFailed}
          <img
            src={imageSrc(matchedGame.coverUrl)}
            alt={matchedGame.name}
            onerror={() => (coverFailed = true)}
          />
        {:else if selectedProfileId === GLOBAL_PROFILE_ID && !activeGame}
          <OverlayIcon name="globe" size={18} />
        {:else}
          <OverlayIcon name="gamepad" size={18} />
        {/if}
      </div>

      <div class="ov-game-meta">
        <div class="ov-game-title-row">
          {#if isLiveActive}
            <span class="ov-live-dot" title="Detected running"></span>
          {/if}
          <span class="ov-game-title">{displayName}</span>
          <span class="ov-chevron" class:open={pickerOpen}>
            <OverlayIcon name="chevron-down" size={14} />
          </span>
        </div>
        <div class="ov-game-sub">{subtitle}</div>
      </div>
    </button>

    <button
      type="button"
      class="ov-close-btn ov-focusable"
      onclick={onClose}
      aria-label="Close overlay (Esc)"
      title="Close overlay (Esc)"
    >
      <OverlayIcon name="x" size={16} />
    </button>
  </div>

  {#if !activeGame && selectedProfileId === GLOBAL_PROFILE_ID && !pickerOpen}
    <div class="ov-no-game-bar">
      <span class="ov-no-game-dot"></span>
      <span>No active game detected — editing <strong>Global</strong></span>
      <button
        type="button"
        class="ov-pick-pill ov-focusable"
        onclick={() => (pickerOpen = true)}
      >
        Pick game
      </button>
    </div>
  {/if}

  {#if pickerOpen}
    <div class="ov-picker" role="dialog" aria-label="Select game or profile">
      <div class="ov-search-wrap">
        <OverlayIcon name="search" size={14} class="ov-search-ico" />
        <input
          bind:this={searchInput}
          bind:value={query}
          type="search"
          class="ov-search-input"
          placeholder="Search library games..."
          aria-label="Search games"
        />
      </div>

      <div class="ov-picker-list ov-scroll" role="listbox">
        {#if activeGame && activeGame.gameId}
          <button
            type="button"
            class="ov-picker-item ov-focusable"
            class:selected={selectedProfileId === activeGame.gameId}
            onclick={() => pick(activeGame.gameId!)}
          >
            <span class="ov-picker-badge live">LIVE</span>
            <span class="ov-picker-name">{activeGame.name}</span>
            {#if selectedProfileId === activeGame.gameId}
              <OverlayIcon name="check" size={14} class="ov-picker-check" />
            {/if}
          </button>
        {/if}

        <button
          type="button"
          class="ov-picker-item ov-focusable"
          class:selected={selectedProfileId === GLOBAL_PROFILE_ID}
          onclick={() => pick(GLOBAL_PROFILE_ID)}
        >
          <span class="ov-picker-badge global">
            <OverlayIcon name="globe" size={12} />
          </span>
          <div class="ov-picker-text">
            <span class="ov-picker-name">Global Profile</span>
            <span class="ov-picker-sub">Default DLSS & wrapper settings</span>
          </div>
          {#if selectedProfileId === GLOBAL_PROFILE_ID}
            <OverlayIcon name="check" size={14} class="ov-picker-check" />
          {/if}
        </button>

        {#each filteredGames as game (game.id)}
          <button
            type="button"
            class="ov-picker-item ov-focusable"
            class:selected={selectedProfileId === game.id}
            onclick={() => pick(game.id)}
          >
            <span class="ov-picker-thumb">
              {#if game.coverUrl}
                <img src={imageSrc(game.coverUrl)} alt="" loading="lazy" />
              {:else}
                <OverlayIcon name="gamepad" size={13} />
              {/if}
            </span>
            <div class="ov-picker-text">
              <span class="ov-picker-name">{game.name}</span>
              <span class="ov-picker-sub">
                {game.runtime.type === 'proton'
                  ? (game.runtime.version ?? 'Proton')
                  : game.runtime.type === 'native'
                    ? 'Native'
                    : game.source}
                {#if game.dlss.hasDlss}
                  · DLSS {game.dlss.ngxUpdaterSrVersion ?? game.dlss.srVersion ?? ''}
                {/if}
              </span>
            </div>
            {#if selectedProfileId === game.id}
              <OverlayIcon name="check" size={14} class="ov-picker-check" />
            {/if}
          </button>
        {:else}
          <div class="ov-picker-empty">No matching games</div>
        {/each}
      </div>
    </div>
  {/if}
</header>

<style>
  .ov-header {
    position: relative;
    padding: 12px 14px 10px;
    border-bottom: 1px solid var(--ov-border);
    flex-shrink: 0;
    z-index: 20;
  }

  .ov-header-row {
    display: flex;
    align-items: center;
    gap: 10px;
  }

  .ov-game-trigger {
    flex: 1;
    min-width: 0;
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 5px 8px 5px 5px;
    margin: -5px 0 -5px -5px;
    border: 1px solid transparent;
    border-radius: var(--radius-sm);
    background: transparent;
    color: var(--text);
    text-align: left;
    cursor: pointer;
    transition:
      background var(--dur-fast) var(--ease-out),
      border-color var(--dur-fast) var(--ease-out),
      transform var(--dur-fast) var(--ease-spring);
  }

  .ov-game-trigger:hover {
    background: var(--ov-surface);
    border-color: var(--ov-border);
  }

  .ov-game-trigger:active {
    transform: scale(0.985);
  }

  .ov-cover {
    width: 36px;
    height: 36px;
    border-radius: 9px;
    overflow: hidden;
    flex-shrink: 0;
    display: grid;
    place-items: center;
    background: var(--ov-surface-sunk);
    border: 1px solid var(--ov-border);
    color: var(--accent);
    box-shadow: 0 2px 8px rgb(0 0 0 / 0.25);
  }

  .ov-cover.is-live {
    border-color: rgb(var(--accent-rgb) / 0.65);
    box-shadow: 0 0 12px rgb(var(--accent-rgb) / 0.3);
  }

  .ov-cover img {
    width: 100%;
    height: 100%;
    object-fit: cover;
    display: block;
  }

  .ov-game-meta {
    flex: 1;
    min-width: 0;
  }

  .ov-game-title-row {
    display: flex;
    align-items: center;
    gap: 6px;
  }

  .ov-live-dot {
    width: 7px;
    height: 7px;
    border-radius: 999px;
    background: var(--accent);
    box-shadow: 0 0 8px var(--accent);
    flex-shrink: 0;
  }

  .ov-game-title {
    font-size: 13.5px;
    font-weight: 650;
    letter-spacing: -0.01em;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    text-shadow: var(--ov-text-shadow);
  }

  .ov-chevron {
    display: inline-flex;
    color: var(--text-2);
    transition: transform var(--dur-fast) var(--ease-out);
    flex-shrink: 0;
  }

  .ov-chevron.open {
    transform: rotate(180deg);
  }

  .ov-game-sub {
    font-size: 11px;
    color: var(--text-2);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    margin-top: 1px;
  }

  .ov-close-btn {
    width: 30px;
    height: 30px;
    border-radius: 10px;
    border: 1px solid var(--ov-border);
    background: var(--ov-surface);
    color: var(--text-2);
    display: grid;
    place-items: center;
    cursor: pointer;
    flex-shrink: 0;
    transition:
      background var(--dur-fast) var(--ease-out),
      color var(--dur-fast) var(--ease-out),
      transform var(--dur-fast) var(--ease-spring);
  }

  .ov-close-btn:hover {
    background: var(--ov-surface-hover);
    color: var(--text);
  }

  .ov-close-btn:active {
    transform: scale(0.92);
  }

  .ov-no-game-bar {
    margin-top: 8px;
    padding: 5px 8px;
    border-radius: 9px;
    background: var(--ov-surface-sunk);
    border: 1px solid var(--ov-border);
    display: flex;
    align-items: center;
    gap: 7px;
    font-size: 11px;
    color: var(--text-2);
  }

  .ov-no-game-dot {
    width: 6px;
    height: 6px;
    border-radius: 999px;
    background: var(--text-3);
    flex-shrink: 0;
  }

  .ov-no-game-bar span:nth-child(2) {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .ov-no-game-bar strong {
    color: var(--text);
    font-weight: 600;
  }

  .ov-pick-pill {
    border: 1px solid rgb(var(--accent-rgb) / 0.45);
    background: rgb(var(--accent-rgb) / 0.16);
    color: var(--text);
    font-size: 10.5px;
    font-weight: 600;
    padding: 2px 8px;
    border-radius: 999px;
    cursor: pointer;
    flex-shrink: 0;
    transition:
      background var(--dur-fast) var(--ease-out),
      transform var(--dur-fast) var(--ease-spring);
  }

  .ov-pick-pill:hover {
    background: rgb(var(--accent-rgb) / 0.28);
  }

  .ov-pick-pill:active {
    transform: scale(0.94);
  }

  .ov-picker {
    position: absolute;
    left: 10px;
    right: 10px;
    top: calc(100% + 6px);
    border-radius: var(--radius-md);
    background: var(--ov-panel-bg);
    border: 1px solid var(--ov-border-strong);
    box-shadow: var(--ov-edge-glow);
    backdrop-filter: blur(var(--ov-blur)) saturate(var(--ov-saturate));
    -webkit-backdrop-filter: blur(var(--ov-blur)) saturate(var(--ov-saturate));
    padding: 8px;
    z-index: 40;
    animation: ov-pop-in var(--dur-fast) var(--ease-spring);
  }

  @keyframes ov-pop-in {
    from {
      opacity: 0;
      transform: translateY(-6px) scale(0.98);
    }
    to {
      opacity: 1;
      transform: translateY(0) scale(1);
    }
  }

  .ov-search-wrap {
    display: flex;
    align-items: center;
    gap: 7px;
    padding: 6px 9px;
    border-radius: 10px;
    background: var(--ov-surface-sunk);
    border: 1px solid var(--ov-border);
    color: var(--text-2);
    margin-bottom: 6px;
  }

  .ov-search-wrap:focus-within {
    border-color: rgb(var(--accent-rgb) / 0.65);
  }

  .ov-search-input {
    flex: 1;
    min-width: 0;
    border: none;
    background: transparent;
    color: var(--text);
    font-family: inherit;
    font-size: 12px;
    outline: none;
  }

  .ov-search-input::placeholder {
    color: var(--text-3);
  }

  .ov-picker-list {
    max-height: 230px;
    overflow-y: auto;
    display: flex;
    flex-direction: column;
    gap: 3px;
  }

  .ov-picker-item {
    display: flex;
    align-items: center;
    gap: 9px;
    padding: 6px 8px;
    border-radius: 10px;
    border: 1px solid transparent;
    background: transparent;
    color: var(--text);
    text-align: left;
    cursor: pointer;
    transition:
      background var(--dur-fast) var(--ease-out),
      border-color var(--dur-fast) var(--ease-out);
  }

  .ov-picker-item:hover {
    background: var(--ov-surface-hover);
  }

  .ov-picker-item.selected {
    background: rgb(var(--accent-rgb) / 0.14);
    border-color: rgb(var(--accent-rgb) / 0.4);
  }

  .ov-picker-thumb,
  .ov-picker-badge {
    width: 26px;
    height: 26px;
    border-radius: 7px;
    overflow: hidden;
    display: grid;
    place-items: center;
    flex-shrink: 0;
    background: var(--ov-surface-sunk);
    border: 1px solid var(--ov-border);
    color: var(--text-2);
  }

  .ov-picker-thumb img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }

  .ov-picker-badge.live {
    width: auto;
    padding: 0 6px;
    font-size: 9.5px;
    font-weight: 700;
    letter-spacing: 0.04em;
    color: var(--accent);
    border-color: rgb(var(--accent-rgb) / 0.45);
    background: rgb(var(--accent-rgb) / 0.14);
  }

  .ov-picker-badge.global {
    color: var(--accent);
  }

  .ov-picker-text {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
  }

  .ov-picker-name {
    font-size: 12px;
    font-weight: 600;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .ov-picker-sub {
    font-size: 10.5px;
    color: var(--text-2);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  :global(.ov-picker-check) {
    color: var(--accent);
    flex-shrink: 0;
  }

  .ov-picker-empty {
    padding: 14px;
    text-align: center;
    font-size: 11.5px;
    color: var(--text-3);
  }
</style>
