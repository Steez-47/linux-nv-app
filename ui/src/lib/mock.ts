// Browser-only mock backend so the UI runs with `npm run dev` (no Tauri).
// Data mirrors the real control ids the Rust backend exposes (see docs/ARCHITECTURE.md).
// UI owners may extend this freely.

import type {
  ActiveGame, AppSettings, ConfigEdit, ConfigEntry, ConfigFile, Control, ControlKind, DlssKind,
  DlssLibrary, DlssRelease, EnvVar, Game, GpuInfo, GpuTelemetry, Json, LaunchPreview,
  LauncherStatus, OverlayStatus, SystemInfo,
} from './types'

const listeners = new Map<string, Set<(p: any) => void>>()
export function mockListen<T>(event: string, cb: (p: T) => void): Promise<() => void> {
  if (!listeners.has(event)) listeners.set(event, new Set())
  listeners.get(event)!.add(cb)
  return Promise.resolve(() => listeners.get(event)?.delete(cb))
}
function emit(event: string, payload: unknown) { listeners.get(event)?.forEach((cb) => cb(payload)) }

const sleep = (ms: number) => new Promise((r) => setTimeout(r, ms))

// ── helpers ──
const toggle: ControlKind = { type: 'toggle' }
const slider = (min: number, max: number, step: number, unit: string | null = null): ControlKind => ({ type: 'slider', min, max, step, unit })
const select = (...opts: [Json, string, string?][]): ControlKind => ({
  type: 'select', options: opts.map(([value, label, description]) => ({ value, label, description })),
})
const text = (placeholder: string | null = null): ControlKind => ({ type: 'text', placeholder })

function ctl(p: Partial<Control> & Pick<Control, 'id' | 'label' | 'group' | 'kind' | 'value'>): Control {
  return {
    default: p.value, available: true, requiresPrivilege: false, applyTiming: 'live', inherited: false, advanced: false, ...p,
  } as Control
}

const PRESETS = select(
  ['default', 'App default', 'Use what the game ships with'],
  ['render_preset_latest', 'Latest / Recommended', 'Newest transformer model (DLSS 4.5+)'],
  ['render_preset_k', 'Preset K', 'Transformer, 2nd gen — crisp stability'],
  ['render_preset_l', 'Preset L', 'Transformer, experimental sharpness'],
  ['render_preset_m', 'Preset M', 'Transformer, motion clarity'],
  ['render_preset_j', 'Preset J', 'Transformer, 1st gen'],
  ['render_preset_e', 'Preset E', 'CNN, best ghosting/stability balance'],
  ['render_preset_c', 'Preset C', 'CNN, fast-paced scenes'],
)

// ── state ──
let settings: AppSettings = {
  overlayHotkey: 'Alt+Z', overlayPosition: 'right', overlayOpacity: 0.92, overlayShowTelemetry: true,
  theme: 'noir', accentColor: '#f5f5f2', reduceTransparency: false, reduceMotion: false, highContrast: false,
  telemetryIntervalMs: 1000, startMinimized: false, closeToTray: true, autostart: false,
  temperatureUnit: 'c', applyGpuOnStart: false, checkDlssUpdates: true, checkAppUpdates: true,
}

const gpu: GpuInfo = {
  index: 0, name: 'NVIDIA GeForce RTX 4070 SUPER', uuid: 'GPU-9c4f21a0-mock', pciBusId: '00000000:01:00.0',
  driverVersion: '615.78.08', cudaVersion: '13.4', vbiosVersion: '95.04.5E.00.01', architecture: 'Ada Lovelace',
  memoryTotalMb: 12282, pcieGenMax: 4, pcieWidthMax: 16, powerLimitDefaultW: 220, powerLimitMinW: 100,
  powerLimitMaxW: 245, fanCount: 2,
}

const initialGpuControls = (): Control[] => [
  ctl({ id: 'gpu.powerLimit', label: 'Power limit', group: 'Power', kind: slider(100, 245, 1, 'W'), value: 220, default: 220, requiresPrivilege: true, description: 'Maximum board power the GPU may draw.' }),
  ctl({ id: 'gpu.powerMizer', label: 'Performance mode', group: 'Power', kind: select(['adaptive', 'Adaptive'], ['max', 'Max perf'], ['auto', 'Auto']), value: 'adaptive', default: 'adaptive', description: 'PowerMizer clock scaling preference.' }),
  ctl({ id: 'gpu.persistence', label: 'Persistence mode', group: 'Power', kind: toggle, value: false, default: false, requiresPrivilege: true, advanced: true, description: 'Keep the NVIDIA driver initialized even when no clients are connected.' }),
  ctl({ id: 'gpu.clockOffset', label: 'Core clock offset', group: 'Clocks', kind: slider(-500, 500, 5, 'MHz'), value: 0, default: 0, requiresPrivilege: true, description: 'Boost curve offset applied to graphics clocks.' }),
  ctl({ id: 'gpu.memOffset', label: 'Memory clock offset', group: 'Clocks', kind: slider(-1000, 2000, 10, 'MHz'), value: 0, default: 0, requiresPrivilege: true, description: 'Effective GDDR6X transfer rate offset.' }),
  ctl({ id: 'gpu.lockedClocks', label: 'Lock max GPU clock', group: 'Clocks', kind: slider(0, 3105, 15, 'MHz'), value: 0, default: 0, requiresPrivilege: true, advanced: true, description: '0 = unlocked boost curve.' }),
  ctl({ id: 'gpu.fanMode', label: 'Fan control', group: 'Cooling', kind: select(['auto', 'Automatic'], ['manual', 'Manual']), value: 'auto', default: 'auto', description: 'Switch between VBIOS fan curve and manual target speed.' }),
  ctl({ id: 'gpu.fanSpeed', label: 'Fan speed', group: 'Cooling', kind: slider(30, 100, 1, '%'), value: 50, default: 50, requiresPrivilege: true, available: false, unavailableReason: 'Set fan control to Manual first' }),
  ctl({ id: 'gpu.digitalVibrance', label: 'Digital vibrance', group: 'Display', kind: slider(-1024, 1023, 1), value: 0, default: 0, available: false, unavailableReason: 'Requires X11 (nvidia-settings) — not available on Wayland sessions' }),
]
let gpuControls: Control[] = initialGpuControls()

