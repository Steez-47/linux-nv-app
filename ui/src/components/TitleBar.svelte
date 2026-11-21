<script lang="ts">
  import {
    Gamepad2,
    Minus,
    Moon,
    PanelLeftClose,
    PanelLeftOpen,
    Square,
    Sun,
    X,
  } from '@lucide/svelte'
  import { win } from '../lib/api'
  import { app } from '../lib/stores/app.svelte'
  import { telemetry } from '../lib/stores/telemetry.svelte'

  const PAGE_TITLES: Record<string, string> = {
    dashboard: 'Dashboard',
    games: 'Games',
    'dlss-global': 'DLSS Global Profile',
    'gpu-tuning': 'GPU Tuning',
    overlay: 'In-Game Overlay',
    settings: 'Settings',
  }

  const latest = $derived(telemetry.latest(app.selectedGpuIndex))

  function onBarMouseDown(e: MouseEvent) {
    if (e.button !== 0) return
    const target = e.target as HTMLElement
    if (target.closest('button, a, input, [data-no-drag]')) return
    win.startDragging()
  }

  function onBarDblClick(e: MouseEvent) {
    const target = e.target as HTMLElement
    if (target.closest('button, a, input, [data-no-drag]')) return
    win.toggleMaximize()
  }
</script>

<!-- svelte-ignore a11y_no_static_element_interactions -->
<header class="titlebar" onmousedown={onBarMouseDown} ondblclick={onBarDblClick}>
  <div class="left">
    <button
      type="button"
      class="icon-btn"
      aria-label={app.sidebarCollapsed ? 'Expand sidebar' : 'Collapse sidebar'}
      title={app.sidebarCollapsed ? 'Expand sidebar' : 'Collapse sidebar'}
      onclick={() => (app.sidebarCollapsed = !app.sidebarCollapsed)}
    >
      {#if app.sidebarCollapsed}
        <PanelLeftOpen size={16} />
      {:else}
        <PanelLeftClose size={16} />
      {/if}
    </button>

    <div class="brand">
      <span class="emblem" aria-hidden="true">
        <svg width="16" height="16" viewBox="0 0 24 24" fill="none">
          <path
            d="M4 17V7l5.5 7.5V7M14 7l3 10 3-10"
            stroke="currentColor"
            stroke-width="2.3"
            stroke-linecap="round"
            stroke-linejoin="round"
          />
        </svg>
      </span>
      <span class="brand-name">NV Control</span>
    </div>

    <span class="sep" aria-hidden="true">/</span>
    <span class="crumb">{PAGE_TITLES[app.route.page] ?? 'NV Control'}</span>
  </div>

  <div class="right">
    {#if app.activeGame && app.route.page !== 'dashboard'}
      <button
        type="button"
        class="status-pill active-game"
        title="Active game detected — click to configure"
        onclick={() => {
          if (app.activeGame?.gameId) app.openGame(app.activeGame.gameId)
          else app.navigate('games')
        }}
      >
        <span class="live-dot"></span>
        <Gamepad2 size={13} />
        <span class="pill-text">{app.activeGame.name}</span>
      </button>
    {/if}

    {#if latest && app.route.page !== 'dashboard'}
      <button
        type="button"
        class="status-pill mono"
        title="Jump to live GPU telemetry"
        onclick={() => app.navigate('dashboard')}
      >
        <span>{app.formatTemp(latest.temperatureC)}</span>
        <span class="dot-sep">·</span>
        <span>{latest.gpuUtilPct ?? 0}%</span>
        <span class="dot-sep">·</span>
        <span>{latest.powerDrawW != null ? `${Math.round(latest.powerDrawW)}W` : '—'}</span>
      </button>
    {/if}

    <button
      type="button"
      class="icon-btn"
      aria-label="Toggle light or dark theme"
      title={app.resolvedTheme === 'dark' ? 'Switch to light mode' : 'Switch to dark mode'}
      onclick={() => app.toggleThemeQuick()}
    >
      {#if app.resolvedTheme === 'dark'}
        <Sun size={15} />
      {:else}
        <Moon size={15} />
      {/if}
    </button>

    <div class="win-controls">
      <button type="button" class="win-btn" aria-label="Minimize" title="Minimize" onclick={() => win.minimize()}>
        <Minus size={14} />
      </button>
      <button type="button" class="win-btn" aria-label="Maximize" title="Maximize" onclick={() => win.toggleMaximize()}>
        <Square size={11} />
      </button>
      <button type="button" class="win-btn close" aria-label="Close" title="Close" onclick={() => win.close()}>
        <X size={14} />
      </button>
    </div>
  </div>
</header>

<style>
  .titlebar {
    height: 46px;
    padding: 0 12px 0 14px;
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 12px;
    border-bottom: 1px solid var(--divider);
    flex-shrink: 0;
    position: relative;
    z-index: 20;
    isolation: isolate;
  }

  .titlebar::before {
    content: '';
    position: absolute;
    inset: 0;
    z-index: -1;
    background: var(--titlebar-bg);
    backdrop-filter: blur(var(--glass-blur)) saturate(var(--glass-saturate));
    -webkit-backdrop-filter: blur(var(--glass-blur)) saturate(var(--glass-saturate));
    pointer-events: none;
  }

  .left,
  .right {
    display: flex;
    align-items: center;
    gap: 8px;
    min-width: 0;
  }

  .brand {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    margin-left: 2px;
  }

  .emblem {
    width: 24px;
    height: 24px;
    border-radius: 7px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    background: linear-gradient(145deg, rgb(var(--accent-rgb) / 0.96), rgb(var(--accent-rgb) / 0.62));
    color: var(--accent-contrast);
    box-shadow:
      0 1px 0 rgb(255 255 255 / 0.45) inset,
      0 4px 14px -4px rgb(var(--accent-rgb) / 0.75);
    flex-shrink: 0;
  }

  .brand-name {
    font-size: 13.5px;
    font-weight: 680;
    letter-spacing: -0.02em;
    color: var(--text);
  }

  .sep {
    color: var(--text-3);
    font-size: 13px;
  }

  .crumb {
    font-size: 12.5px;
    font-weight: 500;
    color: var(--text-2);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .status-pill {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    height: 27px;
    padding: 0 10px;
    border-radius: 999px;
    border: 1px solid var(--glass-border);
    background: var(--surface-pill);
    color: var(--text-2);
    font-family: inherit;
    font-size: 11.5px;
    font-weight: 560;
    cursor: pointer;
    transition:
      background var(--dur-fast),
      border-color var(--dur-fast),
      color var(--dur-fast),
      transform var(--dur-fast) var(--ease-spring);
  }

  .status-pill:hover {
    background: var(--glass-bg-hover);
    border-color: var(--glass-highlight);
    color: var(--text);
  }

  .status-pill:active {
    transform: scale(0.97);
  }

  .status-pill.active-game {
    background: rgb(var(--accent-rgb) / 0.12);
    border-color: rgb(var(--accent-rgb) / 0.32);
    color: var(--text);
  }

  .pill-text {
    max-width: 170px;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .dot-sep {
    color: var(--text-3);
  }

  .icon-btn {
    width: 30px;
    height: 30px;
    border-radius: var(--radius-xs);
    border: 1px solid transparent;
    background: transparent;
    color: var(--text-2);
    display: inline-flex;
    align-items: center;
    justify-content: center;
    cursor: pointer;
    transition:
      background var(--dur-fast),
      color var(--dur-fast),
      transform var(--dur-fast) var(--ease-spring);
  }

  .icon-btn:hover {
    background: var(--surface-pill);
    color: var(--text);
  }

  .icon-btn:active {
    transform: scale(0.94);
  }

  .win-controls {
    display: inline-flex;
    align-items: center;
    gap: 3px;
    margin-left: 4px;
    padding-left: 8px;
    border-left: 1px solid var(--divider);
  }

  .win-btn {
    width: 28px;
    height: 28px;
    border-radius: 8px;
    border: none;
    background: transparent;
    color: var(--text-2);
    display: inline-flex;
    align-items: center;
    justify-content: center;
    cursor: pointer;
    transition:
      background var(--dur-fast),
      color var(--dur-fast),
      transform var(--dur-fast) var(--ease-spring);
  }

  .win-btn:hover {
    background: var(--surface-pill);
    color: var(--text);
  }

  .win-btn.close:hover {
    background: rgb(255 92 108 / 0.22);
    color: var(--danger);
  }

  .win-btn:active {
    transform: scale(0.92);
  }

  @media (max-width: 820px) {
    .pill-text {
      max-width: 110px;
    }
  }
</style>
