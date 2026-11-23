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
    if (activeGame?.gameId) return games.find((g) => g.id === activeGame.gameId) ?? null
    if (activeGame?.appId) return games.find((g) => g.appId === activeGame.appId) ?? null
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
    if (selectedProfileId === GLOBAL_PROFILE_ID) return 'Editing Global profile · Pick a game'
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
      class="ov-game-trigger pressable ov-focusable"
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
          <OverlayIcon name="globe" size={17} />
        {:else}
          <OverlayIcon name="gamepad" size={17} />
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
      class="icon-btn icon-btn--ghost icon-btn--sm pressable ov-focusable"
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
        class="btn btn--tinted btn--sm pressable ov-pick-btn ov-focusable"
        onclick={() => (pickerOpen = true)}
      >
        Pick game
      </button>
    </div>
  {/if}

  {#if pickerOpen}
    <div class="ov-picker popup open" role="dialog" aria-label="Select game or profile">
      <div class="ov-search-wrap">
        <OverlayIcon name="search" size={14} class="ov-search-ico" />
        <input
          bind:this={searchInput}
          bind:value={query}
          type="search"
          class="ov-search-input"
          placeholder="Search library games…"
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
            <span class="badge tone-info">Live</span>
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
          <span class="ov-picker-thumb">
            <OverlayIcon name="globe" size={13} />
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
    border-bottom: var(--stroke-w) solid var(--hairline);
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
    padding: 4px 8px 4px 4px;
    margin: -4px 0 -4px -4px;
    border-radius: var(--r-md);
    color: var(--text-1);
    text-align: left;
  }

  .ov-game-trigger:hover {
    background: var(--fill);
  }

  .ov-cover {
    width: 34px;
    height: 34px;
    border-radius: var(--r-sm);
    overflow: hidden;
    flex-shrink: 0;
    display: grid;
    place-items: center;
    background: var(--fill-2);
    box-shadow: inset 0 0 0 var(--stroke-w) var(--hairline);
    color: var(--accent-text);
  }

  .ov-cover.is-live {
    box-shadow: inset 0 0 0 1.5px var(--accent);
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
    width: 6px;
    height: 6px;
    border-radius: 50%;
    background: var(--accent);
    flex-shrink: 0;
  }

  .ov-game-title {
    font-size: var(--t-callout);
    font-weight: 600;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .ov-chevron {
    display: inline-flex;
    color: var(--text-2);
    transition: transform var(--dur-2) var(--spring);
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
  }

  .ov-no-game-bar {
    margin-top: 8px;
    padding: 5px 8px;
    border-radius: var(--r-sm);
    background: var(--fill);
    box-shadow: inset 0 0 0 var(--stroke-w) var(--hairline);
    display: flex;
    align-items: center;
    gap: 7px;
    font-size: 11px;
    color: var(--text-2);
  }

  .ov-no-game-dot {
    width: 6px;
    height: 6px;
    border-radius: 50%;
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
    color: var(--text-1);
    font-weight: 600;
  }

  .ov-pick-btn {
    height: 24px;
    padding: 0 9px;
    border-radius: var(--r-full);
    font-size: 11px;
  }

  .ov-picker {
    position: absolute;
    left: 10px;
    right: 10px;
    top: calc(100% + 6px);
    padding: 8px;
    z-index: 40;
  }

  .ov-search-wrap {
    display: flex;
    align-items: center;
    gap: 7px;
    padding: 6px 10px;
    border-radius: var(--r-sm);
    background: var(--fill);
    box-shadow: inset 0 0 0 var(--stroke-w) var(--hairline);
    color: var(--text-2);
    margin-bottom: 6px;
  }

  .ov-search-wrap:focus-within {
    box-shadow: inset 0 0 0 1.5px var(--accent);
  }

  .ov-search-input {
    flex: 1;
    min-width: 0;
    border: none;
    background: transparent;
    color: var(--text-1);
    font-size: var(--t-caption);
    outline: none;
  }

  .ov-search-input::placeholder {
    color: var(--text-3);
  }

  .ov-picker-list {
    max-height: 230px;
    overflow-y: auto;
    display: grid;
    gap: 2px;
  }

  .ov-picker-item {
    display: flex;
    align-items: center;
    gap: 9px;
    padding: 6px 8px;
    border-radius: var(--r-sm);
    color: var(--text-1);
    text-align: left;
    transition: background-color var(--dur-1) var(--ease-out);
  }

  .ov-picker-item:hover {
    background: var(--fill-2);
  }

  .ov-picker-item.selected {
    background: var(--accent-soft);
  }

  .ov-picker-thumb {
    width: 26px;
    height: 26px;
    border-radius: var(--r-xs);
    overflow: hidden;
    display: grid;
    place-items: center;
    flex-shrink: 0;
    background: var(--fill);
    box-shadow: inset 0 0 0 var(--stroke-w) var(--hairline);
    color: var(--text-2);
  }

  .ov-picker-thumb img {
    width: 100%;
    height: 100%;
    object-fit: cover;
  }

  .ov-picker-text {
    flex: 1;
    min-width: 0;
    display: grid;
  }

  .ov-picker-name {
    font-size: var(--t-caption);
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
    color: var(--accent-text);
    flex-shrink: 0;
    margin-left: auto;
  }

  .ov-picker-empty {
    padding: 14px;
    text-align: center;
    font-size: var(--t-caption);
    color: var(--text-3);
  }
</style>
