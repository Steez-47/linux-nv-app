import { api, errorMessage, events } from '../api'
import type {
  ActiveGame, AppSettings, GpuInfo, OverlayStatus, SystemInfo, ThemeMode,
} from '../types'
import { toasts } from './toasts.svelte'

export type NavPage = 'dashboard' | 'games' | 'dlss-global' | 'gpu-tuning' | 'overlay' | 'settings'

export interface Route {
  page: NavPage
  gameId?: string
}

const DEFAULT_SETTINGS: AppSettings = {
  overlayHotkey: 'Alt+Z',
  overlayPosition: 'right',
  overlayOpacity: 0.92,
  overlayShowTelemetry: true,
  theme: 'dark',
  accentColor: '#76b900',
  reduceTransparency: false,
  reduceMotion: false,
  telemetryIntervalMs: 1000,
  startMinimized: false,
  closeToTray: true,
  autostart: false,
  temperatureUnit: 'c',
  applyGpuOnStart: false,
  checkDlssUpdates: true,
}

function hexToRgb(hex: string): [number, number, number] | null {
  const clean = hex.trim().replace(/^#/, '')
  if (!/^[0-9a-fA-F]{6}$/.test(clean)) return null
  return [
    parseInt(clean.slice(0, 2), 16),
    parseInt(clean.slice(2, 4), 16),
    parseInt(clean.slice(4, 6), 16),
  ]
}

function contrastForRgb([r, g, b]: [number, number, number]): string {
  const lum = (0.2126 * r + 0.7152 * g + 0.0722 * b) / 255
  return lum > 0.52 ? '#0b0f05' : '#ffffff'
}

function resolveTheme(mode: ThemeMode): 'dark' | 'light' {
  if (mode === 'dark' || mode === 'light') return mode
  if (typeof window !== 'undefined' && window.matchMedia?.('(prefers-color-scheme: light)').matches) {
    return 'light'
  }
  return 'dark'
}

export function applyAppearance(s: AppSettings) {
  if (typeof document === 'undefined') return
  const root = document.documentElement
  root.dataset.theme = resolveTheme(s.theme)
  root.dataset.reduceTransparency = String(s.reduceTransparency)
  root.dataset.reduceMotion = String(s.reduceMotion)

  const rgb = hexToRgb(s.accentColor)
  if (rgb) {
    root.style.setProperty('--accent', s.accentColor)
    root.style.setProperty('--accent-rgb', `${rgb[0]} ${rgb[1]} ${rgb[2]}`)
    root.style.setProperty('--accent-contrast', contrastForRgb(rgb))
  }
}

class AppStore {
  settings = $state<AppSettings>({ ...DEFAULT_SETTINGS })
  gpus = $state<GpuInfo[]>([])
  selectedGpuIndex = $state(0)
  activeGame = $state<ActiveGame | null>(null)
  systemInfo = $state<SystemInfo | null>(null)
  overlayStatus = $state<OverlayStatus | null>(null)
  gamesCount = $state<number | null>(null)
  sidebarCollapsed = $state(false)
  route = $state<Route>({ page: 'dashboard' })
  ready = $state(false)

  selectedGpu = $derived(this.gpus.find((g) => g.index === this.selectedGpuIndex) ?? this.gpus[0] ?? null)
  resolvedTheme = $derived(resolveTheme(this.settings.theme))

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
      this.settings = s
      applyAppearance(s)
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
      this.settings = s
      applyAppearance(s)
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

  async updateSettings(patch: Partial<AppSettings>, silent = false) {
    const prev = { ...this.settings }
    const next = { ...this.settings, ...patch }
    this.settings = next
    applyAppearance(next)
    try {
      const saved = await api.settingsSet(next)
      this.settings = saved
      applyAppearance(saved)
      if (!silent) toasts.success('Settings updated')
    } catch (e) {
      this.settings = prev
      applyAppearance(prev)
      toasts.error(errorMessage(e))
    }
  }

  toggleThemeQuick() {
    const next: ThemeMode = this.resolvedTheme === 'dark' ? 'light' : 'dark'
    this.updateSettings({ theme: next }, true)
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