const baseProfileControls = (): Control[] => [
  ctl({ id: 'dlss.sr.override', label: 'Override Super Resolution', group: 'Super Resolution', kind: toggle, value: true, default: false, applyTiming: 'next-launch', description: 'Force the driver-side DLSS SR preset & quality mode below.' }),
  ctl({ id: 'dlss.sr.preset', label: 'Model preset', group: 'Super Resolution', kind: PRESETS, value: 'render_preset_latest', default: 'default', applyTiming: 'next-launch', description: 'Choose which DLSS Super Resolution neural model to load.' }),
  ctl({ id: 'dlss.sr.mode', label: 'Quality mode', group: 'Super Resolution', kind: select(['default', 'App default'], ['dlaa', 'DLAA (native)'], ['quality', 'Quality'], ['balanced', 'Balanced'], ['performance', 'Performance'], ['ultra_performance', 'Ultra Perf'], ['custom', 'Custom scale']), value: 'default', default: 'default', applyTiming: 'next-launch' }),
  ctl({ id: 'dlss.sr.scale', label: 'Custom render scale', group: 'Super Resolution', kind: slider(33, 100, 1, '%'), value: 67, default: 67, applyTiming: 'next-launch', available: false, unavailableReason: 'Set quality mode to Custom scale' }),
  ctl({ id: 'dlss.rr.override', label: 'Override Ray Reconstruction', group: 'Ray Reconstruction', kind: toggle, value: false, default: false, applyTiming: 'next-launch', description: 'Override the ray-traced denoiser preset for supported titles.' }),
  ctl({ id: 'dlss.rr.preset', label: 'Model preset', group: 'Ray Reconstruction', kind: PRESETS, value: 'default', default: 'default', applyTiming: 'next-launch' }),
  ctl({ id: 'dlss.fg.override', label: 'Override Frame Generation', group: 'Frame Generation', kind: toggle, value: false, default: false, applyTiming: 'next-launch' }),
  ctl({ id: 'dlss.fg.multiFrame', label: 'Multi Frame Generation', group: 'Frame Generation', kind: select([0, 'App'], [1, '2×'], [2, '3× (RTX 50)'], [3, '4× (RTX 50)']), value: 0, default: 0, applyTiming: 'next-launch' }),
  ctl({ id: 'dlss.ngxUpdater', label: 'Auto-update DLSS (NGX updater)', group: 'Libraries', kind: toggle, value: true, default: false, applyTiming: 'next-launch', description: 'PROTON_ENABLE_NGX_UPDATER=1 — driver downloads newest DLSS DLLs into the prefix.' }),
  ctl({ id: 'dlss.indicator', label: 'Show DLSS HUD indicator', group: 'Libraries', kind: toggle, value: false, default: false, applyTiming: 'next-launch', description: 'Displays active DLSS version, preset letter, and render resolution in-game.' }),
  ctl({ id: 'nv.smoothMotion', label: 'Smooth Motion', group: 'Latency & Frame pacing', kind: toggle, value: false, default: false, applyTiming: 'next-launch', description: 'Driver frame generation for any Vulkan/DX game. Do not combine with DLSS FG.' }),
  ctl({ id: 'nv.reflex', label: 'NVIDIA Reflex (Vulkan layer)', group: 'Latency & Frame pacing', kind: toggle, value: true, default: false, applyTiming: 'next-launch' }),
  ctl({ id: 'perf.fpsLimit', label: 'Frame rate limit', group: 'Latency & Frame pacing', kind: slider(0, 360, 1, 'fps'), value: 0, default: 0, applyTiming: 'next-launch', description: '0 = unlimited (DXVK_FRAME_RATE / VKD3D_FRAME_RATE)' }),
  ctl({ id: 'wrap.gamemode', label: 'Feral GameMode', group: 'Wrappers', kind: toggle, value: true, default: false, applyTiming: 'next-launch', description: 'Prepends gamemoderun for CPU governor & I/O priority.' }),
  ctl({ id: 'wrap.mangohud', label: 'MangoHud', group: 'Wrappers', kind: toggle, value: false, default: false, applyTiming: 'next-launch' }),
  ctl({ id: 'proton.hdr', label: 'HDR', group: 'Proton', kind: toggle, value: false, default: false, applyTiming: 'next-launch', description: 'Sets PROTON_ENABLE_HDR=1 and DXVK_HDR=1.' }),
  ctl({ id: 'proton.wayland', label: 'Native Wayland (Proton)', group: 'Proton', kind: toggle, value: false, default: false, applyTiming: 'next-launch', advanced: true }),
  ctl({ id: 'proton.ntsync', label: 'NTSync kernel primitives', group: 'Proton', kind: toggle, value: true, default: false, applyTiming: 'next-launch', advanced: true }),
  ctl({ id: 'env.custom', label: 'Custom environment variables', group: 'Proton', kind: text('KEY=VAL KEY2=VAL2'), value: '', default: '', applyTiming: 'next-launch', advanced: true }),
]

