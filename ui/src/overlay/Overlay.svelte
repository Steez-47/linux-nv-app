<script lang="ts">
  import { onMount } from 'svelte'
  import { api, errorMessage, events, isTauri } from '../lib/api'
  import { applyAppearance, STEEZ_THEMES } from '../lib/stores/app.svelte'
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
  import TabBar, { type OverlayTab } from './components/TabBar.svelte'
  import TelemetryStrip from './components/TelemetryStrip.svelte'
  import ToastStack, { type ToastItem } from './components/ToastStack.svelte'

  const TAB_ORDER: OverlayTab[] = ['dlss', 'game', 'gpu', 'info']
  const MAX_HISTORY = 28
  const THEME_IDS = new Set<string>([...STEEZ_THEMES.map((t) => t.id), 'light', 'dark', 'system'])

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
    const theme: ThemeMode | null = themeRaw && THEME_IDS.has(themeRaw) ? (themeRaw as ThemeMode) : null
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
  let globalValues = $state<Record<string, import('../lib/types').Json>>({})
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

  function applySettingsToRoot(s: AppSettings) {
    applyAppearance(s)
    document.documentElement.style.setProperty(
      '--ov-opacity',
      String(Math.max(0.3, Math.min(1, s.overlayOpacity ?? 0.92))),
    )
  }

  let position = $derived<OverlayPosition>(settings?.overlayPosition ?? 'right')

  let matchedGame = $derived.by(() => {
    if (selectedProfileId === GLOBAL_PROFILE_ID) return null
    return games.find((g) => g.id === selectedProfileId) ?? null
  })

  async function loadProfile(pid: string) {
    profileLoading = true
    try {
      const [ctls, glob] = await Promise.all([
        api.profileControls(pid),
        pid === GLOBAL_PROFILE_ID ? Promise.resolve(null) : api.profileControls(GLOBAL_PROFILE_ID).catch(() => null),
      ])
      profileControls = ctls
      if (glob) {
        globalValues = Object.fromEntries(glob.map((c) => [c.id, c.value]))
      } else if (pid === GLOBAL_PROFILE_ID) {
        globalValues = Object.fromEntries(ctls.map((c) => [c.id, c.value]))
      }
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
      const [ctls, presets] = await Promise.all([api.gameSettings(pid), api.gamePresets(pid)])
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
    const items = Array.from(panelEl.querySelectorAll<HTMLElement>('[data-nav-item="true"]')).filter(
      (el) => el.offsetParent !== null,
    )
    if (items.length === 0) return

    const cur = document.activeElement as HTMLElement | null
    const curRow = cur?.closest<HTMLElement>('[data-nav-item="true"]') ?? null
    const idx = curRow ? items.indexOf(curRow) : -1
    const nextIdx =
      idx < 0 ? (dir > 0 ? 0 : items.length - 1) : (idx + dir + items.length) % items.length

    const target = items[nextIdx]
    target.focus({ preventScroll: false })
    target.scrollIntoView({ block: 'nearest', behavior: settings?.reduceMotion ? 'auto' : 'smooth' })
  }

  function handleWindowKeyDown(e: KeyboardEvent) {
    const inTextInput =
      e.target instanceof HTMLInputElement && (e.target.type === 'text' || e.target.type === 'search')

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
          if (gameParam) selectedProfileId = gameParam
        }

        if (selectedProfileId === GLOBAL_PROFILE_ID && status.activeGame?.gameId) {
          selectedProfileId = status.activeGame.gameId
        }

        await Promise.all([loadProfile(selectedProfileId), loadGameSettings(selectedProfileId), loadGpuControls()])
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
          if (pid === selectedProfileId || pid === GLOBAL_PROFILE_ID) loadProfile(selectedProfileId)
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

{#if !isTauri}
  <div class="ov-dev-backdrop" aria-hidden="true">
    <div class="wallpaper">
      <div class="blob b1"></div>
      <div class="blob b2"></div>
      <div class="blob b3"></div>
      <div class="blob b4"></div>
    </div>

    {#if !visible}
      <button
        type="button"
        class="btn btn--secondary btn--sm ov-dev-restore"
        onclick={() => api.overlaySetVisible(true)}
      >
        Overlay hidden · Press Alt+Z or click to show
      </button>
    {/if}

    {#if devBarOpen}
      <div class="ov-dev-bar">
        <button
          type="button"
          class="btn btn--secondary btn--sm "
          onclick={() => {
            if (!settings) return
            const ids = STEEZ_THEMES.map((t) => t.id)
            const cur = ids.indexOf(settings.theme as any)
            const nextTheme = ids[(cur + 1) % ids.length]
            settings = { ...settings, theme: nextTheme }
            applySettingsToRoot(settings)
          }}
        >
          Theme: {settings?.theme ?? 'noir'}
        </button>
        <button
          type="button"
          class="btn btn--secondary btn--sm "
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
          inheritedValues={globalValues}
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
  .ov-dev-backdrop {
    background: var(--rail);
    position: fixed;
    inset: 0;
    z-index: 0;
    overflow: hidden;
  }

  .ov-dev-restore {
    position: fixed;
    bottom: 18px;
    right: 18px;
    z-index: 2;
  }

  .ov-dev-bar {
    position: fixed;
    bottom: 14px;
    left: 14px;
    z-index: 60;
    display: flex;
    gap: 6px;
  }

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

  .ov-panel {
    position: relative;
    width: min(400px, 100%);
    height: 100%;
    max-height: 100%;
    display: flex;
    flex-direction: column;
    overflow: hidden;
    contain: layout paint;
    border-radius: var(--r-xl);
    background: var(--ov-panel-bg);
    -webkit-backdrop-filter: none;
    backdrop-filter: none;
    box-shadow: var(--shadow-4), inset 0 0 0 var(--stroke-w) var(--edge);

    opacity: 0;
    pointer-events: none;
    transition:
      opacity var(--dur-2) var(--ease-out),
      transform var(--dur-2) var(--spring);
  }

  .ov-panel[data-pos='right'] {
    transform: translateX(24px) scale(0.985);
  }

  .ov-panel[data-pos='left'] {
    transform: translateX(-24px) scale(0.985);
  }

  .ov-panel[data-pos='center'] {
    height: min(696px, 100%);
    transform: scale(0.94) translateY(8px);
  }

  .ov-panel.is-visible {
    opacity: 1;
    transform: none;
    pointer-events: auto;
  }

  .ov-content {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    padding: 6px 14px 16px;
  }
</style>
