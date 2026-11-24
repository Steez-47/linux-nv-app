<script lang="ts">
  import { Check, Gamepad2, Minus, Palette, Settings, Square, X } from '@lucide/svelte'
  import GlassSegmented from './GlassSegmented.svelte'
  import { win } from '../lib/api'
  import { app, STEEZ_THEMES, type NavPage } from '../lib/stores/app.svelte'
  import { telemetry } from '../lib/stores/telemetry.svelte'

  const NAV_OPTIONS: { value: NavPage; label: string }[] = [
    { value: 'dashboard', label: 'Overview' },
    { value: 'games', label: 'Games' },
    { value: 'dlss-global', label: 'Global Profile' },
    { value: 'gpu-tuning', label: 'GPU Tuning' },
    { value: 'overlay', label: 'Overlay' },
  ]

  let themeMenuOpen = $state(false)
  let themeWrapEl = $state<HTMLDivElement | null>(null)

  const latest = $derived(telemetry.latest(app.selectedGpuIndex))
  const shortGpu = $derived(
    app.selectedGpu?.name.replace(/^NVIDIA\s+GeForce\s+/i, '') ?? 'NV Control',
  )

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

  $effect(() => {
    if (!themeMenuOpen) return
    function onDocClick(e: PointerEvent) {
      if (themeWrapEl && !themeWrapEl.contains(e.target as Node)) {
        themeMenuOpen = false
      }
    }
    function onKey(e: KeyboardEvent) {
      if (e.key === 'Escape') themeMenuOpen = false
    }
    window.addEventListener('pointerdown', onDocClick)
    window.addEventListener('keydown', onKey)
    return () => {
      window.removeEventListener('pointerdown', onDocClick)
      window.removeEventListener('keydown', onKey)
    }
  })
</script>

<!-- STZ 4.2.01 · Floating glass title bar with integrated nav -->
<!-- svelte-ignore a11y_no_static_element_interactions -->
<header
  class="titlebar glass glass--thick"
  data-tauri-drag-region
  onmousedown={onBarMouseDown}
  ondblclick={onBarDblClick}