// Persistent profile maps: profileId -> Record<controlId, Json>
let globalValues: Record<string, Json> = Object.fromEntries(baseProfileControls().map((c) => [c.id, c.value]))
const gameOverrides: Record<string, Record<string, Json>> = {
  'steam:1174180': {
    'dlss.sr.preset': 'render_preset_k',
    'dlss.sr.mode': 'quality',
    'proton.hdr': true,
  },
  'steam:1091500': {
    'dlss.sr.preset': 'render_preset_latest',
    'dlss.rr.override': true,
    'dlss.rr.preset': 'render_preset_latest',
    'dlss.fg.override': true,
  },
}

const games: Game[] = [
  {
    id: 'steam:1174180', source: 'steam', appId: '1174180', name: 'Red Dead Redemption 2',
    installDir: '~/.local/share/Steam/steamapps/common/Red Dead Redemption 2',
    prefixDir: '~/.local/share/Steam/steamapps/compatdata/1174180',
    runtime: { type: 'proton', version: 'Proton 11.0' },
    coverUrl: 'https://cdn.cloudflare.steamstatic.com/steam/apps/1174180/library_600x900.jpg',
    heroUrl: 'https://cdn.cloudflare.steamstatic.com/steam/apps/1174180/library_hero.jpg',
    sizeBytes: 121e9, lastPlayed: 1763700000,
    dlss: { hasDlss: true, srVersion: '2.2.10.0', fgVersion: null, rrVersion: null, ngxUpdaterSrVersion: '310.5.3' },
    launchWrapperInstalled: true, hasProfile: true, hasKnownSettings: true,
  },
  {
    id: 'steam:1091500', source: 'steam', appId: '1091500', name: 'Cyberpunk 2077',
    installDir: '~/.local/share/Steam/steamapps/common/Cyberpunk 2077',
    prefixDir: '~/.local/share/Steam/steamapps/compatdata/1091500',
    runtime: { type: 'proton', version: 'Proton - Experimental' },
    coverUrl: 'https://cdn.cloudflare.steamstatic.com/steam/apps/1091500/library_600x900.jpg',
    heroUrl: 'https://cdn.cloudflare.steamstatic.com/steam/apps/1091500/library_hero.jpg',
    sizeBytes: 86.4e9, lastPlayed: 1763680000,
    dlss: { hasDlss: true, srVersion: '3.7.10.0', fgVersion: '3.7.10.0', rrVersion: '3.7.10.0', ngxUpdaterSrVersion: '310.5.3' },
    launchWrapperInstalled: true, hasProfile: true, hasKnownSettings: true,
  },
  {
    id: 'steam:252950', source: 'steam', appId: '252950', name: 'Rocket League',
    installDir: '~/.local/share/Steam/steamapps/common/rocketleague',
    prefixDir: '~/.local/share/Steam/steamapps/compatdata/252950',
    runtime: { type: 'proton', version: 'Proton - Experimental' },
    coverUrl: 'https://cdn.cloudflare.steamstatic.com/steam/apps/252950/library_600x900.jpg',
    heroUrl: null, sizeBytes: 2.4e10, lastPlayed: 1763600000,
    dlss: { hasDlss: false, srVersion: null, fgVersion: null, rrVersion: null, ngxUpdaterSrVersion: null },
    launchWrapperInstalled: false, hasProfile: false, hasKnownSettings: true,
  },
  {
    id: 'steam:730', source: 'steam', appId: '730', name: 'Counter-Strike 2',
    installDir: '~/.local/share/Steam/steamapps/common/Counter-Strike Global Offensive',
    prefixDir: null, runtime: { type: 'native' },
    coverUrl: 'https://cdn.cloudflare.steamstatic.com/steam/apps/730/library_600x900.jpg',
    heroUrl: 'https://cdn.cloudflare.steamstatic.com/steam/apps/730/library_hero.jpg',
    sizeBytes: 42.8e9, lastPlayed: 1763550000,
    dlss: { hasDlss: false, srVersion: null, fgVersion: null, rrVersion: null, ngxUpdaterSrVersion: null },
    launchWrapperInstalled: false, hasProfile: false, hasKnownSettings: false,
  },
  {
    id: 'steam:2060160', source: 'steam', appId: '2060160', name: 'The Farmer Was Replaced',
    installDir: '~/.local/share/Steam/steamapps/common/The Farmer Was Replaced',
    prefixDir: null, runtime: { type: 'native' },
    coverUrl: 'https://cdn.cloudflare.steamstatic.com/steam/apps/2060160/library_600x900.jpg',
    heroUrl: null, sizeBytes: 3e8, lastPlayed: 1763000000,
    dlss: { hasDlss: false, srVersion: null, fgVersion: null, rrVersion: null, ngxUpdaterSrVersion: null },
    launchWrapperInstalled: false, hasProfile: false, hasKnownSettings: false,
  },
  {
    id: 'steam:1245620', source: 'steam', appId: '1245620', name: 'ELDEN RING',
    installDir: '~/.local/share/Steam/steamapps/common/ELDEN RING',
    prefixDir: '~/.local/share/Steam/steamapps/compatdata/1245620',
    runtime: { type: 'proton', version: 'Proton 11.0' },
    coverUrl: 'https://cdn.cloudflare.steamstatic.com/steam/apps/1245620/library_600x900.jpg',
    heroUrl: 'https://cdn.cloudflare.steamstatic.com/steam/apps/1245620/library_hero.jpg',
    sizeBytes: 68.5e9, lastPlayed: 1763200000,
    dlss: { hasDlss: false, srVersion: null, fgVersion: null, rrVersion: null, ngxUpdaterSrVersion: null },
    launchWrapperInstalled: true, hasProfile: false, hasKnownSettings: false,
  },
]

