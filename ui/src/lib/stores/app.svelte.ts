import { api, errorMessage, events } from '../api'
import type {
  ActiveGame,
  AppSettings,
  Game,
  GpuInfo,
  OverlayStatus,
  SteezTheme,
  SystemInfo,
  ThemeMode,
} from '../types'
import { toasts } from './toasts.svelte'

export type NavPage = 'dashboard' | 'games' | 'dlss-global' | 'gpu-tuning' | 'overlay'
export type SettingsSection = 'appearance' | 'telemetry' | 'behavior' | 'system' | 'updates'

export interface Route {
  page: NavPage
  gameId?: string
}

export const STEEZ_THEMES: {
  id: SteezTheme
  name: string
  scheme: 'dark' | 'light'
}[] = [
  { id: 'noir', name: 'Noir', scheme: 'dark' },
  { id: 'harbor', name: 'Harbor', scheme: 'dark' },
  { id: 'evergreen', name: 'Evergreen', scheme: 'dark' },
  { id: 'espresso', name: 'Espresso', scheme: 'dark' },
  { id: 'porcelain', name: 'Porcelain', scheme: 'light' },
  { id: 'paper', name: 'Paper', scheme: 'light' },
  { id: 'bubblegum', name: 'Bubblegum', scheme: 'light' },
  { id: 'tropic', name: 'Tropic', scheme: 'light' },
]

const VALID_THEMES = new Set<string>(STEEZ_THEMES.map((t) => t.id))
const STORAGE_KEY = 'nvctl.stz'

const DEFAULT_SETTINGS: AppSettings = {
  overlayHotkey: 'Alt+Z',
  overlayPosition: 'right',
  overlayOpacity: 0.92,
  overlayShowTelemetry: true,
  theme: 'noir',
  accentColor: '#f5f5f2',
  reduceTransparency: false,
  reduceMotion: false,
  highContrast: false,
  telemetryIntervalMs: 1000,
  startMinimized: false,
  closeToTray: true,
  autostart: false,
  temperatureUnit: 'c',
  applyGpuOnStart: false,
  checkDlssUpdates: true,
  checkAppUpdates: true,
}

export function resolveSteezTheme(mode: ThemeMode | string | undefined): SteezTheme {
  if (mode && VALID_THEMES.has(mode)) return mode as SteezTheme
  if (mode === 'light') return 'porcelain'
  if (mode === 'dark') return 'noir'
  if (mode === 'system') {
    if (typeof window !== 'undefined' && window.matchMedia?.('(prefers-color-scheme: light)').matches) {
      return 'porcelain'
    }
    return 'noir'
  }
  return 'noir'
}

function persistPrePaint(theme: SteezTheme, s: AppSettings) {
  try {
    localStorage.setItem(
      STORAGE_KEY,
      JSON.stringify({
        theme,
        transparency: s.reduceTransparency ? 'reduced' : undefined,
        motion: s.reduceMotion ? 'reduced' : undefined,
        contrast: s.highContrast ? 'more' : undefined,
      }),
    )
  } catch {
    // ignore
  }
}

export function applyAppearance(s: AppSettings) {
  if (typeof document === 'undefined') return
  const root = document.documentElement
  const theme = resolveSteezTheme(s.theme)
  root.dataset.theme = theme

  if (s.reduceTransparency) root.dataset.transparency = 'reduced'
  else delete root.dataset.transparency

  if (s.reduceMotion) root.dataset.motion = 'reduced'
  else delete root.dataset.motion

  if (s.highContrast) root.dataset.contrast = 'more'
  else delete root.dataset.contrast

  persistPrePaint(theme, s)
}

class AppStore {
  settings = $state<AppSettings>({ ...DEFAULT_SETTINGS })
  gpus = $state<GpuInfo[]>([])
  selectedGpuIndex = $state(0)
  activeGame = $state<ActiveGame | null>(null)
  systemInfo = $state<SystemInfo | null>(null)
  overlayStatus = $state<OverlayStatus | null>(null)
  games = $state.raw<Game[]>([])
  libraryLoading = $state(true)
  libraryError = $state('')
  private scan?: Promise<void>

  loadLibrary(refresh = false) {
    if (this.scan) return this.scan
    this.libraryLoading = true
    this.libraryError = ''
    this.scan = api.gamesList(refresh)
      .then((games) => { this.games = games })
      .catch((error) => { this.libraryError = errorMessage(error) })
      .finally(() => {
        this.scan = undefined
        this.libraryLoading = false
      })
    return this.scan
  }

  updateGame(game: Game) {
    this.games = this.games.map((g) => g.id === game.id ? game : g)
  }

  route = $state<Route>({ page: 'dashboard' })
  settingsOpen = $state(false)
  settingsSection = $state<SettingsSection>('appearance')
  ready = $state(false)

