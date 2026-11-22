<script lang="ts">
  import { onMount } from 'svelte'
  import { api, errorMessage, events, isTauri } from '../lib/api'
  import {
    GLOBAL_PROFILE_ID,
    type ActiveGame,
    type AppSettings,
    type Control,
    type Game,
    type GpuInfo,
    type GpuTelemetry,
    type OverlayPosition,
    type OverlayStatus,
    type SystemInfo,
    type ThemeMode,
  } from '../lib/types'
  import DlssTab from './components/DlssTab.svelte'
  import GameTab from './components/GameTab.svelte'
  import GpuTab from './components/GpuTab.svelte'
  import InfoTab from './components/InfoTab.svelte'
  import OverlayHeader from './components/OverlayHeader.svelte'
  import OverlayIcon from './components/OverlayIcon.svelte'
  import TabBar, { type OverlayTab } from './components/TabBar.svelte'
  import TelemetryStrip from './components/TelemetryStrip.svelte'
  import ToastStack, { type ToastItem } from './components/ToastStack.svelte'

  const TAB_ORDER: OverlayTab[] = ['dlss', 'game', 'gpu', 'info']
  const MAX_HISTORY = 28

  function readDevParams() {
    if (isTauri || typeof window === 'undefined') {
      return {
        tab: 'dlss' as OverlayTab,
        game: null as string | null,
        theme: null as ThemeMode | null,
        pos: null as OverlayPosition | null,
        hidden: false,
      }
    }
    const p = new URLSearchParams(window.location.search)
    const tabRaw = p.get('tab') as OverlayTab | null
    const themeRaw = p.get('theme')
    const posRaw = p.get('pos')
    const theme: ThemeMode | null =
      themeRaw === 'light' || themeRaw === 'dark' || themeRaw === 'system' ? themeRaw : null
    const pos: OverlayPosition | null =
      posRaw === 'left' || posRaw === 'right' || posRaw === 'center' ? posRaw : null
    return {
      tab: tabRaw && TAB_ORDER.includes(tabRaw) ? tabRaw : ('dlss' as OverlayTab),
      game: p.get('game'),
      theme,
      pos,
      hidden: p.get('hidden') === '1',
    }
  }

  const devInit = readDevParams()

  let settings = $state<AppSettings | null>(null)
  let overlayStatus = $state<OverlayStatus | null>(null)
  let systemInfo = $state<SystemInfo | null>(null)
  let gpu = $state<GpuInfo | null>(null)
  let games = $state<Game[]>([])
  let activeGame = $state<ActiveGame | null>(null)
  let selectedProfileId = $state<string>(devInit.game ?? GLOBAL_PROFILE_ID)

  let telemetry = $state<GpuTelemetry | null>(null)
  let telemetryHistory = $state<GpuTelemetry[]>([])
  let telemetryBuffer: GpuTelemetry[] = []

  let profileControls = $state<Control[]>([])
  let profileLoading = $state(false)
  let gameControls = $state<Control[]>([])
  let gamePresets = $state<string[]>([])
  let gameLoading = $state(false)
  let gpuControls = $state<Control[]>([])
  let gpuLoading = $state(false)

  let visible = $state(!isTauri && !devInit.hidden)
  let activeTab = $state<OverlayTab>(devInit.tab)
  let pickerOpen = $state(false)
  let toasts = $state<ToastItem[]>([])
  let scrollEl = $state<HTMLElement | null>(null)
  let panelEl = $state<HTMLElement | null>(null)
  let devBarOpen = $state(false)
  let toastSeq = 0

  function pushToast(kind: 'error' | 'info' | 'success', message: string) {
    const id = ++toastSeq
    toasts = [...toasts.slice(-2), { id, kind, message }]
    setTimeout(() => {
      toasts = toasts.filter((t) => t.id !== id)
    }, 3600)
  }

  function hexToRgbTuple(hex: string): string | null {
    const clean = hex.trim().replace(/^#/, '')
    if (!/^[0-9a-fA-F]{6}$/.test(clean)) return null
    const r = parseInt(clean.slice(0, 2), 16)
    const g = parseInt(clean.slice(2, 4), 16)
    const b = parseInt(clean.slice(4, 6), 16)
    return `${r} ${g} ${b}`
  }

  function applySettingsToRoot(s: AppSettings) {
    const root = document.documentElement
    const prefersLight = window.matchMedia?.('(prefers-color-scheme: light)').matches ?? false
    const resolvedTheme = s.theme === 'system' ? (prefersLight ? 'light' : 'dark') : s.theme
    root.dataset.theme = resolvedTheme
    root.dataset.reduceTransparency = String(Boolean(s.reduceTransparency))
    root.dataset.reduceMotion = String(Boolean(s.reduceMotion))
    root.style.setProperty('--ov-opacity', String(Math.max(0.25, Math.min(1, s.overlayOpacity ?? 0.92))))

    const rgb = hexToRgbTuple(s.accentColor)
    if (rgb) {
      root.style.setProperty('--accent', s.accentColor)
      root.style.setProperty('--accent-rgb', rgb)
    }
  }

  let position = $derived<OverlayPosition>(settings?.overlayPosition ?? 'right')

  let matchedGame = $derived.by(() => {
    if (selectedProfileId === GLOBAL_PROFILE_ID) return null
    return games.find((g) => g.id === selectedProfileId) ?? null
  })

  async function loadProfile(pid: string) {
    profileLoading = true
    try {
      profileControls = await api.profileControls(pid)
    } catch (e) {
      pushToast('error', errorMessage(e))
    } finally {
      profileLoading = false
    }
  }

  async function loadGameSettings(pid: string) {
    if (pid === GLOBAL_PROFILE_ID) {
      gameControls = []
      gamePresets = []
      return
    }
    gameLoading = true
    try {
      const [ctls, presets] = await Promise.all([
        api.gameSettings(pid),
        api.gamePresets(pid),
      ])
      gameControls = ctls
      gamePresets = presets
    } catch (e) {
      pushToast('error', errorMessage(e))
    } finally {
      gameLoading = false
    }
  }

  async function loadGpuControls() {
    gpuLoading = true
    try {
      gpuControls = await api.gpuControls(0)
    } catch (e) {
      pushToast('error', errorMessage(e))
    } finally {
      gpuLoading = false
    }
  }

  async function selectProfile(pid: string) {
    selectedProfileId = pid
    await Promise.all([loadProfile(pid), loadGameSettings(pid)])
  }

  async function closeOverlay() {
    pickerOpen = false
    visible = false
    try {
      await api.overlaySetVisible(false)
    } catch (e) {
      pushToast('error', errorMessage(e))
    }
  }

  async function openMainWindow() {
    if (isTauri) {
      try {
        const { WebviewWindow } = await import('@tauri-apps/api/webviewWindow')
        const mainWin = await WebviewWindow.getByLabel('main')
        if (mainWin) {
          await mainWin.show()
          await mainWin.unminimize()
          await mainWin.setFocus()
          return
        }
        pushToast('error', 'Main window handle not found')
      } catch (e) {
        pushToast('error', errorMessage(e))
      }
    } else {
      pushToast('info', 'Main window opens at / in the desktop app')
    }
  }

  function pushTelemetry(sample: GpuTelemetry) {
    telemetryBuffer = [...telemetryBuffer.slice(-(MAX_HISTORY - 1)), sample]
    if (!visible) return
    telemetry = sample
    telemetryHistory = telemetryBuffer
  }

  function flushTelemetryBuffer() {
    if (telemetryBuffer.length > 0) {
      telemetry = telemetryBuffer[telemetryBuffer.length - 1]
      telemetryHistory = telemetryBuffer
    }
  }

  function stepTab(dir: -1 | 1) {
    const idx = TAB_ORDER.indexOf(activeTab)
    const next = (idx + dir + TAB_ORDER.length) % TAB_ORDER.length
    activeTab = TAB_ORDER[next]
    queueMicrotask(() => {
      if (scrollEl) scrollEl.scrollTop = 0
    })
  }

  function moveRowFocus(dir: -1 | 1) {
    if (!panelEl) return
    const items = Array.from(
      panelEl.querySelectorAll<HTMLElement>('[data-nav-item="true"]'),
    ).filter((el) => el.offsetParent !== null)
    if (items.length === 0) return

    const cur = document.activeElement as HTMLElement | null
    const curRow = cur?.closest<HTMLElement>('[data-nav-item="true"]') ?? null
    const idx = curRow ? items.indexOf(curRow) : -1
    const nextIdx =
      idx < 0
        ? dir > 0
          ? 0
          : items.length - 1
        : (idx + dir + items.length) % items.length

    const target = items[nextIdx]
    target.focus({ preventScroll: false })
    target.scrollIntoView({ block: 'nearest', behavior: settings?.reduceMotion ? 'auto' : 'smooth' })
  }

  function handleWindowKeyDown(e: KeyboardEvent) {
    const inTextInput =
      e.target instanceof HTMLInputElement &&
      (e.target.type === 'text' || e.target.type === 'search')

    if (!isTauri && e.altKey && (e.key === 'z' || e.key === 'Z')) {
      e.preventDefault()
      api.overlayToggle().catch(() => {
        visible = !visible
      })
      return
    }

    if (!isTauri && e.ctrlKey && e.shiftKey && (e.key === 'd' || e.key === 'D')) {
      e.preventDefault()
      devBarOpen = !devBarOpen
      return
    }

    if (!visible) return

    if (e.key === 'Escape') {
      if (pickerOpen) {
        e.preventDefault()
        pickerOpen = false
        return
      }
      e.preventDefault()
      closeOverlay()
      return
    }

    if (inTextInput) return

    if (e.key === 'q' || e.key === 'Q' || e.key === '[') {
      e.preventDefault()
      stepTab(-1)
    } else if (e.key === 'e' || e.key === 'E' || e.key === ']') {
      e.preventDefault()
      stepTab(1)
    } else if (e.key === 'ArrowDown') {
      e.preventDefault()
      moveRowFocus(1)
    } else if (e.key === 'ArrowUp') {
      e.preventDefault()
      moveRowFocus(-1)
    }
  }

  function applyDevQueryOverrides(base: AppSettings): AppSettings {
    if (isTauri) return base
    const next = { ...base }
    if (devInit.theme) next.theme = devInit.theme
    if (devInit.pos) next.overlayPosition = devInit.pos
    return next
  }

  onMount(() => {
    const unsubs: (() => void)[] = []
    const media = window.matchMedia?.('(prefers-color-scheme: light)')
    const onMediaChange = () => {
      if (settings) applySettingsToRoot(settings)
    }
    media?.addEventListener('change', onMediaChange)

    ;(async () => {
      try {
        const [s, status, sys, gpus, gameList, initialTelem] = await Promise.all([
          api.settingsGet(),
          api.overlayStatus(),
          api.systemInfo().catch(() => null),
          api.gpuList().catch(() => [] as GpuInfo[]),
          api.gamesList().catch(() => [] as Game[]),
          api.gpuTelemetry(0).catch(() => null),
        ])

        const effectiveSettings = applyDevQueryOverrides(s)
        settings = effectiveSettings
        applySettingsToRoot(effectiveSettings)

        overlayStatus = status
        systemInfo = sys
        gpu = gpus[0] ?? null
        games = gameList
        activeGame = status.activeGame
        if (initialTelem) pushTelemetry(initialTelem)

        if (isTauri) {
          visible = status.visible
          if (visible) flushTelemetryBuffer()
        } else {
          const params = new URLSearchParams(window.location.search)
          if (params.get('hidden') !== '1') {
            visible = true
            flushTelemetryBuffer()
            api.overlaySetVisible(true).catch(() => {})
          }
          const gameParam = params.get('game')
          if (gameParam) {
            selectedProfileId = gameParam
          }
        }

        if (selectedProfileId === GLOBAL_PROFILE_ID && status.activeGame?.gameId) {
          selectedProfileId = status.activeGame.gameId
        }

        await Promise.all([
          loadProfile(selectedProfileId),
          loadGameSettings(selectedProfileId),
          loadGpuControls(),
        ])
      } catch (e) {
        pushToast('error', errorMessage(e))
      }

      unsubs.push(
        await events.onSettingsChanged((s) => {
          settings = s
          applySettingsToRoot(s)
        }),
      )
      unsubs.push(
        await events.onOverlayVisibility((v) => {
          visible = v
          if (v) flushTelemetryBuffer()
          else pickerOpen = false
        }),
      )
      unsubs.push(
        await events.onActiveGame((g) => {
          activeGame = g
          if (g?.gameId && selectedProfileId === GLOBAL_PROFILE_ID) {
            selectProfile(g.gameId)
          }
        }),
      )
      unsubs.push(
        await events.onTelemetry((list) => {
          if (list[0]) pushTelemetry(list[0])
        }),
      )
      unsubs.push(
        await events.onProfileChanged((pid) => {
          if (pid === selectedProfileId) loadProfile(pid)
        }),
      )
    })()

    return () => {
      media?.removeEventListener('change', onMediaChange)
      unsubs.forEach((fn) => fn())
    }
  })
</script>

<svelte:window onkeydown={handleWindowKeyDown} />

<!-- Dev-only simulated game frame backdrop (never shown inside Tauri) -->
{#if !isTauri}
  <div class="ov-dev-backdrop" aria-hidden="true">
    <div class="ov-dev-sky"></div>
    <div class="ov-dev-sun"></div>
    <div class="ov-dev-grid"></div>
    <div class="ov-dev-mountain m1"></div>
    <div class="ov-dev-mountain m2"></div>
    <div class="ov-dev-hud-sample top-left">
      <span class="badge">MISSION: BLACKWATER RIDGE</span>
      <strong>142 FPS · DX12 / VKD3D</strong>
    </div>
    <div class="ov-dev-hud-sample bottom-left">
      <div class="hp-bar"><span></span></div>
      <small>AMMO 24 / 120 · STAMINA 92%</small>
    </div>
    <div class="ov-dev-crosshair">+</div>

    {#if !visible}
      <button
        type="button"
        class="ov-dev-restore"
        onclick={() => api.overlaySetVisible(true)}
      >
        Overlay hidden · Press Alt+Z or click to show
      </button>
    {/if}

    {#if devBarOpen}
      <div class="ov-dev-bar">
        <button
          type="button"
          onclick={() => {
            if (!settings) return
            const next = { ...settings, theme: settings.theme === 'light' ? 'dark' : 'light' } as AppSettings
            settings = next
            applySettingsToRoot(next)
          }}
        >
          Theme: {settings?.theme ?? 'dark'}
        </button>
        <button
          type="button"
          onclick={() => {
            if (!settings) return
            const order: OverlayPosition[] = ['right', 'left', 'center']
            const nextPos = order[(order.indexOf(settings.overlayPosition) + 1) % order.length]
            settings = { ...settings, overlayPosition: nextPos }
          }}
        >
          Pos: {position}
        </button>
      </div>
    {/if}
  </div>
{/if}

<!-- Main transparent overlay stage -->
<!-- svelte-ignore a11y_click_events_have_key_events -->
<!-- svelte-ignore a11y_no_static_element_interactions -->
<div
  class="ov-stage"
  class:is-visible={visible}
  data-pos={position}
  onclick={(e) => {
    if (e.target === e.currentTarget && visible) closeOverlay()
  }}
>
  <aside
    bind:this={panelEl}
    class="ov-panel"
    class:is-visible={visible}
    data-pos={position}
    aria-label="NV Control In-Game Overlay"
    aria-hidden={!visible}
  >
    <div class="ov-specular-layer" aria-hidden="true"></div>

    <OverlayHeader
      {activeGame}
      {games}
      {selectedProfileId}
      bind:pickerOpen
      onSelectProfile={selectProfile}
      onClose={closeOverlay}
    />

    {#if settings?.overlayShowTelemetry ?? true}
      <TelemetryStrip
        {telemetry}
        history={telemetryHistory}
        tempUnit={settings?.temperatureUnit ?? 'c'}
      />
    {/if}

    <TabBar {activeTab} onSelect={(t) => (activeTab = t)} />

    <main bind:this={scrollEl} class="ov-content ov-scroll">
      {#if activeTab === 'dlss'}
        <DlssTab
          profileId={selectedProfileId}
          game={matchedGame}
          controls={profileControls}
          loading={profileLoading}
          onControlsUpdated={(next) => (profileControls = next)}
          onToast={pushToast}
        />
      {:else if activeTab === 'game'}
        <GameTab
          profileId={selectedProfileId}
          game={matchedGame}
          controls={gameControls}
          presets={gamePresets}
          loading={gameLoading}
          onControlsUpdated={(next) => (gameControls = next)}
          onPickGame={() => (pickerOpen = true)}
          onOpenMain={openMainWindow}
          onToast={pushToast}
        />
      {:else if activeTab === 'gpu'}
        <GpuTab
          {gpu}
          controls={gpuControls}
          loading={gpuLoading}
          onControlsUpdated={(next) => (gpuControls = next)}
          onToast={pushToast}
        />
      {:else}
        <InfoTab
          status={overlayStatus}
          {systemInfo}
          {gpu}
          onOpenMain={openMainWindow}
          onToast={pushToast}
        />
      {/if}
    </main>

    <ToastStack
      {toasts}
      onDismiss={(id) => (toasts = toasts.filter((t) => t.id !== id))}
    />
  </aside>
</div>

<style>
  /* Dev-only busy background so glass blur/contrast can be inspected over bright & dark areas */
  .ov-dev-backdrop {
    position: fixed;
    inset: 0;
    z-index: 0;
    overflow: hidden;
    background: #101722;
  }

  .ov-dev-sky {
    position: absolute;
    inset: 0;
    background:
      radial-gradient(circle at 72% 18%, #ffe79a 0%, #ff8b5e 22%, #6842c2 54%, #101829 88%),
      linear-gradient(125deg, #00e5ff 0%, #ff3d81 50%, #0d1321 100%);
    opacity: 0.92;
  }

  .ov-dev-sun {
    position: absolute;
    top: 8%;
    right: 14%;
    width: 150px;
    height: 150px;
    border-radius: 999px;
    background: radial-gradient(circle, #fffbe0 0%, #ffd166 48%, transparent 72%);
    filter: blur(2px);
  }

  .ov-dev-grid {
    position: absolute;
    left: -20%;
    right: -20%;
    bottom: -10%;
    height: 55%;
    background-image:
      linear-gradient(rgb(0 255 200 / 0.28) 1px, transparent 1px),
      linear-gradient(90deg, rgb(255 80 180 / 0.25) 1px, transparent 1px);
    background-size: 34px 34px;
    transform: perspective(360px) rotateX(62deg);
  }

  .ov-dev-mountain {
    position: absolute;
    bottom: 26%;
    width: 75%;
    height: 220px;
    background: linear-gradient(180deg, #2d1f4d 0%, #0e1320 100%);
    clip-path: polygon(0% 100%, 28% 18%, 54% 62%, 78% 8%, 100% 100%);
    opacity: 0.92;
  }

  .ov-dev-mountain.m1 {
    left: -10%;
  }

  .ov-dev-mountain.m2 {
    right: -12%;
    background: linear-gradient(180deg, #1b365d 0%, #090d16 100%);
    opacity: 0.85;
  }

  .ov-dev-hud-sample {
    position: absolute;
    padding: 8px 12px;
    border-radius: 8px;
    background: rgb(0 0 0 / 0.45);
    color: #fff;
    font-size: 11px;
    display: flex;
    flex-direction: column;
    gap: 4px;
  }

  .ov-dev-hud-sample.top-left {
    top: 18px;
    left: 18px;
  }

  .ov-dev-hud-sample.top-left .badge {
    color: #ffd166;
    font-weight: 700;
    letter-spacing: 0.06em;
  }

  .ov-dev-hud-sample.bottom-left {
    bottom: 20px;
    left: 18px;
  }

  .hp-bar {
    width: 150px;
    height: 7px;
    background: rgb(255 255 255 / 0.2);
    border-radius: 4px;
    overflow: hidden;
  }

  .hp-bar span {
    display: block;
    width: 78%;
    height: 100%;
    background: #57d68d;
  }

  .ov-dev-crosshair {
    position: absolute;
    inset: 0;
    display: grid;
    place-items: center;
    font-size: 24px;
    color: rgb(255 255 255 / 0.5);
    pointer-events: none;
  }

  .ov-dev-restore {
    position: fixed;
    bottom: 18px;
    right: 18px;
    z-index: 2;
    padding: 9px 14px;
    border-radius: 999px;
    border: 1px solid rgb(118 185 0 / 0.6);
    background: rgb(15 20 26 / 0.88);
    color: #fff;
    font-family: var(--font-sans);
    font-size: 12px;
    font-weight: 600;
    cursor: pointer;
  }

  .ov-dev-bar {
    position: fixed;
    bottom: 14px;
    left: 14px;
    z-index: 60;
    display: flex;
    gap: 6px;
  }

  .ov-dev-bar button {
    padding: 5px 10px;
    border-radius: 8px;
    border: 1px solid rgb(255 255 255 / 0.25);
    background: rgb(12 16 22 / 0.85);
    color: #fff;
    font-size: 11px;
    cursor: pointer;
  }

  /* Overlay stage */
  .ov-stage {
    position: fixed;
    inset: 0;
    z-index: 10;
    padding: 10px;
    display: flex;
    align-items: stretch;
    justify-content: flex-end;
    background: transparent;
    pointer-events: none;
    transition: background var(--dur-med) var(--ease-out);
  }

  .ov-stage.is-visible {
    pointer-events: auto;
  }

  .ov-stage[data-pos='left'] {
    justify-content: flex-start;
  }

  .ov-stage[data-pos='right'] {
    justify-content: flex-end;
  }

  .ov-stage[data-pos='center'] {
    justify-content: center;
    align-items: center;
  }

  /* Liquid glass HUD panel (translucent over transparent overlay window; avoids
     expensive live backdrop-filter / filter:blur over running games) */
  .ov-panel {
    position: relative;
    width: min(400px, 100%);
    height: 100%;
    max-height: 100%;
    display: flex;
    flex-direction: column;
    overflow: hidden;
    contain: layout paint;
    border-radius: var(--radius-xl);
    background: var(--ov-panel-bg);
    border: 1px solid var(--ov-border);
    box-shadow: var(--ov-edge-glow);

    opacity: 0;
    pointer-events: none;
    transition:
      opacity var(--dur-med) var(--ease-out),
      transform var(--dur-med) var(--ease-spring);
  }

  .ov-panel[data-pos='right'] {
    transform: translateX(28px) scale(0.985);
  }

  .ov-panel[data-pos='left'] {
    transform: translateX(-28px) scale(0.985);
  }

  .ov-panel[data-pos='center'] {
    height: min(696px, 100%);
    transform: scale(0.92) translateY(10px);
  }

  .ov-panel.is-visible {
    opacity: 1;
    transform: translateX(0) translateY(0) scale(1);
    pointer-events: auto;
  }

  /* Specular top liquid-glass highlight sheen */
  .ov-specular-layer {
    position: absolute;
    inset: 0 0 auto 0;
    height: 110px;
    background: var(--ov-specular);
    pointer-events: none;
    z-index: 0;
  }

  .ov-panel > :not(.ov-specular-layer) {
    position: relative;
    z-index: 1;
  }

  .ov-content {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    padding: 6px 14px 16px;
  }
</style>