const dlssLibsByGame: Record<string, DlssLibrary[]> = {
  'steam:1174180': [
    { kind: 'sr', path: '~/.local/share/Steam/steamapps/common/Red Dead Redemption 2/nvngx_dlss.dll', fileName: 'nvngx_dlss.dll', version: '2.2.10.0', hasBackup: false, backupVersion: null, origin: 'game' },
  ],
  'steam:1091500': [
    { kind: 'sr', path: '…/Cyberpunk 2077/bin/x64/nvngx_dlss.dll', fileName: 'nvngx_dlss.dll', version: '3.7.10.0', hasBackup: true, backupVersion: '3.5.0.0', origin: 'game' },
    { kind: 'fg', path: '…/Cyberpunk 2077/bin/x64/nvngx_dlssg.dll', fileName: 'nvngx_dlssg.dll', version: '3.7.10.0', hasBackup: false, backupVersion: null, origin: 'game' },
    { kind: 'rr', path: '…/Cyberpunk 2077/bin/x64/nvngx_dlssd.dll', fileName: 'nvngx_dlssd.dll', version: '3.7.10.0', hasBackup: false, backupVersion: null, origin: 'game' },
  ],
}

const cachedVersions = new Set<string>(['sr:310.5.3', 'fg:310.5.3', 'rr:310.5.3'])

const configEntriesByFile: Record<string, ConfigEntry[]> = {
  f1: [
    { section: 'graphics', key: 'dlssQuality', value: '2', valueType: 'int' },
    { section: 'graphics', key: 'vsync', value: 'false', valueType: 'bool' },
    { section: 'graphics', key: 'textureQuality', value: 'kSettingLevel_Ultra', valueType: 'string' },
    { section: 'graphics', key: 'shadowQuality', value: 'kSettingLevel_High', valueType: 'string' },
    { section: 'video', key: 'screenWidth', value: '2560', valueType: 'int' },
    { section: 'video', key: 'screenHeight', value: '1440', valueType: 'int' },
  ],
  f2: [
    { section: 'Engine', key: 'MaxAnisotropy', value: '16', valueType: 'int' },
    { section: 'Engine', key: 'AsyncCompute', value: 'true', valueType: 'bool' },
  ],
}
const configOriginals = structuredClone(configEntriesByFile)