  selectedGpu = $derived(this.gpus.find((g) => g.index === this.selectedGpuIndex) ?? this.gpus[0] ?? null)
  resolvedTheme = $derived<SteezTheme>(resolveSteezTheme(this.settings.theme))
  themeMeta = $derived(STEEZ_THEMES.find((t) => t.id === this.resolvedTheme) ?? STEEZ_THEMES[0])

  private unlisteners: (() => void)[] = []
  private mediaQuery: MediaQueryList | null = null
  private mediaHandler: (() => void) | null = null

  async init() {
    // Slow game discovery and tool probes should not delay the live monitor.
    void this.loadLibrary()
    void api.systemInfo().then((sys) => { this.systemInfo = sys }).catch(() => {})

    if (typeof window !== 'undefined' && window.matchMedia) {
      this.mediaQuery = window.matchMedia('(prefers-color-scheme: light)')
      this.mediaHandler = () => {
        if (this.settings.theme === 'system') applyAppearance(this.settings)
      }
      this.mediaQuery.addEventListener('change', this.mediaHandler)
    }

    try {
      const [s, gpus, active, overlay] = await Promise.all([
        api.settingsGet().catch(() => DEFAULT_SETTINGS),
        api.gpuList().catch(() => []),
        api.activeGame().catch(() => null),
        api.overlayStatus().catch(() => null),
      ])
      const normalized: AppSettings = { ...DEFAULT_SETTINGS, ...s }
      if (typeof window !== 'undefined') {
        const q = new URLSearchParams(window.location.search).get('theme')
        if (q && VALID_THEMES.has(q)) normalized.theme = q as SteezTheme
      }
      this.settings = normalized
      applyAppearance(normalized)
      this.gpus = gpus
      if (gpus.length > 0) this.selectedGpuIndex = gpus[0].index
      this.activeGame = active
      this.overlayStatus = overlay
    } finally {
      this.ready = true
    }

    const u1 = await events.onSettingsChanged((s) => {
      const normalized: AppSettings = { ...DEFAULT_SETTINGS, ...s }
      this.settings = normalized
      applyAppearance(normalized)
    })
    const u2 = await events.onActiveGame((g) => {
      this.activeGame = g
    })
    const u3 = await events.onOverlayVisibility((visible) => {
      if (this.overlayStatus) {
        this.overlayStatus = { ...this.overlayStatus, visible }
      }
    })
    this.unlisteners.push(u1, u2, u3)
  }

  destroy() {
    for (const u of this.unlisteners) u()
    this.unlisteners = []
    if (this.mediaQuery && this.mediaHandler) {
      this.mediaQuery.removeEventListener('change', this.mediaHandler)
    }
  }

  private beforeLeave?: (proceed: () => void) => void

  // Restarting for an update must respect the same draft guards as navigation.
  withSavedEdits(proceed: () => void) {
    if (this.beforeLeave) this.beforeLeave(proceed)
    else proceed()
  }

  guardEdits(guard: (proceed: () => void) => void) {
    this.beforeLeave = guard
    return () => { if (this.beforeLeave === guard) this.beforeLeave = undefined }
  }

  navigate(page: NavPage, gameId?: string) {
    if (this.route.page === page && this.route.gameId === gameId) return
    this.withSavedEdits(() => { this.route = { page, gameId } })
  }

  openGame(gameId: string) {
    this.navigate('games', gameId)
  }

  openSettings(section?: SettingsSection) {
    if (section) this.settingsSection = section
    this.settingsOpen = true
  }

  closeSettings() {
    this.settingsOpen = false
  }

  async updateSettings(patch: Partial<AppSettings>, silent = false) {
    const prev = { ...this.settings }
    const next: AppSettings = { ...this.settings, ...patch }
    this.settings = next
    applyAppearance(next)
    try {
      const saved = await api.settingsSet(next)
      this.settings = { ...DEFAULT_SETTINGS, ...saved }
      applyAppearance(this.settings)
      if (!silent) toasts.success('Settings updated')
    } catch (e) {
      this.settings = prev
      applyAppearance(prev)
      toasts.error(errorMessage(e))
    }
  }

  setTheme(theme: SteezTheme) {
    if (theme !== this.settings.theme) void this.updateSettings({ theme }, true)
  }

  formatTemp(tempC: number | null | undefined): string {
    if (tempC == null) return '—'
    if (this.settings.temperatureUnit === 'f') {
      return `${Math.round((tempC * 9) / 5 + 32)}°F`
    }
    return `${Math.round(tempC)}°C`
  }

  tempValue(tempC: number | null | undefined): number | null {
    if (tempC == null) return null
    return this.settings.temperatureUnit === 'f' ? Math.round((tempC * 9) / 5 + 32) : Math.round(tempC)
  }

  tempUnit(): string {
    return this.settings.temperatureUnit === 'f' ? '°F' : '°C'
  }
}

export const app = new AppStore()
