import { api, errorMessage, events } from '../api'
import type {
  ActiveGame,
  AppSettings,
  GpuInfo,
  OverlayStatus,
  SteezTheme,
  SystemInfo,
  ThemeMode,
} from '../types'
import { toasts } from './toasts.svelte'

export type NavPage = 'dashboard' | 'games' | 'dlss-global' | 'gpu-tuning' | 'overlay'
export type SettingsSection = 'appearance' | 'telemetry' | 'behavior' | 'system'

export interface Route {
  page: NavPage
  gameId?: string
}

export interface SteezThemeMeta {
  id: SteezTheme
  code: string
  name: string
  pair: string
  traits: string
  scheme: 'dark' | 'light'
  swatchA: string
  swatchB: string
}

export const STEEZ_THEMES: SteezThemeMeta[] = [
  {
    id: 'noir',
    code: 'T7',
    name: 'Noir',
    pair: 'Default · Dark',
    traits: 'Monochrome · Instrument Serif',
    scheme: 'dark',
    swatchA: '#0d0d0d',
    swatchB: '#f5f5f2',
  },
  {
    id: 'harbor',
    code: 'T1',
    name: 'Harbor',
    pair: 'Dark',
    traits: 'Navy night · Brass · Manrope',
    scheme: 'dark',
    swatchA: '#1d3557',
    swatchB: '#d4a85a',
  },
  {
    id: 'porcelain',
    code: 'T2',
    name: 'Porcelain',
    pair: 'Light',
    traits: 'Cool neutral · Cobalt · Plus Jakarta Sans',
    scheme: 'light',
    swatchA: '#d7e4f5',
    swatchB: '#2457d6',
  },
  {
    id: 'espresso',
    code: 'T3',
    name: 'Espresso',
    pair: 'Dark',
    traits: 'Dark roast · Caramel · Fraunces',
    scheme: 'dark',
    swatchA: '#3d2a1e',
    swatchB: '#e0a066',
  },
  {
    id: 'paper',
    code: 'T4',
    name: 'Paper',
    pair: 'Light',
    traits: 'Warm stock · Vermilion · Newsreader',
    scheme: 'light',
    swatchA: '#e6ddcb',
    swatchB: '#c63f26',
  },
  {
    id: 'evergreen',
    code: 'T5',
    name: 'Evergreen',
    pair: 'Dark',
    traits: 'Deep spruce · Mint · Outfit',
    scheme: 'dark',
    swatchA: '#163a2c',
    swatchB: '#6fd3a5',
  },
  {
    id: 'bubblegum',
    code: 'T6',
    name: 'Bubblegum',
    pair: 'Light',
    traits: 'Pastel pink · Magenta · Nunito',
    scheme: 'light',
    swatchA: '#ffa8d5',
    swatchB: '#c9286f',
  },
  {
    id: 'tropic',
    code: 'T8',
    name: 'Tropic',
    pair: 'Light',
    traits: 'Sun-bright · Coral · Bricolage Grotesque',
    scheme: 'light',
    swatchA: '#ffd23f',
    swatchB: '#ff6b47',
  },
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

function isMotionReduced(s: AppSettings): boolean {
  if (s.reduceMotion) return true
  if (typeof window !== 'undefined' && window.matchMedia?.('(prefers-reduced-motion: reduce)').matches) {
    return true
  }
  return false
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
  gamesCount = $state<number | null>(null)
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
    applyAppearance(this.settings)

    if (typeof window !== 'undefined' && window.matchMedia) {
      this.mediaQuery = window.matchMedia('(prefers-color-scheme: light)')
      this.mediaHandler = () => {
        if (this.settings.theme === 'system') applyAppearance(this.settings)
      }
      this.mediaQuery.addEventListener('change', this.mediaHandler)
    }

    try {
      const [s, gpus, active, sys, overlay, games] = await Promise.all([
        api.settingsGet().catch(() => DEFAULT_SETTINGS),
        api.gpuList().catch(() => []),
        api.activeGame().catch(() => null),
        api.systemInfo().catch(() => null),
        api.overlayStatus().catch(() => null),
        api.gamesList(false).catch(() => []),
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
      this.systemInfo = sys
      this.overlayStatus = overlay
      this.gamesCount = games.length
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

  navigate(page: NavPage, gameId?: string) {
    this.route = { page, gameId }
  }

  openGame(gameId: string) {
    this.route = { page: 'games', gameId }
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

  /** Switch Steez theme with circular view-transition reveal (STZ 8.1). */
  setTheme(id: SteezTheme, origin?: Element | { x: number; y: number } | null) {
    if (id === this.resolvedTheme) return
    const commit = () => {
      void this.updateSettings({ theme: id }, true)
    }

    const doc = document as Document & {
      startViewTransition?: (cb: () => void) => { ready: Promise<void> }
    }
    if (!doc.startViewTransition || isMotionReduced(this.settings)) {
      commit()
      return
    }

    let x = window.innerWidth - 96
    let y = 26
    if (origin instanceof Element) {
      const b = origin.getBoundingClientRect()
      x = b.left + b.width / 2
      y = b.top + b.height / 2
    } else if (origin) {
      x = origin.x
      y = origin.y
    }
    const r = Math.hypot(Math.max(x, window.innerWidth - x), Math.max(y, window.innerHeight - y))
    doc
      .startViewTransition(() => {
        this.settings = { ...this.settings, theme: id }
        applyAppearance(this.settings)
      })
      .ready.then(() => {
        document.documentElement.animate(
          { clipPath: [`circle(0px at ${x}px ${y}px)`, `circle(${r}px at ${x}px ${y}px)`] },
          { duration: 640, easing: 'cubic-bezier(.65,0,.35,1)', pseudoElement: '::view-transition-new(root)' },
        )
      })
      .catch(() => {})
    void api.settingsSet({ ...this.settings, theme: id }).catch(() => {})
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