>
  <div class="tb-left" data-tauri-drag-region>
    <span class="brand" data-tauri-drag-region>
      <svg class="i i-sm" viewBox="0 0 24 24" aria-hidden="true">
        <path d="M4 17V7l5.5 8V7M14 7l3 10 3-10" />
      </svg>
      NV
    </span>
    <span class="title" data-tauri-drag-region>{shortGpu}</span>
    {#if latest?.pstate}
      <span class="badges" data-tauri-drag-region>
        <span class="badge mono">{latest.pstate}</span>
      </span>
    {/if}
  </div>

  <nav class="tb-center" aria-label="Primary sections" data-no-drag>
    <GlassSegmented
      options={NAV_OPTIONS}
      value={app.route.page}
      size="sm"
      ariaLabel="Navigation"
      onchange={(p) => app.navigate(p)}
    />
  </nav>

  <div class="tb-right" data-tauri-drag-region>
    {#if app.activeGame && app.route.page !== 'dashboard'}
      <button
        type="button"
        class="tb-game pressable"
        title="Active game — click to configure"
        onclick={() => {
          if (app.activeGame?.gameId) app.openGame(app.activeGame.gameId)
          else app.navigate('games')
        }}
      >
        <span class="live-dot" aria-hidden="true"></span>
        <Gamepad2 size={12} />
        <span class="tb-game-name">{app.activeGame.name}</span>
      </button>
    {/if}

    {#if latest && app.route.page !== 'dashboard'}
      <button
        type="button"
        class="tb-stat mono pressable"
        title="Jump to live GPU overview"
        onclick={() => app.navigate('dashboard')}
      >
        {app.formatTemp(latest.temperatureC)} · {latest.gpuUtilPct ?? 0}% · {latest.powerDrawW != null ? `${Math.round(latest.powerDrawW)}W` : '—'}
      </button>
    {/if}

    <div bind:this={themeWrapEl} class="theme-wrap" data-no-drag>
      <button
        type="button"
        class="icon-btn icon-btn--ghost icon-btn--sm pressable"
        aria-label="Theme · {app.themeMeta.name}"
        aria-haspopup="menu"
        aria-expanded={themeMenuOpen}
        data-tip="Theme · {app.themeMeta.name}"
        onclick={() => (themeMenuOpen = !themeMenuOpen)}
      >
        <Palette size={16} />
      </button>

      <div class="popup theme-pop" class:open={themeMenuOpen} role="menu" aria-label="Themes">
        <div class="menu-label">Theme</div>
        {#each STEEZ_THEMES as t, idx (t.id)}
          {@const active = app.resolvedTheme === t.id}
          <button
            type="button"
            class="menu-item"
            role="menuitemradio"
            aria-checked={active}
            style="--n: {idx}"
            onclick={(e) => {
              themeMenuOpen = false
              app.setTheme(t.id, e.currentTarget)
            }}
          >
            <span class="t-swatch" style="--a: {t.swatchA}; --b: {t.swatchB}"></span>
            <span class="t-name">{t.name}</span>
            <span class="t-scheme">{t.scheme}</span>
            <span class="mi-check"><Check size={14} /></span>
          </button>
        {/each}
      </div>
    </div>

    <button
      type="button"
      class="icon-btn icon-btn--ghost icon-btn--sm pressable"
      aria-label="Settings"
      data-tip="Settings · Ctrl+,"
      onclick={() => app.openSettings()}
    >
      <Settings size={16} />
    </button>

    <span class="tb-sep" aria-hidden="true"></span>

    <button
      type="button"
      class="icon-btn icon-btn--ghost icon-btn--sm pressable win-btn"
      aria-label="Minimize"
      onclick={() => win.minimize()}
    >
      <Minus size={14} />
    </button>
    <button
      type="button"
      class="icon-btn icon-btn--ghost icon-btn--sm pressable win-btn"
      aria-label="Maximize"
      onclick={() => win.toggleMaximize()}
    >
      <Square size={11} />
    </button>
    <button
      type="button"
      class="icon-btn icon-btn--ghost icon-btn--sm pressable win-btn win-close"
      aria-label="Close"
      onclick={() => win.close()}
    >
      <X size={14} />
    </button>
  </div>
</header>

<style>
  .titlebar {
    margin: 6px 6px 0;
    height: 44px;
    flex-shrink: 0;
    z-index: 30;
    display: grid;
    grid-template-columns: 1fr auto 1fr;
    align-items: center;
    gap: var(--s-2);
    padding: 0 4px 0 12px;
    border-radius: var(--r-lg);
  }

  .titlebar :global([data-tip]::after) {
    bottom: auto;
    top: calc(100% + 10px);
  }

  .tb-left {
    display: flex;
    align-items: center;
    gap: var(--s-2);
    min-width: 0;
  }

  .tb-center {
    display: flex;
    justify-content: center;
  }

  .tb-center :global(.seg) {
    padding: 2px;
    background: var(--fill);
  }

  .tb-center :global(.seg button) {
    height: 28px;
    padding: 0 11px;
    font-size: var(--t-caption);
  }

  .tb-center :global(.seg .liquid-thumb) {
    top: 2px;
    bottom: 2px;
  }

  .tb-right {
    display: flex;
    align-items: center;
    justify-content: flex-end;
    gap: var(--s-1);
    min-width: 0;
  }

  .brand {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    font: 600 var(--t-caption) / 1 var(--font-body);
    letter-spacing: 0.08em;
    color: var(--text-1);
    flex: none;
  }

  .title {
    margin-left: var(--s-1);
    font-size: var(--t-caption);
    font-weight: 500;
    color: var(--text-2);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    min-width: 0;
  }

  .badges {
    display: inline-flex;
    gap: 4px;
    flex: none;
  }

  .badges .badge {
    height: 20px;
    padding: 0 7px;
    font-size: 11px;
  }

  .tb-game {
    display: inline-flex;
    align-items: center;
    gap: 5px;
    height: 26px;
    padding: 0 9px;
    border-radius: var(--r-full);
    background: var(--accent-soft);
    color: var(--accent-text);
    font-size: 11px;
    font-weight: 600;
    white-space: nowrap;
    max-width: 160px;
  }

  .tb-game:hover {
    background: color-mix(in oklab, var(--accent) 28%, transparent);
  }

  .tb-game-name {
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .live-dot {
    width: 6px;
    height: 6px;
    border-radius: 50%;
    background: currentColor;
    flex: none;
  }

  .tb-stat {
    height: 26px;
    padding: 0 9px;
    border-radius: var(--r-sm);
    font-size: 11px;
    font-weight: 500;
    color: var(--text-2);
    white-space: nowrap;
  }

  .tb-stat:hover {
    background: var(--fill);
    color: var(--text-1);
  }

  .tb-sep {
    width: 1px;
    height: 18px;
    background: var(--hairline);
    margin: 0 3px;
    flex: none;
  }

  .win-btn {
    border-radius: var(--r-sm);
    color: var(--text-2);
  }

  .win-btn:hover {
    color: var(--text-1);
  }

  .win-close:hover {
    background: var(--danger);
    color: var(--danger-ink);
  }

  .theme-wrap {
    position: relative;
  }

  .theme-pop {
    right: 0;
    top: calc(100% + 8px);
    min-width: 210px;
    --origin: top right;
  }

  .t-swatch {
    width: 16px;
    height: 16px;
    border-radius: 50%;
    flex: none;
    background: conic-gradient(from 210deg, var(--a), var(--b), var(--a));
    box-shadow: inset 0 0 0 1px color-mix(in oklab, var(--text-1) 20%, transparent);
  }

  .t-name {
    font-weight: 500;
  }

  .t-scheme {
    margin-left: auto;
    font-size: 11px;
    color: var(--text-3);
    text-transform: capitalize;
  }

  .theme-pop .menu-item:hover .t-scheme {
    color: inherit;
    opacity: 0.75;
  }

  .theme-pop .mi-check {
    margin-left: 4px;
    display: inline-grid;
    place-items: center;
  }

  @media (max-width: 1080px) {
    .tb-game {
      display: none;
    }
  }

  @media (max-width: 960px) {
    .title,
    .badges,
    .tb-stat {
      display: none;
    }
  }
</style>