const gameSettingsStore: Record<string, Control[]> = {
  'steam:1174180': [
    ctl({ id: 'game.resolution', label: 'Resolution', group: 'Display', kind: select(['2560x1440', '2560×1440'], ['1920x1080', '1920×1080'], ['3840x2160', '3840×2160']), value: '2560x1440', applyTiming: 'restart' }),
    ctl({ id: 'game.vsync', label: 'V-Sync', group: 'Display', kind: toggle, value: false, applyTiming: 'restart' }),
    ctl({ id: 'game.upscaler', label: 'Upscaler', group: 'Upscaling', kind: select(['dlss', 'DLSS'], ['taa', 'TAA'], ['fsr', 'FSR 1.0']), value: 'dlss', applyTiming: 'restart' }),
    ctl({ id: 'game.dlssQuality', label: 'DLSS quality', group: 'Upscaling', kind: select([0, 'Auto'], [1, 'Quality'], [2, 'Balanced'], [3, 'Performance']), value: 1, applyTiming: 'restart' }),
    ctl({ id: 'game.textures', label: 'Texture quality', group: 'Quality', kind: select(['low', 'Low'], ['medium', 'Medium'], ['high', 'High'], ['ultra', 'Ultra']), value: 'ultra', applyTiming: 'restart' }),
  ],
  'steam:1091500': [
    ctl({ id: 'game.rayTracing', label: 'Path Tracing (Overdrive)', group: 'Ray Tracing', kind: toggle, value: true, applyTiming: 'restart' }),
    ctl({ id: 'game.dlssQuality', label: 'DLSS Super Resolution', group: 'Upscaling', kind: select(['auto', 'Auto'], ['quality', 'Quality'], ['balanced', 'Balanced'], ['performance', 'Performance']), value: 'quality', applyTiming: 'restart' }),
    ctl({ id: 'game.crowdDensity', label: 'Crowd density', group: 'Quality', kind: select(['low', 'Low'], ['medium', 'Medium'], ['high', 'High']), value: 'high', applyTiming: 'restart' }),
  ],
  'steam:252950': [
    ctl({ id: 'game.renderQuality', label: 'Render quality', group: 'Quality', kind: select(['perf', 'Performance'], ['high', 'High Quality']), value: 'high', applyTiming: 'restart' }),
    ctl({ id: 'game.vsync', label: 'Vertical sync', group: 'Display', kind: toggle, value: false, applyTiming: 'restart' }),
  ],
}

function buildProfileControls(profileId: string): Control[] {
  const isGlobal = profileId === 'global'
  const game = isGlobal ? null : games.find((g) => g.id === profileId)
  const isNative = game?.runtime.type === 'native'
  const overrides = gameOverrides[profileId] ?? {}

  const effective = (id: string) => (id in overrides ? overrides[id] : globalValues[id])
  const srMode = effective('dlss.sr.mode')

  return baseProfileControls().map((c) => {
    const isInherited = !isGlobal && !(c.id in overrides)
    const value = effective(c.id)
    let available = c.available
    let unavailableReason = c.unavailableReason

    if (c.id === 'dlss.sr.scale') {
      available = srMode === 'custom'
      unavailableReason = available ? undefined : 'Set quality mode to Custom scale'
    }

    if (isNative && (c.id.startsWith('dlss.') || c.id.startsWith('proton.')) && c.id !== 'dlss.indicator') {
      available = false
      unavailableReason = 'DRS & Proton overrides only apply to Proton/Wine games'
    }

    return {
      ...c,
      value,
      inherited: isInherited,
      available,
      unavailableReason,
    }
  })
}

function buildLaunchPreview(profileId: string): LaunchPreview {
  const ctls = buildProfileControls(profileId)
  const val = (id: string) => ctls.find((c) => c.id === id && c.available)?.value
  const env: EnvVar[] = []
  const wrappers: string[] = []

  if (val('dlss.ngxUpdater')) env.push({ key: 'PROTON_ENABLE_NGX_UPDATER', value: '1', sourceControl: 'dlss.ngxUpdater' })
  if (val('dlss.sr.override')) env.push({ key: 'DXVK_NVAPI_DRS_NGX_DLSS_SR_OVERRIDE', value: 'on', sourceControl: 'dlss.sr.override' })
  const srPreset = val('dlss.sr.preset')
  if (srPreset && srPreset !== 'default') env.push({ key: 'DXVK_NVAPI_DRS_NGX_DLSS_SR_OVERRIDE_RENDER_PRESET_SELECTION', value: String(srPreset), sourceControl: 'dlss.sr.preset' })
  const srMode = val('dlss.sr.mode')
  if (srMode && srMode !== 'default') {
    env.push({ key: 'DXVK_NVAPI_DRS_NGX_DLSS_SR_MODE', value: String(srMode), sourceControl: 'dlss.sr.mode' })
    if (srMode === 'dlaa') env.push({ key: 'DXVK_NVAPI_DRS_NGX_DLAA_OVERRIDE', value: 'dlaa_on', sourceControl: 'dlss.sr.mode' })
  }
  if (srMode === 'custom') env.push({ key: 'DXVK_NVAPI_DRS_NGX_DLSS_SR_OVERRIDE_SCALING_RATIO', value: String(val('dlss.sr.scale')), sourceControl: 'dlss.sr.scale' })
  if (val('dlss.rr.override')) env.push({ key: 'DXVK_NVAPI_DRS_NGX_DLSS_RR_OVERRIDE', value: 'on', sourceControl: 'dlss.rr.override' })
  const rrPreset = val('dlss.rr.preset')
  if (rrPreset && rrPreset !== 'default') env.push({ key: 'DXVK_NVAPI_DRS_NGX_DLSS_RR_OVERRIDE_RENDER_PRESET_SELECTION', value: String(rrPreset), sourceControl: 'dlss.rr.preset' })
  if (val('dlss.fg.override')) env.push({ key: 'DXVK_NVAPI_DRS_NGX_DLSS_FG_OVERRIDE', value: 'on', sourceControl: 'dlss.fg.override' })
  const mfg = Number(val('dlss.fg.multiFrame') ?? 0)
  if (mfg > 0) env.push({ key: 'DXVK_NVAPI_DRS_NGX_DLSSG_MULTI_FRAME_COUNT', value: String(mfg), sourceControl: 'dlss.fg.multiFrame' })
  if (val('dlss.indicator')) env.push({ key: 'DXVK_NVAPI_SET_NGX_DEBUG_OPTIONS', value: 'DLSSIndicator=1024,DLSSGIndicator=2', sourceControl: 'dlss.indicator' })
  if (val('nv.smoothMotion')) env.push({ key: 'NVPRESENT_ENABLE_SMOOTH_MOTION', value: '1', sourceControl: 'nv.smoothMotion' })
  if (val('nv.reflex')) env.push({ key: 'DXVK_NVAPI_VKREFLEX', value: '1', sourceControl: 'nv.reflex' })
  const fps = Number(val('perf.fpsLimit') ?? 0)
  if (fps > 0) {
    env.push({ key: 'DXVK_FRAME_RATE', value: String(fps), sourceControl: 'perf.fpsLimit' })
    env.push({ key: 'VKD3D_FRAME_RATE', value: String(fps), sourceControl: 'perf.fpsLimit' })
  }
  if (val('proton.hdr')) {
    env.push({ key: 'PROTON_ENABLE_HDR', value: '1', sourceControl: 'proton.hdr' })
    env.push({ key: 'DXVK_HDR', value: '1', sourceControl: 'proton.hdr' })
  }
  if (val('proton.wayland')) env.push({ key: 'PROTON_ENABLE_WAYLAND', value: '1', sourceControl: 'proton.wayland' })
  if (val('proton.ntsync')) env.push({ key: 'PROTON_USE_NTSYNC', value: '1', sourceControl: 'proton.ntsync' })
  if (val('wrap.gamemode')) wrappers.push('gamemoderun')
  if (val('wrap.mangohud')) wrappers.push('mangohud')

  return { env, wrappers, steamLaunchOptions: 'nv-control-run %command%' }
}

