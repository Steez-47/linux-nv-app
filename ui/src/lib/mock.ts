// Browser-only mock backend so the UI runs with `npm run dev` (no Tauri).
// Data mirrors the real control ids the Rust backend exposes (see docs/ARCHITECTURE.md).
// UI owners may extend this freely.

import type {
  AppSettings, ConfigEntry, ConfigFile, Control, ControlKind, DlssLibrary, DlssRelease, Game,
  GpuInfo, GpuTelemetry, Json, LaunchPreview, OverlayStatus, SystemInfo,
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
function ctl(p: Partial<Control> & Pick<Control, 'id' | 'label' | 'group' | 'kind' | 'value'>): Control {
  return {
    default: p.value, available: true, requiresPrivilege: false, applyTiming: 'live', inherited: false, advanced: false, ...p,
  } as Control
}

const PRESETS = select(
  ['default', 'App default', 'Use what the game ships with'],
  ['render_preset_latest', 'Latest / Recommended', 'Newest transformer model (DLSS 4.5+)'],
  ['render_preset_k', 'Preset K', 'Transformer, 2nd gen'],
  ['render_preset_l', 'Preset L'], ['render_preset_m', 'Preset M'],
  ['render_preset_j', 'Preset J', 'Transformer, 1st gen'],
  ['render_preset_e', 'Preset E', 'CNN, best ghosting/stability balance'],
  ['render_preset_c', 'Preset C', 'CNN, fast-paced'],
)

// ── state ──
let settings: AppSettings = {
  overlayHotkey: 'Alt+Z', overlayPosition: 'right', overlayOpacity: 0.92, overlayShowTelemetry: true,
  theme: 'system', accentColor: '#76b900', reduceTransparency: false, reduceMotion: false,
  telemetryIntervalMs: 1000, startMinimized: false, closeToTray: true, autostart: false,
  temperatureUnit: 'c', applyGpuOnStart: false, checkDlssUpdates: true,
}

const gpu: GpuInfo = {
  index: 0, name: 'NVIDIA GeForce RTX 4070 SUPER', uuid: 'GPU-mock', pciBusId: '00000000:01:00.0',
  driverVersion: '615.78.08', cudaVersion: '13.4', vbiosVersion: '95.04.5E.00.01', architecture: 'Ada Lovelace',
  memoryTotalMb: 12282, pcieGenMax: 4, pcieWidthMax: 16, powerLimitDefaultW: 220, powerLimitMinW: 100,
  powerLimitMaxW: 245, fanCount: 2,
}

let gpuControls: Control[] = [
  ctl({ id: 'gpu.powerLimit', label: 'Power limit', group: 'Power', kind: slider(100, 245, 1, 'W'), value: 220, requiresPrivilege: true, description: 'Maximum board power the GPU may draw.' }),
  ctl({ id: 'gpu.powerMizer', label: 'Performance mode', group: 'Power', kind: select(['adaptive', 'Adaptive'], ['max', 'Prefer maximum performance'], ['auto', 'Auto']), value: 'adaptive' }),
  ctl({ id: 'gpu.persistence', label: 'Persistence mode', group: 'Power', kind: toggle, value: false, requiresPrivilege: true, advanced: true }),
  ctl({ id: 'gpu.clockOffset', label: 'Core clock offset', group: 'Clocks', kind: slider(-500, 500, 5, 'MHz'), value: 0, requiresPrivilege: true }),
  ctl({ id: 'gpu.memOffset', label: 'Memory clock offset', group: 'Clocks', kind: slider(-1000, 2000, 10, 'MHz'), value: 0, requiresPrivilege: true }),
  ctl({ id: 'gpu.lockedClocks', label: 'Lock max GPU clock', group: 'Clocks', kind: slider(0, 3105, 15, 'MHz'), value: 0, requiresPrivilege: true, advanced: true, description: '0 = unlocked' }),
  ctl({ id: 'gpu.fanMode', label: 'Fan control', group: 'Cooling', kind: select(['auto', 'Automatic'], ['manual', 'Manual']), value: 'auto' }),
  ctl({ id: 'gpu.fanSpeed', label: 'Fan speed', group: 'Cooling', kind: slider(30, 100, 1, '%'), value: 50, available: false, unavailableReason: 'Set fan control to Manual first' }),
  ctl({ id: 'gpu.digitalVibrance', label: 'Digital vibrance', group: 'Display', kind: slider(-1024, 1023, 1), value: 0, available: false, unavailableReason: 'Requires X11 (nvidia-settings) — not available on Wayland sessions' }),
]

const profileControls = (): Control[] => [
  ctl({ id: 'dlss.sr.override', label: 'Override Super Resolution', group: 'Super Resolution', kind: toggle, value: true, applyTiming: 'next-launch', description: 'Force the driver-side DLSS SR preset & mode below.' }),
  ctl({ id: 'dlss.sr.preset', label: 'Model preset', group: 'Super Resolution', kind: PRESETS, value: 'render_preset_latest', applyTiming: 'next-launch' }),
  ctl({ id: 'dlss.sr.mode', label: 'Quality mode', group: 'Super Resolution', kind: select(['default', 'App default'], ['dlaa', 'DLAA (native)'], ['quality', 'Quality'], ['balanced', 'Balanced'], ['performance', 'Performance'], ['ultra_performance', 'Ultra Performance'], ['custom', 'Custom scale']), value: 'default', applyTiming: 'next-launch' }),
  ctl({ id: 'dlss.sr.scale', label: 'Custom render scale', group: 'Super Resolution', kind: slider(33, 100, 1, '%'), value: 67, applyTiming: 'next-launch', available: false, unavailableReason: 'Set quality mode to Custom scale' }),
  ctl({ id: 'dlss.rr.override', label: 'Override Ray Reconstruction', group: 'Ray Reconstruction', kind: toggle, value: false, applyTiming: 'next-launch' }),
  ctl({ id: 'dlss.rr.preset', label: 'Model preset', group: 'Ray Reconstruction', kind: PRESETS, value: 'default', applyTiming: 'next-launch' }),
  ctl({ id: 'dlss.fg.override', label: 'Override Frame Generation', group: 'Frame Generation', kind: toggle, value: false, applyTiming: 'next-launch' }),
  ctl({ id: 'dlss.fg.multiFrame', label: 'Multi Frame Generation', group: 'Frame Generation', kind: select([0, 'App controlled'], [1, '2×'], [2, '3× (RTX 50)'], [3, '4× (RTX 50)']), value: 0, applyTiming: 'next-launch' }),
  ctl({ id: 'dlss.ngxUpdater', label: 'Auto-update DLSS (NGX updater)', group: 'Libraries', kind: toggle, value: true, applyTiming: 'next-launch', description: 'PROTON_ENABLE_NGX_UPDATER=1 — driver downloads the newest DLSS DLLs into the prefix.' }),
  ctl({ id: 'dlss.indicator', label: 'Show DLSS indicator', group: 'Libraries', kind: toggle, value: false, applyTiming: 'next-launch' }),
  ctl({ id: 'nv.smoothMotion', label: 'Smooth Motion', group: 'Latency & Frame pacing', kind: toggle, value: false, applyTiming: 'next-launch', description: 'Driver frame generation for any Vulkan/DX game. Do not combine with DLSS FG.' }),
  ctl({ id: 'nv.reflex', label: 'Reflex (Vulkan layer)', group: 'Latency & Frame pacing', kind: toggle, value: true, applyTiming: 'next-launch' }),
  ctl({ id: 'perf.fpsLimit', label: 'Frame rate limit', group: 'Latency & Frame pacing', kind: slider(0, 360, 1, 'fps'), value: 0, applyTiming: 'next-launch', description: '0 = unlimited (DXVK_FRAME_RATE / VKD3D)' }),
  ctl({ id: 'wrap.gamemode', label: 'Feral GameMode', group: 'Wrappers', kind: toggle, value: true, applyTiming: 'next-launch' }),
  ctl({ id: 'wrap.mangohud', label: 'MangoHud', group: 'Wrappers', kind: toggle, value: false, applyTiming: 'next-launch' }),
  ctl({ id: 'proton.hdr', label: 'HDR', group: 'Proton', kind: toggle, value: false, applyTiming: 'next-launch' }),
  ctl({ id: 'proton.wayland', label: 'Native Wayland (Proton)', group: 'Proton', kind: toggle, value: false, applyTiming: 'next-launch', advanced: true }),
]

const games: Game[] = [
  { id: 'steam:1174180', source: 'steam', appId: '1174180', name: 'Red Dead Redemption 2', installDir: '~/.local/share/Steam/steamapps/common/Red Dead Redemption 2', prefixDir: '~/.local/share/Steam/steamapps/compatdata/1174180', runtime: { type: 'proton', version: 'Proton 11.0' }, coverUrl: 'https://cdn.cloudflare.steamstatic.com/steam/apps/1174180/library_600x900.jpg', heroUrl: 'https://cdn.cloudflare.steamstatic.com/steam/apps/1174180/library_hero.jpg', sizeBytes: 121e9, lastPlayed: 1763700000, dlss: { hasDlss: true, srVersion: '2.2.10.0', fgVersion: null, rrVersion: null, ngxUpdaterSrVersion: '310.5.3' }, launchWrapperInstalled: true, hasProfile: true, hasKnownSettings: true },
  { id: 'steam:2060160', source: 'steam', appId: '2060160', name: 'The Farmer Was Replaced', installDir: '…', prefixDir: null, runtime: { type: 'native' }, coverUrl: 'https://cdn.cloudflare.steamstatic.com/steam/apps/2060160/library_600x900.jpg', heroUrl: null, sizeBytes: 3e8, lastPlayed: 1763000000, dlss: { hasDlss: false, srVersion: null, fgVersion: null, rrVersion: null, ngxUpdaterSrVersion: null }, launchWrapperInstalled: false, hasProfile: false, hasKnownSettings: false },
  { id: 'steam:252950', source: 'steam', appId: '252950', name: 'Rocket League', installDir: '…', prefixDir: '…', runtime: { type: 'proton', version: 'Proton - Experimental' }, coverUrl: 'https://cdn.cloudflare.steamstatic.com/steam/apps/252950/library_600x900.jpg', heroUrl: null, sizeBytes: 2.4e10, lastPlayed: 1763600000, dlss: { hasDlss: false, srVersion: null, fgVersion: null, rrVersion: null, ngxUpdaterSrVersion: null }, launchWrapperInstalled: false, hasProfile: false, hasKnownSettings: true },
]

const t0 = Date.now()
function telemetry(): GpuTelemetry {
  const t = (Date.now() - t0) / 1000
  const load = 55 + 35 * Math.sin(t / 7) + Math.random() * 6
  return {
    index: 0, timestampMs: Date.now(), temperatureC: Math.round(48 + load * 0.22), gpuUtilPct: Math.round(Math.max(0, Math.min(100, load))),
    memUtilPct: Math.round(load * 0.6), encoderUtilPct: 0, decoderUtilPct: 0, memoryUsedMb: Math.round(2100 + load * 60), memoryTotalMb: 12282,
    powerDrawW: Math.round((40 + load * 1.8) * 10) / 10, powerLimitW: 220, clockGraphicsMhz: Math.round(1200 + load * 14), clockMemoryMhz: 10501,
    clockSmMhz: Math.round(1200 + load * 14), clockVideoMhz: 1650, fanSpeedPct: [Math.round(30 + load * 0.4), Math.round(30 + load * 0.4)], pstate: load > 30 ? 'P0' : 'P8',
    pcieGenCurrent: 4, pcieWidthCurrent: 16, throttleReasons: load > 85 ? ['Power cap'] : [], processes: [{ pid: 4242, name: 'RDR2.exe', usedMemoryMb: 6900 }],
  }
}
setInterval(() => emit('nv://telemetry', [telemetry()]), 1000)

let overlayVisible = false

export async function mockInvoke<T>(cmd: string, a: Record<string, any> = {}): Promise<T> {
  await sleep(80 + Math.random() * 120)
  const r = (v: unknown) => v as T
  switch (cmd) {
    case 'app_settings_get': return r(settings)
    case 'app_settings_set': settings = a.settings; emit('nv://settings-changed', settings); return r(settings)
    case 'system_info': return r({ driverVersion: '615.78.08', kernel: '7.2.15-300.fc45.x86_64', distro: 'Fedora Linux 45 (KDE Plasma)', desktop: 'KDE', sessionType: 'wayland', protonVersions: ['Proton 11.0', 'Proton - Experimental'], tools: [
      { name: 'gamemode', installed: true, version: '1.8.2', path: '/usr/bin/gamemoderun' }, { name: 'mangohud', installed: true, version: '0.8.3', path: '/usr/bin/mangohud' },
      { name: 'gamescope', installed: true, version: '3.16.29', path: '/usr/bin/gamescope' }, { name: 'nvidia-settings', installed: true, version: '615.78.08', path: '/usr/bin/nvidia-settings' },
      { name: 'pkexec', installed: true, version: null, path: '/usr/bin/pkexec' }] } satisfies SystemInfo)
    case 'gpu_list': return r([gpu])
    case 'gpu_telemetry': return r(telemetry())
    case 'gpu_controls': return r(gpuControls)
    case 'gpu_set_control': {
      gpuControls = gpuControls.map((c) => (c.id === a.id ? { ...c, value: a.value } : c))
      if (a.id === 'gpu.fanMode') gpuControls = gpuControls.map((c) => c.id === 'gpu.fanSpeed' ? { ...c, available: a.value === 'manual', unavailableReason: a.value === 'manual' ? undefined : 'Set fan control to Manual first' } : c)
      return r(gpuControls.find((c) => c.id === a.id))
    }
    case 'gpu_reset_controls': gpuControls = gpuControls.map((c) => ({ ...c, value: c.default })); return r(gpuControls)
    case 'games_list': return r(games)
    case 'game_get': return r(games.find((g) => g.id === a.gameId))
    case 'active_game': return r(null)
    case 'dlss_scan': return r([{ kind: 'sr', path: '…/nvngx_dlss.dll', fileName: 'nvngx_dlss.dll', version: '2.2.10.0', hasBackup: false, backupVersion: null, origin: 'game' }] satisfies DlssLibrary[])
    case 'dlss_releases': return r(['310.5.3', '310.4.0', '310.3.0', '310.2.1', '3.8.10'].map((v, i) => ({ kind: a.kind, version: v, platform: a.platform, downloadUrl: '#', sizeBytes: 52e6, sha256: null, cached: i === 0, publishedAt: null })) satisfies DlssRelease[])
    case 'dlss_download': for (let i = 1; i <= 10; i++) { await sleep(120); emit('nv://dlss-download', { kind: a.kind, version: a.version, downloaded: i * 5.2e6, total: 52e6, done: i === 10, error: null }) } return r({ kind: a.kind, version: a.version, platform: a.platform, downloadUrl: '#', sizeBytes: 52e6, sha256: null, cached: true, publishedAt: null })
    case 'dlss_swap': return r({ kind: a.kind, path: '…/nvngx_dlss.dll', fileName: 'nvngx_dlss.dll', version: a.version, hasBackup: true, backupVersion: '2.2.10.0', origin: 'game' })
    case 'dlss_restore': return r({ kind: a.kind, path: '…/nvngx_dlss.dll', fileName: 'nvngx_dlss.dll', version: '2.2.10.0', hasBackup: false, backupVersion: null, origin: 'game' })
    case 'profile_controls': return r(profileControls().map((c) => a.profileId === 'global' ? c : { ...c, inherited: true }))
    case 'profile_set_control': return r({ ...profileControls().find((c) => c.id === a.id)!, value: a.value, inherited: a.value === null })
    case 'profile_reset': return r(profileControls())
    case 'launch_preview': return r({ env: [
      { key: 'PROTON_ENABLE_NGX_UPDATER', value: '1', sourceControl: 'dlss.ngxUpdater' },
      { key: 'DXVK_NVAPI_DRS_NGX_DLSS_SR_OVERRIDE', value: 'on', sourceControl: 'dlss.sr.override' },
      { key: 'DXVK_NVAPI_DRS_NGX_DLSS_SR_OVERRIDE_RENDER_PRESET_SELECTION', value: 'render_preset_latest', sourceControl: 'dlss.sr.preset' },
      { key: 'DXVK_NVAPI_VKREFLEX', value: '1', sourceControl: 'nv.reflex' }], wrappers: ['gamemoderun'], steamLaunchOptions: 'nv-control-run %command%' } satisfies LaunchPreview)
    case 'launcher_status': return r({ wrapperPath: '~/.local/bin/nv-control-run', wrapperExists: true, steamRunning: true, steamUsers: ['12345678'] })
    case 'launcher_install': case 'launcher_uninstall': return r({ ...games.find((g) => g.id === a.gameId)!, launchWrapperInstalled: cmd === 'launcher_install' })
    case 'game_config_files': return r([
      { id: 'f1', path: '/x/system.xml', displayPath: '~/…/Red Dead Redemption 2/Settings/system.xml', format: 'xml', sizeBytes: 5300, modified: 1763700000, hasBackup: false, known: true, relevance: 98 },
      { id: 'f2', path: '/x/profile.ini', displayPath: '~/…/Profiles/profile.ini', format: 'ini', sizeBytes: 900, modified: 1763600000, hasBackup: true, known: false, relevance: 40 }] satisfies ConfigFile[])
    case 'config_read': return r([
      { section: 'graphics', key: 'dlssQuality', value: '2', valueType: 'int' }, { section: 'graphics', key: 'vsync', value: 'false', valueType: 'bool' },
      { section: 'graphics', key: 'textureQuality', value: 'kSettingLevel_Ultra', valueType: 'string' }, { section: 'video', key: 'screenWidth', value: '2560', valueType: 'int' }] satisfies ConfigEntry[])
    case 'config_write': case 'config_restore': return r([])
    case 'game_settings': return r(a.gameId === 'steam:1174180' ? [
      ctl({ id: 'game.resolution', label: 'Resolution', group: 'Display', kind: select(['2560x1440', '2560×1440'], ['1920x1080', '1920×1080'], ['3840x2160', '3840×2160']), value: '2560x1440', applyTiming: 'restart' }),
      ctl({ id: 'game.vsync', label: 'V-Sync', group: 'Display', kind: toggle, value: false, applyTiming: 'restart' }),
      ctl({ id: 'game.upscaler', label: 'Upscaler', group: 'Upscaling', kind: select(['dlss', 'DLSS'], ['taa', 'TAA'], ['fsr', 'FSR 1.0']), value: 'dlss', applyTiming: 'restart' }),
      ctl({ id: 'game.dlssQuality', label: 'DLSS quality', group: 'Upscaling', kind: select([0, 'Auto'], [1, 'Quality'], [2, 'Balanced'], [3, 'Performance']), value: 1, applyTiming: 'restart' }),
      ctl({ id: 'game.textures', label: 'Texture quality', group: 'Quality', kind: select(['low', 'Low'], ['medium', 'Medium'], ['high', 'High'], ['ultra', 'Ultra']), value: 'ultra', applyTiming: 'restart' }),
    ] : [])
    case 'game_set_setting': { const c = (await mockInvoke<Control[]>('game_settings', { gameId: a.gameId })).find((x) => x.id === a.id); return r(c ? { ...c, value: a.value } : null) }
    case 'game_presets': return r(a.gameId === 'steam:1174180' ? ['low', 'medium', 'high', 'ultra'] : [])
    case 'game_apply_preset': return r(await mockInvoke<Control[]>('game_settings', { gameId: a.gameId }))
    case 'overlay_toggle': overlayVisible = !overlayVisible; emit('nv://overlay-visibility', overlayVisible); return r(status())
    case 'overlay_set_visible': overlayVisible = !!a.visible; emit('nv://overlay-visibility', overlayVisible); return r(status())
    case 'overlay_status': return r(status())
    default: throw { kind: 'not-implemented', message: `mock: ${cmd}` }
  }
}
function status(): OverlayStatus {
  return { visible: overlayVisible, hotkey: settings.overlayHotkey, backend: 'portal', toggleCommand: 'nv-control --toggle-overlay', activeGame: null }
}
