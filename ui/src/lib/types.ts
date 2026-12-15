// Mirror of src-tauri/src/models.rs — keep in sync. Owner: integrator.

export type Json = null | boolean | number | string | Json[] | { [k: string]: Json }

export interface SelectOption { value: Json; label: string; description?: string }

export type ControlKind =
  | { type: 'toggle' }
  | { type: 'slider'; min: number; max: number; step: number; unit: string | null }
  | { type: 'select'; options: SelectOption[] }
  | { type: 'text'; placeholder: string | null }

export type ApplyTiming = 'live' | 'next-launch' | 'restart'

export interface Control {
  id: string
  label: string
  description?: string
  group: string
  kind: ControlKind
  /** null in a per-game profile = inherit from global */
  value: Json
  default: Json
  available: boolean
  unavailableReason?: string
  requiresPrivilege: boolean
  applyTiming: ApplyTiming
  inherited: boolean
  advanced: boolean
}

export interface GpuInfo {
  index: number; name: string; uuid: string; pciBusId: string; driverVersion: string
  cudaVersion: string | null; vbiosVersion: string | null; architecture: string | null
  memoryTotalMb: number; pcieGenMax: number | null; pcieWidthMax: number | null
  powerLimitDefaultW: number | null; powerLimitMinW: number | null; powerLimitMaxW: number | null
  fanCount: number
}

export interface GpuProcess { pid: number; name: string; usedMemoryMb: number | null }

export interface GpuTelemetry {
  index: number; timestampMs: number
  temperatureC: number | null; gpuUtilPct: number | null; memUtilPct: number | null
  encoderUtilPct: number | null; decoderUtilPct: number | null
  memoryUsedMb: number | null; memoryTotalMb: number | null
  powerDrawW: number | null; powerLimitW: number | null
  clockGraphicsMhz: number | null; clockMemoryMhz: number | null; clockSmMhz: number | null; clockVideoMhz: number | null
  fanSpeedPct: number[]; pstate: string | null
  pcieGenCurrent: number | null; pcieWidthCurrent: number | null
  throttleReasons: string[]; processes: GpuProcess[]
}

export type GameSource = 'steam' | 'heroic' | 'lutris' | 'manual'
export type GameRuntime =
  | { type: 'native' }
  | { type: 'proton'; version: string | null }
  | { type: 'wine'; version: string | null }
  | { type: 'unknown' }
export type DlssKind = 'sr' | 'fg' | 'rr'

export interface DlssSummary {
  hasDlss: boolean; srVersion: string | null; fgVersion: string | null; rrVersion: string | null
  ngxUpdaterSrVersion: string | null
}

export interface Game {
  id: string; source: GameSource; appId: string | null; name: string; installDir: string
  prefixDir: string | null; runtime: GameRuntime; coverUrl: string | null; heroUrl: string | null
  sizeBytes: number | null; lastPlayed: number | null; dlss: DlssSummary
  launchWrapperInstalled: boolean; hasProfile: boolean; hasKnownSettings: boolean
}

export interface DlssLibrary {
  kind: DlssKind; path: string; fileName: string; version: string | null
  hasBackup: boolean; backupVersion: string | null; origin: 'game' | 'ngx-updater' | string
}

export interface DlssRelease {
  kind: DlssKind; version: string; platform: 'windows' | 'linux' | string; downloadUrl: string
  sizeBytes: number | null; sha256: string | null; cached: boolean; publishedAt: string | null
}

export interface EnvVar { key: string; value: string; sourceControl: string | null }
export interface LaunchPreview { env: EnvVar[]; wrappers: string[]; steamLaunchOptions: string }
export interface LauncherStatus { wrapperPath: string; wrapperExists: boolean; steamRunning: boolean; steamUsers: string[] }
export interface ActiveGame { gameId: string | null; appId: string | null; name: string; pid: number; exe: string }

export type ConfigFormat = 'ini' | 'xml' | 'json' | 'cfg' | 'vdf' | 'unknown'
export interface ConfigFile {
  id: string; path: string; displayPath: string; format: ConfigFormat; sizeBytes: number
  modified: number; hasBackup: boolean; known: boolean; relevance: number
}
export interface ConfigEntry { section: string; key: string; value: string; valueType: 'bool' | 'int' | 'float' | 'string' | string }
export interface ConfigEdit { section: string; key: string; value: string }

export type HotkeyBackend = 'portal' | 'x11' | 'external'
export interface OverlayStatus {
  visible: boolean; hotkey: string; backend: HotkeyBackend; toggleCommand: string
  activeGame: ActiveGame | null; warning?: string
}

export type SteezTheme =
  | 'noir'
  | 'harbor'
  | 'porcelain'
  | 'espresso'
  | 'paper'
  | 'evergreen'
  | 'bubblegum'
  | 'tropic'

export type ThemeMode = SteezTheme | 'system' | 'dark' | 'light'
export type OverlayPosition = 'left' | 'right' | 'center'
export interface AppSettings {
  overlayHotkey: string; overlayPosition: OverlayPosition; overlayOpacity: number; overlayShowTelemetry: boolean
  theme: ThemeMode; accentColor: string; reduceTransparency: boolean; reduceMotion: boolean; highContrast?: boolean
  telemetryIntervalMs: number; startMinimized: boolean; closeToTray: boolean; autostart: boolean
  temperatureUnit: 'c' | 'f'; applyGpuOnStart: boolean; checkDlssUpdates: boolean; checkAppUpdates: boolean
}

export interface ToolStatus { name: string; installed: boolean; version: string | null; path: string | null }
export interface SystemInfo {
  driverVersion: string | null; kernel: string; distro: string; desktop: string | null
  sessionType: 'wayland' | 'x11' | 'unknown' | string; protonVersions: string[]; tools: ToolStatus[]
}

export interface DownloadProgress { kind: DlssKind; version: string; downloaded: number; total: number | null; done: boolean; error: string | null }

export interface AppError { kind: 'not-found' | 'unsupported' | 'invalid-input' | 'permission' | 'not-implemented' | 'io' | 'other'; message: string }

export const GLOBAL_PROFILE_ID = 'global'

export const EVENTS = {
  telemetry: 'nv://telemetry',
  overlayVisibility: 'nv://overlay-visibility',
  activeGame: 'nv://active-game',
  dlssDownload: 'nv://dlss-download',
  settingsChanged: 'nv://settings-changed',
  profileChanged: 'nv://profile-changed',
} as const