const activeGameState: ActiveGame = {
  gameId: 'steam:1174180',
  appId: '1174180',
  name: 'Red Dead Redemption 2',
  pid: 4242,
  exe: 'RDR2.exe',
}

const t0 = Date.now()
function telemetry(): GpuTelemetry {
  const t = (Date.now() - t0) / 1000
  const load = 58 + 26 * Math.sin(t / 7) + Math.sin(t / 2.3) * 5
  const powerLim = Number(gpuControls.find((c) => c.id === 'gpu.powerLimit')?.value ?? 220)
  const clkOff = Number(gpuControls.find((c) => c.id === 'gpu.clockOffset')?.value ?? 0)
  const memOff = Number(gpuControls.find((c) => c.id === 'gpu.memOffset')?.value ?? 0)
  const fanManual = gpuControls.find((c) => c.id === 'gpu.fanMode')?.value === 'manual'
  const fanTarget = Number(gpuControls.find((c) => c.id === 'gpu.fanSpeed')?.value ?? 50)
  const power = Math.min(powerLim, Math.round((42 + load * 1.85) * 10) / 10)
  const fan = fanManual ? fanTarget : Math.round(32 + load * 0.42)
  return {
    index: 0,
    timestampMs: Date.now(),
    temperatureC: Math.round(46 + load * 0.28),
    gpuUtilPct: Math.round(Math.max(0, Math.min(100, load))),
    memUtilPct: Math.round(Math.min(100, load * 0.62)),
    encoderUtilPct: 4,
    decoderUtilPct: 0,
    memoryUsedMb: Math.round(2800 + load * 62),
    memoryTotalMb: 12282,
    powerDrawW: power,
    powerLimitW: powerLim,
    clockGraphicsMhz: Math.round(1420 + load * 13.5 + clkOff),
    clockMemoryMhz: 10501 + memOff,
    clockSmMhz: Math.round(1420 + load * 13.5 + clkOff),
    clockVideoMhz: 1650,
    fanSpeedPct: [fan, Math.max(0, fan - 2)],
    pstate: load > 25 ? 'P0' : 'P8',
    pcieGenCurrent: 4,
    pcieWidthCurrent: 16,
    throttleReasons: power >= powerLim - 4 ? ['Power cap'] : [],
    processes: [
      { pid: 4242, name: 'RDR2.exe', usedMemoryMb: 6840 },
      { pid: 1908, name: 'kwin_wayland', usedMemoryMb: 312 },
      { pid: 2411, name: 'steamwebhelper', usedMemoryMb: 148 },
    ],
  }
}

let telemetryTimer = setInterval(() => emit('nv://telemetry', [telemetry()]), settings.telemetryIntervalMs)
function restartTelemetryTimer() {
  clearInterval(telemetryTimer)
  telemetryTimer = setInterval(() => emit('nv://telemetry', [telemetry()]), Math.max(250, settings.telemetryIntervalMs))
}

let overlayVisible = false

