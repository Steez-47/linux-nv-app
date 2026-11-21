// Typed API over Tauri commands. Owner: integrator.
// In a plain browser (`npm run dev` without Tauri) every call is served by ./mock.ts,
// so the UI can be developed and screenshotted without the backend.

import type {
  ActiveGame, AppSettings, ConfigEdit, ConfigEntry, ConfigFile, Control, DlssKind, DlssLibrary,
  DlssRelease, DownloadProgress, Game, GpuInfo, GpuTelemetry, Json, LaunchPreview, LauncherStatus,
  OverlayStatus, SystemInfo,
} from './types'
import { EVENTS } from './types'

export const isTauri = typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window

async function call<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
  if (isTauri) {
    const { invoke } = await import('@tauri-apps/api/core')
    return invoke<T>(cmd, args)
  }
  const { mockInvoke } = await import('./mock')
  return mockInvoke<T>(cmd, args)
}

type Unlisten = () => void
async function on<T>(event: string, cb: (payload: T) => void): Promise<Unlisten> {
  if (isTauri) {
    const { listen } = await import('@tauri-apps/api/event')
    return listen<T>(event, (e) => cb(e.payload))
  }
  const { mockListen } = await import('./mock')
  return mockListen<T>(event, cb)
}

/**
 * Make a backend-provided image URL loadable in the webview. Local `file://` paths
 * (Steam/Heroic cover caches) go through Tauri's asset protocol; https URLs pass through.
 */
let convertFileSrc: ((p: string) => string) | null = null
if (isTauri) import('@tauri-apps/api/core').then((m) => { convertFileSrc = m.convertFileSrc })
export function imageSrc(url: string | null | undefined): string | null {
  if (!url) return null
  if (!url.startsWith('file://')) return url
  const path = decodeURI(url.slice('file://'.length))
  return convertFileSrc ? convertFileSrc(path) : (window as any).__TAURI_INTERNALS__?.convertFileSrc?.(path) ?? null
}

/** Human-readable message from a rejected command. */
export function errorMessage(e: unknown): string {
  if (e && typeof e === 'object' && 'message' in e) return String((e as { message: unknown }).message)
  return String(e)
}

export const api = {
  // app
  settingsGet: () => call<AppSettings>('app_settings_get'),
  settingsSet: (settings: AppSettings) => call<AppSettings>('app_settings_set', { settings }),
  systemInfo: () => call<SystemInfo>('system_info'),

  // gpu
  gpuList: () => call<GpuInfo[]>('gpu_list'),
  gpuTelemetry: (index = 0) => call<GpuTelemetry>('gpu_telemetry', { index }),
  gpuControls: (index = 0) => call<Control[]>('gpu_controls', { index }),
  gpuSetControl: (index: number, id: string, value: Json) => call<Control>('gpu_set_control', { index, id, value }),
  gpuResetControls: (index = 0) => call<Control[]>('gpu_reset_controls', { index }),

  // games
  gamesList: (refresh = false) => call<Game[]>('games_list', { refresh }),
  gameGet: (gameId: string) => call<Game>('game_get', { gameId }),
  activeGame: () => call<ActiveGame | null>('active_game'),

  // dlss libraries
  dlssScan: (gameId: string) => call<DlssLibrary[]>('dlss_scan', { gameId }),
  dlssReleases: (kind: DlssKind, platform: 'windows' | 'linux', refresh = false) =>
    call<DlssRelease[]>('dlss_releases', { kind, platform, refresh }),
  dlssDownload: (kind: DlssKind, version: string, platform: 'windows' | 'linux') =>
    call<DlssRelease>('dlss_download', { kind, version, platform }),
  dlssSwap: (gameId: string, kind: DlssKind, version: string) => call<DlssLibrary>('dlss_swap', { gameId, kind, version }),
  dlssRestore: (gameId: string, kind: DlssKind) => call<DlssLibrary>('dlss_restore', { gameId, kind }),

  // launch profiles (DLSS presets, overrides, wrappers). profileId = 'global' | game id
  profileControls: (profileId: string) => call<Control[]>('profile_controls', { profileId }),
  profileSetControl: (profileId: string, id: string, value: Json) => call<Control>('profile_set_control', { profileId, id, value }),
  profileReset: (profileId: string) => call<Control[]>('profile_reset', { profileId }),
  launchPreview: (profileId: string) => call<LaunchPreview>('launch_preview', { profileId }),
  launcherStatus: () => call<LauncherStatus>('launcher_status'),
  launcherInstall: (gameId: string) => call<Game>('launcher_install', { gameId }),
  launcherUninstall: (gameId: string) => call<Game>('launcher_uninstall', { gameId }),

  // in-game settings
  gameConfigFiles: (gameId: string) => call<ConfigFile[]>('game_config_files', { gameId }),
  configRead: (gameId: string, fileId: string) => call<ConfigEntry[]>('config_read', { gameId, fileId }),
  configWrite: (gameId: string, fileId: string, edits: ConfigEdit[]) => call<ConfigEntry[]>('config_write', { gameId, fileId, edits }),
  configRestore: (gameId: string, fileId: string) => call<ConfigEntry[]>('config_restore', { gameId, fileId }),
  gameSettings: (gameId: string) => call<Control[]>('game_settings', { gameId }),
  gameSetSetting: (gameId: string, id: string, value: Json) => call<Control>('game_set_setting', { gameId, id, value }),
  gamePresets: (gameId: string) => call<string[]>('game_presets', { gameId }),
  gameApplyPreset: (gameId: string, preset: string) => call<Control[]>('game_apply_preset', { gameId, preset }),

  // overlay
  overlayToggle: () => call<OverlayStatus>('overlay_toggle'),
  overlaySetVisible: (visible: boolean) => call<OverlayStatus>('overlay_set_visible', { visible }),
  overlayStatus: () => call<OverlayStatus>('overlay_status'),
}

export const events = {
  onTelemetry: (cb: (t: GpuTelemetry[]) => void) => on(EVENTS.telemetry, cb),
  onOverlayVisibility: (cb: (visible: boolean) => void) => on(EVENTS.overlayVisibility, cb),
  onActiveGame: (cb: (g: ActiveGame | null) => void) => on(EVENTS.activeGame, cb),
  onDlssDownload: (cb: (p: DownloadProgress) => void) => on(EVENTS.dlssDownload, cb),
  onSettingsChanged: (cb: (s: AppSettings) => void) => on(EVENTS.settingsChanged, cb),
  onProfileChanged: (cb: (profileId: string) => void) => on(EVENTS.profileChanged, cb),
}

/** Window controls for the custom (decorations: false) title bar. No-ops in browser. */
export const win = {
  async current() {
    if (!isTauri) return null
    const { getCurrentWindow } = await import('@tauri-apps/api/window')
    return getCurrentWindow()
  },
  async minimize() { (await this.current())?.minimize() },
  async toggleMaximize() { (await this.current())?.toggleMaximize() },
  async close() { (await this.current())?.close() },
  async hide() { (await this.current())?.hide() },
  async startDragging() { (await this.current())?.startDragging() },
}