export async function mockInvoke<T>(cmd: string, a: Record<string, any> = {}): Promise<T> {
  await sleep(60 + Math.random() * 80)
  const r = (v: unknown) => v as T
  switch (cmd) {
    case 'app_settings_get':
      return r(structuredClone(settings))
    case 'app_settings_set': {
      const intervalChanged = a.settings.telemetryIntervalMs !== settings.telemetryIntervalMs
      settings = structuredClone(a.settings)
      if (intervalChanged) restartTelemetryTimer()
      emit('nv://settings-changed', settings)
      return r(structuredClone(settings))
    }
    case 'system_info':
      return r({
        driverVersion: '615.78.08',
        kernel: '7.2.15-300.fc45.x86_64',
        distro: 'Fedora Linux 45 (KDE Plasma)',
        desktop: 'KDE Plasma 6.6',
        sessionType: 'wayland',
        protonVersions: ['Proton 11.0', 'Proton - Experimental', 'GE-Proton10-4'],
        tools: [
          { name: 'gamemode', installed: true, version: '1.8.2', path: '/usr/bin/gamemoderun' },
          { name: 'mangohud', installed: true, version: '0.8.3', path: '/usr/bin/mangohud' },
          { name: 'gamescope', installed: true, version: '3.16.29', path: '/usr/bin/gamescope' },
          { name: 'nvidia-settings', installed: true, version: '615.78.08', path: '/usr/bin/nvidia-settings' },
          { name: 'pkexec', installed: true, version: '126', path: '/usr/bin/pkexec' },
        ],
      } satisfies SystemInfo)
    case 'gpu_list':
      return r([gpu])
    case 'gpu_telemetry':
      return r(telemetry())
    case 'gpu_controls':
      return r(structuredClone(gpuControls))
    case 'gpu_set_control': {
      gpuControls = gpuControls.map((c) => (c.id === a.id ? { ...c, value: a.value } : c))
      if (a.id === 'gpu.fanMode') {
        gpuControls = gpuControls.map((c) =>
          c.id === 'gpu.fanSpeed'
            ? { ...c, available: a.value === 'manual', unavailableReason: a.value === 'manual' ? undefined : 'Set fan control to Manual first' }
            : c,
        )
      }
      return r(structuredClone(gpuControls.find((c) => c.id === a.id)))
    }
    case 'gpu_reset_controls':
      gpuControls = initialGpuControls()
      return r(structuredClone(gpuControls))
    case 'games_list':
      return r(structuredClone(games))
    case 'game_get':
      return r(structuredClone(games.find((g) => g.id === a.gameId)))
    case 'active_game':
      return r(activeGameState)
    case 'dlss_scan':
      return r(structuredClone(dlssLibsByGame[a.gameId] ?? []))
    case 'dlss_releases':
      return r(
        ['310.5.3', '310.4.0', '310.3.0', '310.2.1', '3.8.10', '3.7.20'].map((v, i) => ({
          kind: a.kind as DlssKind,
          version: v,
          platform: a.platform,
          downloadUrl: `https://github.com/NVIDIA/DLSS/releases/tag/v${v}`,
          sizeBytes: 49_800_000 + i * 1_100_000,
          sha256: null,
          cached: cachedVersions.has(`${a.kind}:${v}`),
          publishedAt: `2026-0${Math.max(1, 9 - i)}-14`,
        })) satisfies DlssRelease[],
      )
    case 'dlss_download': {
      const total = 52_000_000
      for (let i = 1; i <= 10; i++) {
        await sleep(90)
        emit('nv://dlss-download', {
          kind: a.kind,
          version: a.version,
          downloaded: Math.round((total / 10) * i),
          total,
          done: i === 10,
          error: null,
        })
      }
      cachedVersions.add(`${a.kind}:${a.version}`)
      return r({ kind: a.kind, version: a.version, platform: a.platform, downloadUrl: '#', sizeBytes: total, sha256: null, cached: true, publishedAt: '2026-10-01' })
    }
    case 'dlss_swap': {
      const libs = dlssLibsByGame[a.gameId] ?? []
      const idx = libs.findIndex((l) => l.kind === a.kind)
      if (idx >= 0) {
        const cur = libs[idx]
        const updated: DlssLibrary = {
          ...cur,
          backupVersion: cur.hasBackup ? cur.backupVersion : cur.version,
          hasBackup: true,
          version: a.version,
        }
        libs[idx] = updated
        const g = games.find((x) => x.id === a.gameId)
        if (g) {
          if (a.kind === 'sr') g.dlss.srVersion = a.version
          if (a.kind === 'fg') g.dlss.fgVersion = a.version
          if (a.kind === 'rr') g.dlss.rrVersion = a.version
        }
        return r(structuredClone(updated))
      }
      throw { kind: 'not-found', message: `No ${a.kind} library found for ${a.gameId}` }
    }
    case 'dlss_restore': {
      const libs = dlssLibsByGame[a.gameId] ?? []
      const idx = libs.findIndex((l) => l.kind === a.kind)
      if (idx >= 0) {
        const cur = libs[idx]
        const restored: DlssLibrary = {
          ...cur,
          version: cur.backupVersion ?? cur.version,
          hasBackup: false,
          backupVersion: null,
        }
        libs[idx] = restored
        const g = games.find((x) => x.id === a.gameId)
        if (g && a.kind === 'sr') g.dlss.srVersion = restored.version
        return r(structuredClone(restored))
      }
      throw { kind: 'not-found', message: 'No backup available to restore' }
    }
    case 'profile_controls':
      return r(buildProfileControls(a.profileId))
    case 'profile_set_control': {
      if (a.profileId === 'global') {
        globalValues[a.id] = a.value
      } else {
        if (!gameOverrides[a.profileId]) gameOverrides[a.profileId] = {}
        if (a.value === null) {
          delete gameOverrides[a.profileId][a.id]
        } else {
          gameOverrides[a.profileId][a.id] = a.value
        }
        const g = games.find((x) => x.id === a.profileId)
        if (g) g.hasProfile = Object.keys(gameOverrides[a.profileId]).length > 0
      }
      emit('nv://profile-changed', a.profileId)
      const updated = buildProfileControls(a.profileId).find((c) => c.id === a.id)!
      return r(updated)
    }
    case 'profile_reset': {
      if (a.profileId === 'global') {
        globalValues = Object.fromEntries(baseProfileControls().map((c) => [c.id, c.default]))
      } else {
        delete gameOverrides[a.profileId]
        const g = games.find((x) => x.id === a.profileId)
        if (g) g.hasProfile = false
      }
      emit('nv://profile-changed', a.profileId)
      return r(buildProfileControls(a.profileId))
    }
    case 'launch_preview':
      return r(buildLaunchPreview(a.profileId))
    case 'launcher_status':
      return r({
        wrapperPath: '~/.local/bin/nv-control-run',
        wrapperExists: true,
        steamRunning: true,
        steamUsers: ['12345678'],
      } satisfies LauncherStatus)
    case 'launcher_install':
    case 'launcher_uninstall': {
      const g = games.find((x) => x.id === a.gameId)
      if (!g) throw { kind: 'not-found', message: 'Game not found' }
      g.launchWrapperInstalled = cmd === 'launcher_install'
      return r(structuredClone(g))
    }
    case 'game_config_files':
      return r(
        a.gameId === 'steam:1174180'
          ? ([
              { id: 'f1', path: '/x/system.xml', displayPath: '~/…/Red Dead Redemption 2/Settings/system.xml', format: 'xml', sizeBytes: 5340, modified: 1763700000, hasBackup: true, known: true, relevance: 98 },
              { id: 'f2', path: '/x/profile.ini', displayPath: '~/…/Profiles/profile.ini', format: 'ini', sizeBytes: 912, modified: 1763600000, hasBackup: false, known: false, relevance: 40 },
            ] satisfies ConfigFile[])
          : ([
              { id: 'f2', path: '/x/settings.ini', displayPath: '~/…/Config/settings.ini', format: 'ini', sizeBytes: 1240, modified: 1763600000, hasBackup: false, known: false, relevance: 50 },
            ] satisfies ConfigFile[]),
      )
    case 'config_read':
      return r(structuredClone(configEntriesByFile[a.fileId] ?? configEntriesByFile.f2))
    case 'config_write': {
      const list = configEntriesByFile[a.fileId] ?? []
      for (const edit of a.edits as ConfigEdit[]) {
        const entry = list.find((e) => e.section === edit.section && e.key === edit.key)
        if (entry) entry.value = edit.value
      }
      return r(structuredClone(list))
    }
    case 'config_restore': {
      configEntriesByFile[a.fileId] = structuredClone(configOriginals[a.fileId] ?? [])
      return r(structuredClone(configEntriesByFile[a.fileId]))
    }
    case 'game_settings':
      return r(structuredClone(gameSettingsStore[a.gameId] ?? []))
    case 'game_set_setting': {
      const list = gameSettingsStore[a.gameId] ?? []
      const item = list.find((c) => c.id === a.id)
      if (item) item.value = a.value
      return r(structuredClone(item))
    }
    case 'game_presets':
      return r(a.gameId === 'steam:1174180' || a.gameId === 'steam:1091500' ? ['low', 'medium', 'high', 'ultra'] : [])
    case 'game_apply_preset': {
      const list = gameSettingsStore[a.gameId] ?? []
      for (const item of list) {
        if (item.id === 'game.textures') item.value = a.preset
        if (item.id === 'game.dlssQuality') item.value = a.preset === 'ultra' ? 1 : a.preset === 'high' ? 2 : 3
        if (item.id === 'game.crowdDensity') item.value = a.preset === 'ultra' ? 'high' : a.preset
      }
      return r(structuredClone(list))
    }
    case 'overlay_toggle':
      overlayVisible = !overlayVisible
      emit('nv://overlay-visibility', overlayVisible)
      return r(status())
    case 'overlay_set_visible':
      overlayVisible = !!a.visible
      emit('nv://overlay-visibility', overlayVisible)
      return r(status())
    case 'overlay_status':
      return r(status())
    default:
      throw { kind: 'not-implemented', message: `mock: ${cmd}` }
  }
}

function status(): OverlayStatus {
  return {
    visible: overlayVisible,
    hotkey: settings.overlayHotkey,
    backend: 'portal',
    toggleCommand: 'nv-control --toggle-overlay',
    activeGame: activeGameState,
    warning: 'On Wayland, the always-on-top overlay displays over borderless & windowed games. Exclusive XWayland fullscreen or Gamescope sessions may cover it.',
  }
}
